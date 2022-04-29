use fast_image_resize as resize;
use spng;
use std::cmp;
use std::error;
use std::fmt;
use std::io;
use std::result;

use crate::types::{ColorSpace, Dimensions, PixelFormat};

#[derive(Debug)]
pub enum ImageError {
    IoError(io::Error),
    PngError(spng::Error),
    ImageBufferError(resize::ImageBufferError),
}

impl error::Error for ImageError {}

impl fmt::Display for ImageError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::ImageError::*;
        match self {
            IoError(err) => write!(fmt, "{}", err),
            PngError(err) => write!(fmt, "{}", err),
            ImageBufferError(err) => write!(fmt, "{}", err),
        }
    }
}

impl From<io::Error> for ImageError {
    fn from(err: io::Error) -> ImageError {
        ImageError::IoError(err)
    }
}

impl From<spng::Error> for ImageError {
    fn from(err: spng::Error) -> ImageError {
        ImageError::PngError(err)
    }
}

impl From<resize::ImageBufferError> for ImageError {
    fn from(err: resize::ImageBufferError) -> ImageError {
        ImageError::ImageBufferError(err)
    }
}

pub type Result<T> = result::Result<T, ImageError>;

enum ImageData<'a> {
    Borrowed(&'a mut [u8]),
    Owned(Vec<u8>),
}

impl<'a> ImageData<'a> {
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Self::Borrowed(slice) => slice,
            Self::Owned(vec) => vec.as_slice(),
        }
    }
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        match self {
            Self::Borrowed(slice) => slice,
            Self::Owned(vec) => vec.as_mut_slice(),
        }
    }
}

pub struct Image<'a> {
    format: PixelFormat,
    width: u32,
    height: u32,
    data: ImageData<'a>,
}

impl<'a> Image<'a> {
    pub fn data_len(format: PixelFormat, width: u32, height: u32) -> usize {
        let (block_size, byte_len) = format.describe();
        let (block_x, block_y, _) = into_u32(block_size.to_tuple(1));
        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;
        byte_len * (block_count_x * block_count_y) as usize
    }

    pub fn new(format: PixelFormat, width: u32, height: u32) -> Self {
        let len = Self::data_len(format, width, height);
        let mut buffer = Vec::<u8>::with_capacity(len);
        unsafe {
            buffer.set_len(len);
        }
        Self {
            format,
            width,
            height,
            data: ImageData::Owned(buffer),
        }
    }

    pub(self) fn from_slice_unchecked(
        slice: &'a mut [u8],
        format: PixelFormat,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            format,
            width,
            height,
            data: ImageData::Borrowed(slice),
        }
    }

    pub fn from_slice(
        slice: &'a mut [u8],
        format: PixelFormat,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        if slice.len() != Self::data_len(format, width, height) {
            panic!("invalid slice len"); // todo
        }
        Ok(Self::from_slice_unchecked(slice, format, width, height))
    }

    // todo: visibility imageops only, result
    pub(in crate) fn set_format(&mut self, nformat: PixelFormat) -> Result<()> {
        if self.format.byte_size() != nformat.byte_size()
            || self.format.block_size() == nformat.block_size()
        {
            panic!("incompatible format");
        }

        self.format = nformat;

        Ok(())
    }

    pub fn format(&self) -> PixelFormat {
        self.format
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn dimensions(&self) -> Dimensions {
        Dimensions::D2(self.width, self.height)
    }

    pub fn byte_len(&self) -> usize {
        self.data.as_slice().len()
    }

    pub fn as_slice(&self) -> &[u8] {
        self.data.as_slice()
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.data.as_mut_slice()
    }
}

