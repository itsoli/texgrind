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
mod ktx;
mod types;

use codec::create_encoder;
use ktx::{write_ktx, DataDescriptor};
use types::{ColorSpace, Dimensions, PixelFormat, ResizeFilter, Sign};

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
    #[clap(short='c', long, arg_enum)]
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

fn prev_power_of_two(x: usize) -> usize {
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
        rayon::ThreadPoolBuilder::new().num_threads(jobs).build_global().unwrap();
    }

    let (image_info, mut input_image) = if let Some(input) = options.input {
        image::decode_rgba8(&mut fs::File::open(input)?, options.input_color_space)
    } else {
        image::decode_rgba8(&mut io::stdin(), options.input_color_space)
    }?;

    let mut width = image_info.width;
    let mut height = image_info.height;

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

    let mut level_data = image::MipmapData::uncompressed(
        width,
        height,
        image_info.pixel_format.byte_size(),
        options.mipmaps.unwrap_or(Some(1)),
    );

    if width != image_info.width || height != image_info.height {
        image::resize_rgba8(
            image_info.width,
            image_info.height,
            width,
            height,
            options.filter,
            &input_image,
            level_data.mut_slice(0),
        )?;
    } else {
        level_data.mut_slice(0).copy_from_slice(&input_image);
    }

    // free input image memory
    // input_image = Vec::new();

    // optionally create mipmap chain
    for level in 1..level_data.len() {
        let (level_width, level_height, _) = level_data.dimensions(level).to_tuple(0); // fixme
        image::resize_rgba8(
            width,
            height,
            level_width,
            level_height,
            options.filter,
            &input_image,
            level_data.mut_slice(level),
        )?;
    }

    input_image = Vec::new();
    input_image.clear();

    let (block_size, block_bytes) = options.format.describe();

    let mut compressed = image::MipmapData::new(
        Dimensions::D2(width, height),
        block_size,
        block_bytes,
        Some(level_data.len()),
    );

    let mut encoder = create_encoder(
        options.format,
        image_info.pixel_format,
        // image_info.color_format,
        // image_info.channel_type,
        // image_info.color_space,
        options.quality,
    )?;

    for level in 0..level_data.len() {
        let dim = level_data.dimensions(level);
        encoder.encode_image(dim, level_data.slice(level), compressed.mut_slice(level))?;
    }

    let desc = DataDescriptor {
        format: options.format,
        width: width,
        height: height,
        levels: compressed.len(),
        yflipped: options.yflip,
        ..DataDescriptor::default()
    };
    let output_buffer = write_ktx(&desc, &compressed.create_slices())?;

    if let Some(output) = options.output {
        std::fs::write(output, output_buffer)?;
    } else {
        io::stdout().write_all(output_buffer.as_slice())?;
    }

    Ok(())
}
