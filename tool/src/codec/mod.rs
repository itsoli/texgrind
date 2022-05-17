use std::error;
use std::fmt;
use std::result;

use crate::types::{CompressionFormat, Dimensions, PixelFormat};

mod astcenc;
use astcenc::{AstcEncoder, ComponentFormat, Profile, Swizzle, SwizzleSelector};
mod bc7enc;
use bc7enc::Bc7Encoder;
mod etcpak;
use etcpak::{EtcEncoder, EtcFormat};
mod rgbcx;
use rgbcx::{BcFormat, RgbcxEncoder};

#[derive(Debug)]
pub enum CodecError {
    Specific(String),
    UnsupportedInputFormat(PixelFormat),
    UnsupportedOutputFormat(PixelFormat),
}

impl error::Error for CodecError {}

impl fmt::Display for CodecError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::CodecError::*;
        match self {
            Specific(desc) => write!(fmt, "{}", desc),
            UnsupportedInputFormat(format) => write!(fmt, "Unsupported input format {:#?}", format),
            UnsupportedOutputFormat(format) => {
                write!(fmt, "Unsupported output format {:#?}", format)
            }
        }
    }
}

pub type Result<T> = result::Result<T, CodecError>;

pub trait Encoder {
    fn encode_image(&mut self, dim: Dimensions, src: &[u8], dst: &mut [u8]) -> Result<()>;
}

pub(crate) fn create_encoder(
    output_format: PixelFormat,
    input_format: PixelFormat,
    quality: f32,
) -> Result<Box<dyn Encoder>> {
    if input_format.is_compressed() {
        return Err(CodecError::UnsupportedInputFormat(input_format));
    }

    // todo
    if input_format.is_srgb() != output_format.is_srgb() {
        panic!("input and output formats different color space");
    }

    let encoder = match output_format.compression_format() {
        Some(CompressionFormat::Astc) => {
            let (block_size, _) = output_format.describe();
            let profile = if output_format.is_srgb() {
                Profile::LdrSrgb
            } else {
                Profile::Ldr
            };
            let mut astc_encoder = AstcEncoder::new(block_size, profile, quality)?;
            astc_encoder.set_data_type(ComponentFormat::U8);
            astc_encoder.set_swizzle(Swizzle {
                r: SwizzleSelector::Red,
                g: SwizzleSelector::Green,
                b: SwizzleSelector::Blue,
                a: SwizzleSelector::Alpha,
            });
            Box::new(astc_encoder) as Box<dyn Encoder>
        }
        Some(CompressionFormat::Bc) => match output_format.base_format() {
            PixelFormat::Bc7 => {
                Box::new(Bc7Encoder::new(quality, output_format.is_srgb())?) as Box<dyn Encoder>
            }
            _ => Box::new(RgbcxEncoder::new(
                BcFormat::try_from(output_format).unwrap(),
                quality,
            )?) as Box<dyn Encoder>,
        },
        Some(CompressionFormat::Etc) | Some(CompressionFormat::Etc2) => Box::new(EtcEncoder::new(
            EtcFormat::try_from(output_format).unwrap(),
        )?)
            as Box<dyn Encoder>,
        _ => {
            return Err(CodecError::UnsupportedOutputFormat(output_format));
        }
    };

    Ok(encoder)
}
