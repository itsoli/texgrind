use clap::{ArgEnum, PossibleValue};
// use resize;
use fast_image_resize as resize;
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

/// Resizing filter to use.
#[derive(ArgEnum, Copy, Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
// #[allow(non_camel_case_types)]
pub enum PixelFormat {
    // Normal 32-bit formats
    /// Red, green, blue, and alpha channels. 8 bit unsigned integer per channel.
    Rgba8Unorm,
    /// Red, green, blue, and alpha channels. 8 bit unsigned integer per channel. sRGB color space.
    Rgba8UnormSrgb,

    // Adaptive Scalable Texture Compression (ASTC)
    /// 128-bit RGB+A. 4x4 block size (8 bit/px).
    Astc4x4,
    /// 128-bit RGB+A. 4x4 block size (8 bit/px). sRGB color space.
    Astc4x4Srgb,
    // /// 128-bit RGB+A. 4x4 block size (8 bit/px). High-dynamic range.
    // Astc4x4Hdr,
    /// 128-bit RGB+A. 5x4 block size (6.4 bit/px).
    Astc5x4,
    /// 128-bit RGB+A. 5x4 block size (6.4 bit/px). sRGB color space.
    Astc5x4Srgb,
    // /// 128-bit RGB+A. 5x4 block size (6.4 bit/px). High-dynamic range.
    // Astc5x4Hdr,
    /// 128-bit RGB+A. 5x5 block size (5.12 bit/px).
    Astc5x5,
    /// 128-bit RGB+A. 5x5 block size (5.12 bit/px). sRGB color space.
    Astc5x5Srgb,
    // /// 128-bit RGB+A. 5x5 block size (5.12 bit/px). High-dynamic range.
    // Astc5x5Hdr,
    /// 128-bit RGB+A. 6x5 block size (4.27 bit/px).
    Astc6x5,
    /// 128-bit RGB+A. 6x5 block size (4.27 bit/px). sRGB color space.
    Astc6x5Srgb,
    // /// 128-bit RGB+A. 6x5 block size (4.27 bit/px). High-dynamic range.
    // Astc6x5Hdr,
    /// 128-bit RGB+A. 6x6 block size (3.56 bit/px).
    Astc6x6,
    /// 128-bit RGB+A. 6x6 block size (3.56 bit/px). sRGB color space.
    Astc6x6Srgb,
    // /// 128-bit RGB+A. 6x6 block size (3.56 bit/px). High-dynamic range.
    // Astc6x6Hdr,
    /// 128-bit RGB+A. 8x5 block size (3.2 bit/px).
    Astc8x5,
    /// 128-bit RGB+A. 8x5 block size (3.2 bit/px). sRGB color space.
    Astc8x5Srgb,
    // /// 128-bit RGB+A. 8x5 block size (3.2 bit/px). High-dynamic range.
    // Astc8x5Hdr,
    /// 128-bit RGB+A. 8x6 block size (2.67 bit/px).
    Astc8x6,
    /// 128-bit RGB+A. 8x6 block size (2.67 bit/px). sRGB color space.
    Astc8x6Srgb,
    // /// 128-bit RGB+A. 8x6 block size (2.67 bit/px). High-dynamic range.
    // Astc8x6Hdr,
    /// 128-bit RGB+A. 8x8 block size (2 bit/px).
    Astc8x8,
    /// 128-bit RGB+A. 8x8 block size (2 bit/px). sRGB color space.
    Astc8x8Srgb,
    // /// 128-bit RGB+A. 8x8 block size (2 bit/px). High-dynamic range.
    // Astc8x8Hdr,
    /// 128-bit RGB+A. 10x5 block size (2.56 bit/px).
    Astc10x5,
    /// 128-bit RGB+A. 10x5 block size (2.56 bit/px). sRGB color space.
    Astc10x5Srgb,
    // /// 128-bit RGB+A. 10x5 block size (2.56 bit/px). High-dynamic range.
    // Astc10x5Hdr,
    /// 128-bit RGB+A. 10x6 block size (2.13 bit/px).
    Astc10x6,
    /// 128-bit RGB+A. 10x6 block size (2.13 bit/px). sRGB color space.
    Astc10x6Srgb,
    // /// 128-bit RGB+A. 10x6 block size (2.13 bit/px). High-dynamic range.
    // Astc10x6Hdr,
    /// 128-bit RGB+A. 10x8 block size (1.6 bit/px).
    Astc10x8,
    /// 128-bit RGB+A. 10x8 block size (1.6 bit/px). sRGB color space.
    Astc10x8Srgb,
    // /// 128-bit RGB+A. 10x8 block size (1.6 bit/px). High-dynamic range.
    // Astc10x8Hdr,
    /// 128-bit RGB+A. 10x10 block size (1.28 bit/px).
    Astc10x10,
    /// 128-bit RGB+A. 10x10 block size (1.28 bit/px). sRGB color space.
    Astc10x10Srgb,
    // /// 128-bit RGB+A. 10x10 block size (1.28 bit/px). High-dynamic range.
    // Astc10x10Hdr,
    /// 128-bit RGB+A. 12x10 block size (1.07 bit/px).
    Astc12x10,
    /// 128-bit RGB+A. 12x10 block size (1.07 bit/px). sRGB color space.
    Astc12x10Srgb,
    // /// 128-bit RGB+A. 12x10 block size (1.07 bit/px). High-dynamic range.
    // Astc12x10Hdr,
    /// 128-bit RGB+A. 12x12 block size (0.89 bit/px).
    Astc12x12,
    /// 128-bit RGB+A. 12x12 block size (0.89 bit/px). sRGB color space.
    Astc12x12Srgb,
    // /// 128-bit RGB+A. 12x12 block size (0.89 bit/px). High-dynamic range.
    // Astc12x12Hdr,

