use crate::types::{ColorSpace, PixelFormat, ResizeFilter};

use clap::{self, ArgEnum, Parser};
use std::path::PathBuf;
use std::str::FromStr;
use std::{error, fmt, result};

#[derive(Debug)]
pub enum Error {
    InvalidEnumStringValue,
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::Error::*;
        match self {
            InvalidEnumStringValue => write!(fmt, "Invalid enum string value"),
        }
    }
}

impl ArgEnum for PixelFormat {
    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self] {
        use PixelFormat::*;
        const VALUES: [PixelFormat; 41] = [
            // Rgba8Unorm,
            // Rgba8UnormSrgb
            Astc4x4,
            Astc4x4Srgb,
            Astc5x4,
            Astc5x4Srgb,
            Astc5x5,
            Astc5x5Srgb,
            Astc6x5,
            Astc6x5Srgb,
            Astc6x6,
            Astc6x6Srgb,
            Astc8x5,
            Astc8x5Srgb,
            Astc8x6,
            Astc8x6Srgb,
            Astc8x8,
            Astc8x8Srgb,
            Astc10x5,
            Astc10x5Srgb,
            Astc10x6,
            Astc10x6Srgb,
            Astc10x8,
            Astc10x8Srgb,
            Astc10x10,
            Astc10x10Srgb,
            Astc12x10,
            Astc12x10Srgb,
            Astc12x12,
            Astc12x12Srgb,
            Bc1,
            Bc1Srgb,
            Bc3,
            Bc3Srgb,
            Bc4,
            Bc5,
            Bc7,
            Bc7Srgb,
            EtcRgb8,
            Etc2Rgb8,
            Etc2Rgb8Srgb,
            Etc2Rgba8,
            Etc2Rgba8Srgb,
        ];
        &VALUES
    }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value<'a>(&self) -> Option<clap::PossibleValue<'a>> {
        use PixelFormat::*;
        match self {
            Rgba8Unorm => Some(clap::PossibleValue::new("rgba8-unorm")),
            Rgba8UnormSrgb => Some(clap::PossibleValue::new("rgba8-unorm-srgb")),
            Astc4x4 => Some(clap::PossibleValue::new("astc4x4")),
            Astc4x4Srgb => Some(clap::PossibleValue::new("astc4x4-srgb")),
            Astc5x4 => Some(clap::PossibleValue::new("astc5x4")),
            Astc5x4Srgb => Some(clap::PossibleValue::new("astc5x4-srgb")),
            Astc5x5 => Some(clap::PossibleValue::new("astc5x5")),
            Astc5x5Srgb => Some(clap::PossibleValue::new("astc5x5-srgb")),
            Astc6x5 => Some(clap::PossibleValue::new("astc6x5")),
            Astc6x5Srgb => Some(clap::PossibleValue::new("astc6x5-srgb")),
            Astc6x6 => Some(clap::PossibleValue::new("astc6x6")),
            Astc6x6Srgb => Some(clap::PossibleValue::new("astc6x6-srgb")),
            Astc8x5 => Some(clap::PossibleValue::new("astc8x5")),
            Astc8x5Srgb => Some(clap::PossibleValue::new("astc8x5-srgb")),
            Astc8x6 => Some(clap::PossibleValue::new("astc8x6")),
            Astc8x6Srgb => Some(clap::PossibleValue::new("astc8x6-srgb")),
            Astc8x8 => Some(clap::PossibleValue::new("astc8x8")),
            Astc8x8Srgb => Some(clap::PossibleValue::new("astc8x8-srgb")),
            Astc10x5 => Some(clap::PossibleValue::new("astc10x5")),
            Astc10x5Srgb => Some(clap::PossibleValue::new("astc10x5-srgb")),
            Astc10x6 => Some(clap::PossibleValue::new("astc10x6")),
            Astc10x6Srgb => Some(clap::PossibleValue::new("astc10x6-srgb")),
            Astc10x8 => Some(clap::PossibleValue::new("astc10x8")),
            Astc10x8Srgb => Some(clap::PossibleValue::new("astc10x8-srgb")),
            Astc10x10 => Some(clap::PossibleValue::new("astc10x10")),
            Astc10x10Srgb => Some(clap::PossibleValue::new("astc10x10-srgb")),
            Astc12x10 => Some(clap::PossibleValue::new("astc12x10")),
            Astc12x10Srgb => Some(clap::PossibleValue::new("astc12x10-srgb")),
            Astc12x12 => Some(clap::PossibleValue::new("astc12x12")),
            Astc12x12Srgb => Some(clap::PossibleValue::new("astc12x12-srgb")),
            Bc1 => Some(clap::PossibleValue::new("bc1")),
            Bc1Srgb => Some(clap::PossibleValue::new("bc1-srgb")),
            Bc3 => Some(clap::PossibleValue::new("bc3")),
            Bc3Srgb => Some(clap::PossibleValue::new("bc3-srgb")),
            Bc4 => Some(clap::PossibleValue::new("bc4")),
            Bc5 => Some(clap::PossibleValue::new("bc5")),
            Bc7 => Some(clap::PossibleValue::new("bc7")),
            Bc7Srgb => Some(clap::PossibleValue::new("bc7-srgb")),
            EtcRgb8 => Some(clap::PossibleValue::new("etc-rgb8")),
            Etc2Rgb8 => Some(clap::PossibleValue::new("etc2-rgb8")),
            Etc2Rgb8Srgb => Some(clap::PossibleValue::new("etc2-rgb8-srgb")),
            Etc2Rgba8 => Some(clap::PossibleValue::new("etc2-rgba8")),
            Etc2Rgba8Srgb => Some(clap::PossibleValue::new("etc2-rgba8-srgb")),
        }
    }
}

