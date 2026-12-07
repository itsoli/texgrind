use crate::types::PixelFormat;

pub type VkFormat = u32;

const VK_FORMAT_BC1_RGB_UNORM_BLOCK: VkFormat = 131;
const VK_FORMAT_BC1_RGB_SRGB_BLOCK: VkFormat = 132;
const VK_FORMAT_BC3_UNORM_BLOCK: VkFormat = 137;
const VK_FORMAT_BC3_SRGB_BLOCK: VkFormat = 138;
const VK_FORMAT_BC4_UNORM_BLOCK: VkFormat = 139;
const VK_FORMAT_BC5_UNORM_BLOCK: VkFormat = 141;
const VK_FORMAT_BC7_UNORM_BLOCK: VkFormat = 145;
const VK_FORMAT_BC7_SRGB_BLOCK: VkFormat = 146;
const VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK: VkFormat = 147;
const VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK: VkFormat = 148;
const VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK: VkFormat = 151;
const VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK: VkFormat = 152;
const VK_FORMAT_ASTC_4X4_UNORM_BLOCK: VkFormat = 157;

// Khronos Data Format Specification
const KHR_DF_MODEL_BC1A: u8 = 128;
const KHR_DF_MODEL_BC3: u8 = 130;
const KHR_DF_MODEL_BC4: u8 = 131;
const KHR_DF_MODEL_BC5: u8 = 132;
const KHR_DF_MODEL_BC7: u8 = 134;
const KHR_DF_MODEL_ETC2: u8 = 161;
const KHR_DF_MODEL_ASTC: u8 = 162;

const KHR_DF_PRIMARIES_BT709: u8 = 1;
const KHR_DF_TRANSFER_LINEAR: u8 = 1;
const KHR_DF_TRANSFER_SRGB: u8 = 2;

const KHR_DF_SAMPLE_DATATYPE_LINEAR: u8 = 0x10;

// Channel ids; the meaning depends on the colour model.
const CHANNEL_COLOR: u8 = 0; // BC1A/BC3/BC4/BC7/ASTC data and color
const CHANNEL_BC5_GREEN: u8 = 1;
const CHANNEL_ETC2_COLOR: u8 = 2;
const CHANNEL_ALPHA: u8 = 15; // BC3/ETC2 alpha

const DESCRIPTOR_VERSION: u32 = 2;
const DFD_TOTAL_SIZE_LENGTH: usize = 4;
const BLOCK_HEADER_LENGTH: usize = 24;
const SAMPLE_LENGTH: usize = 16;

/// One sample of a compressed block: a bit range holding a channel.
struct Sample {
    bit_offset: u16,
    bit_length: u16,
    channel: u8,
}

const fn sample(bit_offset: u16, bit_length: u16, channel: u8) -> Sample {
    Sample {
        bit_offset,
        bit_length,
        channel,
    }
}

/// Returns `None` for formats that cannot be stored in KTX2 by this tool.
pub fn vk_format(format: PixelFormat) -> Option<VkFormat> {
    use PixelFormat::*;
    let srgb = format.is_srgb();
    let pick = |unorm, srgb_format| if srgb { srgb_format } else { unorm };
    Some(match format.base_format() {
        Bc1 => pick(VK_FORMAT_BC1_RGB_UNORM_BLOCK, VK_FORMAT_BC1_RGB_SRGB_BLOCK),
        Bc3 => pick(VK_FORMAT_BC3_UNORM_BLOCK, VK_FORMAT_BC3_SRGB_BLOCK),
        Bc4 => VK_FORMAT_BC4_UNORM_BLOCK,
        Bc5 => VK_FORMAT_BC5_UNORM_BLOCK,
        Bc7 => pick(VK_FORMAT_BC7_UNORM_BLOCK, VK_FORMAT_BC7_SRGB_BLOCK),
        // ETC1 is a subset of ETC2 and has no VkFormat of its own
        EtcRgb8 | Etc2Rgb8 => pick(
            VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK,
            VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK,
        ),
        Etc2Rgba8 => pick(
            VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK,
            VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK,
        ),
        Astc4x4 | Astc5x4 | Astc5x5 | Astc6x5 | Astc6x6 | Astc8x5 | Astc8x6 | Astc8x8
        | Astc10x5 | Astc10x6 | Astc10x8 | Astc10x10 | Astc12x10 | Astc12x12 => {
            // UNORM and SRGB variants alternate, in block size order
            let index = ASTC_ORDER.iter().position(|&f| f == format.base_format())?;
            VK_FORMAT_ASTC_4X4_UNORM_BLOCK + 2 * index as u32 + srgb as u32
        }
        _ => return None,
    })
}

