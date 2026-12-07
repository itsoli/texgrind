use fast_image_resize as resize;
use std::sync::LazyLock;

use crate::image::{Image, ImageError, ImageView, ImageViewMut, Result};
use crate::types::{Dimensions, PixelFormat, ResizeFilter};

impl From<resize::ImageBufferError> for ImageError {
    fn from(err: resize::ImageBufferError) -> Self {
        Self::ImageBufferError(err)
    }
}

impl From<resize::ResizeError> for ImageError {
    fn from(err: resize::ResizeError) -> Self {
        Self::ResizeError(err)
    }
}

impl From<resize::MappingError> for ImageError {
    fn from(err: resize::MappingError) -> Self {
        Self::MappingError(err)
    }
}

static SRGB_MAPPER: LazyLock<resize::PixelComponentMapper> =
    LazyLock::new(resize::create_srgb_mapper);

fn ensure_2d_rgba8(dimensions: Dimensions, format: PixelFormat) -> Result<()> {
    if !matches!(dimensions, Dimensions::D2(_, _)) {
        return Err(ImageError::Invalid("operation not supported for non-2d images"));
    }
    if format != PixelFormat::Rgba8Unorm && format != PixelFormat::Rgba8UnormSrgb {
        return Err(ImageError::Invalid("operation not supported for pixel format"));
    }
    Ok(())
}

/// copys input into output image provided that dimensions and formats match
pub fn copy_in(input: &ImageView, output: &mut ImageViewMut) -> Result<()> {
    if input.format().base_format() != output.format().base_format() {
        return Err(ImageError::Invalid("input image format incompatible with output"));
    }
    if input.dimensions() != output.dimensions() {
        return Err(ImageError::Invalid("input image dimensions incompatible with output"));
    }
    output.as_mut_slice().copy_from_slice(input.as_slice());
    output.set_format(input.format())?;
    Ok(())
}

pub fn flip_y_rgba8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let row_len = input.width() as usize * input.format().byte_size();
    if row_len == 0 {
        return Ok(());
    }
    let rows = input.height() as usize;
    let (top, bottom) = input.as_mut_slice().split_at_mut(rows / 2 * row_len);
    let bottom = &mut bottom[rows % 2 * row_len..]; // skip middle row if odd
    for (t, b) in top
        .chunks_exact_mut(row_len)
        .zip(bottom.chunks_exact_mut(row_len).rev())
    {
        t.swap_with_slice(b);
    }
    Ok(())
}

fn resize_rgba8_internal(
    input: &ImageView,
    output: &mut ImageViewMut,
    filter: ResizeFilter,
) -> Result<()> {
    let src = resize::images::ImageRef::new(
        input.width(),
        input.height(),
        input.as_slice(),
        resize::PixelType::U8x4,
    )?;
    let mut dst = resize::images::Image::from_slice_u8(
        output.width(),
        output.height(),
        output.as_mut_slice(),
        resize::PixelType::U8x4,
    )?;
    // premultiplies alpha before and divides it after filtering
    let options = resize::ResizeOptions::new()
        .resize_alg(filter.into())
        .use_alpha(true);
    let mut resizer = resize::Resizer::new();

    if input.format().is_srgb() {
        // filter in linear light with 16 bit precision to not crush dark colors
        let mut linear_src =
            resize::images::Image::new(src.width(), src.height(), resize::PixelType::U16x4);
        SRGB_MAPPER.forward_map(&src, &mut linear_src)?;
        let mut linear_dst =
            resize::images::Image::new(dst.width(), dst.height(), resize::PixelType::U16x4);
        resizer.resize(&linear_src, &mut linear_dst, Some(&options))?;
        SRGB_MAPPER.backward_map(&linear_dst, &mut dst)?;
    } else {
        resizer.resize(&src, &mut dst, Some(&options))?;
    }

    Ok(())
}

pub fn resize_rgba8(
    input: &ImageView,
    nwidth: u32,
    nheight: u32,
    filter: ResizeFilter,
) -> Result<Image> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let mut output = Image::new_2d(nwidth, nheight, input.format())?;
    resize_rgba8_internal(input, &mut output.mut_view(), filter)?;
    Ok(output)
}

pub fn resize_rgba8_in(
    input: &ImageView,
    output: &mut ImageViewMut,
    filter: ResizeFilter,
) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    ensure_2d_rgba8(output.dimensions(), output.format())?;
    resize_rgba8_internal(input, output, filter)?;
    output.set_format(input.format())?;
    Ok(())
}

