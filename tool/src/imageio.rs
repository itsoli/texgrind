use spng;
use std::io;

use crate::image::{Image, ImageError, Result};
use crate::types::{ColorSpace, PixelFormat};

impl From<io::Error> for ImageError {
    fn from(err: io::Error) -> Self {
        Self::IoError(err)
    }
}

impl From<spng::Error> for ImageError {
    fn from(err: spng::Error) -> Self {
        Self::PngError(err)
    }
}

pub fn decode_rgba8<R: io::Read>(read: &mut R, color_space: Option<ColorSpace>) -> Result<Image> {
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

    // // indexed/palette?
    // let has_alpha = match info.color_type {
    //     spng::ColorType::RGBA | spng::ColorType::GA | spng::ColorType::Indexed => true,
    //     _ => false,
    // };

    let mut output = Image::new_2d(info.width, info.height, pixel_format)?;
    // assert!(output.byte_len() == info.buffer_size);
    reader.next_frame(output.mut_view().as_mut_slice())?;

    Ok(output)
}