pub fn decode_rgba8<'a, 'b, R>(
    read: &'a mut R,
    color_space: Option<ColorSpace>,
) -> Result<Image<'b>>
where
    R: io::Read,
{
    let mut buffer = Vec::new();
    read.read_to_end(&mut buffer)?;

    let decoder = spng::Decoder::new(buffer.as_slice());
    let (info, mut reader) = decoder.read_info()?;
    if info.color_type != spng::ColorType::RGBA || info.bit_depth != spng::BitDepth::Eight {
        let decoder = spng::Decoder::new(buffer.as_slice()).with_output_format(spng::Format::Rgba8);
        let (_, new_reader) = decoder.read_info()?;
        reader = new_reader;
    }

    let pixel_format = match color_space {
        Some(ColorSpace::Linear) => PixelFormat::Rgba8Unorm,
        Some(ColorSpace::Srgb) | None => PixelFormat::Rgba8UnormSrgb,
    };

    let mut output = Image::new(pixel_format, info.width, info.height);
    // assert!(output.byte_len() == info.buffer_size);
    reader.next_frame(output.as_mut_slice())?;

    Ok(output)
}

fn calc_num_mipmap_levels(dimensions: Dimensions) -> usize {
    let (width, height, depth) = dimensions.to_tuple(1);
    1 + (cmp::max(width, cmp::max(height, depth)) as f32).log2() as usize
}

/*
struct MipmapLevel {
    w: usize,
    h: usize,
    d: usize,
}

impl Iterator for MipmapLevel {
    type Item = (usize, usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.w == 0 && self.h == 0 && self.d == 0 {
            return None;
        }
        let ret = (
            cmp::max(1, self.w),
            cmp::max(1, self.h),
            cmp::max(1, self.d),
        );
        self.w /= 2;
        self.h /= 2;
        self.d /= 2;
        Some(ret)
    }
}

fn mipmap_levels(width: usize, height: usize, depth: usize) -> MipmapLevel {
    MipmapLevel {
        w: width,
        h: height,
        d: depth,
    }
}
*/

/*
struct MipmapLevel(u32, u32, u32);

impl Iterator for MipmapLevel {
    type Item = (u32, u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 && self.0 == 0 && self.0 == 0 {
            return None;
        }

        let ret = (
            cmp::max(1, self.0),
            cmp::max(1, self.1),
            cmp::max(1, self.2),
        );

        self.0 /= 2;
        self.1 /= 2;
        self.2 /= 2;

        Some(ret)
    }
}

fn mipmap_levels(width: u32, height: u32, depth: u32) -> MipmapLevel {
    MipmapLevel(width, height, depth)
}
*/

// fn into_usize((x, y, z): (u8, u8, u8)) -> (usize, usize, usize) {
//     (x as usize, y as usize, z as usize)
// }

fn into_u32((x, y, z): (u8, u8, u8)) -> (u32, u32, u32) {
    (x as u32, y as u32, z as u32)
}

// pub struct MipmapImages<'a>(Vec<u8>, pub Vec<Image<'a>>);
// pub type Mips<'a> = (Vec<u8>, Vec<Image<'a>>);
// pub struct MipmapImages<'a>{
//     buffer: Vec<u8>,
//     pub images: Vec<Image<'a>>,
// }

// fn mkimages<'a>(format: PixelFormat, levels: &[(u32, u32, usize)], slice: &'a mut [u8]) -> Vec::<Image<'a>> {
// fn mkimages<'a, 'b>(format: PixelFormat, levels: &[(u32, u32, usize)], slice: &'a mut [u8]) -> Vec::<Image<'b>> {
//     let mut slice2 = slice;
//     let mut images = Vec::<Image>::with_capacity(levels.len());
//     {
//         // let mut slice = buffer.as_mut_slice();
//         // let b: &mut Vec::<u8> = buffer.borrow_mut();
//         // let mut slice = b.as_mut_slice();
//         // let mut slice = buffer.as_mut_slice();
//         for (width, height, len) in levels.into_iter() {
//             let (left, right) = slice2.split_at_mut(*len);
//             slice2 = right;
//             images.push(Image::from_slice_unchecked(left, format, *width, *height));
//         }
//     }
//     images
// }

