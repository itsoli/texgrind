use crate::gl_format::GLPixelFormat;
use crate::image::{Image, ImageKind};

use std::cmp;
use std::error;
use std::fmt;
use std::io;
use std::result::Result;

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

impl Default for KtxOptions {
    fn default() -> Self {
        Self { yflipped: false }
    }
}

fn aligned_offset<const ALIGNMENT: usize>(n: usize) -> usize {
    (n + ALIGNMENT - 1) / ALIGNMENT * ALIGNMENT
}

fn ktx_aligned_offset(n: usize) -> usize {
    aligned_offset::<KTX_ALIGNMENT>(n)
}

fn key_value_byte_length(key: &str, value: &str) -> usize {
    // u32 byte size + key chars + 0 terminator + value chars + 0 terminator
    ktx_aligned_offset(4 + key.len() + value.len() + 2)
}

struct Writer<'a, W: io::Write> {
    w: &'a mut W,
    len: usize,
}

impl<'a, W: io::Write> Writer<'a, W> {
    pub fn new(w: &'a mut W) -> Self {
        Self { w, len: 0 }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub fn write_all(&mut self, array: &[u8]) -> io::Result<()> {
        self.w.write_all(array)?;
        self.len += array.len();
        Ok(())
    }

    #[inline(always)]
    pub fn write_u32(&mut self, val: u32) -> io::Result<()> {
        self.write_all(&val.to_le_bytes())
    }

    #[inline(always)]
    pub fn write_string(&mut self, s: &str) -> io::Result<()> {
        self.write_all(&s.as_bytes())?;
        self.write_all(&[0])
    }

    pub fn align(&mut self) -> io::Result<()> {
        let padded_len = ktx_aligned_offset(self.len());
        while self.len() < padded_len {
            self.write_all(&[0])?
        }
        Ok(())
    }
}

pub fn write<W: io::Write>(image: &Image, options: KtxOptions, w: &mut W) -> Result<(), KtxError> {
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

    let (width, height, depth, array_layers, faces) = match image.kind() {
        ImageKind::D1(w) => (w, 0, 0, 0, 1),
        ImageKind::D2(w, h) => (w, h, 0, 0, 1),
        ImageKind::D2Array(w, h, l) => (w, h, 0, l, 1),
        ImageKind::Cube(w, h) => (w, h, 0, 0, 6),
        ImageKind::CubeArray(w, h, l) => (w, h, 0, l, 6),
        ImageKind::D3(w, h, d) => (w, h, d, 0, 1),
    };
    let is_non_array_cube = match image.kind() {
        ImageKind::Cube(_, _) => true,
        _ => false,
    };

    let key_value_pairs = [[
        "KTXorientation",
        &format!("S=r T={}", if options.yflipped { "u" } else { "d" }),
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
                        len = ktx_aligned_offset(len); // cubePadding
                    }
                }
            }
            len = ktx_aligned_offset(len); // mipPadding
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
        let len = key.len() + value.len() + 1;
        w.write_u32(len as u32)?;
        w.write_string(key)?;
        w.write_string(value)?;
        w.align()?;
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
                    w.align()?; // cubePadding
                }
            }
        }
        w.align()?; // mipPadding
    }

    assert_eq!(w.len(), ktx_len, "KTX data length mismatch");

    Ok(())
}
