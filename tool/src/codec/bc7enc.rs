use ::bc7enc_sys::{self as sys};

use rayon::prelude::*;
use std::mem::{size_of, MaybeUninit};
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::types::Dimensions;
use crate::util::BlockIterator;

const BLOCK_BYTE_LEN: usize = 16;
const BLOCK_SIZE_X: usize = 4;
const BLOCK_SIZE_Y: usize = 4;
const BLOCK_ENCODE_COUNT: usize = 8 * 2;

pub(crate) struct Bc7Encoder {
    params: sys::ispc_bc7e_compress_block_params,
}

impl Bc7Encoder {
    pub fn new(quality: f32, perceptual: bool) -> Result<Self, CodecError> {
        let params = unsafe {
            sys::ispc_bc7e_compress_block_init();

            let mut params = MaybeUninit::<sys::ispc_bc7e_compress_block_params>::uninit();
            let level_delta: f32 = 100.0 / 7.0;
            if quality < 1.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_ultrafast(
                    params.as_mut_ptr(),
                    perceptual,
                );
            } else if quality < 2.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_veryfast(params.as_mut_ptr(), perceptual);
            } else if quality < 3.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_fast(params.as_mut_ptr(), perceptual);
            } else if quality < 4.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_basic(params.as_mut_ptr(), perceptual);
            } else if quality < 5.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_slow(params.as_mut_ptr(), perceptual);
            } else if quality < 6.0 * level_delta {
                sys::ispc_bc7e_compress_block_params_init_veryslow(params.as_mut_ptr(), perceptual);
            } else {
                sys::ispc_bc7e_compress_block_params_init_slowest(params.as_mut_ptr(), perceptual);
            }
            params.assume_init()
        };

        Ok(Self { params })
    }

    fn compress(&self, block_offset: usize, block: &[u32], dst_offset: usize, dst: &mut [u64]) {
        unsafe {
            let count = (block_offset / (BLOCK_SIZE_X * BLOCK_SIZE_Y)) as u32;
            let src_ptr = block.as_ptr();
            let dst_ptr = dst.as_mut_ptr().add(dst_offset);
            let params = &self.params as *const _;
            sys::ispc_bc7e_compress_blocks(count, dst_ptr, src_ptr, params);
        }
    }

    fn encode_blocks(
        &self,
        width: u32,
        height: u32,
        block_start: u32,
        block_count: u32,
        src: &[u8],
        dst: &mut [u8],
    ) {
        let (prefix, src, suffix) = unsafe { src.align_to::<u32>() };
        if prefix.len() != 0 || suffix.len() != 0 {
            panic!("src data incorrectly aligned");
        }
        let (prefix, dst, suffix) = unsafe { dst.align_to_mut::<u64>() };
        if prefix.len() != 0 || suffix.len() != 0 {
            panic!("dst data incorrectly aligned");
        }

        let dst_stride = (BLOCK_BYTE_LEN / size_of::<u64>()) * BLOCK_ENCODE_COUNT;
        let block_x = BLOCK_SIZE_X as u32;
        let block_y = BLOCK_SIZE_Y as u32;

        const BLOCK_BUFFER_LEN: usize = BLOCK_SIZE_X * BLOCK_SIZE_Y * BLOCK_ENCODE_COUNT;
        let mut block: [u32; BLOCK_BUFFER_LEN] = [0; BLOCK_BUFFER_LEN];
        let mut block_offset = 0;
        let mut block_index = 0;
        let mut dst_offset = 0;

        for src_offset in BlockIterator::new(1, width, height, block_x, block_y, block_start) {
            if block_index >= block_count {
                break;
            }

            block[block_offset] = src[src_offset];

            block_offset += 1;

            if block_offset >= block.len() {
                self.compress(block_offset, &block, dst_offset, dst);

                block_offset = 0;
                block_index += 1;
                dst_offset += dst_stride;
            }
        }
        if block_offset != 0 {
            self.compress(block_offset, &block, dst_offset, dst);
        }
    }
}

impl Encoder for Bc7Encoder {
    fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let (width, height) = match dim {
            Dimensions::D2(x, y) => Ok((x, y)),
            _ => Err(CodecError::Specific(format!("BC7 supports only 2d"))),
        }?;

        let block_x = BLOCK_SIZE_X as u32;
        let block_y = BLOCK_SIZE_Y as u32;
        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;
        let block_count = block_count_x * block_count_y;
        if dst.len() != block_count as usize * BLOCK_BYTE_LEN {
            return Err(CodecError::Specific(format!("invalid dst len")));
        }

        if block_count > BLOCK_ENCODE_COUNT as u32 {
            dst.par_chunks_mut(BLOCK_BYTE_LEN * BLOCK_ENCODE_COUNT)
                .enumerate()
                .for_each(|(index, dst)| {
                    let block_start = (index * BLOCK_ENCODE_COUNT) as u32;
                    let block_count = (dst.len() / BLOCK_BYTE_LEN) as u32;
                    self.encode_blocks(width, height, block_start, block_count, src, dst);
                });
        } else {
            self.encode_blocks(width, height, 0, block_count, src, dst);
        }
        Ok(())
    }
}
