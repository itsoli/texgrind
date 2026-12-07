use fast_image_resize as resize;
use std::{cmp, error, fmt, io, mem, result, slice};

use crate::types::{Dimensions, PixelFormat};
use crate::util::{calc_num_mipmap_levels, pad_to};

#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub enum ImageError {
    IoError(io::Error),
    WuffsError(String),
    ImageBufferError(resize::ImageBufferError),
    ResizeError(resize::ResizeError),
    MappingError(resize::MappingError),
    Invalid(&'static str),
}

impl error::Error for ImageError {}

impl fmt::Display for ImageError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::ImageError::*;
        match self {
            IoError(err) => write!(fmt, "{}", err),
            WuffsError(msg) => write!(fmt, "{}", msg),
            ImageBufferError(err) => write!(fmt, "{}", err),
            ResizeError(err) => write!(fmt, "{}", err),
            MappingError(err) => write!(fmt, "{}", err),
            Invalid(msg) => write!(fmt, "{}", msg),
        }
    }
}

pub type Result<T> = result::Result<T, ImageError>;

#[allow(dead_code)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ImageKind {
    /// width
    D1(u32),
    /// width, height
    D2(u32, u32),
    /// width, height, array_layers
    D2Array(u32, u32, u32),
    /// width, height
    Cube(u32, u32),
    /// width, height, array_layers
    CubeArray(u32, u32, u32),
    /// width, height, depth
    D3(u32, u32, u32),
}

impl ImageKind {
    pub fn dimensions(self) -> Dimensions {
        match self {
            ImageKind::D1(w) => Dimensions::D1(w),
            ImageKind::D2(w, h)
            | ImageKind::D2Array(w, h, _)
            | ImageKind::Cube(w, h)
            | ImageKind::CubeArray(w, h, _) => Dimensions::D2(w, h),
            ImageKind::D3(w, h, d) => Dimensions::D3(w, h, d),
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum MipOption {
    None,
    Full,
    MaxLevel(u32),
}

pub struct ImageView<'a> {
    dimensions: Dimensions,
    format: PixelFormat,
    data: &'a [u8],
}

impl<'a> ImageView<'a> {
    #[inline(always)]
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }
    #[inline(always)]
    pub fn width(&self) -> u32 {
        self.dimensions.width()
    }
    #[inline(always)]
    pub fn height(&self) -> u32 {
        self.dimensions.height()
    }
    // #[inline(always)]
    // pub fn depth(&self) -> u32 {
    //     self.dimensions.depth()
    // }
    #[inline(always)]
    pub fn format(&self) -> PixelFormat {
        self.format
    }
    #[inline(always)]
    pub fn as_slice(&self) -> &[u8] {
        self.data
    }
    #[inline(always)]
    pub fn byte_len(&self) -> usize {
        self.data.len()
    }
}

pub struct ImageViewMut<'a> {
    dimensions: Dimensions,
    format: &'a mut PixelFormat,
    data: &'a mut [u8],
}

impl<'a> ImageViewMut<'a> {
    #[inline(always)]
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }
    #[inline(always)]
    pub fn width(&self) -> u32 {
        self.dimensions.width()
    }
    #[inline(always)]
    pub fn height(&self) -> u32 {
        self.dimensions.height()
    }
    // #[inline(always)]
    // pub fn depth(&self) -> u32 {
    //     self.dimensions.depth()
    // }
    #[inline(always)]
    pub fn format(&self) -> PixelFormat {
        *self.format
    }
    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.data
    }

    // todo: visibility imageops only, result
    pub(crate) fn set_format(&mut self, nformat: PixelFormat) -> Result<()> {
        if self.format.base_format() != nformat.base_format() {
            return Err(ImageError::Invalid("incompatible format"));
        }

        *self.format = nformat;

        Ok(())
    }
}

struct ImageElement {
    offset: usize,
    len: usize,
    dimensions: Dimensions,
    format: PixelFormat,
}

pub struct Image {
    kind: ImageKind,
    mip_level_count: u32,
    buffer: Vec<u8>,
    elements: Vec<ImageElement>,
}