/*
fn extend_raw<PixelType: rgb::Pod>(
    src: &[PixelType],
    dst: &mut [PixelType],
    width: usize,
    height: usize,
    top: usize,
    left: usize,
    bottom: usize,
    right: usize,
    background: PixelType,
) -> Result<()> {
    if src.len() < width * height * mem::size_of::<PixelType>() {
        return Err(ImageError::InvalidSourceBufferSize);
    }

    let dst_width = left + width + right;
    let dst_height = top + height + bottom;

    if dst.len() < dst_width * dst_height * mem::size_of::<PixelType>() {
        return Err(ImageError::InvalidDestinationBufferSize);
    }

    let right_x = left + width;
    let bottom_y = top + height;

    // copy src image into dst
    for y in 0..height {
        for x in 0..width {
            dst[(y + top) * dst_width + x + left] = src[y * width + x];
        }
    }

    // extend top
    for y in 0..top {
        for x in 0..dst_width {
            dst[y * dst_width + x] = background;
        }
    }

    // extend left
    if left > 0 {
        for y in top..bottom_y {
            for x in 0..left {
                dst[y * dst_width + x] = background;
            }
        }
    }

    // extend right
    if right > 0 {
        for y in top..bottom_y {
            for x in right_x..dst_width {
                dst[y * dst_width + x] = background;
            }
        }
    }

    // extend bottom
    for y in bottom_y..dst_height {
        for x in 0..dst_width {
            dst[y * dst_width + x] = background;
        }
    }

    Ok(())
}

// #[derive(Default, Builder, Debug)]
// #[builder(setter(into))]
// pub struct Extend<PixelType: rgb::Pod> {
//     top: usize,
//     left: usize,
//     bottom: usize,
//     right: usize,
//     background: PixelType,
// }

// pub fn extend<PixelType: rgb::Pod>(
//     input: Bitmap<PixelType>,
//     options: &Extend<PixelType>,
// ) -> Result<Bitmap<PixelType>> {
//     if options.top == 0 && options.left == 0 && options.bottom == 0 && options.right == 0 {
//         return Ok(input);
//     }

//     let width = input.width + options.left + options.right;
//     let height = input.height + options.top + options.bottom;

//     let raw = vec![0u8; width*height*3];

//     PixelType::n
// }

pub fn extend<PixelType: rgb::Pod>(
    input: Bitmap<PixelType>,
    top: usize,
    left: usize,
    bottom: usize,
    right: usize,
    background: PixelType,
) -> Result<Bitmap<PixelType>> {
    let output_width = left + input.width + right;
    let output_height = top + input.height + bottom;

    let mut output_buffer = vec![PixelType::zeroed(); output_width * output_height];
    extend_raw(
        input.buffer.as_slice(),
        output_buffer.as_mut_slice(),
        input.width,
        input.height,
        top,
        left,
        bottom,
        right,
        background,
    )?;

    Ok(Bitmap::<PixelType> { buffer: output_buffer, width: output_width, height: output_height })
}
*/

/// inplace converts linear rgba unorm8 to srgb
pub fn convert_linear8_to_srgb8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    if input.format() != PixelFormat::Rgba8UnormSrgb {
        let mut image = rgba8_image_mut(input)?;
        SRGB_MAPPER.backward_map_inplace(&mut image)?;
        input.set_format(PixelFormat::Rgba8UnormSrgb)?;
    }
    Ok(())
}

/// inplace converts srgb to linear rgba unorm8
pub fn convert_srgb8_to_linear8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    if input.format() != PixelFormat::Rgba8Unorm {
        let mut image = rgba8_image_mut(input)?;
        SRGB_MAPPER.forward_map_inplace(&mut image)?;
        input.set_format(PixelFormat::Rgba8Unorm)?;
    }
    Ok(())
}