pub fn create_mipmap_images<'a>(
    format: PixelFormat,
    width: u32,
    height: u32,
    num_levels: Option<usize>,
) -> Result<Vec<Image<'a>>> {
    let dimensions = Dimensions::D2(width, height);
    let (width, height, depth) = dimensions.to_tuple(0);
    // let (block_size, _block_byte_len) = format.describe();
    let block_size = format.block_size();
    let (_block_x, block_y, block_z) = into_u32(block_size.to_tuple(0));

    if depth > 0 || block_z > 0 || height == 0 || block_y == 0 {
        panic!("only 2d images supported")
    }

    let max_levels = calc_num_mipmap_levels(dimensions);
    let num_levels = num_levels.map_or(max_levels, |num_levels| cmp::min(num_levels, max_levels));

    let (mut w, mut h) = (width, height);

    let images = (0..num_levels)
        .map(|_| {
            let width = cmp::max(1, w);
            let height = cmp::max(1, h);

            w /= 2;
            h /= 2;

            Image::new(format, width, height)
        })
        .collect();

    Ok(images)
}

/*
pub fn create_mipmap_images<'a>(
    format: PixelFormat,
    width: u32,
    height: u32,
    num_levels: Option<usize>,
// ) -> Result<(Vec<u8>, Vec<Image<'a>>)> {
) -> Result<MipmapImages<'a>> {
    let dimensions = Dimensions::D2(width, height);
    let (width, height, depth) = dimensions.to_tuple(0);
    let (block_size, block_byte_len) = format.describe();
    let (block_x, block_y, block_z) = into_u32(block_size.to_tuple(0));

    if depth > 0 || block_z > 0 || height == 0 || block_y == 0 {
        panic!("only 2d images supported")
    }

    let max_levels = calc_num_mipmap_levels(dimensions);
    let num_levels = num_levels.map_or(max_levels, |num_levels| cmp::min(num_levels, max_levels));

    let mut total_byte_len = 0;
    let (mut w, mut h) = (width, height);

    let levels = (0..num_levels)
        .map(|_| {
            let width = cmp::max(1, w);
            let height = cmp::max(1, h);
            let block_count_x = (width + block_x - 1) / block_x;
            let block_count_y = (height + block_y - 1) / block_y;
            let len = (block_count_x * block_count_y) as usize * block_byte_len;

            total_byte_len += len;

            w /= 2;
            h /= 2;

            (width, height, len)
        })
        .collect::<Vec<(u32, u32, usize)>>();

    let mut buffer = Vec::<u8>::with_capacity(total_byte_len);
    unsafe {
        buffer.set_len(total_byte_len);
    }

    // let images = {
    //     // let b = &mut buffer;
    //     // let mut slice = b.as_mut_slice();
    //     let mut slice: &mut [u8] = buffer.borrow_mut().as_mut_slice();
    //     levels.into_iter().map(|(width, height, len)| {
    //         // let slice_ = slice.borrow_mut();
    //         // let slice_ = slice;
    //         // let (left, right) = slice_.split_at_mut(len);
    //         let (left, right) = {slice.borrow_mut()}.split_at_mut(len);
    //         slice = right;
    //         Image::from_slice_unchecked(left, format, width, height)
    //     }).collect()
    // };

    // let mut images = Vec::<Image>::with_capacity(levels.len());
    // {
    //     // let mut slice = buffer.as_mut_slice();
    //     // let b: &mut Vec::<u8> = buffer.borrow_mut();
    //     // let mut slice = b.as_mut_slice();
    //     let mut slice = buffer.as_mut_slice();
    //     for (width, height, len) in levels.into_iter() {
    //         let (left, right) = slice.split_at_mut(len);
    //         slice = right;
    //         images.push(Image::from_slice_unchecked(left, format, width, height));
    //     }
    // }

    let images = mkimages(format, levels.as_slice(), buffer.as_mut_slice());

    // let mut slice = buffer.as_mut_slice();
    // let images = levels.into_iter().map(|(width, height, len)| {
    //     let (left, right) = {slice}.split_at_mut(len);
    //     slice = right;
    //     Image::from_slice_unchecked(left, format, width, height)
    // }).collect();

    // Ok((buffer, images))
    // Ok(Mips(buffer, images))
    Ok(MipmapImages { buffer, images })
}
*/

