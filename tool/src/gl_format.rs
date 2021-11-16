use crate::types::CompressionFormat;

pub type GLenum = u32;

pub const GL_INVALID_ENUM: GLenum = 0x0500;

// pub const GL_RED: GLenum = 0x1903;
// pub const GL_RG: GLenum = 0x8227;
// pub const GL_RGB: GLenum = 0x1907;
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
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_5x4: GLenum = 0x93b1;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_5x5: GLenum = 0x93b2;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_6x5: GLenum = 0x93b3;
#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_RGBA_ASTC_6x6: GLenum = 0x93b4;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_8x5: GLenum = 0x93b5;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_8x6: GLenum = 0x93b6;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_8x8: GLenum = 0x93b7;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_10x5: GLenum = 0x93b8;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_10x6: GLenum = 0x93b9;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_10x8: GLenum = 0x93ba;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_10x10: GLenum = 0x93bb;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_12x10: GLenum = 0x93bc;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_RGBA_ASTC_12x12: GLenum = 0x93bd;

#[allow(non_upper_case_globals)]
pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4: GLenum = 0x93d0;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x4: GLenum = 0x93d1;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x5: GLenum = 0x93d2;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x5: GLenum = 0x93d3;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6: GLenum = 0x93d4;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x5: GLenum = 0x93d5;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x6: GLenum = 0x93d6;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8: GLenum = 0x93d7;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x5: GLenum = 0x93d8;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x6: GLenum = 0x93d9;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x8: GLenum = 0x93da;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10: GLenum = 0x93db;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x10: GLenum = 0x93dc;
// #[allow(non_upper_case_globals)]
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12: GLenum = 0x93dd;

// pub const GL_COMPRESSED_RGB_ETC1: GLenum = 0x8d64;

// pub const GL_COMPRESSED_R11_EAC: GLenum = 0x9270;
// pub const GL_COMPRESSED_SIGNED_R11_EAC: GLenum = 0x9271;
// pub const GL_COMPRESSED_RG11_EAC: GLenum = 0x9272;
// pub const GL_COMPRESSED_SIGNED_RG11_EAC: GLenum = 0x9273;
// pub const GL_COMPRESSED_RGB8_ETC2: GLenum = 0x9274;
// pub const GL_COMPRESSED_SRGB8_ETC2: GLenum = 0x9275;
// pub const GL_COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2: GLenum = 0x9276;
// pub const GL_COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2: GLenum = 0x9277;
// pub const GL_COMPRESSED_RGBA8_ETC2_EAC: GLenum = 0x9278;
// pub const GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC: GLenum = 0x9279;

// pub const GL_COMPRESSED_RGB_S3TC_DXT1: GLenum = 0x83f0;
// pub const GL_COMPRESSED_RGBA_S3TC_DXT1: GLenum = 0x83f1;
// pub const GL_COMPRESSED_RGBA_S3TC_DXT3: GLenum = 0x83f2;
// pub const GL_COMPRESSED_RGBA_S3TC_DXT5: GLenum = 0x83f3;

// pub const GL_COMPRESSED_SRGB_S3TC_DXT1: GLenum = 0x8c4c;
// pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT1: GLenum = 0x8c4d;
// pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT3: GLenum = 0x8c4e;
// pub const GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5: GLenum = 0x8c4f;

fn to_gl_internal_format(format: CompressionFormat) -> GLenum {
    use CompressionFormat::*;
    match format {
        ASTC(4, 4) => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4,
        // ASTC(4, 4) => GL_COMPRESSED_RGBA_ASTC_4x4,
        ASTC(6, 6) => GL_COMPRESSED_RGBA_ASTC_6x6,
        // ASTC_4x4 => GL_COMPRESSED_RGBA_ASTC_4x4,
        // ASTC_5x4 => GL_COMPRESSED_RGBA_ASTC_5x4,
        // ASTC_5x5 => GL_COMPRESSED_RGBA_ASTC_5x5,
        // ASTC_6x5 => GL_COMPRESSED_RGBA_ASTC_6x5,
        // ASTC_6x6 => GL_COMPRESSED_RGBA_ASTC_6x6,
        // ASTC_8x5 => GL_COMPRESSED_RGBA_ASTC_8x5,
        // ASTC_8x6 => GL_COMPRESSED_RGBA_ASTC_8x6,
        // ASTC_8x8 => GL_COMPRESSED_RGBA_ASTC_8x8,
        // ASTC_10x5 => GL_COMPRESSED_RGBA_ASTC_10x5,
        // ASTC_10x6 => GL_COMPRESSED_RGBA_ASTC_10x6,
        // ASTC_10x8 => GL_COMPRESSED_RGBA_ASTC_10x8,
        // ASTC_10x10 => GL_COMPRESSED_RGBA_ASTC_10x10,
        // ASTC_12x10 => GL_COMPRESSED_RGBA_ASTC_12x10,
        // ASTC_12x12 => GL_COMPRESSED_RGBA_ASTC_12x12,
        // ASTC_4x4_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4,
        // ASTC_5x4_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x4,
        // ASTC_5x5_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x5,
        // ASTC_6x5_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x5,
        // ASTC_6x6_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6,
        // ASTC_8x5_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x5,
        // ASTC_8x6_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x6,
        // ASTC_8x8_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8,
        // ASTC_10x5_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x5,
        // ASTC_10x6_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x6,
        // ASTC_10x8_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x8,
        // ASTC_10x10_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10,
        // ASTC_12x10_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x10,
        // ASTC_12x12_SRGB => GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12,
        // ETC_R8G8B8 => GL_COMPRESSED_RGB_ETC1,
        // ETC2_R8G8B8 => GL_COMPRESSED_RGB8_ETC2,
        // ETC2_R8G8B8A8 => GL_COMPRESSED_RGBA8_ETC2_EAC,
        // BC1 => GL_COMPRESSED_RGB_S3TC_DXT1,
        // BC1_ALPHA => GL_COMPRESSED_RGBA_S3TC_DXT1,
        // BC2 => GL_COMPRESSED_RGBA_S3TC_DXT3,
        // BC3 => GL_COMPRESSED_RGBA_S3TC_DXT5,
        _ => GL_INVALID_ENUM,
    }
}

fn to_gl_base_internal_format(format: CompressionFormat) -> GLenum {
    // use CompressionFormat::*;
    match format {
        // ETC_R8G8B8 | ETC2_R8G8B8 | BC1 => GL_RGB,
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

impl From<CompressionFormat> for GLPixelFormat {
    fn from(format: CompressionFormat) -> Self {
        Self {
            gl_type: 0,
            gl_type_size: 1,
            gl_format: 0,
            gl_internal_format: to_gl_internal_format(format),
            gl_base_internal_format: to_gl_base_internal_format(format),
        }
    }
}