impl Image {
    pub fn new(kind: ImageKind, format: PixelFormat, mip: MipOption) -> Result<Self> {
        let (width, height, depth, array_layer_count) = match kind {
            ImageKind::D1(w) => (w, 1, 1, 1),
            ImageKind::D2(w, h) => (w, h, 1, 1),
            ImageKind::D2Array(w, h, l) => (w, h, 1, l),
            ImageKind::Cube(w, h) => (w, h, 1, 6),
            ImageKind::CubeArray(w, h, l) => (w, h, 1, l * 6),
            ImageKind::D3(w, h, d) => (w, h, d, 1),
        };
        if width == 0 || height == 0 || depth == 0 || array_layer_count == 0 {
            return Err(ImageError::Invalid("invalid image dimensions"));
        }
        if matches!(kind, ImageKind::Cube(..) | ImageKind::CubeArray(..)) && width != height {
            return Err(ImageError::Invalid("cube maps must be square"));
        }

        let mip_level_count = match mip {
            MipOption::None => 1,
            MipOption::Full => calc_num_mipmap_levels(width, height, depth),
            MipOption::MaxLevel(max_level) => {
                cmp::min(max_level, calc_num_mipmap_levels(width, height, depth))
            }
        };
        if mip_level_count == 0 {
            return Err(ImageError::Invalid("invalid number of mipmap levels"));
        }

        let (block_size, block_byte_len) = format.describe();
        let (block_x, block_y, block_z) = {
            let (x, y, z) = block_size.to_tuple(1);
            (x as u32, y as u32, z as u32)
        };

        if format.is_compressed() && block_size.len() != kind.dimensions().len() {
            return Err(ImageError::Invalid(
                "image dimensions incompatible to compression block dimensions",
            ));
        }

        let mut offset = 0;
        let mut elements = Vec::with_capacity((array_layer_count * mip_level_count) as usize);
        let (mut w, mut h, mut d) = (width, height, depth);
        let dimensions = kind.dimensions();

        for _ in 0..mip_level_count {
            let block_count_x = w.div_ceil(block_x);
            let block_count_y = h.div_ceil(block_y);
            let block_count_z = d.div_ceil(block_z);
            let block_count = (block_count_x * block_count_y * block_count_z) as usize;
            let len = block_count * block_byte_len;
            let padding = pad_to::<4>(len); // align to 4 byte

            let dimensions = match dimensions {
                Dimensions::D1(_) => Dimensions::D1(w),
                Dimensions::D2(_, _) => Dimensions::D2(w, h),
                Dimensions::D3(_, _, _) => Dimensions::D3(w, h, d),
            };

            for _ in 0..array_layer_count {
                elements.push(ImageElement {
                    offset,
                    len,
                    dimensions,
                    format,
                });
                offset += len + padding;
            }

            w = cmp::max(1, w / 2);
            h = cmp::max(1, h / 2);
            d = cmp::max(1, d / 2);
        }

        let buffer = vec![0; offset];

        Ok(Self {
            kind,
            mip_level_count,
            buffer,
            elements,
        })
    }

    pub fn new_2d(width: u32, height: u32, format: PixelFormat) -> Result<Self> {
        Self::new(ImageKind::D2(width, height), format, MipOption::None)
    }