const ASTC_ORDER: [PixelFormat; 14] = [
    PixelFormat::Astc4x4,
    PixelFormat::Astc5x4,
    PixelFormat::Astc5x5,
    PixelFormat::Astc6x5,
    PixelFormat::Astc6x6,
    PixelFormat::Astc8x5,
    PixelFormat::Astc8x6,
    PixelFormat::Astc8x8,
    PixelFormat::Astc10x5,
    PixelFormat::Astc10x6,
    PixelFormat::Astc10x8,
    PixelFormat::Astc10x10,
    PixelFormat::Astc12x10,
    PixelFormat::Astc12x12,
];

/// Colour model and samples of a block compressed format.
fn layout(format: PixelFormat) -> Option<(u8, Vec<Sample>)> {
    use PixelFormat::*;
    Some(match format.base_format() {
        Bc1 => (KHR_DF_MODEL_BC1A, vec![sample(0, 64, CHANNEL_COLOR)]),
        Bc3 => (
            KHR_DF_MODEL_BC3,
            vec![sample(0, 64, CHANNEL_ALPHA), sample(64, 64, CHANNEL_COLOR)],
        ),
        Bc4 => (KHR_DF_MODEL_BC4, vec![sample(0, 64, CHANNEL_COLOR)]),
        Bc5 => (
            KHR_DF_MODEL_BC5,
            vec![
                sample(0, 64, CHANNEL_COLOR),
                sample(64, 64, CHANNEL_BC5_GREEN),
            ],
        ),
        Bc7 => (KHR_DF_MODEL_BC7, vec![sample(0, 128, CHANNEL_COLOR)]),
        EtcRgb8 | Etc2Rgb8 => (KHR_DF_MODEL_ETC2, vec![sample(0, 64, CHANNEL_ETC2_COLOR)]),
        Etc2Rgba8 => (
            KHR_DF_MODEL_ETC2,
            vec![
                sample(0, 64, CHANNEL_ALPHA),
                sample(64, 64, CHANNEL_ETC2_COLOR),
            ],
        ),
        Astc4x4 | Astc5x4 | Astc5x5 | Astc6x5 | Astc6x6 | Astc8x5 | Astc8x6 | Astc8x8
        | Astc10x5 | Astc10x6 | Astc10x8 | Astc10x10 | Astc12x10 | Astc12x12 => {
            (KHR_DF_MODEL_ASTC, vec![sample(0, 128, CHANNEL_COLOR)])
        }
        _ => return None,
    })
}

