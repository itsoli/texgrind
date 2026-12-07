use std::error;
use std::fs::File;
use std::io::{stdin, stdout, Write};
use std::result;

mod args;
mod codec;
mod gl_format;
mod image;
mod imageio;
mod imageops;
mod io;
mod ktx;
mod ktx2;
mod pipeline;
#[cfg(test)]
mod test_support;
mod types;
mod util;
mod vk_format;

use codec::create_encoder;
use image::{Image, ImageKind, MipOption};
use types::Container;

type Result<T> = result::Result<T, Box<dyn error::Error>>;

fn main() -> Result<()> {
    let options = args::parse();

    if let Some(jobs) = options.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build_global()?;
    }

    let input_color_space = options.resolved_input_color_space();
    let input_image = if let Some(input) = &options.input {
        imageio::decode_rgba8(&mut File::open(input)?, input_color_space)
    } else {
        imageio::decode_rgba8(&mut stdin(), input_color_space)
    }?;

    let input_image = pipeline::prepare(input_image, &options)?;

    let mut output_image = Image::new(
        ImageKind::D2(input_image.width(), input_image.height()),
        options.format,
        MipOption::MaxLevel(input_image.mip_level_count()),
    )?;

    ktx::validate(&output_image)?;

    let mut encoder = create_encoder(options.format, input_image.format(), options.quality)?;

    for (input, mut output) in input_image.iter().zip(output_image.iter_mut()) {
        encoder.encode_image(input.dimensions(), input.as_slice(), output.as_mut_slice())?;
    }

    if let Some(implied) = options.extension_container_conflict() {
        eprintln!(
            "warning: output file extension suggests {} but --container selects {}",
            implied.name(),
            options.resolved_container().name()
        );
    }

    let container = options.resolved_container();
    let ktx_options = ktx::KtxOptions {
        yflipped: options.yflip,
    };
    if let Some(output) = options.output {
        write_container(
            container,
            &output_image,
            ktx_options,
            &mut File::create(output)?,
        )?;
    } else {
        write_container(container, &output_image, ktx_options, &mut stdout())?;
    }

    Ok(())
}

fn write_container<W: Write>(
    container: Container,
    image: &Image,
    options: ktx::KtxOptions,
    w: &mut W,
) -> result::Result<(), ktx::KtxError> {
    match container {
        Container::Ktx => ktx::write(image, options, w),
        Container::Ktx2 => ktx2::write(image, options, w),
    }
}
