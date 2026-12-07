use crate::gl_format::GLPixelFormat;
use crate::image::{Image, ImageKind};
use crate::io::Writer;
use crate::types::PixelFormat;
use crate::util::align_to;

use std::result::Result;
use std::{cmp, error, fmt, io};

/// identifier + header elements (not including key value meta-data pairs)
const KTX_HEADER_LENGTH: usize = 12 + 13 * 4;

/// ktx identifier / file magic
const KTX_IDENTIFIER: [u8; 12] = [
    0xab, 0x4b, 0x54, 0x58, 0x20, 0x31, 0x31, 0xbb, 0x0d, 0x0a, 0x1a, 0x0a,
];

/// indicates the endianess of the stored data
const KTX_ENDIANESS: u32 = 0x04030201;

// ktx data alignment
const KTX_ALIGNMENT: usize = 4;

// OpenGL 4.5 guaranteed minimum limits
const GL_MAX_TEXTURE_SIZE: u32 = 16384;
const GL_MAX_3D_TEXTURE_SIZE: u32 = 2048;
const GL_MAX_ARRAY_TEXTURE_LAYERS: u32 = 2048;

#[derive(Debug)]
pub enum KtxError {
    InvalidWidth,
    InvalidHeight,
    InvalidDepth,
    InvalidNumberOfMipMapLevels,
    InvalidNumberOfLayers,
    UnsupportedFormat(PixelFormat),
    IoError(io::Error),
}

impl error::Error for KtxError {}

impl fmt::Display for KtxError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> Result<(), fmt::Error> {
        use self::KtxError::*;
        match self {
            InvalidWidth => write!(fmt, "Invalid width"),
            InvalidHeight => write!(fmt, "Invalid height"),
            InvalidDepth => write!(fmt, "Invalid depth"),
            InvalidNumberOfMipMapLevels => write!(fmt, "Invalid number of mipmap levels"),
            InvalidNumberOfLayers => write!(fmt, "Invalid number of layers"),
            UnsupportedFormat(format) => write!(fmt, "Format {:?} is not supported", format),
            IoError(err) => write!(fmt, "{}", err),
        }
    }
}

impl From<io::Error> for KtxError {
    fn from(err: io::Error) -> Self {
        Self::IoError(err)
    }
}

pub struct KtxOptions {
    /// Specifies wheather the image data is y flipped.
    pub yflipped: bool,
}

#[allow(clippy::derivable_impls)]
impl Default for KtxOptions {
    fn default() -> Self {
        Self { yflipped: false }
    }
}

fn key_value_byte_length(key: &str, value: &str) -> usize {
    // u32 byte size + key chars + 0 terminator + value chars + 0 terminator
    align_to::<KTX_ALIGNMENT>(4 + key.len() + value.len() + 2)
}

/// Checks that the image can be stored in a KTX file.
pub fn validate(image: &Image) -> Result<(), KtxError> {
    if image.width() == 0 || image.width() > GL_MAX_TEXTURE_SIZE {
        return Err(KtxError::InvalidWidth);
    }
    if image.height() == 0 || image.height() > GL_MAX_TEXTURE_SIZE {
        return Err(KtxError::InvalidHeight);
    }
    if image.depth() == 0 || image.depth() > GL_MAX_3D_TEXTURE_SIZE {
        return Err(KtxError::InvalidDepth);
    }
    if image.mip_level_count() == 0 {
        return Err(KtxError::InvalidNumberOfMipMapLevels);
    }
    if image.array_layer_count() == 0 || image.array_layer_count() > GL_MAX_ARRAY_TEXTURE_LAYERS {
        return Err(KtxError::InvalidNumberOfLayers);
    }
    Ok(())
}

/// Header fields shared by KTX 1 and 2: width, height, depth, array layers, faces.
/// Unused dimensions are 0 (faces is 1 or 6).
pub fn header_dimensions(kind: ImageKind) -> (u32, u32, u32, u32, u32) {
    match kind {
        ImageKind::D1(w) => (w, 0, 0, 0, 1),
        ImageKind::D2(w, h) => (w, h, 0, 0, 1),
        ImageKind::D2Array(w, h, l) => (w, h, 0, l, 1),
        ImageKind::Cube(w, h) => (w, h, 0, 0, 6),
        ImageKind::CubeArray(w, h, l) => (w, h, 0, l, 6),
        ImageKind::D3(w, h, d) => (w, h, d, 0, 1),
    }
}

