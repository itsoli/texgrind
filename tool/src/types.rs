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
    /// 128-bit RGB+A, 4x4 block
    // ASTC_4x4,
    /// 128-bit RGB+A, 6x6 block
    // ASTC_6x6,
    ASTC(u8, u8),
    // 24-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors)
    // BC1,
    // 32-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha)
    // BC3,
    // ETC1,
    // ETC2,
}

/*
impl From<CompressionFormat> for usize {
    fn from(format: CompressionFormat) -> usize {
        use CompressionFormat::*;
        match format {
            ASTC(4, 4) => 0,
            ASTC(6, 6) => 1,
            _ => panic!("Trying to convert invalid CompressionFormat value"),
        }
    }
}

impl From<usize> for CompressionFormat {
    fn from(index: usize) -> CompressionFormat {
        use CompressionFormat::*;
        match format {
            ASTC(4, 4) => 0,
            ASTC(6, 6) => 1,
            _ => panic!("Trying to convert invalid CompressionFormat value"),
        }
    }
}
*/

// impl Into<usize> for CompressionFormat {
//     fn into(&self) -> usize {
//         use CompressionFormat::*;
//         match self {
//             ASTC(4, 4) => 0,
//             ASTC(6, 6) => 1,
//             _ => panic!("Trying to convert invalid CompressionFormat value"),
//         }
//     }
// }

// #[allow(non_upper_case_globals)]
// const ASTC_4x4_STR: &'static str = "astc_4x4";
// #[allow(non_upper_case_globals)]
// const ASTC_6x6_STR: &'static str = "astc_6x6";

// fn arg_equal(arg_str: &'static str, input: &str, case_insensitive: bool) -> bool {
//     if !case_insensitive {
//         return arg_str == input;
//     }
//     if arg_str.len() != input.len() {
//         return false;
//     }
//     for (a, b) in arg_str.chars().zip(input.chars()) {
//         match b.to_lowercase().next() {
//             Some(b) => {
//                 if a != b {
//                     return false;
//                 }
//             }
//             None => return false,
//         }
//     }
//     true
// }

impl ArgEnum for CompressionFormat {
    /// All possible argument choices, in display order.
    // static VARIANTS: &'static [&'static str] = &[ASTC_4x4_STR, ASTC_6x6_STR];

    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self] {
        use CompressionFormat::*;
        const VALUES: [CompressionFormat; 2] = [ASTC(4, 4), ASTC(6, 6)];
        &VALUES
    }

    // /// Parse an argument into `Self`.
    // fn from_str(input: &str, ignore_case: bool) -> Result<Self, String> {
    //     use CompressionFormat::*;
    //     if arg_equal(ASTC_4x4_STR, input, case_insensitive) {
    //         Ok(ASTC(4, 4))
    //     } else if arg_equal(ASTC_6x6_STR, input, case_insensitive) {
    //         Ok(ASTC(6, 6))
    //     } else {
    //         Err("".to_owned())
    //     }
    // }

    // /// The canonical argument value.
    // ///
    // /// The value is `None` for skipped variants.
    // fn as_arg(&self) -> Option<&'static str> {
    //     use CompressionFormat::*;
    //     match self {
    //         ASTC(4, 4) => Some(ASTC_4x4_STR),
    //         ASTC(6, 6) => Some(ASTC_6x6_STR),
    //         _ => None,
    //     }
    // }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value<'a>(&self) -> Option<PossibleValue<'a>> {
        use CompressionFormat::*;
        match self {
            ASTC(4, 4) => Some(PossibleValue::new("astc_4x4")),
            ASTC(6, 6) => Some(PossibleValue::new("astc_6x6")),
            _ => None,
        }
    }
}

// impl CompressionFormat {
//     fn is_astc(&self) -> bool {
//         use CompressionFormat::*;
//         match self {
//             ASTC_4x4 | ASTC_6x6 => true,
//             _ => false,
//         }
//     }

