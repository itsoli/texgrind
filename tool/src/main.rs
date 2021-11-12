use anyhow::{anyhow, Result};
use clap::{self, crate_name, crate_version, Parser};
use futures::executor::{block_on, ThreadPool};
use futures::future::join_all;
use futures::task::SpawnExt;
use num_cpus;
use std::error;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::mem::MaybeUninit;
use std::path::PathBuf;
use std::result;

use ktx::{write_ktx, DataDescriptor};
use types::{ColorFormat, CompressionFormat, ResizeFilter, Sign};

use astcenc_sys::{
    astcenc_compress_image, astcenc_compress_reset, astcenc_config, astcenc_config_init,
    astcenc_context, astcenc_context_alloc, astcenc_context_free, astcenc_error_ASTCENC_SUCCESS,
    astcenc_image, astcenc_swizzle, astcenc_swz_ASTCENC_SWZ_1, astcenc_swz_ASTCENC_SWZ_A,
    astcenc_swz_ASTCENC_SWZ_B, astcenc_swz_ASTCENC_SWZ_G, astcenc_swz_ASTCENC_SWZ_R,
    astcenc_type_ASTCENC_TYPE_U8,
};

mod gl_format;
mod image;
mod ktx;
mod types;

#[derive(Debug)]
pub enum Error {
    Invalid,
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use crate::Error::*;
        match self {
            Invalid => write!(fmt, "Invalid"),
        }
    }
}

#[derive(Parser, Debug)]
// #[clap(name = crate_name!(), version = crate_version!(), author = crate_authors!())]
// #[clap(name = crate_name!(), version = crate_version!(), color = clap::ColorChoice::Auto)]
#[clap(name = crate_name!(), version = crate_version!())]
// #[clap(setting = AppSettings::ColoredHelp)]
struct Options {
    /// The texture compression format to use
    #[clap(name = "FORMAT", arg_enum)]
    format: CompressionFormat,
    /// Input file (read from standard input stream if omitted)
    #[clap(name = "INPUT", parse(from_os_str))]
    input: Option<PathBuf>,
    /// Ouput file (write to standard output if omitted)
    #[clap(short, long, parse(from_os_str))]
    output: Option<PathBuf>,
    /// A float value between 0 (fastest) and 100 (best quality) controlling the
    /// quality vs performance trade-off
    #[clap(short, long, default_value = "80")]
    quality: f64,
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

struct AstcCompressionWorkload {
    pub context: *mut astcenc_sys::astcenc_context,
    pub image: *mut astcenc_sys::astcenc_image,
    pub swizzle: *const astcenc_sys::astcenc_swizzle,
    pub data_out: *mut u8,
    pub data_len: astcenc_sys::size_t,
}

unsafe impl Send for AstcCompressionWorkload {}

impl Into<astcenc_swizzle> for ColorFormat {
    fn into(self) -> astcenc_swizzle {
        use ColorFormat::*;
        match self {
            L => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_R,
                b: astcenc_swz_ASTCENC_SWZ_R,
                a: astcenc_swz_ASTCENC_SWZ_1,
            },
            LA => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_R,
                b: astcenc_swz_ASTCENC_SWZ_R,
                a: astcenc_swz_ASTCENC_SWZ_A,
            },
            RGB => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_G,
                b: astcenc_swz_ASTCENC_SWZ_B,
                a: astcenc_swz_ASTCENC_SWZ_1,
            },
            RGBA => astcenc_swizzle {
                r: astcenc_swz_ASTCENC_SWZ_R,
                g: astcenc_swz_ASTCENC_SWZ_G,
                b: astcenc_swz_ASTCENC_SWZ_B,
                a: astcenc_swz_ASTCENC_SWZ_A,
            },
        }
    }
}

impl CompressionFormat {
    fn to_astc_blocksize(self) -> (u32, u32, u32) {
        use CompressionFormat::ASTC;
        match self {
            ASTC(x, y) => (x as u32, y as u32, 1),
            _ => panic!("not astc"),
        }
    }
}

