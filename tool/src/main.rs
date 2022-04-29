use clap::{self, Parser};
use rayon;
use std::error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::result;

mod codec;
mod gl_format;
mod image;
mod imageops;
mod ktx;
mod types;

use codec::create_encoder;
use ktx::{write_ktx, DataDescriptor};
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
    mipmaps: Option<Option<usize>>,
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
        image::decode_rgba8(&mut fs::File::open(input)?, options.input_color_space)
    } else {
        image::decode_rgba8(&mut io::stdin(), options.input_color_space)
    }?;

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
            imageops::convert_srgb8_to_linear8(&input_image)?
        } else {
            input_image
        };
        input_image = imageops::resize_rgba8(&src_image, width, height, options.filter)?;
    }

    // let mut level_images_ = image::create_mipmap_images(
    let mut level_images = image::create_mipmap_images(
        input_image.format(),
        width,
        height,
        options.mipmaps.unwrap_or(Some(1)),
    )?;
    // let level_images = &mut level_images_.images;

    let output_srgb = options.format.is_srgb();

    if input_image.format().is_srgb() != output_srgb {
        if output_srgb {
            imageops::convert_linear8_to_srgb8_in(&input_image, &mut level_images[0])?;
        } else {
            // fixme: just to copy image
            imageops::convert_srgb8_to_linear8_in(&level_images[0], &mut input_image)?;
        }
    }

    // optionally create mipmap chain
    if level_images.len() > 1 {
        if input_image.format().is_srgb() {
            if output_srgb {
                imageops::convert_srgb8_to_linear8_inplace(&mut input_image)?;
            } else {
                imageops::convert_srgb8_to_linear8_in(&level_images[0], &mut input_image)?;
            }
        }
        for level in level_images.iter_mut().skip(1) {
            imageops::resize_rgba8_in(&input_image, level, options.filter)?;
        }
        if output_srgb {
            for level in level_images.iter_mut().skip(1) {
                imageops::convert_linear8_to_srgb8_inplace(level)?;
            }
        }
    }

    // let mut compressed_images_ =
    let mut compressed_images =
        image::create_mipmap_images(options.format, width, height, Some(level_images.len()))?;
    // let compressed_images = &mut compressed_images_.images;

    let mut encoder = create_encoder(options.format, level_images[0].format(), options.quality)?;

    for (level, compressed) in level_images.into_iter().zip(compressed_images.iter_mut()) {
        encoder.encode_image(level.dimensions(), level.as_slice(), compressed.as_mut_slice())?;
    }

    let desc = DataDescriptor {
        format: options.format,
        width: width,
        height: height,
        levels: compressed_images.len() as u32,
        yflipped: options.yflip,
        ..DataDescriptor::default()
    };
    let compressed_slices = compressed_images.iter().map(|x| x.as_slice()).collect::<Vec<&[u8]>>();
    let output_buffer = write_ktx(&desc, compressed_slices.as_slice())?;

    if let Some(output) = options.output {
        std::fs::write(output, output_buffer)?;
    } else {
        io::stdout().write_all(output_buffer.as_slice())?;
    }

    Ok(())
}
