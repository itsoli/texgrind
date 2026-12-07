use crate::types::PixelFormat;

pub type GLenum = u32;

pub const GL_INVALID_ENUM: GLenum = 0x0500;

pub const GL_RED: GLenum = 0x1903;
pub const GL_RG: GLenum = 0x8227;
pub const GL_RGB: GLenum = 0x1907;
pub const GL_RGBA: GLenum = 0x1908;
// pub const GL_BGR: GLenum = 0x80E0;
// pub const GL_BGRA: GLenum = 0x80E1;
// pub const GL_LUMINANCE: GLenum = 0x1909;
// pub const GL_LUMINANCE_ALPHA: GLenum = 0x190A;

// pub const GL_UNSIGNED_BYTE: GLenum = 0x1401;
// pub const GL_UNSIGNED_SHORT: GLenum = 0x1403;
// pub const GL_HALF_FLOAT: GLenum = 0x140B;
// pub const GL_FLOAT: GLenum = 0x1406;

#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_4x4: GLenum = 0x93b0;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_5x4: GLenum = 0x93b1;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_5x5: GLenum = 0x93b2;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_6x5: GLenum = 0x93b3;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_6x6: GLenum = 0x93b4;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_8x5: GLenum = 0x93b5;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_8x6: GLenum = 0x93b6;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_8x8: GLenum = 0x93b7;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_10x5: GLenum = 0x93b8;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_10x6: GLenum = 0x93b9;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_10x8: GLenum = 0x93ba;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_10x10: GLenum = 0x93bb;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_12x10: GLenum = 0x93bc;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_12x12: GLenum = 0x93bd;

#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4: GLenum = 0x93d0;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x4: GLenum = 0x93d1;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x5: GLenum = 0x93d2;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x5: GLenum = 0x93d3;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6: GLenum = 0x93d4;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x5: GLenum = 0x93d5;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x6: GLenum = 0x93d6;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8: GLenum = 0x93d7;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x5: GLenum = 0x93d8;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x6: GLenum = 0x93d9;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x8: GLenum = 0x93da;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10: GLenum = 0x93db;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x10: GLenum = 0x93dc;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12: GLenum = 0x93dd;

pub const GL_COMPRESSED_RGB_ETC1: GLenum = 0x8d64;

// pub const GL_COMPRESSED_R11_EAC: GLenum = 0x9270;
// pub const GL_COMPRESSED_SIGNED_R11_EAC: GLenum = 0x9271;
// pub const GL_COMPRESSED_RG11_EAC: GLenum = 0x9272;
// pub const GL_COMPRESSED_SIGNED_RG11_EAC: GLenum = 0x9273;
pub const GL_COMPRESSED_RGB8_ETC2: GLenum = 0x9274;
pub const GL_COMPRESSED_SRGB8_ETC2: GLenum = 0x9275;
// pub const GL_COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2: GLenum = 0x9276;
// pub const GL_COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2: GLenum = 0x9277;
pub const GL_COMPRESSED_RGBA8_ETC2_EAC: GLenum = 0x9278;
pub const GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC: GLenum = 0x9279;

pub const GL_COMPRESSED_RGB_S3TC_DXT1: GLenum = 0x83f0;
// pub const GL_COMPRESSED_RGBA_S3TC_DXT1: GLenum = 0x83f1;
// pub const GL_COMPRESSED_RGBA_S3TC_DXT3: GLenum = 0x83f2;
pub const GL_COMPRESSED_RGBA_S3TC_DXT5: GLenum = 0x83f3;

pub const GL_COMPRESSED_SRGB_S3TC_DXT1: GLenum = 0x8c4c;
// pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT1: GLenum = 0x8c4d;
// pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT3: GLenum = 0x8c4e;
pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5: GLenum = 0x8c4f;

pub const GL_COMPRESSED_RED_RGTC1: GLenum = 0x8dbb;
// pub const GL_COMPRESSED_SIGNED_RED_RGTC1: GLenum = 0x8dbc;
pub const GL_COMPRESSED_RG_RGTC2: GLenum = 0x8dbd;
// pub const GL_COMPRESSED_SIGNED_RG_RGTC2: GLenum = 0x8dbe;

pub const GL_COMPRESSED_RGBA_BPTC_UNORM: GLenum = 0x8e8c;
pub const GL_COMPRESSED_SRGB_ALPHA_BPTC_UNORM: GLenum = 0x8e8d;
// pub const GL_COMPRESSED_RGB_BPTC_SIGNED_FLOAT: GLenum = 0x8e8e;
// pub const GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT: GLenum = 0x8e8f;

