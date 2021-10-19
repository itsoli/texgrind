use clap::ArgEnum;

#[derive(ArgEnum, Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum ColorFormat {
    /// 128-bit RGB+A, 4x4 block
    ASTC_4x4,
    /// 128-bit RGB+A, 6x6 block
    ASTC_6x6,
    // 24-bit RGB, 64-bit 4x4 block (2-bit color / 4 opaque colors)
    // BC1,
    // 32-bit RGBA, 128-bit 4x4 block (2-bit color + 3-bit interpolated alpha -> gradient alpha)
    // BC3,
    // ETC1,
    // ETC2,
}

// impl ColorFormat {
//     fn is_astc(&self) -> bool {
//         match self {
//             Self::ASTC_4x4 | Self::ASTC_6x6 => true,
//             _ => false,
//         }
//     }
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