    #[inline(always)]
    pub fn kind(&self) -> ImageKind {
        self.kind
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub fn dimensions(&self) -> Dimensions {
        self.elements[0].dimensions
    }

    #[inline(always)]
    pub fn width(&self) -> u32 {
        self.elements[0].dimensions.width()
    }

    #[inline(always)]
    pub fn height(&self) -> u32 {
        self.elements[0].dimensions.height()
    }

    #[inline(always)]
    pub fn depth(&self) -> u32 {
        self.elements[0].dimensions.depth()
    }

    #[inline(always)]
    pub fn format(&self) -> PixelFormat {
        self.elements[0].format
    }

    #[inline(always)]
    pub fn mip_level_count(&self) -> u32 {
        self.mip_level_count
    }

    pub fn array_layer_count(&self) -> u32 {
        match self.kind {
            ImageKind::D2Array(_, _, l) => l,
            ImageKind::Cube(_, _) => 6,
            ImageKind::CubeArray(_, _, l) => l * 6,
            _ => 1,
        }
    }

    #[inline(always)]
    fn index_of(&self, mipmap_level: u32, array_layer: u32) -> usize {
        (mipmap_level * self.array_layer_count() + array_layer) as usize
    }

    pub fn view_at(&self, mipmap_level: u32, array_layer: u32) -> ImageView<'_> {
        let e = &self.elements[self.index_of(mipmap_level, array_layer)];
        ImageView {
            dimensions: e.dimensions,
            format: e.format,
            data: &self.buffer[e.offset..(e.offset + e.len)],
        }
    }

    pub fn mut_view_at(&mut self, mipmap_level: u32, array_layer: u32) -> ImageViewMut<'_> {
        let index = self.index_of(mipmap_level, array_layer);
        let e = &mut self.elements[index];
        ImageViewMut {
            dimensions: e.dimensions,
            format: &mut e.format,
            data: &mut self.buffer[e.offset..(e.offset + e.len)],
        }
    }

    pub fn view(&self) -> ImageView<'_> {
        self.view_at(0, 0)
    }

    pub fn mut_view(&mut self) -> ImageViewMut<'_> {
        self.mut_view_at(0, 0)
    }

    pub fn iter(&self) -> impl Iterator<Item = ImageView<'_>> {
        ImageViewIterator {
            buffer: self.buffer.as_slice(),
            element: self.elements.iter(),
        }
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = ImageViewMut<'_>> {
        ImageViewIteratorMut {
            slice: self.buffer.as_mut_slice(),
            consumed: 0,
            element: self.elements.iter_mut(),
        }
    }

    #[allow(dead_code)]
    pub fn parts(&self) -> impl Iterator<Item = (u32, u32)> {
        ImageContainerIterator {
            mipmap_level_len: self.mip_level_count(),
            array_layer_len: self.array_layer_count(),
            mipmap_level: 0,
            array_layer: 0,
        }
    }
}

struct ImageContainerIterator {
    mipmap_level_len: u32,
    array_layer_len: u32,
    mipmap_level: u32,
    array_layer: u32,
}

impl Iterator for ImageContainerIterator {
    type Item = (u32, u32);
    fn next(&mut self) -> Option<Self::Item> {
        while self.mipmap_level < self.mipmap_level_len {
            if self.array_layer < self.array_layer_len {
                let part = (self.mipmap_level, self.array_layer);
                self.array_layer += 1;
                return Some(part);
            }
            self.mipmap_level += 1;
            self.array_layer = 0;
        }
        None
    }
}

struct ImageViewIterator<'a> {
    buffer: &'a [u8],
    element: slice::Iter<'a, ImageElement>,
}

impl<'a> Iterator for ImageViewIterator<'a> {
    type Item = ImageView<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.element.next() {
            Some(e) => Some(ImageView {
                dimensions: e.dimensions,
                format: e.format,
                data: &self.buffer[e.offset..e.offset + e.len],
            }),
            None => None,
        }
    }
}

struct ImageViewIteratorMut<'a> {
    /// remaining buffer, starting at offset `consumed`
    slice: &'a mut [u8],
    consumed: usize,
    element: slice::IterMut<'a, ImageElement>,
}

