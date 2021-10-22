use anyhow::{anyhow, Result};
use clap::{self, crate_name, crate_version, Parser};
use core_affinity;
// use resize;
// use rgb::ComponentBytes;
use spng;
use std::fs;
use std::io::{self, Write};
use std::mem::MaybeUninit;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use ktx::{write_ktx, DataDescriptor};
use types::{ColorFormat, ResizeFilter, Sign};

use astcenc_sys::{
    astcenc_compress_image, astcenc_config, astcenc_config_init, astcenc_context,
    astcenc_context_alloc, astcenc_error, astcenc_error_ASTCENC_SUCCESS, astcenc_image,
    astcenc_swizzle, astcenc_swz_ASTCENC_SWZ_A, astcenc_swz_ASTCENC_SWZ_B,
    astcenc_swz_ASTCENC_SWZ_G, astcenc_swz_ASTCENC_SWZ_R, astcenc_type_ASTCENC_TYPE_U8,
};

mod gl_format;
// mod image_util;
mod ktx;
mod types;

#[derive(Parser, Debug)]
// #[clap(name = crate_name!(), version = crate_version!(), author = crate_authors!())]
// #[clap(name = crate_name!(), version = crate_version!(), color = clap::ColorChoice::Auto)]
#[clap(name = crate_name!(), version = crate_version!())]
// #[clap(setting = AppSettings::ColoredHelp)]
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
    #[clap(long, arg_enum, default_value = "lanczos3")]
    filter: ResizeFilter,
    /// Disable generation of mipmap levels
    #[clap(long)]
    no_mipmaps: bool,
    /// Ensure image dimensions are a power of two (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    pot: Option<Option<Sign>>,
    /// Ensure all image dimensions are equal (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    square: Option<Option<Sign>>,
    /// Flip image in the vertical axis prior to compression
    #[clap(long)]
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
    // println!("{:#?}", options);

    // let mut input_image = {
    //     let buffer = if let Some(input) = options.input {
    //         std::fs::read(input)?
    //     } else {
    //         let mut buffer = Vec::new();
    //         io::stdin().read_to_end(&mut buffer)?;
    //         buffer
    //     };
    //     // image_util::decode(&buffer)?
    // };

    // let mut width = input_image.width;
    // let mut height = input_image.height;

    let (image_info, mut input_image) = {
        let (mut stdin_read, mut file_read);
        let reader: &mut dyn io::Read = if let Some(input) = options.input {
            file_read = fs::File::open(input)?;
            &mut file_read
        } else {
            stdin_read = io::stdin();
            &mut stdin_read
        };
        spng::decode(reader, spng::Format::Png)?
    };

    println!("Loaded {:?}", image_info);

    let mut width = image_info.width as usize;
    let mut height = image_info.height as usize;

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

    // if width != input_image.width || height != input_image.height {
    //     let filter = options.filter.into();
    //     let mut resizer = resize::new(
    //         input_image.width,
    //         input_image.height,
    //         width,
    //         height,
    //         resize::Pixel::RGBA8,
    //         filter,
    //     )?;
    // }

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

    // let d = input_image.buffer.as_bytes_mut().as_mut_ptr();
    let d = input_image.as_mut_ptr();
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
        let (tx, rx) = mpsc::channel();

        let handles = (&core_ids[0..thread_count])
            .iter()
            .enumerate()
            .map(|(thread_index, id)| {
                let id = id.clone();
                let tx = tx.clone();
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
                    // if astcenc_status != astcenc_error_ASTCENC_SUCCESS {
                    //     println!("ASTC thread {} error {}", thread_index, astcenc_status);
                    // }
                    // println!("astcenc_compress_image {} signal", thread_index);
                    tx.send(astcenc_status).unwrap();
                    // println!("astcenc_compress_image {} done", thread_index);
                })
            })
            .collect::<Vec<_>>();

        let mut astcenc_thread_status = Vec::<(astcenc_error, usize)>::with_capacity(thread_count);
        for thread_index in 0..thread_count {
            let status = rx.recv().unwrap_or(666);
            if status != astcenc_error_ASTCENC_SUCCESS {
                astcenc_thread_status.push((status, thread_index));
            }
        }

        if astcenc_thread_status.len() > 0 {
            return Err(anyhow!(format!(
                "astcenc_compress_image {}",
                astcenc_thread_status
                    .iter()
                    .map(|(thread_index, status)| format!(
                        "thread #{} status={}",
                        thread_index, status
                    ))
                    .collect::<Vec<String>>()
                    .join(", ")
            )));
        }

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
            return Err(anyhow!(format!(
                "astcenc_compress_image {}",
                astcenc_status
            )));
        }
    }

    let desc = DataDescriptor {
        format: ColorFormat::ASTC(4, 4),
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
