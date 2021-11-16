use astcenc_sys::{
    astcenc_compress_image, astcenc_compress_reset, astcenc_config, astcenc_config_init,
    astcenc_context, astcenc_context_alloc, astcenc_context_free, astcenc_error,
    astcenc_error_ASTCENC_SUCCESS, astcenc_image, astcenc_swizzle, astcenc_swz_ASTCENC_SWZ_1,
    astcenc_swz_ASTCENC_SWZ_A, astcenc_swz_ASTCENC_SWZ_B, astcenc_swz_ASTCENC_SWZ_G,
    astcenc_swz_ASTCENC_SWZ_R, astcenc_type, astcenc_type_ASTCENC_TYPE_U8,
};
use async_trait::async_trait;
use futures::future::join_all;
use std::mem::MaybeUninit;
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::thread_pool::ThreadPool;
use crate::types::{BlockSize, ChannelType, ColorFormat, ColorSpace, Dimensions};

// impl From<(&str, astcenc_error)> for CodecError {
//     fn from((op, status): (&str, astcenc_error)) -> CodecError {
//         CodecError::Specific(format!("{} {}", op, status))
//     }
// }

fn check_status(status: astcenc_error, op: &str) -> Result<(), CodecError> {
    match status {
        astcenc_error_ASTCENC_SUCCESS => Ok(()),
        _ => Err(CodecError::Specific(format!("{} {}", op, status))),
    }
}

// TODO: make macro

#[derive(Clone, Copy, Debug)]
struct AstcEncoderContext(pub *mut astcenc_context);

unsafe impl Send for AstcEncoderContext {}

#[derive(Clone, Copy, Debug)]
struct AstcEncoderImage(pub astcenc_image);

impl AstcEncoderImage {
    pub fn new(dim: Dimensions, data_type: astcenc_type, data: &[u8]) -> Self {
        let (dim_x, dim_y, dim_z) = dim.to_tuple(1);
        Self(astcenc_image {
            dim_x: dim_x as u32,
            dim_y: dim_y as u32,
            dim_z: dim_z as u32,
            data_type: data_type,
            data: (&mut [data.as_ptr()]).as_mut_ptr() as *mut *mut ::std::os::raw::c_void,
        })
    }
}

unsafe impl Send for AstcEncoderImage {}

#[derive(Debug)]
struct AstcCompressionWorkload {
    pub context: AstcEncoderContext,
    pub image: AstcEncoderImage,
    pub swizzle: *const astcenc_swizzle,
    pub data_out: *mut u8,
    pub data_len: astcenc_sys::size_t,
}

unsafe impl Send for AstcCompressionWorkload {}

impl Into<astcenc_swizzle> for ColorFormat {
    fn into(self) -> astcenc_swizzle {
        use ColorFormat::*;
        match self {
            L => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_R,
                b: astcenc_swz_ASTCENC_SWZ_R,
                a: astcenc_swz_ASTCENC_SWZ_1,
            },
            LA => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_R,
                b: astcenc_swz_ASTCENC_SWZ_R,
                a: astcenc_swz_ASTCENC_SWZ_A,
            },
            RGB => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_G,
                b: astcenc_swz_ASTCENC_SWZ_B,
                a: astcenc_swz_ASTCENC_SWZ_1,
            },
            RGBA => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_G,
                b: astcenc_swz_ASTCENC_SWZ_B,
                a: astcenc_swz_ASTCENC_SWZ_A,
            },
        }
    }
}

// impl CompressionFormat {
//     pub(crate) fn to_astc_blocksize(self) -> (u32, u32, u32) {
//         use CompressionFormat::ASTC;
//         match self {
//             ASTC(x, y) => (x as u32, y as u32, 1),
//             _ => panic!("not astc"),
//         }
//     }
// }

pub(crate) struct AstcEncoder {
    pool: ThreadPool,
    config: astcenc_config,
    context: AstcEncoderContext,
    data_type: astcenc_type,
    swizzle: astcenc_swizzle,
}

impl AstcEncoder {
    pub fn new(
        pool: ThreadPool,
        block: BlockSize,
        color_format: ColorFormat,
        channel_type: ChannelType,
        color_space: ColorSpace,
        quality: f32,
    ) -> Result<Self, CodecError> {
        let profile = if color_space == ColorSpace::SRGB {
            astcenc_sys::astcenc_profile_ASTCENC_PRF_LDR_SRGB
        } else {
            astcenc_sys::astcenc_profile_ASTCENC_PRF_LDR
        };
        let (block_x, block_y, block_z) = block.to_tuple(1);
        let mut config = MaybeUninit::<astcenc_config>::uninit();
        check_status(
            unsafe {
                astcenc_config_init(
                    profile,
                    block_x as u32,
                    block_y as u32,
                    block_z as u32,
                    f32::max(0.0, f32::min(100.0, quality)),
                    0,
                    config.assume_init_mut(),
                )
            },
            "astcenc_config_init",
        )?;
        let config = unsafe { config.assume_init() };

        let mut context = MaybeUninit::<*mut astcenc_context>::uninit();
        check_status(
            unsafe {
                astcenc_context_alloc(
                    &config,
                    pool.num_threads() as std::os::raw::c_uint,
                    context.assume_init_mut() as *mut *mut astcenc_context,
                )
            },
            "astcenc_context_alloc",
        )?;
        let context = unsafe { context.assume_init() };

        Ok(Self {
            pool,
            config,
            context: AstcEncoderContext(context),
            data_type: astcenc_type_ASTCENC_TYPE_U8,
            swizzle: color_format.into(),
        })
    }
}

#[async_trait]
impl Encoder for AstcEncoder {
    async fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let mut image = AstcEncoderImage::new(dim, self.data_type, src);

        let thread_count = self.pool.num_threads();
        if thread_count > 1 {
            let mut jobs = (0..thread_count)
                .map(|thread_index| {
                    let mut work = AstcCompressionWorkload {
                        context: self.context,
                        image,
                        swizzle: &self.swizzle,
                        data_out: dst.as_mut_ptr(),
                        data_len: dst.len() as astcenc_sys::size_t,
                    };

                    let future = async move {
                        let astcenc_status = unsafe {
                            astcenc_compress_image(
                                work.context.0,
                                &mut work.image.0,
                                work.swizzle,
                                work.data_out,
                                work.data_len,
                                thread_index as std::os::raw::c_uint,
                            )
                        };

                        match astcenc_status {
                            astcenc_error_ASTCENC_SUCCESS => Ok(()),
                            _ => Err(astcenc_status),
                        }
                    };

                    self.pool.spawn(future)
                })
                .collect::<Vec<_>>();

            for result in join_all(jobs.iter_mut()).await {
                if let Err(status) = result {
                    check_status(status, "astcenc_compress_image")?;
                }
            }
        } else {
            check_status(
                unsafe {
                    astcenc_compress_image(
                        self.context.0,
                        &mut image.0,
                        &self.swizzle,
                        dst.as_mut_ptr(),
                        dst.len() as astcenc_sys::size_t,
                        0,
                    )
                },
                "astcenc_compress_image",
            )?;
        }

        check_status(
            unsafe { astcenc_compress_reset(self.context.0) },
            "astcenc_compress_reset",
        );

        Ok(())
    }
}

impl Drop for AstcEncoder {
    fn drop(&mut self) {
        unsafe { astcenc_context_free(self.context.0) };
    }
}
