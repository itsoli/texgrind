use crate::types::{ColorSpace, PixelFormat, ResizeFilter};

use clap::{self, ArgEnum, Parser};
use std::{error, fmt, result};
use std::path::PathBuf;
use std::str::FromStr;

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
