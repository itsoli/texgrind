use clap::ValueEnum;
use fast_image_resize as resize;
use std::path::Path;

/// Resizing filter to use.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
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

    // Block Compression (S3TC, BCn, DXTn)
    /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors), also known as DXT1
    Bc1,
    /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors), also known as DXT1, sRGB color space
    Bc1Srgb,
    // /// 8-bit RGB, 64-bit 4x4 block (2-bit color / 3 opaque colors + 1 punch-thorugh alpha), also known as DXT1
    // Bc1Alpha,
    // /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 4-bit direct alpha -> sharp alpha), also known as DXT2 & DXT3
    // Bc2,
    /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha), also known as DXT4 & DXT5
    Bc3,
    /// 8-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha), also known as DXT4 & DXT5, sRGB color space
    Bc3Srgb,
    /// 8-bit R, 64-bit 4x4 block, also known as 3Dc+ & RGTC1
    Bc4,
    /// 8-bit RG, 128-bit 4x4 block, also known as 3Dc & DXN & RGTC2
    Bc5,
    // /// 16-bit float RGB, 128-bit 4x4 block
    // Bc6H,
    /// 8-bit RGBA, 128-bit 4x4 block
    Bc7,
    /// 8-bit RGBA, 128-bit 4x4 block, sRGB color space
    Bc7Srgb,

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
    Bc,
    Etc,
    Etc2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum ColorSpace {
    /// linear color
    Linear,
    /// sRGB
    Srgb,
}

/// Output file format.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum Container {
    /// KTX 1.0
    Ktx,
    /// KTX 2.0
    Ktx2,
}

impl Container {
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;
        Self::value_variants()
            .iter()
            .copied()
            .find(|container| extension.eq_ignore_ascii_case(container.name()))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ktx => "ktx",
            Self::Ktx2 => "ktx2",
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimensions<T = u32>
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
    pub fn len(self) -> u32 {
        match self {
            Self::D1(_) => 1,
            Self::D2(_, _) => 2,
            Self::D3(_, _, _) => 3,
        }
    }

    pub fn to_tuple(self, undefined: T) -> (T, T, T) {
        match self {
            Self::D1(w) => (w, undefined, undefined),
            Self::D2(w, h) => (w, h, undefined),
            Self::D3(w, h, d) => (w, h, d),
        }
    }
}

impl Dimensions<u32> {
    pub(crate) fn width(self) -> u32 {
        match self {
            Self::D1(w) => w,
            Self::D2(w, _) => w,
            Self::D3(w, _, _) => w,
        }
    }

    pub(crate) fn height(self) -> u32 {
        match self {
            Self::D1(_) => 1,
            Self::D2(_, h) => h,
            Self::D3(_, h, _) => h,
        }
    }

    pub(crate) fn depth(self) -> u32 {
        match self {
            Self::D1(_) => 1,
            Self::D2(_, _) => 1,
            Self::D3(_, _, d) => d,
        }
    }
}