/// Builds the data format descriptor (including its leading `dfdTotalSize`).
pub fn dfd(format: PixelFormat) -> Option<Vec<u8>> {
    let (model, samples) = layout(format)?;
    let (block_size, bytes_per_block) = format.describe();
    let (block_x, block_y, block_z) = block_size.to_tuple(1);

    let block_length = BLOCK_HEADER_LENGTH + samples.len() * SAMPLE_LENGTH;
    let total_length = DFD_TOTAL_SIZE_LENGTH + block_length;
    let transfer = if format.is_srgb() {
        KHR_DF_TRANSFER_SRGB
    } else {
        KHR_DF_TRANSFER_LINEAR
    };

    let mut words = vec![
        total_length as u32,
        0, // vendorId = Khronos, descriptorType = basic
        DESCRIPTOR_VERSION | (block_length as u32) << 16,
        u32::from_le_bytes([model, KHR_DF_PRIMARIES_BT709, transfer, 0]), // flags: straight alpha
        u32::from_le_bytes([block_x - 1, block_y - 1, block_z - 1, 0]),
        bytes_per_block as u32, // bytesPlane0
        0,                      // bytesPlane4..7
    ];
    for s in &samples {
        // the alpha channel of sRGB formats stays linear
        let linear = format.is_srgb() && s.channel == CHANNEL_ALPHA;
        let qualifiers = if linear {
            KHR_DF_SAMPLE_DATATYPE_LINEAR
        } else {
            0
        };
        words.push(
            s.bit_offset as u32
                | (s.bit_length as u32 - 1) << 16
                | ((s.channel | qualifiers) as u32) << 24,
        );
        words.push(0); // samplePosition
        words.push(0); // sampleLower
        words.push(u32::MAX); // sampleUpper
    }

    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(bytes.len(), total_length, "DFD length mismatch");
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::expected;
    use clap::ValueEnum;

    fn words(bytes: &[u8]) -> Vec<u32> {
        bytes
            .chunks(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect()
    }

    #[test]
    fn every_selectable_format_has_a_vk_format_and_dfd() {
        for &format in PixelFormat::value_variants() {
            assert!(vk_format(format).is_some(), "{format:?}");
            assert!(dfd(format).is_some(), "{format:?}");
        }
    }

    #[test]
    fn uncompressed_formats_are_unsupported() {
        assert_eq!(vk_format(PixelFormat::Rgba8Unorm), None);
        assert_eq!(dfd(PixelFormat::Rgba8UnormSrgb), None);
    }

    #[test]
    fn vk_formats_match_the_vulkan_registry() {
        use PixelFormat::*;
        let expected = [
            (Bc1, 131),
            (Bc1Srgb, 132),
            (Bc3, 137),
            (Bc3Srgb, 138),
            (Bc4, 139),
            (Bc5, 141),
            (Bc7, 145),
            (Bc7Srgb, 146),
            (EtcRgb8, 147),
            (Etc2Rgb8, 147),
            (Etc2Rgb8Srgb, 148),
            (Etc2Rgba8, 151),
            (Etc2Rgba8Srgb, 152),
            (Astc4x4, 157),
            (Astc4x4Srgb, 158),
            (Astc5x4, 159),
            (Astc5x5Srgb, 162),
            (Astc6x5, 163),
            (Astc6x6, 165),
            (Astc8x5, 167),
            (Astc8x6, 169),
            (Astc8x8, 171),
            (Astc10x5, 173),
            (Astc10x6, 175),
            (Astc10x8, 177),
            (Astc10x10, 179),
            (Astc12x10, 181),
            (Astc12x12, 183),
            (Astc12x12Srgb, 184),
        ];
        for (format, vk) in expected {
            assert_eq!(vk_format(format), Some(vk), "{format:?}");
        }
    }

    #[test]
    fn all_vk_formats_match_the_vulkan_registry() {
        for &format in PixelFormat::value_variants() {
            assert_eq!(vk_format(format), expected(format).vk, "{format:?}");
        }
    }

    #[test]
    fn all_dfds_describe_their_format() {
        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let words = words(&dfd(format).unwrap());
            let transfer = words[3].to_le_bytes()[2];
            let samples = &words[7..];
            let sample_count = if matches!(
                format.base_format(),
                PixelFormat::Bc3 | PixelFormat::Bc5 | PixelFormat::Etc2Rgba8
            ) {
                2
            } else {
                1
            };
            let bits: u32 = samples.chunks(4).map(|s| (s[0] >> 16 & 0xff) + 1).sum();

            assert_eq!(words[0] as usize, words.len() * 4, "{format:?} dfdTotalSize");
            assert_eq!(words[2] >> 16, words[0] - 4, "{format:?} descriptorBlockSize");
            assert_eq!(
                transfer,
                if want.srgb { KHR_DF_TRANSFER_SRGB } else { KHR_DF_TRANSFER_LINEAR },
                "{format:?} transfer function"
            );
            assert_eq!(
                words[4].to_le_bytes(),
                [want.block.0 as u8 - 1, want.block.1 as u8 - 1, 0, 0],
                "{format:?} texelBlockDimension"
            );
            assert_eq!(words[5] as usize, want.bytes, "{format:?} bytesPlane0");
            assert_eq!(samples.len(), sample_count * 4, "{format:?} sample count");
            assert_eq!(bits as usize, want.bytes * 8, "{format:?} sample bits");
        }
    }

    #[test]
    fn bc1_dfd() {
        assert_eq!(
            words(&dfd(PixelFormat::Bc1).unwrap()),
            [
                44,
                0,
                0x0028_0002,
                0x0001_0180,
                0x0000_0303,
                8,
                0,
                0x003f_0000,
                0,
                0,
                u32::MAX,
            ]
        );
    }

    #[test]
    fn bc3_srgb_dfd_keeps_alpha_linear() {
        assert_eq!(
            words(&dfd(PixelFormat::Bc3Srgb).unwrap()),
            [
                60,
                0,
                0x0038_0002,
                0x0002_0182,
                0x0000_0303,
                16,
                0,
                0x1f3f_0000,
                0,
                0,
                u32::MAX,
                0x003f_0040,
                0,
                0,
                u32::MAX,
            ]
        );
    }

    #[test]
    fn bc5_dfd() {
        assert_eq!(
            words(&dfd(PixelFormat::Bc5).unwrap()),
            [
                60,
                0,
                0x0038_0002,
                0x0001_0184,
                0x0000_0303,
                16,
                0,
                0x003f_0000,
                0,
                0,
                u32::MAX,
                0x013f_0040,
                0,
                0,
                u32::MAX,
            ]
        );
    }

    #[test]
    fn astc_6x5_dfd() {
        assert_eq!(
            words(&dfd(PixelFormat::Astc6x5).unwrap()),
            [
                44,
                0,
                0x0028_0002,
                0x0001_01a2,
                0x0000_0405,
                16,
                0,
                0x007f_0000,
                0,
                0,
                u32::MAX,
            ]
        );
    }
}