    // Ericsson Texture Compression (ETC)
    /// 64-bit RGB. 4x4 block size.
    EtcRgb8,

    // Ericsson Texture Compression 2 (ETC2)
    /// 64-bit RGB, 4x4 block size.
    Etc2Rgb8,
    /// 64-bit RGB, 4x4 block size. sRGB color space.
    Etc2Rgb8Srgb,
    /// 128-bit RGB+A, 4x4 block size.
    Etc2Rgba8,
    /// 128-bit RGB+A, 4x4 block size. sRGB color space.
    Etc2Rgba8Srgb,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CompressionFormat {
    Astc,
    // Bc,
    Etc,
    Etc2,
}

// 4x4,
// 5x4,
// 5x5,
// 6x5,
// 6x6,
// 8x5,
// 8x6,
// 8x8,
// 10x5,
// 10x6,
// 10x8,
// 10x10,
// 12x10,
// 12x12,

/*
// #[derive(ArgEnum, Clone, Copy, Debug, Eq, PartialEq)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum CompressionFormat {
    // Adaptive Scalable Texture Compression (ASTC)
    /// 128-bit RGB+A, variable block size
    ASTC { x: u8, y: u8 },

    // Block Compression (S3TC, BCn, DXTn)
    // /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors), also known as DXT1
    // BC1,
    // /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 3 opaque colors + 1 punch-thorugh alpha), also known as DXT1
    // BC1_ALPHA,
    // /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 4-bit direct alpha -> sharp alpha), also known as DXT2 & DXT3
    // BC2,
    // /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha), also known as DXT4 & DXT5
    // BC3,

    // /// 8-bit R, 64-bit 4x4 block, also known as 3Dc+ & RGTC1
    // BC4
    // /// 8-bit RG, 128-bit 4x4 block, also known as 3Dc & DXN & RGTC2
    // BC5
    // /// 16-bit float RGB, 128-bit 4x4 block
    // BC6H
    // /// 8-bit RGBA, 128-bit 4x4 block
    // BC7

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

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorSpace {
    /// linear color
    Linear,
    /// sRGB
    SRGB,
}
*/

#[derive(ArgEnum, Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorSpace {
    /// linear color
    Linear,
    /// sRGB
    Srgb,
}

#[derive(Debug)]
pub struct InputImageInfo {
    pub width: usize,
    pub height: usize,
    pub pixel_format: PixelFormat,
    // pub color_format: ColorFormat,
    // pub channel_type: ChannelType,
    // pub color_space: ColorSpace,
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

// impl CompressionFormat {
//     pub(crate) fn block_info(self) -> (BlockSize, usize) {
//         use CompressionFormat::*;
//         match self {
//             ASTC { x, y } => (BlockSize::D2(x, y), 16),
//             ETC_RGB => (BlockSize::D2(4, 4), 8),
//             ETC2_RGB => (BlockSize::D2(4, 4), 8),
//             ETC2_RGBA => (BlockSize::D2(4, 4), 16),
//         }
//     }
// }

impl PixelFormat {
    /// block size, byte size
    pub fn describe(self) -> (BlockSize, usize) {
        use PixelFormat::*;
        match self {
            Rgba8Unorm | Rgba8UnormSrgb => (BlockSize::D2(1, 1), 4),
            Astc4x4 | Astc4x4Srgb /*| Astc4x4Hdr*/ => (BlockSize::D2(4, 4), 16),
            Astc5x4 | Astc5x4Srgb /*| Astc5x4Hdr*/ => (BlockSize::D2(5, 4), 16),
            Astc5x5 | Astc5x5Srgb /*| Astc5x5Hdr*/ => (BlockSize::D2(5, 5), 16),
            Astc6x5 | Astc6x5Srgb /*| Astc6x5Hdr*/ => (BlockSize::D2(6, 5), 16),
            Astc6x6 | Astc6x6Srgb /*| Astc6x6Hdr*/ => (BlockSize::D2(6, 6), 16),
            Astc8x5 | Astc8x5Srgb /*| Astc8x5Hdr*/ => (BlockSize::D2(8, 5), 16),
            Astc8x6 | Astc8x6Srgb /*| Astc8x6Hdr*/ => (BlockSize::D2(8, 6), 16),
            Astc8x8 | Astc8x8Srgb /*| Astc8x8Hdr*/ => (BlockSize::D2(8, 8), 16),
            Astc10x5 | Astc10x5Srgb /*| Astc10x5Hdr*/ => (BlockSize::D2(10, 5), 16),
            Astc10x6 | Astc10x6Srgb /*| Astc10x6Hdr*/ => (BlockSize::D2(10, 6), 16),
            Astc10x8 | Astc10x8Srgb /*| Astc10x8Hdr*/ => (BlockSize::D2(10, 8), 16),
            Astc10x10 | Astc10x10Srgb /*| Astc10x10Hdr*/ => (BlockSize::D2(10, 10), 16),
            Astc12x10 | Astc12x10Srgb /*| Astc12x10Hdr*/ => (BlockSize::D2(12, 10), 16),
            Astc12x12 | Astc12x12Srgb /*| Astc12x12Hdr*/ => (BlockSize::D2(12, 12), 16),
            EtcRgb8 => (BlockSize::D2(4, 4), 8),
            Etc2Rgb8 | Etc2Rgb8Srgb => (BlockSize::D2(4, 4), 8),
            Etc2Rgba8 | Etc2Rgba8Srgb => (BlockSize::D2(4, 4), 16),
        }
    }

