/*
use lodepng;
pub use lodepng::Bitmap;
use rgb::*;
use std::error;
use std::fmt;
use std::mem;
use std::result;

#[derive(Debug)]
pub enum ImageError {
    PngError(lodepng::Error),
    InvalidSourceBufferSize,
    InvalidDestinationBufferSize,
}

impl error::Error for ImageError {}

impl fmt::Display for ImageError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::ImageError::*;
        match self {
            PngError(err) => write!(fmt, "{}", err),
            InvalidSourceBufferSize => write!(fmt, "Invalid source buffer size"),
            InvalidDestinationBufferSize => write!(fmt, "Invalid destination buffer size"),
        }
    }
}

impl From<lodepng::Error> for ImageError {
    fn from(err: lodepng::Error) -> ImageError {
        ImageError::PngError(err)
    }
}

pub type Result<T> = result::Result<T, ImageError>;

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
