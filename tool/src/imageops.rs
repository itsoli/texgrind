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

    #[test]
    fn copy_requires_matching_dimensions_and_format() {
        let src = Image::new_2d(2, 2, PixelFormat::Rgba8Unorm).unwrap();
        let mut other_size = Image::new_2d(4, 2, PixelFormat::Rgba8Unorm).unwrap();
        assert!(copy_in(&src.view(), &mut other_size.mut_view()).is_err());
        let mut other_format = Image::new_2d(2, 2, PixelFormat::Bc1).unwrap();
        assert!(copy_in(&src.view(), &mut other_format.mut_view()).is_err());
    }
}