    #[allow(dead_code)]
    pub fn block_size(self) -> BlockSize {
        self.describe().0
    }

    pub fn byte_size(self) -> usize {
        self.describe().1
    }

    pub fn is_srgb(self) -> bool {
        use PixelFormat::*;
        match self {
            Rgba8UnormSrgb | Astc4x4Srgb | Astc5x4Srgb | Astc5x5Srgb | Astc6x5Srgb
            | Astc6x6Srgb | Astc8x5Srgb | Astc8x6Srgb | Astc8x8Srgb | Astc10x5Srgb
            | Astc10x6Srgb | Astc10x8Srgb | Astc10x10Srgb | Astc12x10Srgb | Astc12x12Srgb
            | Etc2Rgb8Srgb | Etc2Rgba8Srgb => true,
            _ => false,
        }
    }

    pub fn compression_format(self) -> Option<CompressionFormat> {
        use PixelFormat::*;
        match self {
            Astc4x4 | Astc4x4Srgb | Astc5x4 | Astc5x4Srgb | Astc5x5 | Astc5x5Srgb | Astc6x5
            | Astc6x5Srgb | Astc6x6 | Astc6x6Srgb | Astc8x5 | Astc8x5Srgb | Astc8x6
            | Astc8x6Srgb | Astc8x8 | Astc8x8Srgb | Astc10x5 | Astc10x5Srgb | Astc10x6
            | Astc10x6Srgb | Astc10x8 | Astc10x8Srgb | Astc10x10 | Astc10x10Srgb | Astc12x10
            | Astc12x10Srgb | Astc12x12 | Astc12x12Srgb => Some(CompressionFormat::Astc),
            EtcRgb8 => Some(CompressionFormat::Etc),
            Etc2Rgb8 | Etc2Rgb8Srgb | Etc2Rgba8 | Etc2Rgba8Srgb => {
                Some(CompressionFormat::Etc2)
            }
            _ => None,
        }
    }

    pub fn is_compessed(self) -> bool {
        self.compression_format().is_some()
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
#[non_exhaustive]
pub enum ResizeFilter {
    /// Nearest neighbor filter
    Nearest,
    /// Box filter
    Box,
    /// Bilinear (triangle) filter
    Bilinear,
    /// Hamming filter
    Hamming,
    /// Catmull-Rom (bicubic) filter
    CatmullRom,
    /// Mitchell-Netravali filter
    Mitchell,
    /// Lanczos3 filter (truncated sinc with radius of 3)
    Lanczos3,
}

// impl Into<resize::Type> for ResizeFilter {
//     fn into(self) -> resize::Type {
//         use ResizeFilter::*;
//         match self {
//             Point => resize::Type::Point,
//             Triangle => resize::Type::Triangle,
//             Catrom => resize::Type::Catrom,
//             Mitchell => resize::Type::Mitchell,
//             Lanczos3 => resize::Type::Lanczos3,
//         }
//     }
// }

impl Into<resize::ResizeAlg> for ResizeFilter {
    fn into(self) -> resize::ResizeAlg {
        use ResizeFilter::*;
        match self {
            Nearest => resize::ResizeAlg::Nearest,
            Box => resize::ResizeAlg::Convolution(resize::FilterType::Box),
            Bilinear => resize::ResizeAlg::Convolution(resize::FilterType::Bilinear),
            Hamming => resize::ResizeAlg::Convolution(resize::FilterType::Hamming),
            CatmullRom => resize::ResizeAlg::Convolution(resize::FilterType::CatmullRom),
            Mitchell => resize::ResizeAlg::Convolution(resize::FilterType::Mitchell),
            Lanczos3 => resize::ResizeAlg::Convolution(resize::FilterType::Lanczos3),
        }
    }
}
