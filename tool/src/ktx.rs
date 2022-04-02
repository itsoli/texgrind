use crate::gl_format::GLPixelFormat;
use crate::types::CompressionFormat;

use std::error;
use std::fmt;
use std::io::Write;
use std::mem::transmute;
use std::result;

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
const GL_MAX_TEXTURE_SIZE: usize = 16384;
const GL_MAX_3D_TEXTURE_SIZE: usize = 2048;
const GL_MAX_ARRAY_TEXTURE_LAYERS: usize = 2048;

#[derive(Debug)]
pub enum KtxError {
    InvalidWidth,
    InvalidHeight,
    InvalidDepth,
    InvalidNumberOfMipMapLevels,
    InvalidNumberOfLayers,
    InvalidNumberOfCubeFaces,
    InvalidInputLength,
}

impl error::Error for KtxError {}

impl fmt::Display for KtxError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> result::Result<(), fmt::Error> {
        use self::KtxError::*;
        match self {
            InvalidWidth => write!(fmt, "Invalid width"),
            InvalidHeight => write!(fmt, "Invalid heigh"),
            InvalidDepth => write!(fmt, "Invalid depth"),
            InvalidNumberOfMipMapLevels => write!(fmt, "Invalid number of mipmap levels"),
            InvalidNumberOfLayers => write!(fmt, "Invalid number of layers"),
            InvalidNumberOfCubeFaces => write!(fmt, "Invalid number of cube faces"),
            InvalidInputLength => write!(fmt, "Invalid input length"),
        }
    }
}

pub type Result<T> = result::Result<T, KtxError>;

pub struct DataDescriptor {
    /// The format of the image data.
    pub format: CompressionFormat,
    /// The width of the texture image for level 0, in pixels.
    pub width: usize,
    /// The height of the texture image for level 0, in pixels.
    /// For 1D textures this must be 0.
    pub height: usize,
    /// The depth of the texture image for level 0, in pixels.
    /// For 2D and cube textures this must be 0.
    pub depth: usize,
    /// The number of mipmap levels.
    /// This must equal 1 for non-mipmapped textures. For mipmapped textures, it equals the number
    /// of mipmaps. Mipmaps are stored in order from largest size to smallest size.
    /// The first mipmap level is always level 0.
    pub levels: usize,
    /// Specifies the number of array elements.
    /// If the texture is not an array texture, this must equal 0.
    pub layers: usize,
    /// Specifies the number of cubemap faces.
    /// For cubemaps and cubemap arrays this should be 6. For non cubemaps this should be 1.
    /// Cube map faces are stored in the order: +X, -X, +Y, -Y, +Z, -Z.
    pub faces: usize,
    /// Specifies wheather the image data is y flipped.
    pub yflipped: bool,
}

