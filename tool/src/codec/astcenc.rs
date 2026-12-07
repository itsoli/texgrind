use astcenc_sys::{
    self as sys, astcenc_compress_image, astcenc_compress_reset, astcenc_config_init,
    astcenc_context, astcenc_context_alloc, astcenc_context_free,
};
use rayon::prelude::*;
use std::error;
use std::fmt;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::result;

use crate::codec::{CodecError, Encoder};
use crate::types::{BlockSize, Dimensions};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
enum Error {
    // Success = sys::astcenc_error_ASTCENC_SUCCESS as u32,
    OutOfMemory = sys::astcenc_error_ASTCENC_ERR_OUT_OF_MEM,
    BadCpuFloat = sys::astcenc_error_ASTCENC_ERR_BAD_CPU_FLOAT,
    BadParam = sys::astcenc_error_ASTCENC_ERR_BAD_PARAM,
    BadBlockSize = sys::astcenc_error_ASTCENC_ERR_BAD_BLOCK_SIZE,
    BadProfile = sys::astcenc_error_ASTCENC_ERR_BAD_PROFILE,
    BadQuality = sys::astcenc_error_ASTCENC_ERR_BAD_QUALITY,
    BadSwizzle = sys::astcenc_error_ASTCENC_ERR_BAD_SWIZZLE,
    BadFlags = sys::astcenc_error_ASTCENC_ERR_BAD_FLAGS,
    BadContext = sys::astcenc_error_ASTCENC_ERR_BAD_CONTEXT,
    NotImplemented = sys::astcenc_error_ASTCENC_ERR_NOT_IMPLEMENTED,
    Unknown = u32::MAX,
}

impl error::Error for Error {}

impl Error {
    fn from_sys(e: sys::astcenc_error) -> Self {
        use self::Error::*;
        match e {
            sys::astcenc_error_ASTCENC_ERR_OUT_OF_MEM => OutOfMemory,
            sys::astcenc_error_ASTCENC_ERR_BAD_CPU_FLOAT => BadCpuFloat,
            sys::astcenc_error_ASTCENC_ERR_BAD_PARAM => BadParam,
            sys::astcenc_error_ASTCENC_ERR_BAD_BLOCK_SIZE => BadBlockSize,
            sys::astcenc_error_ASTCENC_ERR_BAD_PROFILE => BadProfile,
            sys::astcenc_error_ASTCENC_ERR_BAD_QUALITY => BadQuality,
            sys::astcenc_error_ASTCENC_ERR_BAD_SWIZZLE => BadSwizzle,
            sys::astcenc_error_ASTCENC_ERR_BAD_FLAGS => BadFlags,
            sys::astcenc_error_ASTCENC_ERR_BAD_CONTEXT => BadContext,
            sys::astcenc_error_ASTCENC_ERR_NOT_IMPLEMENTED => NotImplemented,
            _ => Unknown,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::Error::*;
        write!(
            fmt,
            "{}",
            match self {
                OutOfMemory => "out of memory",
                BadCpuFloat => "bad cpu float",
                BadParam => "bad parameter",
                BadBlockSize => "bad block size",
                BadProfile => "bad profile",
                BadQuality => "bad quality",
                BadSwizzle => "bad swizzle",
                BadFlags => "bad flags",
                BadContext => "bad context",
                NotImplemented => "not implemented",
                Unknown => "unknown",
            }
        )
    }
}

macro_rules! check_status_result {
    ($fn:expr, $err:expr) => {
        match $err {
            sys::astcenc_error_ASTCENC_SUCCESS => Ok(()),
            _ => Err(CodecError::Specific(format!(
                "{} {}",
                stringify!($fn),
                Error::from_sys($err)
            ))),
        }
    };
}

macro_rules! execute {
    ($fn:expr, $arg1:expr) => {
        check_status_result!($fn, unsafe { $fn($arg1) })
    };
    ($fn:expr, $arg1:expr, $arg2:expr) => {
        check_status_result!($fn, unsafe { $fn($arg1, $arg2) })
    };
    ($fn:expr, $arg1:expr, $arg2:expr, $arg3:expr) => {
        check_status_result!($fn, unsafe { $fn($arg1, $arg2, $arg3) })
    };
    ($fn:expr, $arg1:expr, $arg2:expr, $arg3:expr, $arg4:expr) => {
        check_status_result!($fn, unsafe { $fn($arg1, $arg2, $arg3, $arg4) })
    };
    ($fn:expr, $arg1:expr, $arg2:expr, $arg3:expr, $arg4:expr, $arg5:expr) => {
        check_status_result!($fn, unsafe { $fn($arg1, $arg2, $arg3, $arg4, $arg5) })
    };
    ($fn:expr, $arg1:expr, $arg2:expr, $arg3:expr, $arg4:expr, $arg5:expr, $arg6:expr) => {
        check_status_result!($fn, unsafe {
            $fn($arg1, $arg2, $arg3, $arg4, $arg5, $arg6)
        })
    };
    ($fn:expr, $arg1:expr, $arg2:expr, $arg3:expr, $arg4:expr, $arg5:expr, $arg6:expr, $arg7:expr) => {
        check_status_result!($fn, unsafe {
            $fn($arg1, $arg2, $arg3, $arg4, $arg5, $arg6, $arg7)
        })
    };
}

#[allow(dead_code)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SwizzleSelector {
    Red = sys::astcenc_swz_ASTCENC_SWZ_R,
    Green = sys::astcenc_swz_ASTCENC_SWZ_G,
    Blue = sys::astcenc_swz_ASTCENC_SWZ_B,
    Alpha = sys::astcenc_swz_ASTCENC_SWZ_A,
    Zero = sys::astcenc_swz_ASTCENC_SWZ_0,
    One = sys::astcenc_swz_ASTCENC_SWZ_1,
    Z = sys::astcenc_swz_ASTCENC_SWZ_Z,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Swizzle {
    pub r: SwizzleSelector,
    pub g: SwizzleSelector,
    pub b: SwizzleSelector,
    pub a: SwizzleSelector,
}

impl From<Swizzle> for sys::astcenc_swizzle {
    fn from(val: Swizzle) -> Self {
        sys::astcenc_swizzle {
            r: val.r as sys::astcenc_swz,
            g: val.g as sys::astcenc_swz,
            b: val.b as sys::astcenc_swz,
            a: val.a as sys::astcenc_swz,
        }
    }
}

// impl From<ColorFormat> for Swizzle {
//     fn from(format: ColorFormat) -> Self {
//         use ColorFormat::*;
//         use SwizzleSelector::*;
//         match format {
//             L => Swizzle {
//                 r: Red,
//                 g: Red,
//                 b: Red,
//                 a: One,
//             },
//             LA => Swizzle {
//                 r: Red,
//                 g: Red,
//                 b: Red,
//                 a: Alpha,
//             },
//             RGB => Swizzle {
//                 r: Red,
//                 g: Green,
//                 b: Blue,
//                 a: One,
//             },
//             RGBA => Swizzle {
//                 r: Red,
//                 g: Green,
//                 b: Blue,
//                 a: Alpha,
//             },
//         }
//     }
// }

/// A texel component data format.
#[allow(dead_code)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ComponentFormat {
    /// Unorm 8-bit data per component.
    U8,
    /// 16-bit float per component.
    F16,
    /// 32-bit float per component.
    F32,
}