pub type BlockSize = Dimensions<u8>;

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
            Bc1 => (BlockSize::D2(4, 4), 8),
            Bc1Srgb => (BlockSize::D2(4, 4), 8),
            Bc3 => (BlockSize::D2(4, 4), 16),
            Bc3Srgb => (BlockSize::D2(4, 4), 16),
            Bc4 => (BlockSize::D2(4, 4), 8),
            Bc5 => (BlockSize::D2(4, 4), 16),
            Bc7 => (BlockSize::D2(4, 4), 16),
            Bc7Srgb => (BlockSize::D2(4, 4), 16),
            EtcRgb8 => (BlockSize::D2(4, 4), 8),
            Etc2Rgb8 | Etc2Rgb8Srgb => (BlockSize::D2(4, 4), 8),
            Etc2Rgba8 | Etc2Rgba8Srgb => (BlockSize::D2(4, 4), 16),
        }
    }

    pub fn base_format(self) -> PixelFormat {
        use PixelFormat::*;
        match self {
            Rgba8UnormSrgb => Rgba8Unorm,
            Astc4x4Srgb => Astc4x4,
            Astc5x4Srgb => Astc5x4,
            Astc5x5Srgb => Astc5x5,
            Astc6x5Srgb => Astc6x5,
            Astc6x6Srgb => Astc6x6,
            Astc8x5Srgb => Astc8x5,
            Astc8x6Srgb => Astc8x6,
            Astc8x8Srgb => Astc8x8,
            Astc10x5Srgb => Astc10x5,
            Astc10x6Srgb => Astc10x6,
            Astc10x8Srgb => Astc10x8,
            Astc10x10Srgb => Astc10x10,
            Astc12x10Srgb => Astc12x10,
            Astc12x12Srgb => Astc12x12,
            Bc1Srgb => Bc1,
            Bc3Srgb => Bc3,
            Bc7Srgb => Bc7,
            Etc2Rgb8Srgb => Etc2Rgb8,
            Etc2Rgba8Srgb => Etc2Rgba8,
            _ => self,
        }
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub fn block_size(self) -> BlockSize {
        self.describe().0
    }

    #[inline(always)]
    pub fn byte_size(self) -> usize {
        self.describe().1
    }

    pub fn is_srgb(self) -> bool {
        use PixelFormat::*;
        matches!(
            self,
            Rgba8UnormSrgb
                | Astc4x4Srgb
                | Astc5x4Srgb
                | Astc5x5Srgb
                | Astc6x5Srgb
                | Astc6x6Srgb
                | Astc8x5Srgb
                | Astc8x6Srgb
                | Astc8x8Srgb
                | Astc10x5Srgb
                | Astc10x6Srgb
                | Astc10x8Srgb
                | Astc10x10Srgb
                | Astc12x10Srgb
                | Astc12x12Srgb
                | Bc1Srgb
                | Bc3Srgb
                | Bc7Srgb
                | Etc2Rgb8Srgb
                | Etc2Rgba8Srgb
        )
    }

    pub fn color_space(self) -> ColorSpace {
        if self.is_srgb() {
            ColorSpace::Srgb
        } else {
            ColorSpace::Linear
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
            Bc1 | Bc1Srgb | Bc3 | Bc3Srgb | Bc4 | Bc5 | Bc7 | Bc7Srgb => {
                Some(CompressionFormat::Bc)
            }
            EtcRgb8 => Some(CompressionFormat::Etc),
            Etc2Rgb8 | Etc2Rgb8Srgb | Etc2Rgba8 | Etc2Rgba8Srgb => Some(CompressionFormat::Etc2),
            _ => None,
        }
    }

    #[inline(always)]
    pub fn is_compressed(self) -> bool {
        self.compression_format().is_some()
    }
}

/// Resizing filter to use.
#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum)]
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

impl From<ResizeFilter> for resize::ResizeAlg {
    fn from(val: ResizeFilter) -> Self {
        use ResizeFilter::*;
        match val {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::expected;

    #[test]
    fn selectable_formats_are_unique_and_compressed() {
        let formats = PixelFormat::value_variants();
        assert_eq!(formats.len(), 41);
        for (i, format) in formats.iter().enumerate() {
            assert!(!formats[..i].contains(format), "{format:?} listed twice");
            assert!(format.is_compressed(), "{format:?}");
        }
    }

    #[test]
    fn block_and_byte_sizes_match_the_specs() {
        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let (block, bytes) = format.describe();
            assert_eq!(
                block,
                BlockSize::D2(want.block.0 as u8, want.block.1 as u8),
                "{format:?}"
            );
            assert_eq!(bytes, want.bytes, "{format:?}");
        }
    }

    #[test]
    fn color_space_matches_the_srgb_suffix() {
        for &format in PixelFormat::value_variants() {
            let want = expected(format).srgb;
            assert_eq!(format.is_srgb(), want, "{format:?}");
            assert_eq!(format.is_srgb(), format!("{format:?}").ends_with("Srgb"));
            let color_space = if want { ColorSpace::Srgb } else { ColorSpace::Linear };
            assert_eq!(format.color_space(), color_space, "{format:?}");
        }
    }

    #[test]
    fn base_format_is_the_linear_twin() {
        for &format in PixelFormat::value_variants() {
            let base = format.base_format();
            assert!(!base.is_srgb(), "{format:?}");
            assert_eq!(base.base_format(), base, "{format:?}");
            assert_eq!(base.describe(), format.describe(), "{format:?}");
            assert_eq!(base.compression_format(), format.compression_format());
            if !format.is_srgb() {
                assert_eq!(base, format);
            }
        }
    }
}
