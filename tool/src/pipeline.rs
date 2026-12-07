use crate::args::{Options, Sign};
use crate::image::{Image, ImageKind, MipOption, Result};
use crate::imageops;
use crate::util::prev_power_of_two;

/// Applies flip, resize and mipmap generation as requested by the options.
pub fn prepare(mut input_image: Image, options: &Options) -> Result<Image> {
    if options.yflip {
        for mut image in input_image.iter_mut() {
            imageops::flip_y_rgba8_inplace(&mut image)?;
        }
    }

    let mut width = input_image.width();
    let mut height = input_image.height();
    let mut premultiplied_alpha = false;

    if let Some(pot) = options.pot {
        match pot {
            Some(Sign::Negative) => {
                width = prev_power_of_two(width);
                height = prev_power_of_two(height);
            }
            _ => {
                width = width.next_power_of_two();
                height = height.next_power_of_two();
            }
        }
    }

    #[allow(clippy::comparison_chain)]
    if let Some(square) = options.square {
        match square {
            Some(Sign::Negative) => {
                if width > height {
                    width = height;
                } else if height > width {
                    height = width;
                }
            }
            _ => {
                if width < height {
                    width = height;
                } else if height < width {
                    height = width;
                }
            }
        }
    }

    if width != input_image.width() || height != input_image.height() {
        let mut src_image = if input_image.format().is_srgb() {
            imageops::convert_srgb8_to_linear8(&input_image.view())?
        } else {
            input_image
        };
        imageops::multiply_alpha_inplace(&mut src_image.mut_view())?;
        premultiplied_alpha = true;
        input_image = imageops::resize_rgba8(&src_image.view(), width, height, options.filter)?;
    }

    let output_srgb = options.format.is_srgb();

    if let Some(mip_count) = options.mipmaps {
        // create mip chain
        let mip_option = mip_count.map_or_else(|| MipOption::Full, MipOption::MaxLevel);
        let mut mip_image = Image::new(
            ImageKind::D2(width, height),
            input_image.format(),
            mip_option,
        )?;
        if input_image.format().is_srgb() == output_srgb {
            imageops::copy_in(&input_image.view(), &mut mip_image.mut_view())?;
            if output_srgb {
                imageops::convert_srgb8_to_linear8_inplace(&mut input_image.mut_view())?;
            }
        } else if output_srgb {
            imageops::convert_linear8_to_srgb8_in(&input_image.view(), &mut mip_image.mut_view())?;
        } else {
            imageops::convert_srgb8_to_linear8_in(&input_image.view(), &mut mip_image.mut_view())?;
            imageops::copy_in(&mip_image.view(), &mut input_image.mut_view())?;
        };
        if !premultiplied_alpha {
            imageops::multiply_alpha_inplace(&mut input_image.mut_view())?;
            premultiplied_alpha = true;
        }
        for mut image in mip_image.iter_mut().skip(1) {
            imageops::resize_rgba8_in(&input_image.view(), &mut image, options.filter)?;
        }
        if premultiplied_alpha {
            for mut image in mip_image.iter_mut().skip(1) {
                imageops::divide_alpha_inplace(&mut image)?;
            }
        }
        if output_srgb {
            for mut image in mip_image.iter_mut().skip(1) {
                imageops::convert_linear8_to_srgb8_inplace(&mut image)?;
            }
        }
        input_image = mip_image;
    } else {
        if premultiplied_alpha {
            for mut image in input_image.iter_mut() {
                imageops::divide_alpha_inplace(&mut image)?;
            }
        }
        if input_image.format().is_srgb() != output_srgb {
            if output_srgb {
                imageops::convert_linear8_to_srgb8_inplace(&mut input_image.mut_view())?;
            } else {
                imageops::convert_srgb8_to_linear8_inplace(&mut input_image.mut_view())?;
            }
        }
    }

    Ok(input_image)
}
