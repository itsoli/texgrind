use core::num::NonZeroU32;
use fast_image_resize as resize;
use fast_srgb8;

use crate::image::{Image, ImageError, ImageView, ImageViewMut, Result};
use crate::types::{Dimensions, PixelFormat, ResizeFilter};

impl From<resize::ImageBufferError> for ImageError {
    fn from(err: resize::ImageBufferError) -> Self {
        Self::ImageBufferError(err)
    }
}

fn ensure_2d_rgba8(dimensions: Dimensions, format: PixelFormat) -> Result<()> {
    match dimensions {
        Dimensions::D2(_, _) => (),
        _ => panic!("operation not supported for non-2d images"),
    }
    if format != PixelFormat::Rgba8Unorm && format != PixelFormat::Rgba8UnormSrgb {
        panic!("operation not supported for source pixel format"); // todo: error
    }
    Ok(())
}

/// copys input into output image provided that dimensions and formats match
pub fn copy_in(input: &ImageView, output: &mut ImageViewMut) -> Result<()> {
    if input.format().base_format() != output.format().base_format() {
        panic!("input image format incompatible with output"); // todo
    }
    if input.dimensions() != output.dimensions() {
        panic!("input image dimensions incompatible with output"); // todo
    }
    output.as_mut_slice().copy_from_slice(input.as_slice());
    output.set_format(input.format())?;
    Ok(())
}

pub fn flip_y_rgba8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let row_len = input.width() as usize * input.format().byte_size();
    let mut lo = 0;
    let mut hi = input.height() as usize - 1;
    let slice = input.as_mut_slice();
    while lo < hi {
        let mut i = lo * row_len;
        let mut j = hi * row_len;
        for _ in 0..row_len {
            slice.swap(i, j);
            i += 1;
            j += 1;
        }
        lo += 1;
        hi -= 1;
    }
    // let mut i = 0;
    // let mut j = (input.height() as usize - 1) * row_len;
    // let slice = input.as_mut_slice();
    // while i < j {
    //     let end = i + row_len;
    //     while i < end {
    //         slice.swap(i, j);
    //         i += 1;
    //         j += 1;
    //     }
    //     j -= row_len * 2;
    // }
    Ok(())
}

fn resize_rgba8_internal(
    input: &ImageView,
    output: &mut ImageViewMut,
    filter: ResizeFilter,
) -> Result<()> {
    let src = resize::ImageView::from_buffer(
        NonZeroU32::new(input.width()).unwrap(),
        NonZeroU32::new(input.height()).unwrap(),
        input.as_slice(),
        resize::PixelType::U8x4,
    )?;
    let mut dst = resize::ImageViewMut::from_buffer(
        NonZeroU32::new(output.width()).unwrap(),
        NonZeroU32::new(output.height()).unwrap(),
        output.as_mut_slice(),
        resize::PixelType::U8x4,
    )?;
    resize::Resizer::new(filter.into())
        .resize(&src, &mut dst)
        .unwrap();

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

pub fn multiply_alpha_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let mut image = resize::ImageViewMut::from_buffer(
        NonZeroU32::new(input.width()).unwrap(),
        NonZeroU32::new(input.height()).unwrap(),
        input.as_mut_slice(),
        resize::PixelType::U8x4,
    )?;
    let alpha_mul_div = resize::MulDiv::default();
    // todo: error
    alpha_mul_div.multiply_alpha_inplace(&mut image).unwrap();
    Ok(())
}

pub fn divide_alpha_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let mut image = resize::ImageViewMut::from_buffer(
        NonZeroU32::new(input.width()).unwrap(),
        NonZeroU32::new(input.height()).unwrap(),
        input.as_mut_slice(),
        resize::PixelType::U8x4,
    )?;
    let alpha_mul_div = resize::MulDiv::default();
    // todo: error
    alpha_mul_div.divide_alpha_inplace(&mut image).unwrap();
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

fn f32_to_unorm8(x: f32) -> u8 {
    (x * u8::MAX as f32) as u8
}

fn unorm8_to_f32(x: u8) -> f32 {
    x as f32 / u8::MAX as f32
}

/// converts linear rgba unorm8 to srgb
unsafe fn convert_linear8_to_srgb8_internal(len: usize, src: *const u8, dst: *mut u8) {
    let mut i = 0;
    while i < len {
        let srgb = fast_srgb8::f32x4_to_srgb8([
            unorm8_to_f32(*src.add(i)),
            unorm8_to_f32(*src.add(i + 1)),
            unorm8_to_f32(*src.add(i + 2)),
            0.0,
        ]);

        dst.add(i).write(srgb[0]);
        i += 1;
        dst.add(i).write(srgb[1]);
        i += 1;
        dst.add(i).write(srgb[2]);
        i += 1;
        dst.add(i).write(*src.add(i));
        i += 1;
    }
}

