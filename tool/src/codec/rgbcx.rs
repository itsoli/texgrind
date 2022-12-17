use ::bc7enc_sys::*;

use rayon::prelude::*;
use std::mem;
use std::os::raw::c_void;
use std::ptr;
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::types::{Dimensions, PixelFormat};
use crate::util::map_range;
use crate::util::BlockIterator;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub(crate) enum BcFormat {
    /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors), also known as DXT1
    Bc1,
    /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha), also known as DXT4 & DXT5
    Bc3,
    /// 8-bit R, 64-bit 4x4 block, also known as 3Dc+ & RGTC1
    Bc4,
    /// 8-bit RG, 128-bit 4x4 block, also known as 3Dc & DXN & RGTC2
    Bc5,
}

impl BcFormat {
    const fn block_size(self) -> (u32, u32) {
        (4, 4)
    }
    fn block_bytes(self) -> usize {
        use BcFormat::*;
        match self {
            Bc1 | Bc4 => 8,
            _ => 16,
        }
    }
}

impl TryFrom<PixelFormat> for BcFormat {
    type Error = ();

    fn try_from(value: PixelFormat) -> Result<Self, Self::Error> {
        match value {
            PixelFormat::Bc1 | PixelFormat::Bc1Srgb => Ok(BcFormat::Bc1),
            PixelFormat::Bc3 | PixelFormat::Bc3Srgb => Ok(BcFormat::Bc3),
            PixelFormat::Bc4 => Ok(BcFormat::Bc4),
            PixelFormat::Bc5 => Ok(BcFormat::Bc5),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncodeParameters {
    Bc1 {
        level: u32,
        use_3color_mode: bool,
        use_transparent_texels_for_black: bool,
    },
    Bc3 {
        level: u32,
    },
    Bc3Hq {
        level: u32,
        alpha_search_radius: u32,
        alpha_modes: u32,
    },
    Bc4,
    Bc4Hq {
        alpha_search_radius: u32,
        alpha_modes: u32,
    },
    Bc5,
    Bc5Hq {
        alpha_search_radius: u32,
        alpha_modes: u32,
    },
}

impl EncodeParameters {
    pub fn create_encode_function(&self) -> Box<dyn Fn(*const u8, *mut c_void)> {
        unsafe {
            use EncodeParameters::*;
            match *self {
                Bc1 {
                    level,
                    use_3color_mode,
                    use_transparent_texels_for_black,
                } => Box::new(move |src, dst| {
                    rgbcx_encode_bc1(
                        level,
                        dst,
                        src,
                        use_3color_mode,
                        use_transparent_texels_for_black,
                        ptr::null(),
                    )
                }),
                Bc3 { level } => Box::new(move |src, dst| rgbcx_encode_bc3(level, dst, src)),
                Bc3Hq {
                    level,
                    alpha_search_radius,
                    alpha_modes,
                } => Box::new(move |src, dst| {
                    rgbcx_encode_bc3_hq(level, dst, src, alpha_search_radius, alpha_modes)
                }),
                Bc4 => Box::new(move |src, dst| rgbcx_encode_bc4(dst, src, 4)),
                Bc4Hq {
                    alpha_search_radius,
                    alpha_modes,
                } => Box::new(move |src, dst| {
                    rgbcx_encode_bc4_hq(
                        dst,
                        src,
                        4, // source pixel stride in bytes
                        alpha_search_radius,
                        alpha_modes,
                        ptr::null(),
                    );
                }),
                Bc5 => Box::new(move |src, dst| rgbcx_encode_bc5(dst, src, 0, 1, 4)),
                Bc5Hq {
                    alpha_search_radius,
                    alpha_modes,
                } => Box::new(move |src, dst| {
                    rgbcx_encode_bc5_hq(
                        dst,
                        src,
                        0, // first channel (r)
                        1, // second channel (g)
                        4, // source pixel stride in bytes
                        alpha_search_radius,
                        alpha_modes,
                    );
                }),
            }
        }
    }
}

const MAX_BLOCK_SIZE_X: usize = 4;
const MAX_BLOCK_SIZE_Y: usize = 4;
const BLOCK_ENCODE_COUNT: usize = 8 * 2;
const MIN_QUALITY: f32 = 0.0;
const MAX_QUALITY: f32 = 100.0;
const HQ_QUALITY_THRESHOLD: f32 = 50.0;
const MIN_SEARCH_RADIUS: u32 = 0;
const MAX_SEARCH_RADIUS: u32 = 32;

fn quality_to_level(quality: f32) -> u32 {
    map_range(
        quality,
        MIN_QUALITY,
        MAX_QUALITY,
        rgbcx_MIN_LEVEL as f32,
        rgbcx_MAX_LEVEL as f32,
    ) as u32
}

fn quality_to_search_radius(quality: f32) -> u32 {
    map_range(
        quality,
        HQ_QUALITY_THRESHOLD,
        MAX_QUALITY,
        MIN_SEARCH_RADIUS as f32,
        MAX_SEARCH_RADIUS as f32,
    ) as u32
}

pub(crate) struct RgbcxEncoder {
    format: BcFormat,
    params: EncodeParameters,
}

impl RgbcxEncoder {
    pub fn new(format: BcFormat, quality: f32) -> Result<Self, CodecError> {
        unsafe {
            rgbcx_init(rgbcx_bc1_approx_mode_cBC1Ideal);
        }

        use BcFormat::*;
        let params = match format {
            Bc1 => EncodeParameters::Bc1 {
                level: quality_to_level(quality),
                use_3color_mode: false,
                use_transparent_texels_for_black: false,
            },
            Bc3 => {
                if quality < HQ_QUALITY_THRESHOLD {
                    EncodeParameters::Bc3 {
                        level: quality_to_level(quality),
                    }
                } else {
                    EncodeParameters::Bc3Hq {
                        level: quality_to_level(quality),
                        alpha_search_radius: quality_to_search_radius(quality),
                        alpha_modes: rgbcx_BC4_USE_ALL_MODES,
                    }
                }
            }
            Bc4 => {
                if quality < HQ_QUALITY_THRESHOLD {
                    EncodeParameters::Bc4
                } else {
                    EncodeParameters::Bc4Hq {
                        alpha_search_radius: quality_to_search_radius(quality),
                        alpha_modes: rgbcx_BC4_USE_ALL_MODES,
                    }
                }
            }
            Bc5 => {
                if quality < HQ_QUALITY_THRESHOLD {
                    EncodeParameters::Bc5
                } else {
                    EncodeParameters::Bc5Hq {
                        alpha_search_radius: quality_to_search_radius(quality),
                        alpha_modes: rgbcx_BC4_USE_ALL_MODES,
                    }
                }
            }
        };

        Ok(Self { format, params })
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
        if !prefix.is_empty() || !suffix.is_empty() {
            panic!("src data incorrectly aligned");
        }
        let (prefix, dst, suffix) = unsafe { dst.align_to_mut::<u64>() };
        if !prefix.is_empty() || !suffix.is_empty() {
            panic!("dst data incorrectly aligned");
        }

        let (block_x, block_y) = self.format.block_size();
        let block_bytes = self.format.block_bytes();
        let block_len = (block_x * block_y) as usize;
        let dst_stride = block_bytes / mem::size_of::<u64>();

        const BLOCK_BUFFER_LEN: usize = MAX_BLOCK_SIZE_X * MAX_BLOCK_SIZE_Y;
        let mut block: [u32; BLOCK_BUFFER_LEN] = [0; BLOCK_BUFFER_LEN];
        let mut block_offset = 0;
        let mut block_index = 0;
        let mut dst_offset = 0;

        let encode = self.params.create_encode_function();

        for src_offset in BlockIterator::new(1, width, height, block_x, block_y, block_start) {
            if block_index >= block_count {
                break;
            }

            block[block_offset] = src[src_offset];

            block_offset += 1;

            if block_offset >= block_len {
                unsafe {
                    let src_ptr = block.as_ptr() as *const _;
                    let dst_ptr = dst.as_mut_ptr().add(dst_offset) as *mut c_void;
                    encode(src_ptr, dst_ptr);
                }

                block_offset = 0;
                block_index += 1;
                dst_offset += dst_stride;
            }
        }
        assert!(block_offset == 0);
    }
}

impl Encoder for RgbcxEncoder {
    fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let (width, height) = match dim {
            Dimensions::D2(x, y) => Ok((x, y)),
            _ => Err(CodecError::Specific("BC1-BC5 supports only 2d".to_string())),
        }?;

        let block_bytes = self.format.block_bytes();
        let (block_x, block_y) = self.format.block_size();
        let block_count_x = (width + block_x - 1) / block_x;
        let block_count_y = (height + block_y - 1) / block_y;
        let block_count = block_count_x * block_count_y;
        if dst.len() != block_count as usize * block_bytes {
            return Err(CodecError::Specific("invalid dst len".to_string()));
        }

        if block_count > BLOCK_ENCODE_COUNT as u32 {
            dst.par_chunks_mut(block_bytes * BLOCK_ENCODE_COUNT)
                .enumerate()
                .for_each(|(index, dst)| {
                    let block_start = (index * BLOCK_ENCODE_COUNT) as u32;
                    let block_count = (dst.len() / block_bytes) as u32;
                    self.encode_blocks(width, height, block_start, block_count, src, dst);
                });
        } else {
            self.encode_blocks(width, height, 0, block_count, src, dst);
        }
        Ok(())
    }
}