impl From<ComponentFormat> for sys::astcenc_type {
    fn from(val: ComponentFormat) -> Self {
        use ComponentFormat::*;
        match val {
            U8 => sys::astcenc_type_ASTCENC_TYPE_U8,
            F16 => sys::astcenc_type_ASTCENC_TYPE_F16,
            F32 => sys::astcenc_type_ASTCENC_TYPE_F32,
        }
    }
}

/// A codec color profile.
#[allow(dead_code)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Profile {
    /// The LDR linear color profile.
    Ldr,
    /// The LDR sRGB color profile.
    LdrSrgb,
    /// The HDR RGB with LDR alpha color profile.
    HdrRgbLdrA,
    /// The HDR RGBA color profile.
    Hdr,
}

impl From<Profile> for sys::astcenc_profile {
    fn from(val: Profile) -> Self {
        use Profile::*;
        match val {
            Ldr => sys::astcenc_profile_ASTCENC_PRF_LDR,
            LdrSrgb => sys::astcenc_profile_ASTCENC_PRF_LDR_SRGB,
            HdrRgbLdrA => sys::astcenc_profile_ASTCENC_PRF_HDR_RGB_LDR_A,
            Hdr => sys::astcenc_profile_ASTCENC_PRF_HDR,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Context(pub *mut astcenc_context);

impl Context {
    fn new(
        block: BlockSize,
        profile: Profile,
        quality: f32,
        thread_count: usize,
    ) -> result::Result<Self, CodecError> {
        let (block_x, block_y, block_z) = block.to_tuple(1);
        let mut config = MaybeUninit::<sys::astcenc_config>::uninit();
        execute!(
            astcenc_config_init,
            profile.into(),
            block_x as u32,
            block_y as u32,
            block_z as u32,
            quality.clamp(0.0, 100.0),
            0,
            config.as_mut_ptr()
        )?;
        let config = unsafe { config.assume_init() };

        let mut context = MaybeUninit::<*mut sys::astcenc_context>::uninit();
        execute!(
            astcenc_context_alloc,
            &config,
            thread_count as std::os::raw::c_uint,
            context.as_mut_ptr(),
            std::ptr::null()
        )?;
        let context = unsafe { context.assume_init() };

        Ok(Self(context))
    }

    fn compress_image(
        &mut self,
        image: &Image,
        swizzle: Swizzle,
        dst: Destination,
        thread_index: usize,
    ) -> result::Result<(), CodecError> {
        execute!(
            astcenc_compress_image,
            self.0,
            image.as_sys(),
            &swizzle.into(),
            dst.data,
            dst.len,
            thread_index as std::os::raw::c_uint
        )?;
        Ok(())
    }

    fn reset(&mut self) -> result::Result<(), CodecError> {
        execute!(astcenc_compress_reset, self.0)
    }
}

unsafe impl Send for Context {}

#[derive(Clone, Copy, Debug)]
struct Image(sys::astcenc_image);

impl Image {
    /// `slices` holds one pointer per z-slice and must outlive the image.
    pub fn new(dim: Dimensions, data_type: ComponentFormat, slices: &[*mut c_void]) -> Self {
        let (dim_x, dim_y, dim_z) = dim.to_tuple(1);
        debug_assert_eq!(slices.len(), dim_z as usize);
        Self(sys::astcenc_image {
            dim_x,
            dim_y,
            dim_z,
            data_type: data_type.into(),
            data: slices.as_ptr() as *mut _,
        })
    }

    /// astcenc takes a non-const pointer but only reads the image description and data.
    fn as_sys(&self) -> *mut sys::astcenc_image {
        std::ptr::from_ref(&self.0).cast_mut()
    }
}

unsafe impl Send for Image {}
unsafe impl Sync for Image {}

pub(crate) struct AstcEncoder {
    context: Context,
    data_type: ComponentFormat,
    swizzle: Swizzle,
}

impl AstcEncoder {
    pub fn new(block: BlockSize, profile: Profile, quality: f32) -> Result<Self, CodecError> {
        let num_threads = rayon::current_num_threads();
        let context = Context::new(block, profile, quality, num_threads)?;
        let data_type = ComponentFormat::U8;
        let swizzle = Swizzle {
            r: SwizzleSelector::Red,
            g: SwizzleSelector::Green,
            b: SwizzleSelector::Blue,
            a: SwizzleSelector::Alpha,
        };

        Ok(Self {
            context,
            data_type,
            swizzle,
        })
    }

    pub fn set_data_type(&mut self, data_type: ComponentFormat) {
        self.data_type = data_type;
    }

    pub fn set_swizzle(&mut self, swizzle: Swizzle) {
        self.swizzle = swizzle;
    }
}

#[derive(Clone, Copy, Debug)]
struct Destination {
    pub data: *mut u8,
    pub len: usize,
}

impl Destination {
    fn new(dst: &mut [u8]) -> Self {
        Self {
            data: dst.as_mut_ptr(),
            len: dst.len(),
        }
    }
}

unsafe impl Send for Destination {}

impl Encoder for AstcEncoder {
    fn encode_image(
        &mut self,
        dim: Dimensions,
        src: &[u8],
        dst: &mut [u8],
    ) -> result::Result<(), CodecError> {
        let (_, _, dim_z) = dim.to_tuple(1);
        if src.is_empty() || !src.len().is_multiple_of(dim_z as usize) {
            return Err(CodecError::Specific("invalid src len".to_string()));
        }
        let slices: Vec<*mut c_void> = src
            .chunks_exact(src.len() / dim_z as usize)
            .map(|slice| slice.as_ptr() as *mut c_void)
            .collect();
        let image = Image::new(dim, self.data_type, &slices);

        let num_threads = rayon::current_num_threads();
        if num_threads > 1 {
            let dst = Destination::new(dst);
            (0..num_threads)
                .into_par_iter()
                .map_with((self.context, dst), |(context, dst), thread_index| {
                    context.compress_image(&image, self.swizzle, *dst, thread_index)
                })
                // propagate first error or ok
                .reduce(|| Ok(()), |a, b| if a.is_err() { a } else { b })?;
        } else {
            self.context
                .compress_image(&image, self.swizzle, Destination::new(dst), 0)?;
        }

        self.context.reset()?;

        Ok(())
    }
}

impl Drop for AstcEncoder {
    fn drop(&mut self) {
        unsafe { astcenc_context_free(self.context.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoder(block: BlockSize) -> AstcEncoder {
        AstcEncoder::new(block, Profile::Ldr, 50.0).unwrap()
    }

    fn gradient(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i * 7 % 256) as u8).collect()
    }

    #[test]
    fn encodes_2d_deterministically() {
        let src = gradient(16 * 16 * 4);
        let mut first = vec![0; 16 * 16];
        let mut second = vec![0; 16 * 16];
        let mut encoder = encoder(BlockSize::D2(4, 4));
        encoder
            .encode_image(Dimensions::D2(16, 16), &src, &mut first)
            .unwrap();
        encoder
            .encode_image(Dimensions::D2(16, 16), &src, &mut second)
            .unwrap();
        assert_eq!(first, second);
        assert!(first.iter().any(|&b| b != 0));
    }

    #[test]
    fn encodes_3d_slices() {
        let src = gradient(4 * 4 * 4 * 4);
        let mut dst = vec![0; 16];
        encoder(BlockSize::D3(4, 4, 4))
            .encode_image(Dimensions::D3(4, 4, 4), &src, &mut dst)
            .unwrap();
        assert!(dst.iter().any(|&b| b != 0));
    }

    #[test]
    fn rejects_src_not_divisible_into_slices() {
        let mut dst = vec![0; 16];
        let result = encoder(BlockSize::D3(4, 4, 4)).encode_image(
            Dimensions::D3(4, 4, 4),
            &gradient(10),
            &mut dst,
        );
        assert!(result.is_err());
    }
}
