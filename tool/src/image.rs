use core::num::NonZeroU32;
use fast_image_resize as resize;
// use rgb;
// use rgb::FromSlice;
use spng;
use std::cmp;
use std::error;
use std::fmt;
use std::io;
use std::result;
// use std::slice;

use crate::types::{BlockSize, ColorSpace, Dimensions, InputImageInfo, PixelFormat, ResizeFilter};

#[derive(Debug)]
pub enum ImageError {
    IoError(io::Error),
    PngError(spng::Error),
    ImageBufferError(resize::ImageBufferError),
    // InvalidSourceBufferSize,
    // InvalidDestinationBufferSize,
    // OutOfMemory,
    // InvalidParameters,
}

impl error::Error for ImageError {}

impl fmt::Display for ImageError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::ImageError::*;
        match self {
            IoError(err) => write!(fmt, "{}", err),
            PngError(err) => write!(fmt, "{}", err),
            ImageBufferError(err) => write!(fmt, "{}", err),
            // InvalidSourceBufferSize => write!(fmt, "Invalid source buffer size"),
            // InvalidDestinationBufferSize => write!(fmt, "Invalid destination buffer size"),
            // OutOfMemory => write!(fmt, "Out of memory"),
            // InvalidParameters => write!(fmt, "Invalid parameters"),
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

// impl From<resize::Error> for ImageError {
//     fn from(err: resize::Error) -> ImageError {
//         use resize::Error::*;
//         match err {
//             OutOfMemory => ImageError::OutOfMemory,
//             InvalidParameters => ImageError::InvalidParameters,
//         }
//     }
// }

impl From<resize::ImageBufferError> for ImageError {
    fn from(err: resize::ImageBufferError) -> ImageError {
        ImageError::ImageBufferError(err)
    }
}

pub type Result<T> = result::Result<T, ImageError>;

pub fn decode_rgba8<R>(
    read: &mut R,
    color_space: Option<ColorSpace>,
) -> Result<(InputImageInfo, Vec<u8>)>
where
    R: io::Read,
{
    let mut buffer = Vec::new();
    read.read_to_end(&mut buffer)?;

    let decoder = spng::Decoder::new(buffer.as_slice());
    let (info, mut reader) = decoder.read_info()?;
    // let channel_type = if (info.bit_depth as usize) > 8 {
    //     ChannelType::U16
    // } else {
    //     ChannelType::U8
    // };
    // let pixel_format = PixelFormat::Rgba8UnormSrgb;
    if info.color_type != spng::ColorType::RGBA || (info.bit_depth as usize) < 8 {
        // let decoder = spng::Decoder::new(buffer.as_slice()).with_output_format(
        //     if channel_type == ChannelType::U16 {
        //         spng::Format::Rgba16
        //     } else {
        //         spng::Format::Rgba8
        //     },
        // );
        let decoder = spng::Decoder::new(buffer.as_slice()).with_output_format(spng::Format::Rgba8);
        let (_, new_reader) = decoder.read_info()?;
        reader = new_reader;
    }

    // let color_format = match info.color_type {
    //     Grayscale => ColorFormat::L,
    //     GrayscaleAlpha => ColorFormat::LA,
    //     Truecolor => ColorFormat::RGB,
    //     _ => ColorFormat::RGBA,
    // };

    // let color_space = if reader.raw_context().get_srgb().is_ok() {
    //     ColorSpace::SRGB
    // } else {
    //     ColorSpace::Linear
    // };
    // let color_space = ColorSpace::SRGB;

    // let pixel_format = if srgb || reader.raw_context().get_srgb().is_ok() {
    // let pixel_format = if srgb || reader.raw_context().get_srgb().is_ok() {
    //     PixelFormat::Rgba8UnormSrgb
    // } else {
    //     PixelFormat::Rgba8Unorm
    // };
    let pixel_format = match color_space {
        Some(ColorSpace::Linear) => PixelFormat::Rgba8Unorm,
        Some(ColorSpace::Srgb) | None => PixelFormat::Rgba8UnormSrgb,
    };

    let mut data = Vec::<u8>::with_capacity(reader.output_buffer_size());
    unsafe { data.set_len(reader.output_buffer_size()) };
    reader.next_frame(&mut data)?;
    // use spng::ColorType::*;
    // let input_info = InputImageInfo {
    //     width: info.width as usize,
    //     height: info.height as usize,
    //     color_format,
    //     channel_type,
    //     color_space,
    // };
    let input_info = InputImageInfo {
        width: info.width as usize,
        height: info.height as usize,
        pixel_format,
    };

    Ok((input_info, data))
}

// // fn internal_resize_rgba<Format, T>(
// fn internal_resize_rgba<T: resize::px::f::ToFloat>(
//     src_width: usize,
//     src_height: usize,
//     dst_width: usize,
//     dst_height: usize,
//     format: resize::formats::Rgba<T, T>,
//     filter: ResizeFilter,
//     src: &[u8],
// ) -> Result<Vec<u8>> /*where Format: resize::formats::Rgba<T, T>*/ {
//     let dst_len = dst_width * dst_height * 4;
//     let mut dst = Vec::<T>::with_capacity(dst_len);
//     resize::new(
//         src_width,
//         src_height,
//         dst_width,
//         dst_height,
//         format,
//         filter.into(),
//     )?;
//         // .resize(src.as_rgba(), dst)?,
//     Ok(dst)
// }

// pub fn resize_rgba(
//     src_width: usize,
//     src_height: usize,
//     dst_width: usize,
//     dst_height: usize,
//     bit_depth: ChannelType,
//     filter: ResizeFilter,
//     src: &[u8],
// ) -> Result<Vec<u8>> {
//     let dst_len = dst_width * dst_height * 4 * bit_depth.byte_len();
//     let mut dst = Vec::<u8>::with_capacity(dst_len);
//     unsafe { dst.set_len(dst_len) };
//     use resize::Pixel::*;
//     use ChannelType::*;
//     match bit_depth {
//         Eight => resize::new(
//             src_width,
//             src_height,
//             dst_width,
//             dst_height,
//             RGBA8,
//             filter.into(),
//         )?
//         .resize(src.as_rgba(), dst.as_rgba_mut())?,
//         Sixteen => resize::new(
//             src_width,
//             src_height,
//             dst_width,
//             dst_height,
//             RGBA16,
//             filter.into(),
//         )?
//         .resize(
//             // src.as_rgba().into() as &[rgb::RGBA16],
//             // src.as_rgba_mut().into() as &mut [rgb::RGBA16],
//             unsafe { slice::from_raw_parts(src.as_ptr() as *const u16, src.len() / 2).as_rgba() },
//             unsafe {
//                 slice::from_raw_parts_mut(dst.as_mut_ptr() as *mut u16, dst.len() / 2).as_rgba_mut()
//             },
//         )?,
//     }
//     Ok(dst)
// }

/*
pub fn resize_rgba(
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    channel_type: ChannelType,
    filter: ResizeFilter,
    src: &[u8],
    dst: &mut [u8],
) -> Result<()> {
    use resize::Pixel::*;
    use ChannelType::*;
    match channel_type {
        U8 => resize::new(
            src_width,
            src_height,
            dst_width,
            dst_height,
            RGBA8,
            filter.into(),
        )?
        .resize(src.as_rgba(), dst.as_rgba_mut())?,
        U16 => resize::new(
            src_width,
            src_height,
            dst_width,
            dst_height,
            RGBA16,
            filter.into(),
        )?
        .resize(
            unsafe { slice::from_raw_parts(src.as_ptr() as *const u16, src.len() / 2).as_rgba() },
            unsafe {
                slice::from_raw_parts_mut(dst.as_mut_ptr() as *mut u16, dst.len() / 2).as_rgba_mut()
            },
        )?,
        F32 => resize::new(
            src_width,
            src_height,
            dst_width,
            dst_height,
            RGBAF32,
            filter.into(),
        )?
        .resize(
            unsafe { slice::from_raw_parts(src.as_ptr() as *const f32, src.len() / 4).as_rgba() },
            unsafe {
                slice::from_raw_parts_mut(dst.as_mut_ptr() as *mut f32, dst.len() / 4).as_rgba_mut()
            },
        )?,
    }
    Ok(())
}
*/

pub fn resize_rgba8(
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    filter: ResizeFilter,
    src_buffer: &[u8],
    dst_buffer: &mut [u8],
) -> Result<()> {
    let src = resize::ImageView::from_buffer(
        NonZeroU32::new(src_width as u32).unwrap(),
        NonZeroU32::new(src_height as u32).unwrap(),
        src_buffer,
        resize::PixelType::U8x4,
    )?;
    let mut dst = resize::ImageViewMut::from_buffer(
        NonZeroU32::new(dst_width as u32).unwrap(),
        NonZeroU32::new(dst_height as u32).unwrap(),
        dst_buffer,
        resize::PixelType::U8x4,
    )?;
    resize::Resizer::new(filter.into()).resize(&src, &mut dst).unwrap();
    Ok(())
}

/*

pub fn decode<Bytes: AsRef<[u8]>>(input: Bytes) -> Result<Bitmap<RGBA<u8>>> {
    Ok(lodepng::decode32(input)?)
}

// pub enum PixelFormat<ComponentType> {
//     RGB(ComponentType),
//     RGBA(ComponentType),
// }

fn extend_raw<PixelType: rgb::Pod>(
    src: &[PixelType],
    dst: &mut [PixelType],
    width: usize,
    height: usize,
    top: usize,
    left: usize,
    bottom: usize,
    right: usize,
    background: PixelType,
) -> Result<()> {
    if src.len() < width * height * mem::size_of::<PixelType>() {
        return Err(ImageError::InvalidSourceBufferSize);
    }

    let dst_width = left + width + right;
    let dst_height = top + height + bottom;

    if dst.len() < dst_width * dst_height * mem::size_of::<PixelType>() {
        return Err(ImageError::InvalidDestinationBufferSize);
    }

    let right_x = left + width;
    let bottom_y = top + height;

    // copy src image into dst
    for y in 0..height {
        for x in 0..width {
            dst[(y + top) * dst_width + x + left] = src[y * width + x];
        }
    }

    // extend top
    for y in 0..top {
        for x in 0..dst_width {
            dst[y * dst_width + x] = background;
        }
    }

    // extend left
    if left > 0 {
        for y in top..bottom_y {
            for x in 0..left {
                dst[y * dst_width + x] = background;
            }
        }
    }

    // extend right
    if right > 0 {
        for y in top..bottom_y {
            for x in right_x..dst_width {
                dst[y * dst_width + x] = background;
            }
        }
    }

    // extend bottom
    for y in bottom_y..dst_height {
        for x in 0..dst_width {
            dst[y * dst_width + x] = background;
        }
    }

    Ok(())
}

// #[derive(Default, Builder, Debug)]
// #[builder(setter(into))]
// pub struct Extend<PixelType: rgb::Pod> {
//     top: usize,
//     left: usize,
//     bottom: usize,
//     right: usize,
//     background: PixelType,
// }

// pub fn extend<PixelType: rgb::Pod>(
//     input: Bitmap<PixelType>,
//     options: &Extend<PixelType>,
// ) -> Result<Bitmap<PixelType>> {
//     if options.top == 0 && options.left == 0 && options.bottom == 0 && options.right == 0 {
//         return Ok(input);
//     }

//     let width = input.width + options.left + options.right;
//     let height = input.height + options.top + options.bottom;

//     let raw = vec![0u8; width*height*3];

//     PixelType::n
// }

pub fn extend<PixelType: rgb::Pod>(
    input: Bitmap<PixelType>,
    top: usize,
    left: usize,
    bottom: usize,
    right: usize,
    background: PixelType,
) -> Result<Bitmap<PixelType>> {
    let output_width = left + input.width + right;
    let output_height = top + input.height + bottom;

    let mut output_buffer = vec![PixelType::zeroed(); output_width * output_height];
    extend_raw(
        input.buffer.as_slice(),
        output_buffer.as_mut_slice(),
        input.width,
        input.height,
        top,
        left,
        bottom,
        right,
        background,
    )?;

    Ok(Bitmap::<PixelType> { buffer: output_buffer, width: output_width, height: output_height })
}
*/

// fn calc_num_mipmap_levels(width: usize, height: usize, depth: usize) -> usize {
//     1 + (cmp::max(width, cmp::max(height, depth)) as f32).log2() as usize
// }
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

fn into_usize((x, y, z): (u8, u8, u8)) -> (usize, usize, usize) {
    (x as usize, y as usize, z as usize)
}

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
        let (block_x, block_y, block_z) = into_usize(block_pixel_size.to_tuple(0));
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