/// converts linear rgba unorm8 to srgb
#[allow(dead_code)]
pub fn convert_linear8_to_srgb8(input: &ImageView) -> Result<Image> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let mut output = Image::new_2d(input.width(), input.height(), PixelFormat::Rgba8UnormSrgb)?;
    if input.format() == PixelFormat::Rgba8UnormSrgb {
        output
            .mut_view()
            .as_mut_slice()
            .copy_from_slice(input.as_slice());
    } else {
        unsafe {
            convert_linear8_to_srgb8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                output.mut_view().as_mut_slice().as_mut_ptr(),
            );
        }
    }
    Ok(output)
}

/// converts linear rgba unorm8 to srgb
pub fn convert_linear8_to_srgb8_in(input: &ImageView, output: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    ensure_2d_rgba8(output.dimensions(), output.format())?;
    if input.width() != output.width() || input.height() != output.height() {
        panic!("input image dimensions incompatible to output"); // todo
    }
    if input.format() == PixelFormat::Rgba8UnormSrgb {
        output.as_mut_slice().copy_from_slice(input.as_slice());
    } else {
        unsafe {
            convert_linear8_to_srgb8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                output.as_mut_slice().as_mut_ptr(),
            );
        }
    }
    output.set_format(PixelFormat::Rgba8UnormSrgb)?;
    Ok(())
}

/// inplace converts linear rgba unorm8 to srgb
pub fn convert_linear8_to_srgb8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    if input.format() != PixelFormat::Rgba8UnormSrgb {
        unsafe {
            convert_linear8_to_srgb8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                input.as_mut_slice().as_mut_ptr(),
            );
        }
        input.set_format(PixelFormat::Rgba8UnormSrgb)?;
    }
    Ok(())
}

/// converts srgb to linear rgba unorm8
unsafe fn convert_srgb8_to_linear8_internal(len: usize, src: *const u8, dst: *mut u8) {
    let mut i = 0;
    while i < len {
        dst.add(i)
            .write(f32_to_unorm8(fast_srgb8::srgb8_to_f32(*src.add(i))));
        i += 1;
        dst.add(i)
            .write(f32_to_unorm8(fast_srgb8::srgb8_to_f32(*src.add(i))));
        i += 1;
        dst.add(i)
            .write(f32_to_unorm8(fast_srgb8::srgb8_to_f32(*src.add(i))));
        i += 1;
        dst.add(i).write(*src.add(i));
        i += 1;
    }
}

/// converts srgb to linear rgba unorm8
pub fn convert_srgb8_to_linear8(input: &ImageView) -> Result<Image> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    let mut output = Image::new_2d(input.width(), input.height(), PixelFormat::Rgba8Unorm)?;
    if input.format() == PixelFormat::Rgba8Unorm {
        output
            .mut_view()
            .as_mut_slice()
            .copy_from_slice(input.as_slice());
    } else {
        unsafe {
            convert_srgb8_to_linear8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                output.mut_view().as_mut_slice().as_mut_ptr(),
            );
        }
    }
    Ok(output)
}

/// converts srgb to linear rgba unorm8
pub fn convert_srgb8_to_linear8_in(input: &ImageView, output: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    ensure_2d_rgba8(output.dimensions(), output.format())?;
    if input.width() != output.width() || input.height() != output.height() {
        panic!("input image dimensions incompatible to output"); // todo
    }
    if input.format() == PixelFormat::Rgba8Unorm {
        output.as_mut_slice().copy_from_slice(input.as_slice());
    } else {
        unsafe {
            convert_srgb8_to_linear8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                output.as_mut_slice().as_mut_ptr(),
            );
        }
    }
    output.set_format(PixelFormat::Rgba8Unorm)?;
    Ok(())
}

/// inplace converts srgb to linear rgba unorm8
pub fn convert_srgb8_to_linear8_inplace(input: &mut ImageViewMut) -> Result<()> {
    ensure_2d_rgba8(input.dimensions(), input.format())?;
    if input.format() != PixelFormat::Rgba8Unorm {
        unsafe {
            convert_srgb8_to_linear8_internal(
                input.byte_len(),
                input.as_slice().as_ptr(),
                input.as_mut_slice().as_mut_ptr(),
            );
        }
        input.set_format(PixelFormat::Rgba8Unorm)?;
    }
    Ok(())
}
