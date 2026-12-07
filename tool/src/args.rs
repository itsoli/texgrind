use crate::types::{ColorSpace, Container, PixelFormat, ResizeFilter};

use clap::{self, builder::PossibleValue, Parser, ValueEnum};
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

impl ValueEnum for PixelFormat {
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
    fn to_possible_value(&self) -> Option<PossibleValue> {
        use PixelFormat::*;
        match self {
            Rgba8Unorm => Some(PossibleValue::new("rgba8-unorm")),
            Rgba8UnormSrgb => Some(PossibleValue::new("rgba8-unorm-srgb")),
            Astc4x4 => Some(PossibleValue::new("astc4x4")),
            Astc4x4Srgb => Some(PossibleValue::new("astc4x4-srgb")),
            Astc5x4 => Some(PossibleValue::new("astc5x4")),
            Astc5x4Srgb => Some(PossibleValue::new("astc5x4-srgb")),
            Astc5x5 => Some(PossibleValue::new("astc5x5")),
            Astc5x5Srgb => Some(PossibleValue::new("astc5x5-srgb")),
            Astc6x5 => Some(PossibleValue::new("astc6x5")),
            Astc6x5Srgb => Some(PossibleValue::new("astc6x5-srgb")),
            Astc6x6 => Some(PossibleValue::new("astc6x6")),
            Astc6x6Srgb => Some(PossibleValue::new("astc6x6-srgb")),
            Astc8x5 => Some(PossibleValue::new("astc8x5")),
            Astc8x5Srgb => Some(PossibleValue::new("astc8x5-srgb")),
            Astc8x6 => Some(PossibleValue::new("astc8x6")),
            Astc8x6Srgb => Some(PossibleValue::new("astc8x6-srgb")),
            Astc8x8 => Some(PossibleValue::new("astc8x8")),
            Astc8x8Srgb => Some(PossibleValue::new("astc8x8-srgb")),
            Astc10x5 => Some(PossibleValue::new("astc10x5")),
            Astc10x5Srgb => Some(PossibleValue::new("astc10x5-srgb")),
            Astc10x6 => Some(PossibleValue::new("astc10x6")),
            Astc10x6Srgb => Some(PossibleValue::new("astc10x6-srgb")),
            Astc10x8 => Some(PossibleValue::new("astc10x8")),
            Astc10x8Srgb => Some(PossibleValue::new("astc10x8-srgb")),
            Astc10x10 => Some(PossibleValue::new("astc10x10")),
            Astc10x10Srgb => Some(PossibleValue::new("astc10x10-srgb")),
            Astc12x10 => Some(PossibleValue::new("astc12x10")),
            Astc12x10Srgb => Some(PossibleValue::new("astc12x10-srgb")),
            Astc12x12 => Some(PossibleValue::new("astc12x12")),
            Astc12x12Srgb => Some(PossibleValue::new("astc12x12-srgb")),
            Bc1 => Some(PossibleValue::new("bc1")),
            Bc1Srgb => Some(PossibleValue::new("bc1-srgb")),
            Bc3 => Some(PossibleValue::new("bc3")),
            Bc3Srgb => Some(PossibleValue::new("bc3-srgb")),
            Bc4 => Some(PossibleValue::new("bc4")),
            Bc5 => Some(PossibleValue::new("bc5")),
            Bc7 => Some(PossibleValue::new("bc7")),
            Bc7Srgb => Some(PossibleValue::new("bc7-srgb")),
            EtcRgb8 => Some(PossibleValue::new("etc-rgb8")),
            Etc2Rgb8 => Some(PossibleValue::new("etc2-rgb8")),
            Etc2Rgb8Srgb => Some(PossibleValue::new("etc2-rgb8-srgb")),
            Etc2Rgba8 => Some(PossibleValue::new("etc2-rgba8")),
            Etc2Rgba8Srgb => Some(PossibleValue::new("etc2-rgba8-srgb")),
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

impl ValueEnum for Sign {
    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self] {
        const VALUES: [Sign; 2] = [Sign::Positive, Sign::Negative];
        &VALUES
    }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value(&self) -> Option<PossibleValue> {
        match self {
            Sign::Negative => Some(PossibleValue::new("-")),
            Sign::Positive => Some(PossibleValue::new("+")),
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
            .ok_or(Error::InvalidEnumStringValue)
    }
}

#[derive(Parser, Debug)]
#[clap(version, about, long_about = None)]
pub(crate) struct Options {
    /// The texture compression format to use
    #[clap(name = "FORMAT", value_enum)]
    pub format: PixelFormat,
    /// Input file (read from standard input stream if omitted)
    #[clap(name = "INPUT", value_parser)]
    pub input: Option<PathBuf>,
    /// Color space of the input data; converted if it differs from the output
    /// format's (default: same as the output format, data is not converted)
    #[clap(short = 'c', long, value_enum)]
    pub input_color_space: Option<ColorSpace>,
    /// Ouput file (write to standard output if omitted)
    #[clap(short, long, value_parser)]
    pub output: Option<PathBuf>,
    /// Output file format (default: from the extension of -o, else ktx2)
    #[clap(long, value_enum)]
    pub container: Option<Container>,
    /// A float value between 0 (fastest) and 100 (best quality) controlling the
    /// quality vs performance trade-off (ignored for ETC formats)
    #[clap(short, long, default_value = "80")]
    pub quality: f32,
    /// Interpolation filter to use when resizing
    #[clap(long, value_enum, default_value = "lanczos3")]
    pub filter: ResizeFilter,
    /// Generate mipmaps: all levels, or at most N with -m=N
    #[clap(short, long, require_equals = true, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    pub mipmaps: Option<Option<u32>>,
    /// Resize to power-of-two dimensions: up (+, default) or down (-)
    #[clap(long, value_enum, value_name = "+|-")]
    pub pot: Option<Option<Sign>>,
    /// Resize to equal width and height: up to the larger (+, default) or down to the smaller (-)
    #[clap(long, value_enum, value_name = "+|-")]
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

impl Options {
    pub fn resolved_input_color_space(&self) -> ColorSpace {
        self.input_color_space
            .unwrap_or_else(|| self.format.color_space())
    }

    pub fn resolved_container(&self) -> Container {
        self.container
            .or_else(|| self.output.as_deref().and_then(Container::from_path))
            .unwrap_or(Container::Ktx2)
    }

    /// The container implied by the output extension, if it contradicts an explicit `--container`.
    pub fn extension_container_conflict(&self) -> Option<Container> {
        let requested = self.container?;
        Container::from_path(self.output.as_deref()?).filter(|&implied| implied != requested)
    }
}

pub(crate) fn parse() -> Options {
    Options::parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn try_parse(args: &[&str]) -> Result<Options, clap::Error> {
        Options::try_parse_from(["texgrind"].iter().chain(args))
    }

    #[test]
    fn mipmaps_accepts_flag_and_count() {
        assert_eq!(try_parse(&["bc7"]).unwrap().mipmaps, None);
        assert_eq!(try_parse(&["bc7", "-m"]).unwrap().mipmaps, Some(None));
        assert_eq!(try_parse(&["bc7", "-m=3"]).unwrap().mipmaps, Some(Some(3)));
        assert_eq!(
            try_parse(&["bc7", "--mipmaps=3"]).unwrap().mipmaps,
            Some(Some(3))
        );
    }

    #[test]
    fn mipmaps_does_not_consume_following_argument() {
        let options = try_parse(&["bc7", "-m", "in.png"]).unwrap();
        assert_eq!(options.mipmaps, Some(None));
        assert_eq!(options.input, Some(PathBuf::from("in.png")));
    }

    #[test]
    fn mipmaps_rejects_zero() {
        assert!(try_parse(&["bc7", "-m=0"]).is_err());
    }

    fn container(args: &[&str]) -> Container {
        try_parse(args).unwrap().resolved_container()
    }

    #[test]
    fn container_defaults_to_ktx2() {
        assert_eq!(container(&["bc7"]), Container::Ktx2);
        assert_eq!(container(&["bc7", "-o", "a.bin"]), Container::Ktx2);
        assert_eq!(container(&["bc7", "-o", "a"]), Container::Ktx2);
    }

    #[test]
    fn container_follows_output_extension() {
        assert_eq!(container(&["bc7", "-o", "a.ktx"]), Container::Ktx);
        assert_eq!(container(&["bc7", "-o", "a.ktx2"]), Container::Ktx2);
        assert_eq!(container(&["bc7", "-o", "a.KTX"]), Container::Ktx);
    }

    #[test]
    fn container_flag_overrides_extension() {
        assert_eq!(
            container(&["bc7", "--container", "ktx", "-o", "a.ktx2"]),
            Container::Ktx
        );
        assert_eq!(container(&["bc7", "--container=ktx2"]), Container::Ktx2);
    }

    #[test]
    fn container_rejects_unknown_value() {
        assert!(try_parse(&["bc7", "--container", "ktx3"]).is_err());
    }

    #[test]
    fn conflict_is_reported_only_for_contradicting_extension() {
        let conflict = |args: &[&str]| try_parse(args).unwrap().extension_container_conflict();
        assert_eq!(
            conflict(&["bc7", "--container", "ktx2", "-o", "a.ktx"]),
            Some(Container::Ktx)
        );
        assert_eq!(
            conflict(&["bc7", "--container", "ktx", "-o", "a.ktx"]),
            None
        );
        assert_eq!(conflict(&["bc7", "-o", "a.ktx"]), None);
        assert_eq!(
            conflict(&["bc7", "--container", "ktx", "-o", "a.bin"]),
            None
        );
    }
}