fn rgba8_image_mut<'a>(input: &'a mut ImageViewMut) -> Result<resize::images::Image<'a>> {
    Ok(resize::images::Image::from_slice_u8(
        input.width(),
        input.height(),
        input.as_mut_slice(),
        resize::PixelType::U8x4,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_images_are_errors() {
        let mut volume = Image::new(
            crate::image::ImageKind::D3(2, 2, 2),
            PixelFormat::Rgba8Unorm,
            crate::image::MipOption::None,
        )
        .unwrap();
        assert!(flip_y_rgba8_inplace(&mut volume.mut_view()).is_err());

        let mut compressed = Image::new_2d(4, 4, PixelFormat::Bc1).unwrap();
        assert!(flip_y_rgba8_inplace(&mut compressed.mut_view()).is_err());
    }

    fn rgba8(
        width: u32,
        height: u32,
        format: PixelFormat,
        pixel: impl Fn(u32, u32) -> [u8; 4],
    ) -> Image {
        let mut image = Image::new_2d(width, height, format).unwrap();
        for (i, dst) in image
            .mut_view()
            .as_mut_slice()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            dst.copy_from_slice(&pixel(i as u32 % width, i as u32 / width));
        }
        image
    }

    fn pixels(view: &ImageView) -> Vec<[u8; 4]> {
        view.as_slice().as_chunks::<4>().0.to_vec()
    }

    fn assert_near(actual: [u8; 4], expected: [u8; 4], tolerance: u8) {
        for (a, e) in actual.iter().zip(expected) {
            assert!(
                a.abs_diff(e) <= tolerance,
                "pixel {actual:?} differs from {expected:?}"
            );
        }
    }

    /// pixel (x, y) is [x, y, 0, 255], so rows and columns can be told apart
    fn coordinates(width: u32, height: u32) -> Image {
        rgba8(width, height, PixelFormat::Rgba8Unorm, |x, y| [x as u8, y as u8, 0, 255])
    }

    fn flipped(width: u32, height: u32) -> Vec<[u8; 4]> {
        let mut image = coordinates(width, height);
        flip_y_rgba8_inplace(&mut image.mut_view()).unwrap();
        pixels(&image.view())
    }

    #[test]
    fn flip_reverses_rows_of_even_and_odd_heights() {
        for height in [2, 3, 4, 5] {
            let expected: Vec<_> = (0..height)
                .rev()
                .flat_map(|y| (0..3).map(move |x| [x as u8, y as u8, 0, 255]))
                .collect();
            assert_eq!(flipped(3, height), expected, "height {height}");
        }
    }

    #[test]
    fn flip_leaves_a_single_row_alone() {
        assert_eq!(pixels(&coordinates(4, 1).view()), flipped(4, 1));
    }

    #[test]
    fn flipping_twice_restores_the_image() {
        let mut image = coordinates(3, 5);
        flip_y_rgba8_inplace(&mut image.mut_view()).unwrap();
        flip_y_rgba8_inplace(&mut image.mut_view()).unwrap();
        assert_eq!(pixels(&image.view()), pixels(&coordinates(3, 5).view()));
    }

    #[test]
    fn flip_applies_to_each_mip_level_separately() {
        use crate::image::{ImageKind, MipOption};
        let mut image = Image::new(
            ImageKind::D2(4, 4),
            PixelFormat::Rgba8Unorm,
            MipOption::Full,
        )
        .unwrap();
        for mut level in image.iter_mut() {
            let width = level.width() as usize;
            for (i, pixel) in level.as_mut_slice().as_chunks_mut::<4>().0.iter_mut().enumerate() {
                pixel.copy_from_slice(&[(i / width) as u8, 0, 0, 255]); // row index
            }
            flip_y_rgba8_inplace(&mut level).unwrap();
        }
        for level in image.iter() {
            let rows: Vec<u8> = pixels(&level)
                .chunks(level.width() as usize)
                .map(|row| row[0][0])
                .collect();
            let expected: Vec<u8> = (0..level.height() as u8).rev().collect();
            assert_eq!(rows, expected, "{}x{}", level.width(), level.height());
        }
    }

    #[test]
    fn resize_to_same_size_with_nearest_is_identity() {
        let image = rgba8(3, 2, PixelFormat::Rgba8Unorm, |x, y| {
            [x as u8 * 50, y as u8 * 100, 7, 255]
        });
        let result = resize_rgba8(&image.view(), 3, 2, ResizeFilter::Nearest).unwrap();
        assert_eq!(pixels(&result.view()), pixels(&image.view()));
    }

    #[test]
    fn box_resize_averages_pixels() {
        let image = rgba8(2, 2, PixelFormat::Rgba8Unorm, |x, y| {
            let v = [[0u8, 100], [200, 100]][y as usize][x as usize];
            [v, v / 2, 255, 255]
        });
        let result = resize_rgba8(&image.view(), 1, 1, ResizeFilter::Box).unwrap();
        assert_eq!((result.width(), result.height()), (1, 1));
        assert_near(pixels(&result.view())[0], [100, 50, 255, 255], 1);
    }

    #[test]
    fn srgb_resize_averages_in_linear_light() {
        let pixel = |x, _| if x == 0 { [0, 0, 0, 255] } else { [255, 255, 255, 255] };
        let linear = rgba8(2, 1, PixelFormat::Rgba8Unorm, pixel);
        let srgb = rgba8(2, 1, PixelFormat::Rgba8UnormSrgb, pixel);
        let linear = resize_rgba8(&linear.view(), 1, 1, ResizeFilter::Box).unwrap();
        let srgb = resize_rgba8(&srgb.view(), 1, 1, ResizeFilter::Box).unwrap();
        assert_near(pixels(&linear.view())[0], [128, 128, 128, 255], 1);
        // half the light of white is sRGB 188
        assert_near(pixels(&srgb.view())[0], [188, 188, 188, 255], 2);
        assert_eq!(srgb.format(), PixelFormat::Rgba8UnormSrgb);
    }

    #[test]
    fn resize_in_takes_the_input_format() {
        let input = rgba8(2, 2, PixelFormat::Rgba8UnormSrgb, |_, _| [9, 9, 9, 255]);
        let mut output = Image::new_2d(1, 1, PixelFormat::Rgba8Unorm).unwrap();
        resize_rgba8_in(&input.view(), &mut output.mut_view(), ResizeFilter::Box).unwrap();
        assert_eq!(output.format(), PixelFormat::Rgba8UnormSrgb);
    }

    #[test]
    fn srgb_conversion_matches_the_transfer_function() {
        let ramp = |x, _| [x as u8 * 51, x as u8 * 51, x as u8 * 51, 77];
        let mut image = rgba8(6, 1, PixelFormat::Rgba8Unorm, ramp);
        convert_linear8_to_srgb8_inplace(&mut image.mut_view()).unwrap();
        assert_eq!(image.format(), PixelFormat::Rgba8UnormSrgb);
        let converted = pixels(&image.view());
        // linear 0, 0.2, 0.4, 0.6, 0.8, 1.0 as sRGB
        for (pixel, srgb) in converted.iter().zip([0, 124, 169, 203, 231, 255]) {
            assert_near(*pixel, [srgb, srgb, srgb, 77], 1); // alpha is not touched
        }
        convert_srgb8_to_linear8_inplace(&mut image.mut_view()).unwrap();
        assert_eq!(image.format(), PixelFormat::Rgba8Unorm);
        for (pixel, expected) in pixels(&image.view()).iter().zip(pixels(&rgba8(
            6,
            1,
            PixelFormat::Rgba8Unorm,
            ramp,
        )
        .view()))
        {
            assert_near(*pixel, expected, 2);
        }
    }

    #[test]
    fn converting_to_the_current_color_space_changes_nothing() {
        let mut srgb = rgba8(2, 1, PixelFormat::Rgba8UnormSrgb, |x, _| [x as u8 * 90, 1, 2, 3]);
        let before = pixels(&srgb.view());
        convert_linear8_to_srgb8_inplace(&mut srgb.mut_view()).unwrap();
        assert_eq!(pixels(&srgb.view()), before);
        let mut linear = rgba8(2, 1, PixelFormat::Rgba8Unorm, |x, _| [x as u8 * 90, 1, 2, 3]);
        let before = pixels(&linear.view());
        convert_srgb8_to_linear8_inplace(&mut linear.mut_view()).unwrap();
        assert_eq!(pixels(&linear.view()), before);
    }

    #[test]
    fn copy_transfers_pixels_and_format() {
        let src = rgba8(2, 2, PixelFormat::Rgba8UnormSrgb, |x, y| [x as u8, y as u8, 5, 6]);
        let mut dst = Image::new_2d(2, 2, PixelFormat::Rgba8Unorm).unwrap();
        copy_in(&src.view(), &mut dst.mut_view()).unwrap();
        assert_eq!(pixels(&dst.view()), pixels(&src.view()));
        assert_eq!(dst.format(), PixelFormat::Rgba8UnormSrgb);
    }

    #[test]
    fn copy_requires_matching_dimensions_and_format() {
        let src = Image::new_2d(2, 2, PixelFormat::Rgba8Unorm).unwrap();
        let mut other_size = Image::new_2d(4, 2, PixelFormat::Rgba8Unorm).unwrap();
        assert!(copy_in(&src.view(), &mut other_size.mut_view()).is_err());
        let mut other_format = Image::new_2d(2, 2, PixelFormat::Bc1).unwrap();
        assert!(copy_in(&src.view(), &mut other_format.mut_view()).is_err());
    }
}
