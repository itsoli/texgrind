//! Independent per-format reference values for tests.
//!
//! Values are literals from the ASTC/BCn/ETC, OpenGL and Vulkan specs and deliberately do not
//! reference the production tables, so a wrong entry there is caught here.

use crate::image::{Image, ImageKind, MipOption};
use crate::types::PixelFormat;

pub struct Expected {
    pub block: (u32, u32),
    pub bytes: usize,
    pub srgb: bool,
    /// `None` if the format has no GL compressed internal format
    pub gl: Option<u32>,
    pub gl_base: u32,
    /// `None` if the format cannot be stored in KTX2
    pub vk: Option<u32>,
}

impl Expected {
    pub fn level_bytes(&self, width: u32, height: u32) -> usize {
        (width.div_ceil(self.block.0) * height.div_ceil(self.block.1)) as usize * self.bytes
    }
}

const GL_RED: u32 = 0x1903;
const GL_RGB: u32 = 0x1907;
const GL_RGBA: u32 = 0x1908;
const GL_RG: u32 = 0x8227;

fn astc(block: (u32, u32), index: u32, srgb: bool) -> Expected {
    Expected {
        block,
        bytes: 16,
        srgb,
        gl: Some(if srgb { 0x93d0 } else { 0x93b0 } + index),
        gl_base: GL_RGBA,
        vk: Some(157 + 2 * index + srgb as u32),
    }
}

fn bc(bytes: usize, gl: u32, gl_base: u32, vk: u32, srgb: bool) -> Expected {
    Expected {
        block: (4, 4),
        bytes,
        srgb,
        gl: Some(gl),
        gl_base,
        vk: Some(vk),
    }
}

/// Exhaustive on purpose: a new `PixelFormat` variant must be given reference values here.
pub fn expected(format: PixelFormat) -> Expected {
    use PixelFormat::*;
    match format {
        Rgba8Unorm | Rgba8UnormSrgb => Expected {
            block: (1, 1),
            bytes: 4,
            srgb: format == Rgba8UnormSrgb,
            gl: None,
            gl_base: GL_RGBA,
            vk: None,
        },
        Astc4x4 => astc((4, 4), 0, false),
        Astc4x4Srgb => astc((4, 4), 0, true),
        Astc5x4 => astc((5, 4), 1, false),
        Astc5x4Srgb => astc((5, 4), 1, true),
        Astc5x5 => astc((5, 5), 2, false),
        Astc5x5Srgb => astc((5, 5), 2, true),
        Astc6x5 => astc((6, 5), 3, false),
        Astc6x5Srgb => astc((6, 5), 3, true),
        Astc6x6 => astc((6, 6), 4, false),
        Astc6x6Srgb => astc((6, 6), 4, true),
        Astc8x5 => astc((8, 5), 5, false),
        Astc8x5Srgb => astc((8, 5), 5, true),
        Astc8x6 => astc((8, 6), 6, false),
        Astc8x6Srgb => astc((8, 6), 6, true),
        Astc8x8 => astc((8, 8), 7, false),
        Astc8x8Srgb => astc((8, 8), 7, true),
        Astc10x5 => astc((10, 5), 8, false),
        Astc10x5Srgb => astc((10, 5), 8, true),
        Astc10x6 => astc((10, 6), 9, false),
        Astc10x6Srgb => astc((10, 6), 9, true),
        Astc10x8 => astc((10, 8), 10, false),
        Astc10x8Srgb => astc((10, 8), 10, true),
        Astc10x10 => astc((10, 10), 11, false),
        Astc10x10Srgb => astc((10, 10), 11, true),
        Astc12x10 => astc((12, 10), 12, false),
        Astc12x10Srgb => astc((12, 10), 12, true),
        Astc12x12 => astc((12, 12), 13, false),
        Astc12x12Srgb => astc((12, 12), 13, true),
        Bc1 => bc(8, 0x83f0, GL_RGB, 131, false),
        Bc1Srgb => bc(8, 0x8c4c, GL_RGB, 132, true),
        Bc3 => bc(16, 0x83f3, GL_RGBA, 137, false),
        Bc3Srgb => bc(16, 0x8c4f, GL_RGBA, 138, true),
        Bc4 => bc(8, 0x8dbb, GL_RED, 139, false),
        Bc5 => bc(16, 0x8dbd, GL_RG, 141, false),
        Bc7 => bc(16, 0x8e8c, GL_RGBA, 145, false),
        Bc7Srgb => bc(16, 0x8e8d, GL_RGBA, 146, true),
        // ETC1 is stored as ETC2 RGB8 in KTX2 (no VkFormat of its own)
        EtcRgb8 => bc(8, 0x8d64, GL_RGB, 147, false),
        Etc2Rgb8 => bc(8, 0x9274, GL_RGB, 147, false),
        Etc2Rgb8Srgb => bc(8, 0x9275, GL_RGB, 148, true),
        Etc2Rgba8 => bc(16, 0x9278, GL_RGBA, 151, false),
        Etc2Rgba8Srgb => bc(16, 0x9279, GL_RGBA, 152, true),
    }
}

/// The uncompressed input format matching the colour space of `format`.
pub fn input_format(format: PixelFormat) -> PixelFormat {
    if expected(format).srgb {
        PixelFormat::Rgba8UnormSrgb
    } else {
        PixelFormat::Rgba8Unorm
    }
}

/// Deterministic, non-uniform RGBA8 content in every mip level; colour channels stay in 32..=254
/// so no level encodes to all-zero blocks.
pub fn gradient_rgba8(
    width: u32,
    height: u32,
    format: PixelFormat,
    mip: MipOption,
    alpha: bool,
) -> Image {
    let mut image = Image::new(ImageKind::D2(width, height), format, mip).unwrap();
    for mut level in image.iter_mut() {
        let (w, h) = (level.width(), level.height());
        for (i, pixel) in level.as_mut_slice().as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i as u32 % w, i as u32 / w);
            pixel[0] = (32 + x * 191 / (w - 1).max(1)) as u8;
            pixel[1] = (32 + y * 191 / (h - 1).max(1)) as u8;
            pixel[2] = (32 + (x * 37 + y * 91) % 192) as u8;
            pixel[3] = if alpha { (255 - (x + y) * 16 % 200) as u8 } else { 255 };
        }
    }
    image
}

/// Encodes a gradient with a full mip chain the way `main` does.
pub fn encoded_image(format: PixelFormat, width: u32, height: u32) -> Image {
    use crate::codec::create_encoder;

    let input_format = input_format(format);
    let input = gradient_rgba8(width, height, input_format, MipOption::Full, true);
    let mut output = Image::new(
        ImageKind::D2(width, height),
        format,
        MipOption::MaxLevel(input.mip_level_count()),
    )
    .unwrap();
    let mut encoder = create_encoder(format, input_format, 50.0).unwrap();
    for (input, mut output) in input.iter().zip(output.iter_mut()) {
        encoder
            .encode_image(input.dimensions(), input.as_slice(), output.as_mut_slice())
            .unwrap();
    }
    output
}
