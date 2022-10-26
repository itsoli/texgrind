use ::wuffs_sys::*;

use std::ffi::CStr;
use std::io;
use std::mem::MaybeUninit;

use crate::image::{Image, ImageError, Result};
use crate::types::{ColorSpace, PixelFormat};

impl From<io::Error> for ImageError {
    fn from(err: io::Error) -> Self {
        Self::IoError(err)
    }
}

fn check_wuffs_status(status: wuffs_base__status__struct) -> Result<()> {
    if status.repr.is_null() {
        return Ok(());
    }
    let cstr = unsafe { CStr::from_ptr(status.repr) };
    Err(ImageError::WuffsError(format!(
        "{}",
        cstr.to_str().unwrap()
    )))
}

pub fn decode_rgba8<R: io::Read>(read: &mut R, color_space: Option<ColorSpace>) -> Result<Image> {
    unsafe {
        let mut src_buffer = Vec::new();
        read.read_to_end(&mut src_buffer)?;
        let mut src = wuffs_base__ptr_u8__reader_(src_buffer.as_mut_ptr(), src_buffer.len(), true);

        let decoder = wuffs_png__decoder__alloc();
        if decoder.is_null() {
            return Err(ImageError::WuffsError(format!("failed allocating decoder")));
        }

        let mut image_config = MaybeUninit::<wuffs_base__image_config>::uninit();
        let status = wuffs_png__decoder__decode_image_config(
            decoder,
            image_config.assume_init_mut(),
            &mut src,
        );
        check_wuffs_status(status)?;
        let mut image_config = image_config.assume_init();

        // let pixel_format = wuffs_base__pixel_config__pixel_format_(&image_config.pixcfg);
        // let has_alpha = wuffs_base__pixel_format__transparency_(&pixel_format)
        //     != WUFFS_BASE__PIXEL_ALPHA_TRANSPARENCY__OPAQUE;

        let pixel_format = match color_space {
            Some(ColorSpace::Linear) => PixelFormat::Rgba8Unorm,
            Some(ColorSpace::Srgb) | None => PixelFormat::Rgba8UnormSrgb,
        };

        let width = wuffs_base__pixel_config__width_(&image_config.pixcfg);
        let height = wuffs_base__pixel_config__height_(&image_config.pixcfg);
        let num_pixels = width as usize * height as usize;
        if num_pixels > usize::MAX / 4 {
            return Err(ImageError::WuffsError(format!(
                "excessive image dimensions"
            )));
        }

        // Override the image's native pixel format to be RGBA_NONPREMUL
        wuffs_base__pixel_config__set_(
            &mut image_config.pixcfg,
            WUFFS_BASE__PIXEL_FORMAT__RGBA_NONPREMUL,
            WUFFS_BASE__PIXEL_SUBSAMPLING__NONE,
            width,
            height,
        );

        let workbuf_len = wuffs_png__decoder__workbuf_len(decoder).max_incl;
        if workbuf_len > usize::MAX as u64 {
            return Err(ImageError::WuffsError(format!(
                "excessive working buffer length"
            )));
        }

        let mut workbuf_buffer = Vec::<u8>::with_capacity(workbuf_len as usize);
        workbuf_buffer.set_len(workbuf_len as usize);
        let workbuf_slice =
            wuffs_base__make_slice_u8_(workbuf_buffer.as_mut_ptr(), workbuf_buffer.len());

        let mut output = Image::new_2d(width, height, pixel_format)?;
        let output_slice = wuffs_base__make_slice_u8_(
            output.mut_view().as_mut_slice().as_mut_ptr(),
            output.view().byte_len(),
        );

        let mut pixel_buffer = MaybeUninit::<wuffs_base__pixel_buffer>::uninit();
        let status = wuffs_base__pixel_buffer__set_from_slice_(
            pixel_buffer.assume_init_mut(),
            &image_config.pixcfg,
            output_slice,
        );
        check_wuffs_status(status)?;
        let mut pixel_buffer = pixel_buffer.assume_init();

        let status = wuffs_png__decoder__decode_frame(
            decoder,
            &mut pixel_buffer,
            &mut src,
            WUFFS_BASE__PIXEL_BLEND__SRC as wuffs_base__pixel_blend,
            workbuf_slice,
            0 as *mut _,
        );
        check_wuffs_status(status)?;

        Ok(output)
    }
}