fn to_gl_internal_format(format: PixelFormat) -> GLenum {
    use PixelFormat::*;
    match format {
        Astc4x4 => GL_COMPRESSED_RGBA_ASTC_4x4,
        Astc5x4 => GL_COMPRESSED_RGBA_ASTC_5x4,
        Astc5x5 => GL_COMPRESSED_RGBA_ASTC_5x5,
        Astc6x5 => GL_COMPRESSED_RGBA_ASTC_6x5,
        Astc6x6 => GL_COMPRESSED_RGBA_ASTC_6x6,
        Astc8x5 => GL_COMPRESSED_RGBA_ASTC_8x5,
        Astc8x6 => GL_COMPRESSED_RGBA_ASTC_8x6,
        Astc8x8 => GL_COMPRESSED_RGBA_ASTC_8x8,
        Astc10x5 => GL_COMPRESSED_RGBA_ASTC_10x5,
        Astc10x6 => GL_COMPRESSED_RGBA_ASTC_10x6,
        Astc10x8 => GL_COMPRESSED_RGBA_ASTC_10x8,
        Astc10x10 => GL_COMPRESSED_RGBA_ASTC_10x10,
        Astc12x10 => GL_COMPRESSED_RGBA_ASTC_12x10,
        Astc12x12 => GL_COMPRESSED_RGBA_ASTC_12x12,
        Astc4x4Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4,
        Astc5x4Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x4,
        Astc5x5Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x5,
        Astc6x5Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x5,
        Astc6x6Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6,
        Astc8x5Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x5,
        Astc8x6Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x6,
        Astc8x8Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8,
        Astc10x5Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x5,
        Astc10x6Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x6,
        Astc10x8Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x8,
        Astc10x10Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10,
        Astc12x10Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x10,
        Astc12x12Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12,
        Bc1 => GL_COMPRESSED_RGB_S3TC_DXT1,
        Bc1Srgb => GL_COMPRESSED_SRGB_S3TC_DXT1,
        Bc3 => GL_COMPRESSED_RGBA_S3TC_DXT5,
        Bc3Srgb => GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5,
        Bc4 => GL_COMPRESSED_RED_RGTC1,
        Bc5 => GL_COMPRESSED_RG_RGTC2,
        Bc7 => GL_COMPRESSED_RGBA_BPTC_UNORM,
        Bc7Srgb => GL_COMPRESSED_SRGB_ALPHA_BPTC_UNORM,
        EtcRgb8 => GL_COMPRESSED_RGB_ETC1,
        Etc2Rgb8 => GL_COMPRESSED_RGB8_ETC2,
        Etc2Rgb8Srgb => GL_COMPRESSED_SRGB8_ETC2,
        Etc2Rgba8 => GL_COMPRESSED_RGBA8_ETC2_EAC,
        Etc2Rgba8Srgb => GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC,
        _ => GL_INVALID_ENUM,
    }
}

fn to_gl_base_internal_format(format: PixelFormat) -> GLenum {
    use PixelFormat::*;
    match format {
        Bc4 => GL_RED,
        Bc5 => GL_RG,
        Bc1 | Bc1Srgb | EtcRgb8 | Etc2Rgb8 | Etc2Rgb8Srgb => GL_RGB,
        _ => GL_RGBA,
    }
}

pub struct GLPixelFormat {
    /// `type` parameter passed to `glTex{,Sub}Image*D` (must be 0 for compressed textures)
    pub gl_type: GLenum,
    /// data type size (must be 1 for compressed textures)
    pub gl_type_size: GLenum,
    /// `format` parameter passed to `glTex{,Sub}Image*D` (must be 0 for compressed textures)
    pub gl_format: GLenum,
    /// `internalformat` parameter passed to `glTexStorage*D`, `glTexImage*D` or `glcompressedTexImage*D`
    pub gl_internal_format: GLenum,
    /// base internal format of the texture (`GL_RGB`, `GL_RGBA`, `GL_ALPHA`, etc) */
    pub gl_base_internal_format: GLenum,
}

impl From<PixelFormat> for GLPixelFormat {
    fn from(format: PixelFormat) -> Self {
        Self {
            gl_type: 0,
            gl_type_size: 1,
            gl_format: 0,
            gl_internal_format: to_gl_internal_format(format),
            gl_base_internal_format: to_gl_base_internal_format(format),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::expected;
    use clap::ValueEnum;

    #[test]
    fn gl_formats_match_the_registry() {
        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let gl = GLPixelFormat::from(format);
            assert_eq!(Some(gl.gl_internal_format), want.gl, "{format:?} internal format");
            assert_eq!(gl.gl_base_internal_format, want.gl_base, "{format:?} base format");
            assert_ne!(gl.gl_internal_format, GL_INVALID_ENUM, "{format:?}");
        }
    }

    #[test]
    fn compressed_formats_use_zero_type_and_format() {
        for &format in PixelFormat::value_variants() {
            let gl = GLPixelFormat::from(format);
            assert_eq!(gl.gl_type, 0, "{format:?}");
            assert_eq!(gl.gl_format, 0, "{format:?}");
            assert_eq!(gl.gl_type_size, 1, "{format:?}");
        }
    }

    #[test]
    fn srgb_flavour_differs_from_its_linear_twin() {
        for &format in PixelFormat::value_variants() {
            if format.is_srgb() {
                assert_ne!(
                    GLPixelFormat::from(format).gl_internal_format,
                    GLPixelFormat::from(format.base_format()).gl_internal_format,
                    "{format:?}"
                );
            }
        }
    }

    #[test]
    fn internal_formats_are_unique_per_flavour() {
        let formats = PixelFormat::value_variants();
        for (i, a) in formats.iter().enumerate() {
            for b in &formats[i + 1..] {
                assert_ne!(
                    GLPixelFormat::from(*a).gl_internal_format,
                    GLPixelFormat::from(*b).gl_internal_format,
                    "{a:?} and {b:?}"
                );
            }
        }
    }
}