fn main() -> Result<()> {
    let options: Options = Options::parse();

    let thread_count = options.jobs.unwrap_or(num_cpus::get());
    let pool = ThreadPool::builder()
        .name_prefix("pool-")
        .pool_size(thread_count)
        .create()?;

    let (image_info, mut input_image) = if let Some(input) = options.input {
        image::decode_rgba(&mut fs::File::open(input)?)
    } else {
        image::decode_rgba(&mut io::stdin())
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

    let mut level_data = image::MipmapData::new(
        width,
        height,
        1,
        1,
        image_info.channel_type.byte_size() * 4,
        options.mipmaps.unwrap_or(Some(1)),
    );

    if width != image_info.width || height != image_info.height {
        image::resize_rgba(
            image_info.width,
            image_info.height,
            width,
            height,
            image_info.channel_type,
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
        let (level_width, level_height) = level_data.dimensions(level);
        image::resize_rgba(
            width,
            height,
            level_width,
            level_height,
            image_info.channel_type,
            options.filter,
            // level_data.slice(0),
            &input_image,
            level_data.mut_slice(level),
        )?;
    }

    input_image = Vec::new();
    input_image.clear();

    let profile = astcenc_sys::astcenc_profile_ASTCENC_PRF_LDR;
    let (block_x, block_y, block_z) = options.format.to_astc_blocksize();
    let mut config = MaybeUninit::<astcenc_config>::uninit();
    let astcenc_status = unsafe {
        astcenc_config_init(
            profile,
            block_x,
            block_y,
            block_z,
            options.quality as f32,
            0,
            config.assume_init_mut(),
        )
    };
    if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
        return Err(anyhow!(format!("astcenc_config_init {}", astcenc_status)));
    }
    let config = unsafe { config.assume_init() };

    let mut context = MaybeUninit::<*mut astcenc_context>::uninit();
    let astcenc_status = unsafe {
        astcenc_context_alloc(
            &config,
            thread_count as std::os::raw::c_uint,
            context.assume_init_mut() as *mut *mut astcenc_context,
        )
    };
    if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
        return Err(anyhow!(format!("astcenc_context_alloc {}", astcenc_status)));
    }
    let context = unsafe { context.assume_init() };

    let mut compressed = image::MipmapData::new(
        width,
        height,
        block_x as usize,
        block_y as usize,
        16,
        Some(level_data.len()),
    );

    let data_type = astcenc_type_ASTCENC_TYPE_U8;
    let swizzle: astcenc_swizzle = image_info.color_format.into();

    for level in 0..level_data.len() {
        let (width, height) = level_data.dimensions(level);
        let mut image = astcenc_image {
            dim_x: width as u32,
            dim_y: height as u32,
            dim_z: 1,
            data_type,
            data: (&mut [level_data.slice(level).as_ptr()]).as_mut_ptr()
                as *mut *mut ::std::os::raw::c_void,
        };
        let compressed_data = compressed.mut_slice(level);

        if thread_count > 1 {
            let mut jobs = (0..thread_count)
                .map(|thread_index| {
                    let work = AstcCompressionWorkload {
                        context: context,
                        image: &mut image,
                        swizzle: &swizzle,
                        data_out: compressed_data.as_mut_ptr(),
                        data_len: compressed_data.len() as astcenc_sys::size_t,
                    };

                    let future = async move {
                        let astcenc_status = unsafe {
                            astcenc_compress_image(
                                work.context,
                                work.image,
                                work.swizzle,
                                work.data_out,
                                work.data_len,
                                thread_index as std::os::raw::c_uint,
                            )
                        };

                        if astcenc_status == astcenc_error_ASTCENC_SUCCESS {
                            Ok(())
                        } else {
                            Err(astcenc_status)
                        }
                    };

                    pool.spawn_with_handle(future).unwrap()
                })
                .collect::<Vec<_>>();

            let job_status = block_on(join_all(jobs.iter_mut()));

            if job_status.iter().any(|result| result.is_err()) {
                return Err(anyhow!(format!(
                    "astcenc_compress_image {}",
                    job_status
                        .iter()
                        .enumerate()
                        .filter_map(|(thread_index, result)| {
                            result
                                .map_err(|status| {
                                    format!("thread #{} status={}", thread_index, status)
                                })
                                .err()
                        })
                        .collect::<Vec<String>>()
                        .join(", ")
                )));
            }
        } else {
            let thread_index: std::os::raw::c_uint = 0;
            let astcenc_status = unsafe {
                astcenc_compress_image(
                    context,
                    &mut image,
                    &swizzle,
                    compressed_data.as_mut_ptr(),
                    compressed_data.len() as astcenc_sys::size_t,
                    thread_index,
                )
            };
            if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
                return Err(anyhow!(format!(
                    "astcenc_compress_image {}",
                    astcenc_status
                )));
            }
        }

        let astcenc_status = unsafe { astcenc_compress_reset(context) };
        if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
            return Err(anyhow!(format!(
                "astcenc_compress_reset {}",
                astcenc_status
            )));
        }
    }

    unsafe { astcenc_context_free(context) };

    let desc = DataDescriptor {
        format: options.format,
        width: width,
        height: height,
        levels: compressed.len(),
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
