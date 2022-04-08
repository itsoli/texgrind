use async_trait::async_trait;
use std::error;
use std::fmt;
use std::result;

use crate::thread_pool::ThreadPool;
use crate::types::{ChannelType, ColorFormat, ColorSpace, CompressionFormat, Dimensions};

mod astcenc;
use astcenc::AstcEncoder;
mod etcpak;
use etcpak::{EtcEncoder, EtcFormat};

#[derive(Debug)]
pub enum CodecError {
    Specific(String),
}

impl error::Error for CodecError {}

impl fmt::Display for CodecError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::CodecError::*;
        match self {
            Specific(desc) => write!(fmt, "{}", desc),
        }
    }
}

pub type Result<T> = result::Result<T, CodecError>;

#[async_trait]
pub trait Encoder {
    async fn encode_image(&mut self, dim: Dimensions, src: &[u8], dst: &mut [u8]) -> Result<()>;
}

pub(crate) fn create_encoder(
    pool: ThreadPool,
    format: CompressionFormat,
    color_format: ColorFormat,
    channel_type: ChannelType,
    color_space: ColorSpace,
    quality: f32,
) -> Result<Box<dyn Encoder>> {
    use CompressionFormat::*;
    let encoder = match format {
        ASTC { x: _, y: _ } => {
            let (block_size, _) = format.block_info();
            Box::new(AstcEncoder::new(
                pool,
                block_size,
                color_format,
                channel_type,
                color_space,
                quality,
            )?) as Box<dyn Encoder>
        }
        ETC_RGB | ETC2_RGB | ETC2_RGBA => {
            Box::new(EtcEncoder::new(pool, EtcFormat::try_from(format).unwrap())?)
                as Box<dyn Encoder>
        }
    };
    Ok(encoder)
}
