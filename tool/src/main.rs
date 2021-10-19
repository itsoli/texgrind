use anyhow::{anyhow, Result};
use clap::{self, crate_authors, crate_name, crate_version, AppSettings, ArgEnum, Clap};
use core_affinity;
use rgb::ComponentBytes;
use std::io::{self, Read, Write};
use std::mem::MaybeUninit;
use std::path::PathBuf;
use std::thread;

use types::ColorFormat;
use ktx::{DataDescriptor, write_ktx};

use astcenc_sys::{
    astcenc_compress_image, astcenc_config, astcenc_config_init, astcenc_context,
    astcenc_context_alloc, astcenc_error_ASTCENC_SUCCESS, astcenc_image,
    astcenc_swizzle, astcenc_swz_ASTCENC_SWZ_A, astcenc_swz_ASTCENC_SWZ_B,
    astcenc_swz_ASTCENC_SWZ_G, astcenc_swz_ASTCENC_SWZ_R, astcenc_type_ASTCENC_TYPE_U8,
};

mod gl_format;
mod image_util;
mod types;
mod ktx;

// use crate::image_util::{decode_image};

/// Resizing filter to use.
// #[derive(Debug, Eq, PartialEq, Clap)]
#[derive(ArgEnum, Debug, Eq, PartialEq)]
pub enum ResizeFilter {
    /// Point resizing.
    Point,
    /// Triangle (bilinear) resizing.
    Triangle,
    /// Catmull-Rom (bicubic) resizing.
    Catrom,
    /// Resize using Mitchell-Netravali filter.
    Mitchell,
    /// Resize using Sinc-windowed Sinc with radius of 3.
    Lanczos3,
}

#[derive(Clap, Debug)]
#[clap(name = crate_name!(), version = crate_version!(), author = crate_authors!())]
#[clap(setting = AppSettings::ColoredHelp)]
struct Options {
    /// The texture compression format to use
    #[clap(name = "FORMAT", arg_enum)]
    format: ColorFormat,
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
    #[clap(short, long, arg_enum, default_value = "lanczos3")]
    filter: ResizeFilter,
    /// Disable generation of mipmap levels
    #[clap(short, long)]
    no_mipmaps: bool,
    /// Ensure image dimensions are a power of two (downscale if necessary)
    #[clap(short, long)]
    pot: bool,
    /// Ensure all image dimensions are equal (downscale if necessary)
    #[clap(short, long)]
    square: bool,
    /// Flip image in the vertical axis prior to compression
    #[clap(short, long)]
    yflip: bool,
    /// Verbose mode (-v, -vv, -vvv, etc.)
    #[clap(short, long, parse(from_occurrences))]
    verbose: u8,
}

struct AstcCompressionWorkload {
    pub context: *mut astcenc_sys::astcenc_context,
    pub image: *mut astcenc_sys::astcenc_image,
    pub swizzle: *const astcenc_sys::astcenc_swizzle,
    pub data_out: *mut u8,
    pub data_len: astcenc_sys::size_t,
    // pub error: astcenc_sys::astcenc_error,
}

unsafe impl Send for AstcCompressionWorkload {}

fn main() -> Result<()> {
    let options: Options = Options::parse();
    println!("{:#?}", options);

    let mut input_image = {
        let buffer = if let Some(input) = options.input {
            std::fs::read(input)?
        } else {
            let mut buffer = Vec::new();
            io::stdin().read_to_end(&mut buffer)?;
            buffer
        };
        image_util::decode(&buffer)?
    };

    let mut width = input_image.width;
    let mut height = input_image.height;

    if options.pot {
        width = width.next_power_of_two();
        height = height.next_power_of_two();
    }

    if options.square {
        if width < height {
            width = height;
        } else if height < width {
            height = width;
        }
    }

    // let mut ob = vec![0, width * height * 4];

    // let output_buffer = input_image.buffer.as_bytes();

    // let output_buffer = lodepng::encode32(input_image.buffer.as_bytes(), width, height)?;

    // astcenc_sys::astcenc_image;

    let profile = astcenc_sys::astcenc_profile_ASTCENC_PRF_LDR;
    let block_x = 4;
    let block_y = 4;
    let block_z = 1;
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

    let block_count_x = (width as u32 + block_x - 1) / block_x;
    let block_count_y = (height as u32 + block_y - 1) / block_y;

    let core_ids = core_affinity::get_core_ids().unwrap();
    let thread_count = core_ids.len();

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

    let d = input_image.buffer.as_bytes_mut().as_mut_ptr();
    let mut image = astcenc_image {
        dim_x: width as u32,
        dim_y: height as u32,
        dim_z: 1,
        data_type: astcenc_type_ASTCENC_TYPE_U8,
        data: (&mut [d]).as_mut_ptr() as *mut *mut ::std::os::raw::c_void, // data: &mut [input_image.buffer.as_bytes_mut()] as *mut *mut ::std::os::raw::c_void,
    };

    // Space needed for 16 bytes of output per compressed block
    let comp_len = (block_count_x * block_count_y * 16) as usize;
    let mut comp_data: Vec<u8> = Vec::with_capacity(comp_len);
    unsafe {
        comp_data.set_len(comp_len);
    }

    let swizzle = astcenc_swizzle {
        r: astcenc_swz_ASTCENC_SWZ_R,
        g: astcenc_swz_ASTCENC_SWZ_G,
        b: astcenc_swz_ASTCENC_SWZ_B,
        a: astcenc_swz_ASTCENC_SWZ_A,
    };

    if thread_count > 1 {
        let handles = core_ids.into_iter().enumerate().map(|(thread_index, id)| {
            let work = AstcCompressionWorkload {
                context: context,
                image: &mut image,
                swizzle: &swizzle,
                data_out: comp_data.as_mut_ptr(),
                data_len: comp_len as astcenc_sys::size_t,
            };
            thread::spawn(move || {
                core_affinity::set_for_current(id);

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
                if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
                    println!("ASTC thread {} error {}", thread_index, astcenc_status);
                }
            })
        }).collect::<Vec<_>>();

        for handle in handles.into_iter() {
            handle.join().unwrap();
        }
    } else {
        let thread_index: std::os::raw::c_uint = 0;
        let astcenc_status = unsafe {
            astcenc_compress_image(
                context,
                &mut image,
                &swizzle,
                comp_data.as_mut_ptr(),
                comp_len as astcenc_sys::size_t,
                thread_index,
            )
        };
        if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
            return Err(anyhow!(format!("astcenc_compress_image {}", astcenc_status)));
        }
    }

    let desc = DataDescriptor {
        format: ColorFormat::ASTC_4x4,
        width: width,
        height: height,
        ..DataDescriptor::default()
    };
    let output_buffer = write_ktx(&desc, &[comp_data.as_slice()])?;

    if let Some(output) = options.output {
        std::fs::write(output, output_buffer)?;
    } else {
        io::stdout().write_all(output_buffer.as_slice())?;
    }

    Ok(())
}