/// Used to specify down or upscale for an operation.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Sign {
    /// Negative.
    Negative,
    /// Positive.
    Positive,
}

impl ArgEnum for Sign {
    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self] {
        const VALUES: [Sign; 2] = [Sign::Positive, Sign::Negative];
        &VALUES
    }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value<'a>(&self) -> Option<clap::PossibleValue<'a>> {
        match self {
            Sign::Negative => Some(clap::PossibleValue::new("-")),
            Sign::Positive => Some(clap::PossibleValue::new("+")),
        }
    }
}

impl FromStr for Sign {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::value_variants()
            .iter()
            .find(|v| v.to_possible_value().unwrap().get_name() == s)
            .cloned()
            .ok_or_else(|| Error::InvalidEnumStringValue)
    }
}

#[derive(Parser, Debug)]
#[clap(version, about, long_about = None)]
pub(crate) struct Options {
    /// The texture compression format to use
    #[clap(name = "FORMAT", arg_enum)]
    pub format: PixelFormat,
    /// Input file (read from standard input stream if omitted)
    #[clap(name = "INPUT", parse(from_os_str))]
    pub input: Option<PathBuf>,
    /// Explicitly set color space of input data
    #[clap(short = 'c', long, arg_enum)]
    pub input_color_space: Option<ColorSpace>,
    /// Ouput file (write to standard output if omitted)
    #[clap(short, long, parse(from_os_str))]
    pub output: Option<PathBuf>,
    /// A float value between 0 (fastest) and 100 (best quality) controlling the
    /// quality vs performance trade-off
    #[clap(short, long, default_value = "80")]
    pub quality: f32,
    /// Interpolation filter to use when resizing
    #[clap(long, arg_enum, default_value = "lanczos3")]
    pub filter: ResizeFilter,
    /// Number of mipmap levels to generate
    #[clap(short, long)]
    pub mipmaps: Option<Option<u32>>,
    /// Ensure image dimensions are a power of two (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    pub pot: Option<Option<Sign>>,
    /// Ensure all image dimensions are equal (downscale if necessary)
    #[clap(long, arg_enum, value_name = "+|-")]
    pub square: Option<Option<Sign>>,
    /// Flip image in the vertical axis prior to compression
    #[clap(long)]
    pub yflip: bool,
    /// Maximum number of threads
    #[clap(long)]
    pub jobs: Option<usize>,
    // /// Verbose mode (-v, -vv, -vvv, etc.)
    // #[clap(short, long, parse(from_occurrences))]
    // pub verbose: u8,
}

pub(crate) fn parse() -> Options {
    Options::parse()
}