/*
struct MipmapLevelInfo {
    width: usize,
    height: usize,
    // depth: usize,
    end: usize,
}

pub struct MipmapData {
    // block_x: usize,
    // block_y: usize,
    // block_size: usize,
    buffer: Vec<u8>,
    levels: Vec<MipmapLevelInfo>,
}

impl MipmapData {
    pub fn new(
        dimensions: Dimensions,
        block_pixel_size: BlockSize,
        block_byte_size: usize,
        num_levels: Option<usize>,
    ) -> Self {
        let (width, height, depth) = dimensions.to_tuple(0);
        let (block_x, block_y, block_z) = into_u32(block_pixel_size.to_tuple(0));
        if depth > 0 || block_z > 0 || height == 0 || block_y == 0 {
            panic!("only 2d images supported")
        }
        if block_x == 0 || block_byte_size == 0 {
            panic!("invalid parameters");
        }

        let max_levels = calc_num_mipmap_levels(dimensions);
        let num_levels =
            num_levels.map_or(max_levels, |num_levels| cmp::min(num_levels, max_levels));

        let mut levels = Vec::<MipmapLevelInfo>::with_capacity(num_levels);

        let mut total_len = 0;

        let (mut w, mut h) = (width, height);
        for _ in 0..num_levels {
            let width = cmp::max(1, w);
            let height = cmp::max(1, h);
            let block_count_x = (width + block_x - 1) / block_x;
            let block_count_y = (height + block_y - 1) / block_y;
            let len = block_count_x * block_count_y * block_byte_size;

            total_len += len;
            levels.push(MipmapLevelInfo {
                width,
                height,
                end: total_len,
            });

            w /= 2;
            h /= 2;
        }

        let mut buffer = Vec::<u8>::with_capacity(total_len);
        unsafe {
            buffer.set_len(total_len);
        }
        // use std::iter;
        // buffer.extend(iter::repeat(0xaa).take(total_len));

        MipmapData { buffer, levels }
    }

    pub fn uncompressed(
        width: usize,
        height: usize,
        pixel_byte_size: usize,
        num_levels: Option<usize>,
    ) -> Self {
        Self::new(
            Dimensions::D2(width, height),
            BlockSize::D2(1, 1),
            pixel_byte_size,
            num_levels,
        )
    }

    // pub fn block_x(&self) -> usize {
    //     self.block_x
    // }

    // pub fn block_y(&self) -> usize {
    //     self.block_y
    // }

    // pub fn block_size(&self) -> usize {
    //     self.block_size
    // }

    pub fn len(&self) -> usize {
        self.levels.len()
    }

    // pub fn dimensions(&self, level: usize) -> (usize, usize) {
    //     let x = &self.levels[level];
    //     (x.width, x.height)
    // }
    pub fn dimensions(&self, level: usize) -> Dimensions {
        let x = &self.levels[level];
        Dimensions::D2(x.width, x.height)
    }

    fn slice_at_level(&self, level: usize) -> (usize, usize) {
        let end = self.levels[level].end;
        let start = if level > 0 {
            self.levels[level - 1].end
        } else {
            0
        };
        (start, end)
    }

    pub fn slice(&self, level: usize) -> &[u8] {
        let (start, end) = self.slice_at_level(level);
        &self.buffer[start..end]
    }

    pub fn mut_slice(&mut self, level: usize) -> &mut [u8] {
        let (start, end) = self.slice_at_level(level);
        &mut self.buffer[start..end]
    }

    pub fn create_slices(&self) -> Vec<&[u8]> {
        // pub fn create_slices<'a>(&'a self) -> Vec<&'a [u8]> {
        // (0..self.levels()).map(|x| self.slice(x)).collect::<Vec<_>>()
        // self.levels.fold(Vec::with_capacity(self.levels()), |acc, x| acc.push())
        let mut slices = Vec::with_capacity(self.levels.len());
        let mut start = 0;
        for level in &self.levels {
            slices.push(&self.buffer[start..level.end]);
            start = level.end;
        }
        slices
    }
}
*/
