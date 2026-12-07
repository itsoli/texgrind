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
        return Err(CodecError::Specific(
            "input and output formats have different color spaces".to_string(),
        ));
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
                BcFormat::try_from(output_format)
                    .map_err(|_| CodecError::UnsupportedOutputFormat(output_format))?,
                quality,
            )?) as Box<dyn Encoder>,
        },
        Some(CompressionFormat::Etc) | Some(CompressionFormat::Etc2) => Box::new(EtcEncoder::new(
            EtcFormat::try_from(output_format)
                .map_err(|_| CodecError::UnsupportedOutputFormat(output_format))?,
        )?)
            as Box<dyn Encoder>,
        _ => {
            return Err(CodecError::UnsupportedOutputFormat(output_format));
        }
    };

    Ok(encoder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismatched_color_spaces_are_errors() {
        let result = create_encoder(PixelFormat::Bc7Srgb, PixelFormat::Rgba8Unorm, 50.0);
        assert!(matches!(result, Err(CodecError::Specific(_))));
    }

    #[test]
    fn compressed_input_is_an_error() {
        let result = create_encoder(PixelFormat::Bc7, PixelFormat::Bc1, 50.0);
        assert!(matches!(result, Err(CodecError::UnsupportedInputFormat(_))));
    }

    #[test]
    fn uncompressed_output_is_an_error() {
        let result = create_encoder(PixelFormat::Rgba8Unorm, PixelFormat::Rgba8Unorm, 50.0);
        assert!(matches!(result, Err(CodecError::UnsupportedOutputFormat(_))));
    }

    const GUARD: usize = 16;
    const CANARY: u8 = 0xa5;

    /// Encodes one level into a zeroed buffer flanked by canary bytes, which must survive.
    fn encode_guarded(
        encoder: &mut dyn Encoder,
        dim: Dimensions,
        src: &[u8],
        len: usize,
    ) -> Vec<u8> {
        // u64 backing guarantees the alignment the bc7/bc1-5 encoders assert
        assert_eq!(len % 8, 0);
        let mut words = vec![u64::from_ne_bytes([CANARY; 8]); (len + 2 * GUARD) / 8];
        let (_, buffer, _) = unsafe { words.align_to_mut::<u8>() };
        buffer[GUARD..GUARD + len].fill(0);
        encoder
            .encode_image(dim, src, &mut buffer[GUARD..GUARD + len])
            .unwrap();
        assert!(buffer[..GUARD].iter().all(|&b| b == CANARY), "wrote before dst");
        assert!(buffer[GUARD + len..].iter().all(|&b| b == CANARY), "wrote past dst");
        buffer[GUARD..GUARD + len].to_vec()
    }

    #[test]
    fn every_format_encodes_every_mip_level_within_bounds() {
        use crate::image::MipOption;
        use crate::test_support::{expected, gradient_rgba8, input_format};
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let input_format = input_format(format);
            let mut encoder = create_encoder(format, input_format, 50.0)
                .unwrap_or_else(|e| panic!("{format:?}: {e}"));
            for (width, height, alpha) in [(5, 7, false), (13, 1, false), (16, 16, true)] {
                let input = gradient_rgba8(width, height, input_format, MipOption::Full, alpha);
                for level in input.iter() {
                    let len = want.level_bytes(level.width(), level.height());
                    let output =
                        encode_guarded(&mut *encoder, level.dimensions(), level.as_slice(), len);
                    assert!(
                        output.iter().any(|&b| b != 0),
                        "{format:?} {width}x{height} level {}x{} produced no data",
                        level.width(),
                        level.height()
                    );
                }
            }
        }
    }

    #[test]
    fn every_format_rejects_the_other_color_space() {
        use crate::test_support::{expected, input_format};
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let other = if expected(format).srgb {
                PixelFormat::Rgba8Unorm
            } else {
                PixelFormat::Rgba8UnormSrgb
            };
            assert_ne!(other, input_format(format));
            let result = create_encoder(format, other, 50.0);
            assert!(matches!(result, Err(CodecError::Specific(_))), "{format:?}");
        }
    }

    #[test]
    fn wrong_destination_size_is_an_error() {
        use crate::image::MipOption;
        use crate::test_support::{gradient_rgba8, input_format};
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let input_format = input_format(format);
            let mut encoder = create_encoder(format, input_format, 50.0).unwrap();
            let input = gradient_rgba8(8, 8, input_format, MipOption::None, false);
            let level = input.view();
            let mut dst = vec![0u64; 64]; // larger than any 8x8 level of any format
            let bytes = unsafe { dst.align_to_mut::<u8>().1 };
            let result = encoder.encode_image(level.dimensions(), level.as_slice(), &mut bytes[..8]);
            // only valid if exactly one 8 byte block fits the whole level, which 8x8 never does
            assert!(result.is_err(), "{format:?} accepted a 8 byte destination");
        }
    }
}