pub fn write<W: io::Write>(image: &Image, options: KtxOptions, w: &mut W) -> Result<(), KtxError> {
    validate(image)?;

    let (width, height, depth, array_layers, faces) = header_dimensions(image.kind());
    let is_non_array_cube = matches!(image.kind(), ImageKind::Cube(_, _));

    let key_value_pairs = [[
        "KTXorientation",
        &format!("S=r,T={}", if options.yflipped { "u" } else { "d" }),
    ]];

    let key_value_data_len = key_value_pairs.iter().fold(0, |len, [key, value]| {
        len + key_value_byte_length(key, value)
    });
    let image_data_len = {
        let array_layers = cmp::max(1, array_layers);
        let mut len = 0;
        for mipmap_level in 0..image.mip_level_count() {
            len += 4; // imageSize
            for array_layer in 0..array_layers {
                for face in 0..faces {
                    let view = image.view_at(mipmap_level, (array_layer * faces) + face);
                    len += view.byte_len();
                    if is_non_array_cube {
                        len = align_to::<KTX_ALIGNMENT>(len); // cubePadding
                    }
                }
            }
            len = align_to::<KTX_ALIGNMENT>(len); // mipPadding
        }
        len
    };
    let ktx_len = KTX_HEADER_LENGTH + key_value_data_len + image_data_len;

    let mut w = Writer::new(w);

    // identifier
    w.write_all(&KTX_IDENTIFIER)?;

    // endianess
    w.write_u32(KTX_ENDIANESS)?;

    let gl = GLPixelFormat::from(image.format());

    // metadata
    w.write_u32(gl.gl_type)?; // glType
    w.write_u32(gl.gl_type_size)?; // glTypeSize
    w.write_u32(gl.gl_format)?; // glFormat
    w.write_u32(gl.gl_internal_format)?; // glInternalFormat
    w.write_u32(gl.gl_base_internal_format)?; // glBaseInternalFormat
    w.write_u32(width)?; // pixelWidth
    w.write_u32(height)?; // pixelHeight
    w.write_u32(depth)?; // pixelDepth
    w.write_u32(array_layers)?; // numberOfArrayElements
    w.write_u32(faces)?; // numberOfFaces
    w.write_u32(image.mip_level_count())?; // numberOfMipmapLevels
    w.write_u32(key_value_data_len as u32)?; // bytesOfKeyValueData

    // key value data
    for [key, value] in &key_value_pairs {
        let len = key.len() + 1 + value.len() + 1; // both strings are NUL terminated
        w.write_u32(len as u32)?;
        w.write_cstring(key)?;
        w.write_cstring(value)?;
        w.align::<KTX_ALIGNMENT>()?;
    }

    // mipmap data
    let array_layers = cmp::max(1, array_layers);
    for mipmap_level in 0..image.mip_level_count() {
        let mut image_size = image.view_at(mipmap_level, 0).byte_len() as u32;
        if !is_non_array_cube {
            image_size *= array_layers * faces;
        }
        w.write_u32(image_size)?; // imageSize
        for array_layer in 0..array_layers {
            for face in 0..faces {
                let view = image.view_at(mipmap_level, (array_layer * faces) + face);
                w.write_all(view.as_slice())?;
                if is_non_array_cube {
                    w.align::<KTX_ALIGNMENT>()?; // cubePadding
                }
            }
        }
        w.align::<KTX_ALIGNMENT>()?; // mipPadding
    }

    assert_eq!(w.len(), ktx_len, "KTX data length mismatch");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::MipOption;
    use crate::types::PixelFormat;

    fn u32_at(data: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
    }

    fn written(yflipped: bool) -> Vec<u8> {
        let image =
            Image::new(ImageKind::D2(4, 4), PixelFormat::Bc1, MipOption::None).unwrap();
        let mut data = Vec::new();
        write(&image, KtxOptions { yflipped }, &mut data).unwrap();
        data
    }

    #[test]
    fn validate_rejects_oversized_images() {
        let wide = Image::new(ImageKind::D2(16385, 1), PixelFormat::Bc1, MipOption::None).unwrap();
        assert!(matches!(validate(&wide), Err(KtxError::InvalidWidth)));
        let tall = Image::new(ImageKind::D2(1, 16385), PixelFormat::Bc1, MipOption::None).unwrap();
        assert!(matches!(validate(&tall), Err(KtxError::InvalidHeight)));
        let ok = Image::new(ImageKind::D2(16384, 1), PixelFormat::Bc1, MipOption::None).unwrap();
        assert!(validate(&ok).is_ok());
    }

    #[test]
    fn every_format_is_written_with_its_gl_header_and_level_sizes() {
        use crate::test_support::{encoded_image, expected};
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let image = encoded_image(format, 5, 7);
            let mut data = Vec::new();
            write(&image, KtxOptions::default(), &mut data).unwrap();

            assert_eq!(u32_at(&data, 16), 0, "{format:?} glType");
            assert_eq!(u32_at(&data, 20), 1, "{format:?} glTypeSize");
            assert_eq!(u32_at(&data, 24), 0, "{format:?} glFormat");
            assert_eq!(Some(u32_at(&data, 28)), want.gl, "{format:?} glInternalFormat");
            assert_eq!(u32_at(&data, 32), want.gl_base, "{format:?} glBaseInternalFormat");
            assert_eq!(u32_at(&data, 36), 5, "{format:?} pixelWidth");
            assert_eq!(u32_at(&data, 40), 7, "{format:?} pixelHeight");
            assert_eq!(u32_at(&data, 56), 3, "{format:?} numberOfMipmapLevels");

            let mut offset = KTX_HEADER_LENGTH + u32_at(&data, 60) as usize;
            for (w, h) in [(5, 7), (2, 3), (1, 1)] {
                let size = u32_at(&data, offset) as usize;
                assert_eq!(size, want.level_bytes(w, h), "{format:?} level {w}x{h}");
                offset += 4 + align_to::<KTX_ALIGNMENT>(size);
            }
            assert_eq!(offset, data.len(), "{format:?} file length");
        }
    }

    #[test]
    fn orientation_metadata_is_spec_conformant() {
        for (yflipped, orientation) in [(false, "S=r,T=d"), (true, "S=r,T=u")] {
            let data = written(yflipped);
            let kv_bytes = u32_at(&data, 60) as usize;
            let size = u32_at(&data, KTX_HEADER_LENGTH) as usize;
            let pair = &data[KTX_HEADER_LENGTH + 4..KTX_HEADER_LENGTH + 4 + size];
            let expected = format!("KTXorientation\0{orientation}\0");
            assert_eq!(pair, expected.as_bytes());
            assert_eq!(kv_bytes, align_to::<KTX_ALIGNMENT>(4 + size));
        }
    }
}