impl Default for DataDescriptor {
    fn default() -> Self {
        Self {
            format: CompressionFormat::ASTC { x: 4, y: 4 },
            width: 0,
            height: 0,
            depth: 0,
            levels: 1,
            layers: 0,
            faces: 1,
            yflipped: false,
        }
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

struct KtxWriter {
    buffer: Vec<u8>,
}

impl KtxWriter {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(capacity),
        }
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn write_u8_array(&mut self, array: &[u8]) -> &mut Self {
        self.buffer.write(array).ok();
        self
    }

    pub fn write_u32(&mut self, val: u32) -> &mut Self {
        let buf: [u8; 4] = unsafe { transmute(val) };
        self.buffer.write(&buf).ok();
        self
    }

    pub fn write_string(&mut self, s: &str) -> &mut Self {
        self.buffer.write(s.as_bytes()).ok();
        self.buffer.push(0);
        self
    }

    pub fn align(&mut self) -> &mut Self {
        let padded_len = ktx_aligned_offset(self.buffer.len());
        while self.buffer.len() < padded_len {
            self.buffer.push(0);
        }
        self
    }

    pub fn finalize(self) -> Vec<u8> {
        self.buffer
    }
}

pub fn write_ktx(desc: &DataDescriptor, data: &[&[u8]]) -> Result<Vec<u8>> {
    if desc.width == 0 || desc.width > GL_MAX_TEXTURE_SIZE {
        return Err(KtxError::InvalidWidth);
    }
    if desc.height > GL_MAX_TEXTURE_SIZE {
        return Err(KtxError::InvalidHeight);
    }
    if (desc.depth != 0 && desc.height == 0) || desc.depth > GL_MAX_3D_TEXTURE_SIZE {
        return Err(KtxError::InvalidDepth);
    }
    if desc.levels == 0 {
        return Err(KtxError::InvalidNumberOfMipMapLevels);
    }
    if desc.layers > GL_MAX_ARRAY_TEXTURE_LAYERS {
        return Err(KtxError::InvalidNumberOfLayers);
    }
    if desc.faces != 1 && desc.faces != 6 {
        return Err(KtxError::InvalidNumberOfCubeFaces);
    }

    let layers = std::cmp::max(1, desc.layers);
    let expected_input_len = desc.levels * layers * desc.faces;

    if data.len() != expected_input_len {
        return Err(KtxError::InvalidInputLength);
    }

    let key_value_pairs = [[
        "KTXorientation".to_owned(),
        format!("S=r T={}", if desc.yflipped { "u" } else { "d" }),
    ]];

    let key_value_data_len = key_value_pairs.iter().fold(0, |len, [key, value]| {
        len + key_value_byte_length(key, value)
    });
    let image_data_len = data
        .iter()
        .fold(0, |len, d| len + 4 + ktx_aligned_offset(d.len()));
    let ktx_len = KTX_HEADER_LENGTH + key_value_data_len + image_data_len;

    let mut output = KtxWriter::new(ktx_len);

    // identifier
    output.write_u8_array(&KTX_IDENTIFIER);

    // endianess
    output.write_u32(KTX_ENDIANESS);

    let gl = GLPixelFormat::from(desc.format);

    // metadata
    output
        .write_u32(gl.gl_type) // glType
        .write_u32(gl.gl_type_size) // glTypeSize
        .write_u32(gl.gl_format) // glFormat
        .write_u32(gl.gl_internal_format) // glInternalFormat
        .write_u32(gl.gl_base_internal_format) // glBaseInternalFormat
        .write_u32(desc.width as u32) // pixelWidth
        .write_u32(desc.height as u32) // pixelHeight
        .write_u32(desc.depth as u32) // pixelDepth
        .write_u32(desc.layers as u32) // numberOfArrayElements
        .write_u32(desc.faces as u32) // num    berOfFaces
        .write_u32(desc.levels as u32) // numberOfMipmapLevels
        .write_u32(key_value_data_len as u32); // bytesOfKeyValueData

    // key value data
    for [key, value] in &key_value_pairs {
        let len = key.len() + value.len() + 1;
        output
            .write_u32(len as u32)
            .write_string(key)
            .write_string(value)
            .align();
    }

    // mipmap data
    for image in data {
        output
            .write_u32(image.len() as u32)
            .write_u8_array(image)
            .align();
    }

    assert_eq!(output.len(), ktx_len, "KTX data length mismatch");

    Ok(output.finalize())
}

/*
pub struct Encoder {
    format: CompressionFormat,
    width: usize,
    height: usize,
    depth: usize,
    levels: usize,
    layers: usize,
    faces: usize,
    yflipped: bool,
}

impl Encoder {
    pub fn new(format: CompressionFormat) -> Self {
        Self {
            format,
            width: 0,
            height: 0,
            depth: 0,
            levels: 1,
            layers: 0,
            faces: 1,
            yflipped: false,
        }
    }

    /// The width of the texture image for level 0, in pixels.
    pub fn set_width(&mut self, width: usize) -> &mut Self {
        self.width = width;
        return self;
    }

    /// The height of the texture image for level 0, in pixels.
    /// For 1D textures this must be 0.
    pub fn set_height(&mut self, height: usize) -> &mut Self {
        self.height = height;
        return self;
    }

    /// The depth of the texture image for level 0, in pixels.
    /// For 2D and cube textures this must be 0.
    pub fn set_depth(&mut self, depth: usize) -> &mut Self {
        self.depth = depth;
        return self;
    }

    /// The number of mipmap levels.
    /// This must equal 1 for non-mipmapped textures. For mipmapped textures, it equals the number
    /// of mipmaps. Mipmaps are stored in order from largest size to smallest size.
    /// The first mipmap level is always level 0.
    pub fn set_levels(&mut self, levels: usize) -> &mut Self {
        self.levels = levels;
        return self;
    }

    /// Specifies the number of array elements.
    /// If the texture is not an array texture, this must equal 0.
    pub fn set_layers(&mut self, layers: usize) -> &mut Self {
        self.layers = layers;
        return self;
    }

    /// Specifies the number of cubemap faces.
    /// For cubemaps and cubemap arrays this should be 6. For non cubemaps this should be 1.
    /// Cube map faces are stored in the order: +X, -X, +Y, -Y, +Z, -Z.
    pub fn set_faces(&mut self, faces: usize) -> &mut Self {
        self.faces = faces;
        return self;
    }

    /// Specifies wheather the image data is y flipped.
    pub fn set_yflipped(&mut self, yflipped: bool) -> &mut Self {
        self.yflipped = yflipped;
        return self;
    }
}
*/
