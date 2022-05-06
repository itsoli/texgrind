use clap::{self, Parser};
use rayon;
use std::error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::result;

mod codec;
mod gl_format;
mod image;
mod imageio;
mod imageops;
mod ktx;
mod types;

use codec::create_encoder;
use image::{Image, ImageKind, MipOption};
use types::{ColorSpace, PixelFormat, ResizeFilter, Sign};

type Result<T> = result::Result<T, Box<dyn error::Error>>;

#[derive(Parser, Debug)]
#[clap(version, about, long_about = None)]
struct Options {
    /// The texture compression format to use
    #[clap(name = "FORMAT", arg_enum)]
    format: PixelFormat,
    /// Input file (read from standard input stream if omitted)
    #[clap(name = "INPUT", parse(from_os_str))]
    input: Option<PathBuf>,
    /// Explicitly set color space of input data
    #[clap(short = 'c', long, arg_enum)]
    input_color_space: Option<ColorSpace>,
    /// Ouput file (write to standard output if omitted)
    #[clap(short, long, parse(from_os_str))]
    output: Option<PathBuf>,
    /// A float value between 0 (fastest) and 100 (best quality) controlling the
    /// quality vs performance trade-off
    #[clap(short, long, default_value = "80")]
    quality: f32,
    /// Interpolation filter to use when resizing
    #[clap(long, arg_enum, default_value = "lanczos3")]
    filter: ResizeFilter,
    /// Number of mipmap levels to generate
    #[clap(short, long)]
    mipmaps: Option<Option<u32>>,
    /// Ensure image dimensions are a power of two (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    pot: Option<Option<Sign>>,
    /// Ensure all image dimensions are equal (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    square: Option<Option<Sign>>,
    /// Flip image in the vertical axis prior to compression
    #[clap(long)]
    yflip: bool,
    /// Maximum number of threads
    #[clap(long)]
    jobs: Option<usize>,
    /// Verbose mode (-v, -vv, -vvv, etc.)
    #[clap(short, long, parse(from_occurrences))]
    verbose: u8,
}

fn prev_power_of_two(x: u32) -> u32 {
    let next = x.next_power_of_two();
    if x == next {
        x
    } else {
        next >> 1
    }
}

fn main() -> Result<()> {
    let options: Options = Options::parse();

    if let Some(jobs) = options.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build_global()
            .unwrap();
    }

    let mut input_image = if let Some(input) = options.input {
        imageio::decode_rgba8(&mut fs::File::open(input)?, options.input_color_space)
    } else {
        imageio::decode_rgba8(&mut io::stdin(), options.input_color_space)
    }?;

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
        let mip_option = mip_count.map_or_else(|| MipOption::Full, |max| MipOption::MaxLevel(max));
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

    let mut output_image = Image::new(
        ImageKind::D2(width, height),
        options.format,
        MipOption::MaxLevel(input_image.mip_level_count()),
    )?;

    let mut encoder = create_encoder(options.format, input_image.format(), options.quality)?;

    for (input, mut output) in input_image.iter().zip(output_image.iter_mut()) {
        encoder.encode_image(input.dimensions(), input.as_slice(), output.as_mut_slice())?;
    }

    let ktx_options = ktx::KtxOptions {
        yflipped: options.yflip,
    };
    if let Some(output) = options.output {
        ktx::write(&output_image, ktx_options, &mut fs::File::create(output)?)?;
    } else {
        ktx::write(&output_image, ktx_options, &mut io::stdout())?;
    }

    Ok(())
}
