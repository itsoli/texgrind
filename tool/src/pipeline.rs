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
        input_image = imageops::resize_rgba8(&input_image.view(), width, height, options.filter)?;
    }

    if let Some(mip_count) = options.mipmaps {
        let mip_option = mip_count.map_or_else(|| MipOption::Full, MipOption::MaxLevel);
        let mut mip_image = Image::new(
            ImageKind::D2(width, height),
            input_image.format(),
            mip_option,
        )?;
        imageops::copy_in(&input_image.view(), &mut mip_image.mut_view())?;
        for mut image in mip_image.iter_mut().skip(1) {
            imageops::resize_rgba8_in(&input_image.view(), &mut image, options.filter)?;
        }
        input_image = mip_image;
    }

    let output_srgb = options.format.is_srgb();
    if input_image.format().is_srgb() != output_srgb {
        for mut image in input_image.iter_mut() {
            if output_srgb {
                imageops::convert_linear8_to_srgb8_inplace(&mut image)?;
            } else {
                imageops::convert_srgb8_to_linear8_inplace(&mut image)?;
            }
        }
    }

    Ok(input_image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ColorSpace, PixelFormat};
    use clap::Parser;

    fn options(args: &[&str]) -> Options {
        Options::parse_from(["texgrind"].iter().chain(args))
    }

    fn rgba8_image(width: u32, height: u32, format: PixelFormat, pixels: &[[u8; 4]]) -> Image {
        let mut image = Image::new_2d(width, height, format).unwrap();
        for (dst, src) in image
            .mut_view()
            .as_mut_slice()
            .as_chunks_mut::<4>().0.iter_mut()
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
            for pixel in level.as_slice().as_chunks::<4>().0.iter() {
                assert_pixel_near(pixel, [200, 100, 50, 128], 2);
            }
        }
    }

    #[test]
    fn srgb_resize_keeps_dark_colors() {
        let image = rgba8_image(5, 3, PixelFormat::Rgba8UnormSrgb, &[[5, 5, 5, 255]; 15]);
        let result = prepare(image, &options(&["bc1-srgb", "--square=-"])).unwrap();
        assert_eq!((result.width(), result.height()), (3, 3));
        for pixel in result.view().as_slice().as_chunks::<4>().0.iter() {
            assert_pixel_near(pixel, [5, 5, 5, 255], 1);
        }
    }

    #[test]
    fn srgb_mip_chain_keeps_dark_colors() {
        let image = rgba8_image(8, 8, PixelFormat::Rgba8UnormSrgb, &[[5, 5, 5, 255]; 64]);
        let result = prepare(image, &options(&["bc1-srgb", "-m"])).unwrap();
        assert_eq!(result.mip_level_count(), 4);
        for level in result.iter() {
            for pixel in level.as_slice().as_chunks::<4>().0.iter() {
                assert_pixel_near(pixel, [5, 5, 5, 255], 1);
            }
        }
    }

    #[test]
    fn input_color_space_defaults_to_output_format() {
        assert_eq!(options(&["bc5"]).resolved_input_color_space(), ColorSpace::Linear);
        assert_eq!(options(&["bc7-srgb"]).resolved_input_color_space(), ColorSpace::Srgb);
        assert_eq!(
            options(&["bc5", "-c", "srgb"]).resolved_input_color_space(),
            ColorSpace::Srgb
        );
    }

    #[test]
    fn data_texture_values_pass_through_unchanged() {
        // main decodes with the output format's color space unless told otherwise
        let image = rgba8_image(2, 2, PixelFormat::Rgba8Unorm, &[[128, 128, 255, 255]; 4]);
        let result = prepare(image, &options(&["bc5", "-m"])).unwrap();
        for level in result.iter() {
            for pixel in level.as_slice().as_chunks::<4>().0.iter() {
                assert_pixel_near(pixel, [128, 128, 255, 255], 0);
            }
        }
    }

    #[test]
    fn explicit_color_space_converts_values() {
        let image = rgba8_image(2, 2, PixelFormat::Rgba8UnormSrgb, &[[128, 128, 128, 200]; 4]);
        let result = prepare(image, &options(&["bc5", "-c", "srgb"])).unwrap();
        assert_eq!(result.format(), PixelFormat::Rgba8Unorm);
        for pixel in result.view().as_slice().as_chunks::<4>().0.iter() {
            assert_pixel_near(pixel, [55, 55, 55, 200], 1);
        }
    }

    #[test]
    fn explicit_linear_input_converts_to_srgb() {
        let image = rgba8_image(2, 2, PixelFormat::Rgba8Unorm, &[[55, 0, 255, 200]; 4]);
        let result = prepare(image, &options(&["bc7-srgb", "-c", "linear"])).unwrap();
        assert_eq!(result.format(), PixelFormat::Rgba8UnormSrgb);
        for pixel in result.view().as_slice().as_chunks::<4>().0.iter() {
            assert_pixel_near(pixel, [128, 0, 255, 200], 1);
        }
    }
}
