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
        let src_image = if input_image.format().is_srgb() {
            imageops::convert_srgb8_to_linear8(&input_image.view())?
        } else {
            input_image
        };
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
        for mut image in mip_image.iter_mut().skip(1) {
            imageops::resize_rgba8_in(&input_image.view(), &mut image, options.filter)?;
        }
        if output_srgb {
            for mut image in mip_image.iter_mut().skip(1) {
                imageops::convert_linear8_to_srgb8_inplace(&mut image)?;
            }
        }
        input_image = mip_image;
    } else if input_image.format().is_srgb() != output_srgb {
        if output_srgb {
            imageops::convert_linear8_to_srgb8_inplace(&mut input_image.mut_view())?;
        } else {
            imageops::convert_srgb8_to_linear8_inplace(&mut input_image.mut_view())?;
        }
    }

    Ok(input_image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::PixelFormat;
    use clap::Parser;

    fn options(args: &[&str]) -> Options {
        Options::parse_from(["texgrind"].iter().chain(args))
    }

    fn rgba8_image(width: u32, height: u32, format: PixelFormat, pixels: &[[u8; 4]]) -> Image {
        let mut image = Image::new_2d(width, height, format).unwrap();
        for (dst, src) in image
            .mut_view()
            .as_mut_slice()
            .chunks_exact_mut(4)
            .zip(pixels)
        {
            dst.copy_from_slice(src);
        }
        image
    }

    fn assert_pixel_near(actual: &[u8], expected: [u8; 4], tolerance: u8) {
        for (a, e) in actual.iter().zip(expected) {
            assert!(
                a.abs_diff(e) <= tolerance,
                "pixel {actual:?} differs from {expected:?}"
            );
        }
    }

    #[test]
    fn resize_weights_color_by_alpha_once() {
        let image = rgba8_image(
            2,
            1,
            PixelFormat::Rgba8Unorm,
            &[[200, 0, 0, 128], [0, 0, 0, 255]],
        );
        let result = prepare(
            image,
            &options(&["bc7", "--square=-", "--filter", "box"]),
        )
        .unwrap();
        assert_eq!((result.width(), result.height()), (1, 1));
        // premultiplied average: (100 + 0) / 2 = 50 red over mean alpha 191.5 => ~67
        assert_pixel_near(result.view().as_slice(), [67, 0, 0, 192], 3);
    }

    #[test]
    fn mip_chain_keeps_straight_alpha_after_resize() {
        let image = rgba8_image(3, 3, PixelFormat::Rgba8Unorm, &[[200, 100, 50, 128]; 9]);
        let result = prepare(image, &options(&["bc7", "--pot", "-m"])).unwrap();
        assert_eq!(result.mip_level_count(), 3);
        for level in result.iter() {
            for pixel in level.as_slice().chunks_exact(4) {
                assert_pixel_near(pixel, [200, 100, 50, 128], 2);
            }
        }
    }
}
