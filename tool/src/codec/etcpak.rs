use ::etcpak_sys::{self as sys, CompressEtc1Rgb, CompressEtc2Rgb, CompressEtc2Rgba};

use rayon::prelude::*;
use std::cmp;
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::types::{Dimensions, PixelFormat};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub(crate) enum EtcFormat {
    /// ETC1, 24-bit RGB, 64-bit 4x4 block
    EtcRgb,
    /// ETC2, 4x4 24-bit RGB, 64-bit 4x4 block
    Etc2Rgb,
    /// ETC2, 4x4 32-bit RGBA, 128-bit 4x4 block
    Etc2Rgba,
}

impl EtcFormat {
    fn block_size(self) -> (usize, usize) {
        (4, 4)
    }
    fn block_bytes(self) -> usize {
        if self == EtcFormat::Etc2Rgba {
            16
        } else {
            8
        }
    }
}

impl TryFrom<PixelFormat> for EtcFormat {
    type Error = ();

    fn try_from(value: PixelFormat) -> Result<Self, Self::Error> {
        match value {
            PixelFormat::EtcRgb8 => Ok(EtcFormat::EtcRgb),
            PixelFormat::Etc2Rgb8 | PixelFormat::Etc2Rgb8Srgb => Ok(EtcFormat::Etc2Rgb),
            PixelFormat::Etc2Rgba8 | PixelFormat::Etc2Rgba8Srgb => Ok(EtcFormat::Etc2Rgba),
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
    format: EtcFormat,
}

impl EtcEncoder {
    pub fn new(format: EtcFormat) -> Result<Self, CodecError> {
        Ok(Self { format })
    }

    fn encode_part(
        &self,
        width: usize,
        height: usize,
        src: &[u8],
        dst: &mut [u8],
    ) {
        let bytes_per_pixel = 4; // 4-byte rgba source color
        let block_bytes = self.format.block_bytes();
        let (block_x, block_y) = self.format.block_size();

        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;

        let x_bytes = width * bytes_per_pixel;
        let x_bytes_max = (width - 1) * bytes_per_pixel;
        let y_bytes_max = (height - 1) * width * bytes_per_pixel;

        // compress expects color channels reversed: bgra
        let compress = match self.format {
            EtcFormat::EtcRgb => compress_etc_rgb,
            EtcFormat::Etc2Rgb => compress_etc2_rgb,
            EtcFormat::Etc2Rgba => compress_etc2_rgba,
        };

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
    }
}

impl Encoder for EtcEncoder {
    fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let (width, height) = match dim {
            Dimensions::D2(x, y) => Ok((x, y)),
            _ => Err(CodecError::Specific(format!("ETC supports only 2d"))),
        }?;

        let bytes_per_pixel = 4; // 4-byte rgba source color
        let block_bytes = self.format.block_bytes();
        let (block_x, block_y) = self.format.block_size();

        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;

        let thread_count = cmp::min(rayon::current_num_threads(), block_count_y);

        if thread_count > 1 {
            let lines_per_thread = block_count_y / thread_count;
            let src_row_bytes = width * bytes_per_pixel;
            let src_line_bytes = src_row_bytes * block_y;
            let dst_line_bytes = block_count_x * block_bytes;

            let src_chunks = src.par_chunks(src_line_bytes * lines_per_thread);
            let dst_chunks = dst.par_chunks_mut(dst_line_bytes * lines_per_thread);
            src_chunks.zip(dst_chunks).for_each(|(src, dst)| {
                let height = src.len() / src_row_bytes;
                self.encode_part(width, height, src, dst);
            });
        } else {
            self.encode_part(width, height, src, dst);
        }

        Ok(())
    }
}