impl<'a> Iterator for ImageViewIteratorMut<'a> {
    type Item = ImageViewMut<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.element.next() {
            Some(e) => {
                let padding = e.offset - self.consumed;
                let (_, rest) = mem::take(&mut self.slice).split_at_mut(padding);
                let (first, rest) = rest.split_at_mut(e.len);
                self.slice = rest;
                self.consumed = e.offset + e.len;
                Some(ImageViewMut {
                    dimensions: e.dimensions,
                    format: &mut e.format,
                    data: first,
                })
            }
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// two 3 byte elements, each followed by one byte of padding
    fn padded_image() -> Image {
        let element = |offset| ImageElement {
            offset,
            len: 3,
            dimensions: Dimensions::D2(1, 1),
            format: PixelFormat::Rgba8Unorm,
        };
        Image {
            kind: ImageKind::D2(1, 1),
            mip_level_count: 2,
            buffer: vec![1, 2, 3, 0, 4, 5, 6, 0],
            elements: vec![element(0), element(4)],
        }
    }

    #[test]
    fn parts_enumerate_levels_and_layers() {
        let image = Image::new(
            ImageKind::D2Array(2, 2, 3),
            PixelFormat::Rgba8Unorm,
            MipOption::Full,
        )
        .unwrap();
        let parts: Vec<_> = image.parts().collect();
        assert_eq!(parts, [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]);
    }

    #[test]
    fn iter_skips_padding() {
        let image = padded_image();
        let data: Vec<&[u8]> = image.iter().map(|v| v.data).collect();
        assert_eq!(data, [&[1, 2, 3][..], &[4, 5, 6][..]]);
    }

    #[test]
    fn iter_mut_skips_padding() {
        let mut image = padded_image();
        for (i, mut view) in image.iter_mut().enumerate() {
            view.as_mut_slice().fill(10 + i as u8);
        }
        assert_eq!(image.buffer, [10, 10, 10, 0, 11, 11, 11, 0]);
    }

    #[test]
    fn invalid_parameters_are_errors() {
        let new = |kind, mip| Image::new(kind, PixelFormat::Rgba8Unorm, mip);
        assert!(new(ImageKind::D2(0, 4), MipOption::None).is_err());
        assert!(new(ImageKind::D2(4, 4), MipOption::MaxLevel(0)).is_err());
        assert!(new(ImageKind::Cube(4, 8), MipOption::None).is_err());
        assert!(new(ImageKind::Cube(4, 4), MipOption::None).is_ok());
        assert!(Image::new(ImageKind::D3(4, 4, 4), PixelFormat::Bc1, MipOption::None).is_err());
    }

    #[test]
    fn mip_dimensions_never_reach_zero() {
        let image = Image::new(
            ImageKind::D2(616, 472),
            PixelFormat::Bc1,
            MipOption::Full,
        )
        .unwrap();
        assert_eq!(image.mip_level_count(), 10);
        let last = image.iter().last().unwrap();
        assert_eq!(last.dimensions(), Dimensions::D2(1, 1));
        assert_eq!(last.byte_len(), 8);
    }

    #[test]
    fn level_sizes_are_whole_blocks_for_every_format() {
        use crate::test_support::expected;
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            for (w, h) in [(1, 1), (5, 7), (13, 1), (4, 4), (17, 9)] {
                let image = Image::new(ImageKind::D2(w, h), format, MipOption::Full).unwrap();
                let (mut lw, mut lh) = (w, h);
                for level in image.iter() {
                    assert_eq!(level.dimensions(), Dimensions::D2(lw, lh));
                    assert_eq!(
                        level.byte_len(),
                        want.level_bytes(lw, lh),
                        "{format:?} {w}x{h} level {lw}x{lh}"
                    );
                    lw = (lw / 2).max(1);
                    lh = (lh / 2).max(1);
                }
                assert_eq!(image.mip_level_count(), 32 - w.max(h).leading_zeros());
            }
        }
    }

    #[test]
    fn mip_dimensions_of_non_square_image() {
        let image = Image::new(ImageKind::D2(64, 4), PixelFormat::Rgba8Unorm, MipOption::Full)
            .unwrap();
        let dims: Vec<_> = image.iter().map(|v| v.dimensions()).collect();
        assert_eq!(
            dims,
            [
                Dimensions::D2(64, 4),
                Dimensions::D2(32, 2),
                Dimensions::D2(16, 1),
                Dimensions::D2(8, 1),
                Dimensions::D2(4, 1),
                Dimensions::D2(2, 1),
                Dimensions::D2(1, 1),
            ]
        );
    }
}
