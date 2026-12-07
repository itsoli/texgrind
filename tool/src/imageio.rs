use ::wuffs_sys::*;

use std::ffi::{c_void, CStr};
use std::io;
use std::mem::MaybeUninit;
use std::ptr;

use crate::image::{Image, ImageError, Result};
use crate::types::{ColorSpace, PixelFormat};

impl From<io::Error> for ImageError {
    fn from(err: io::Error) -> Self {
        Self::IoError(err)
    }
}

extern "C" {
    fn free(ptr: *mut c_void);
}

/// Owns a decoder allocated by `wuffs_png__decoder__alloc`, which must be released with `free`.
struct Decoder(*mut wuffs_png__decoder);

impl Decoder {
    fn new() -> Result<Self> {
        let decoder = unsafe { wuffs_png__decoder__alloc() };
        if decoder.is_null() {
            return Err(ImageError::WuffsError(
                "failed allocating decoder".to_string(),
            ));
        }
        Ok(Self(decoder))
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { free(self.0 as *mut c_void) };
    }
}

fn check_wuffs_status(status: wuffs_base__status__struct) -> Result<()> {
    if status.repr.is_null() {
        return Ok(());
    }
    let cstr = unsafe { CStr::from_ptr(status.repr) };
    Err(ImageError::WuffsError(cstr.to_string_lossy().into_owned()))
}

pub fn decode_rgba8<R: io::Read>(read: &mut R, color_space: ColorSpace) -> Result<Image> {
    unsafe {
        let mut src_buffer = Vec::new();
        read.read_to_end(&mut src_buffer)?;
        let mut src = wuffs_base__ptr_u8__reader_(src_buffer.as_mut_ptr(), src_buffer.len(), true);

        let decoder = Decoder::new()?;

        let mut image_config = MaybeUninit::<wuffs_base__image_config>::uninit();
        let status = wuffs_png__decoder__decode_image_config(
            decoder.0,
            image_config.as_mut_ptr(),
            &mut src,
        );
        check_wuffs_status(status)?;
        let mut image_config = image_config.assume_init();

        // let pixel_format = wuffs_base__pixel_config__pixel_format_(&image_config.pixcfg);
        // let has_alpha = wuffs_base__pixel_format__transparency_(&pixel_format)
        //     != WUFFS_BASE__PIXEL_ALPHA_TRANSPARENCY__OPAQUE;

        let pixel_format = match color_space {
            ColorSpace::Linear => PixelFormat::Rgba8Unorm,
            ColorSpace::Srgb => PixelFormat::Rgba8UnormSrgb,
        };

        let width = wuffs_base__pixel_config__width_(&image_config.pixcfg);
        let height = wuffs_base__pixel_config__height_(&image_config.pixcfg);
        let num_pixels = width as usize * height as usize;
        if num_pixels > usize::MAX / 4 {
            return Err(ImageError::WuffsError(
                "excessive image dimensions".to_string(),
            ));
        }

        // Override the image's native pixel format to be RGBA_NONPREMUL
        wuffs_base__pixel_config__set_(
            &mut image_config.pixcfg,
            WUFFS_BASE__PIXEL_FORMAT__RGBA_NONPREMUL,
            WUFFS_BASE__PIXEL_SUBSAMPLING__NONE,
            width,
            height,
        );

        let workbuf_len = wuffs_png__decoder__workbuf_len(decoder.0).max_incl;
        if workbuf_len > usize::MAX as u64 {
            return Err(ImageError::WuffsError(
                "excessive working buffer length".to_string(),
            ));
        }

        let mut workbuf_buffer: Vec<u8> = vec![0; workbuf_len as usize];
        let workbuf_slice =
            wuffs_base__make_slice_u8_(workbuf_buffer.as_mut_ptr(), workbuf_buffer.len());

        let mut output = Image::new_2d(width, height, pixel_format)?;
        let mut output_view = output.mut_view();
        let output_data = output_view.as_mut_slice();
        let output_slice = wuffs_base__make_slice_u8_(output_data.as_mut_ptr(), output_data.len());

        let mut pixel_buffer = MaybeUninit::<wuffs_base__pixel_buffer>::uninit();
        let status = wuffs_base__pixel_buffer__set_from_slice_(
            pixel_buffer.as_mut_ptr(),
            &image_config.pixcfg,
            output_slice,
        );
        check_wuffs_status(status)?;
        let mut pixel_buffer = pixel_buffer.assume_init();

        let status = wuffs_png__decoder__decode_frame(
            decoder.0,
            &mut pixel_buffer,
            &mut src,
            WUFFS_BASE__PIXEL_BLEND__SRC as wuffs_base__pixel_blend,
            workbuf_slice,
            ptr::null_mut(),
        );
        check_wuffs_status(status)?;

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1x1 RGBA PNG with the pixel (10, 20, 30, 40)
    const PNG_1X1: [u8; 70] = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xe0, 0x12, 0x91, 0xd3, 0x00, 0x00, 0x00, 0xcd, 0x00, 0x65, 0x6a, 0x99, 0x84, 0x42, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82];

    #[test]
    fn decodes_rgba_png() {
        let image = decode_rgba8(&mut &PNG_1X1[..], ColorSpace::Linear).unwrap();
        assert_eq!((image.width(), image.height()), (1, 1));
        assert_eq!(image.format(), PixelFormat::Rgba8Unorm);
        assert_eq!(image.view().as_slice(), [10, 20, 30, 40]);
    }

    #[test]
    fn color_space_selects_pixel_format() {
        let image = decode_rgba8(&mut &PNG_1X1[..], ColorSpace::Srgb).unwrap();
        assert_eq!(image.format(), PixelFormat::Rgba8UnormSrgb);
    }

    #[test]
    fn rejects_corrupt_png() {
        assert!(decode_rgba8(&mut &b"not a png"[..], ColorSpace::Linear).is_err());
        assert!(decode_rgba8(&mut &PNG_1X1[..20], ColorSpace::Linear).is_err());
    }
}
