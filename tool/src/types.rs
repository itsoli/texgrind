use clap::{ArgEnum, PossibleValue};
use resize;
use std::error;
use std::fmt;
use std::result;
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

// #[derive(ArgEnum, Clone, Copy, Debug, Eq, PartialEq)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum CompressionFormat {
    // Adaptive Scalable Texture Compression (ASTC)
    /// 128-bit RGB+A, variable block size
    ASTC { x: u8, y: u8 },
    // Block Compression (S3TC, BCn, DXTn)
    // /// 24-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors)
    // BC1,
    // /// 24-bit RGB, 64-bit 4x4 block (2-bit color / 3 opaque colors + 1 punch-thorugh alpha)
    // BC1_ALPHA,
    // /// 32-bit RGBA, 128-bit 4x4 block (2-bit color + 4-bit direct alpha -> sharp alpha)
    // BC2,
    // /// 32-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha)
    // BC3,

    // Ericsson Texture Compression (ETC)
    /// 24-bit RGB, 64-bit 4x4 block
    ETC_RGB,

    // Ericsson Texture Compression 2 (ETC2)
    /// 24-bit RGB, 64-bit 4x4 block
    ETC2_RGB,
    /// 32-bit RGBA, 128-bit 4x4 block
    ETC2_RGBA,
}

impl ArgEnum for CompressionFormat {
    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self] {
        use CompressionFormat::*;
        const VALUES: &[CompressionFormat] = &[
            ASTC { x: 4, y: 4 },
            ASTC { x: 5, y: 4 },
            ASTC { x: 5, y: 5 },
            ASTC { x: 6, y: 5 },
            ASTC { x: 6, y: 6 },
            ASTC { x: 8, y: 5 },
            ASTC { x: 8, y: 6 },
            ASTC { x: 8, y: 8 },
            ASTC { x: 10, y: 5 },
            ASTC { x: 10, y: 6 },
            ASTC { x: 10, y: 8 },
            ASTC { x: 10, y: 10 },
            ASTC { x: 12, y: 10 },
            ASTC { x: 12, y: 12 },
            ETC_RGB,
            ETC2_RGB,
            ETC2_RGBA,
        ];
        VALUES
    }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value<'a>(&self) -> Option<PossibleValue<'a>> {
        use CompressionFormat::*;
        match self {
            ASTC { x: 4, y: 4 } => Some(PossibleValue::new("astc_4x4")),
            ASTC { x: 5, y: 4 } => Some(PossibleValue::new("astc_5x4")),
            ASTC { x: 5, y: 5 } => Some(PossibleValue::new("astc_5x5")),
            ASTC { x: 6, y: 5 } => Some(PossibleValue::new("astc_6x5")),
            ASTC { x: 6, y: 6 } => Some(PossibleValue::new("astc_6x6")),
            ASTC { x: 8, y: 5 } => Some(PossibleValue::new("astc_8x5")),
            ASTC { x: 8, y: 6 } => Some(PossibleValue::new("astc_8x6")),
            ASTC { x: 8, y: 8 } => Some(PossibleValue::new("astc_8x8")),
            ASTC { x: 10, y: 5 } => Some(PossibleValue::new("astc_10x5")),
            ASTC { x: 10, y: 6 } => Some(PossibleValue::new("astc_10x6")),
            ASTC { x: 10, y: 8 } => Some(PossibleValue::new("astc_10x8")),
            ASTC { x: 10, y: 10 } => Some(PossibleValue::new("astc_10x10")),
            ASTC { x: 12, y: 10 } => Some(PossibleValue::new("astc_12x10")),
            ASTC { x: 12, y: 12 } => Some(PossibleValue::new("astc_12x12")),
            ETC_RGB => Some(PossibleValue::new("etc_rgb")),
            ETC2_RGB => Some(PossibleValue::new("etc2_rgb")),
            ETC2_RGBA => Some(PossibleValue::new("etc2_rgba")),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorFormat {
    L,
    LA,
    RGB,
    RGBA,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelType {
    U8,
    U16,
    F32,
}

impl ChannelType {
    pub fn bits(self) -> usize {
        match self {
            ChannelType::U8 => 8,
            ChannelType::U16 => 16,
            ChannelType::F32 => 32,
        }
    }

    pub fn byte_size(self) -> usize {
        self.bits() / 8
    }
}

// #[derive(Clone, Copy, Debug, Eq, PartialEq)]
// pub enum DynamicRange {
//     LDR,
//     HDR,
// }

// #[derive(Clone, Copy, Debug, Eq, PartialEq)]
// pub enum ColorProfile {
//     Linear(DynamicRange),
//     SRGB(DynamicRange),
// }

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorSpace {
    /// linear color
    Linear,
    /// sRGB
    SRGB,
}

#[derive(Debug)]
pub struct InputImageInfo {
    pub width: usize,
    pub height: usize,
    pub color_format: ColorFormat,
    pub channel_type: ChannelType,
    pub color_space: ColorSpace,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimensions<T = usize>
where
    T: Copy,
{
    D1(T),
    D2(T, T),
    D3(T, T, T),
}

impl<T: Copy> Dimensions<T>
where
    T: Copy,
{
    pub fn to_tuple(&self, undefined: T) -> (T, T, T) {
        match *self {
            Self::D1(w) => (w, undefined, undefined),
            Self::D2(w, h) => (w, h, undefined),
            Self::D3(w, h, d) => (w, h, d),
        }
    }
}

pub type BlockSize = Dimensions<u8>;

impl CompressionFormat {
    pub(crate) fn block_info(self) -> (BlockSize, usize) {
        use CompressionFormat::*;
        match self {
            ASTC { x, y } => (BlockSize::D2(x, y), 16),
            ETC_RGB => (BlockSize::D2(4, 4), 8),
            ETC2_RGB => (BlockSize::D2(4, 4), 8),
            ETC2_RGBA => (BlockSize::D2(4, 4), 16),
        }
    }
}

/*

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AstcColorProfile {
    LDR,
    SRGB,
    HDR,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BcColorSpace {
    Linear,
    SRGB,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorFormatXX {
    ASTC(BlockSize, AstcColorProfile),
    // 24-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors)
    BC1(BcColorSpace),
    // 32-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha)
    BC3(BcColorSpace),
    // ETC1,
    // ETC2,
}

*/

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
    fn to_possible_value<'a>(&self) -> Option<PossibleValue<'a>> {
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
            .ok_or_else(|| Error::InvalidEnumStringValue)
    }
}

/// Resizing filter to use.
#[derive(ArgEnum, Copy, Clone, Debug, Eq, PartialEq)]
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

impl Into<resize::Type> for ResizeFilter {
    fn into(self) -> resize::Type {
        use ResizeFilter::*;
        match self {
            Point => resize::Type::Point,
            Triangle => resize::Type::Triangle,
            Catrom => resize::Type::Catrom,
            Mitchell => resize::Type::Mitchell,
            Lanczos3 => resize::Type::Lanczos3,
        }
    }
}
