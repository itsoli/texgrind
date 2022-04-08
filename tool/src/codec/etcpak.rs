use ::etcpak_sys::{self as sys, CompressEtc1Rgb, CompressEtc2Rgb, CompressEtc2Rgba};

use async_trait::async_trait;
use futures::future::join_all;
use std::cmp;
use std::error;
use std::fmt;
use std::mem::MaybeUninit;
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::thread_pool::ThreadPool;
use crate::types::CompressionFormat;
use crate::types::{BlockSize, ChannelType, ColorFormat, ColorSpace, Dimensions};

// #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
// #[repr(u32)]
// enum Error {
//     Unknown = u32::MAX,
// }

// impl error::Error for Error {}

// impl fmt::Display for Error {
//     fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
//         use self::Error::*;
//         write!(
//             fmt,
//             "{}",
//             match self {
//                 Unknown => "unknown",
//             }
//         )
//     }
// }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub(crate) enum EtcFormat {
    /// ETC1, 24-bit RGB, 64-bit 4x4 block
    ETC_RGB,
    /// ETC2, 4x4 24-bit RGB, 64-bit 4x4 block
    ETC2_RGB,
    /// ETC2, 4x4 32-bit RGBA, 128-bit 4x4 block
    ETC2_RGBA,
}

impl TryFrom<CompressionFormat> for EtcFormat {
    type Error = ();

    fn try_from(value: CompressionFormat) -> Result<Self, Self::Error> {
        match value {
            CompressionFormat::ETC_RGB => Ok(EtcFormat::ETC_RGB),
            CompressionFormat::ETC2_RGB => Ok(EtcFormat::ETC2_RGB),
            CompressionFormat::ETC2_RGBA => Ok(EtcFormat::ETC2_RGBA),
            _ => Err(()),
        }
    }
}

const USE_HEURISTICS: bool = true;

unsafe fn compress_etc_rgb(src: *const u8, dst: *mut u8, blocks: usize, width: usize) {
    CompressEtc1Rgb(
        src as *const u32,
        dst as *mut u64,
        blocks as u32,
        width as sys::size_t,
    );
}

unsafe fn compress_etc2_rgb(src: *const u8, dst: *mut u8, blocks: usize, width: usize) {
    CompressEtc2Rgb(
        src as *const u32,
        dst as *mut u64,
        blocks as u32,
        width as sys::size_t,
        USE_HEURISTICS,
    );
}

unsafe fn compress_etc2_rgba(src: *const u8, dst: *mut u8, blocks: usize, width: usize) {
    CompressEtc2Rgba(
        src as *const u32,
        dst as *mut u64,
        blocks as u32,
        width as sys::size_t,
        USE_HEURISTICS,
    );
}

pub(crate) struct EtcEncoder {
    pool: ThreadPool,
    format: EtcFormat,
}

impl EtcEncoder {
    pub fn new(pool: ThreadPool, format: EtcFormat) -> Result<Self, CodecError> {
        Ok(Self { pool, format })
    }
}

#[async_trait]
impl Encoder for EtcEncoder {
    async fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let (width, height) = match dim {
            Dimensions::D2(x, y) => Ok((x, y)),
            _ => Err(CodecError::Specific(format!("ETC supports only 2d"))),
        }?;

        // compress expects color channels reversed: bgra
        let compress = match self.format {
            EtcFormat::ETC_RGB => compress_etc_rgb,
            EtcFormat::ETC2_RGB => compress_etc2_rgb,
            EtcFormat::ETC2_RGBA => compress_etc2_rgba,
        };

        let bytes_per_pixel = 4; // 4-byte rgba source color
        let block_bytes: usize = if self.format == EtcFormat::ETC2_RGBA { 16 } else { 8 };
        let block_x: usize = 4;
        let block_y: usize = 4;

        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;

        let x_bytes = width * bytes_per_pixel;
        let x_bytes_max = (width - 1) * bytes_per_pixel;
        let y_bytes_max = (height - 1) * width * bytes_per_pixel;

        let mut block: [u8; 64] = [0; 64]; // block_x * block_y * bytes_per_pixel

        for y in 0..block_count_y {
            for x in 0..block_count_x {
                let mut block_offset = 0;
                for by in 0..block_y {
                    let src_offset_start = cmp::min(y_bytes_max, (y * block_x + by) * x_bytes);
                    let src_offset_max = src_offset_start + x_bytes_max;
                    let mut src_offset = src_offset_start + x * block_x * bytes_per_pixel;
                    for _ in 0..block_x {
                        block[block_offset + 0] = src[src_offset + 2];
                        block[block_offset + 1] = src[src_offset + 1];
                        block[block_offset + 2] = src[src_offset + 0];
                        block[block_offset + 3] = src[src_offset + 3];
                        block_offset += bytes_per_pixel;
                        src_offset = cmp::min(src_offset_max, src_offset + bytes_per_pixel);
                    }
                }

                unsafe {
                    let src_ptr = &block as *const u8;
                    let dst_ptr = dst.as_mut_ptr().add((y * block_count_x + x) * block_bytes);
                    compress(src_ptr, dst_ptr, 1, block_x);
                }
            }
        }

        Ok(())
    }
}