//     // fn astc_block_size()
// }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorFormat {
    L,
    LA,
    RGB,
    RGBA,
}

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorSpace {
    Linear,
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

// ---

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
// impl<T> Dimensions<T> {
//     pub fn to_tuple<U>(&self, undefined: U) -> (U, U, U) {
//         match *self {
//             Self::D1(w) => (w as U, undefined, undefined),
//             Self::D2(w, h) => (w, h, undefined),
//             Self::D3(w, h, d) => (w, h, d),
//         }
//     }
// }

pub type BlockSize = Dimensions<u8>;
// #[derive(Clone, Copy, Debug, Eq, PartialEq)]
// pub enum BlockSize {
//     D1(u8),
//     D2(u8, u8),
//     D3(u8, u8, u8),
// }

// impl Into<(usize, usize, usize)> for BlockSize {

// }

impl CompressionFormat {
    pub(crate) fn block_info(self) -> (BlockSize, usize) {
        use CompressionFormat::*;
        match self {
            ASTC(x, y) => (BlockSize::D2(x, y), 16),
        }
    }
}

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

// ---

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

// pub(crate) fn new_vec_u8_uninitialized(len: usize) -> Vec<u8> {
//     let mut vec = Vec::<u8>::with_capacity(len);
//     unsafe { vec.set_len(len) };
//     vec
// }

/*
// Adaptive Scalable Texture Compression (ASTC)
export const ASTC_COMPRESSION_FORMATS = [
    // 128-bit RGB+A, variable block size, linear color
    'ASTC_4x4',
    'ASTC_5x4',
    'ASTC_5x5',
    'ASTC_6x5',
    'ASTC_6x6',
    'ASTC_8x5',
    'ASTC_8x6',
    'ASTC_8x8',
    'ASTC_10x5',
    'ASTC_10x6',
    'ASTC_10x8',
    'ASTC_10x10',
    'ASTC_12x10',
    'ASTC_12x12',
    // 128-bit RGB+A, variable block size, sRGB
    'ASTC_4x4_SRGB',
    'ASTC_5x4_SRGB',
    'ASTC_5x5_SRGB',
    'ASTC_6x5_SRGB',
    'ASTC_6x6_SRGB',
    'ASTC_8x5_SRGB',
    'ASTC_8x6_SRGB',
    'ASTC_8x8_SRGB',
    'ASTC_10x5_SRGB',
    'ASTC_10x6_SRGB',
    'ASTC_10x8_SRGB',
    'ASTC_10x10_SRGB',
    'ASTC_12x10_SRGB',
    'ASTC_12x12_SRGB',
] as const;
export type ASTCFormat = typeof ASTC_COMPRESSION_FORMATS[number];
export function isASTCFormat(format: string): format is ASTCFormat {
    return ASTC_COMPRESSION_FORMATS.includes(format as ASTCFormat);
}

// Ericsson Texture Compression (ETC)
export const ETC_COMPRESSION_FORMATS = [
    // 24-bit RGB, 64-bit 4x4 block
    'ETC_R8G8B8',
] as const;
export type ETCFormat = typeof ETC_COMPRESSION_FORMATS[number];
export function isETC1Format(format: string): format is ETCFormat {
    return ETC_COMPRESSION_FORMATS.includes(format as ETCFormat);
}

// Ericsson Texture Compression 2 (ETC2)
export const ETC2_COMPRESSION_FORMATS = [
    // 4x4 24-bit RGB, 64-bit 4x4 block
    'ETC2_R8G8B8',
    // 4x4 32-bit RGBA, 128-bit 4x4 block
    'ETC2_R8G8B8A8',
] as const;
export type ETC2Format = typeof ETC2_COMPRESSION_FORMATS[number];
export function isETC2Format(format: string): format is ETC2Format {
    return ETC2_COMPRESSION_FORMATS.includes(format as ETC2Format);
}

// Block Compression (S3TC, BCn, DXTn)
export const BC_COMPRESSION_FORMATS = [
    // 24-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors)
    'BC1',
    // 24-bit RGB, 64-bit 4x4 block (2-bit color / 3 opaque colors + 1 punch-thorugh alpha)
    'BC1_ALPHA',
    // 32-bit RGBA, 128-bit 4x4 block (2-bit color + 4-bit direct alpha -> sharp alpha)
    'BC2',
    // 32-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha)
    'BC3',
] as const;
export type BCFormat = typeof BC_COMPRESSION_FORMATS[number];
export function isS3TCFormat(format: string): format is BCFormat {
    return BC_COMPRESSION_FORMATS.includes(format as BCFormat);
}

export const COMPRESSION_FORMATS = [
    ...ASTC_COMPRESSION_FORMATS,
    ...ETC_COMPRESSION_FORMATS,
    ...ETC2_COMPRESSION_FORMATS,
    ...BC_COMPRESSION_FORMATS,
] as const;
export type CompressionFormat = typeof COMPRESSION_FORMATS[number];
export function isCompressionFormat(format: string): format is CompressionFormat {
    return COMPRESSION_FORMATS.includes(format as CompressionFormat);
}
*/
