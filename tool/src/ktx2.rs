use crate::image::Image;
use crate::io::Writer;
use crate::ktx::{header_dimensions, validate, KtxError, KtxOptions};
use crate::util::align_to;
use crate::vk_format::{dfd, vk_format};

use std::cmp;
use std::io;

/// «KTX 20»\r\n\x1A\n
const KTX2_IDENTIFIER: [u8; 12] = [
    0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb, 0x0d, 0x0a, 0x1a, 0x0a,
];

/// identifier, 9 header words, 4 index words, 2 index u64 (sgd)
const HEADER_LENGTH: usize = 12 + 9 * 4 + 4 * 4 + 2 * 8;

/// byteOffset, byteLength and uncompressedByteLength
const LEVEL_INDEX_ENTRY_LENGTH: usize = 3 * 8;

const KVD_ALIGNMENT: usize = 4;

/// Key/value data; entries must be sorted by key.
fn key_value_data(options: &KtxOptions) -> Vec<u8> {
    let entries = [
        ("KTXorientation", if options.yflipped { "ru" } else { "rd" }),
        ("KTXwriter", concat!("texgrind ", env!("CARGO_PKG_VERSION"))),
    ];

    let mut data = Vec::new();
    for (key, value) in entries {
        let len = key.len() + 1 + value.len() + 1; // both strings are NUL terminated
        data.extend_from_slice(&(len as u32).to_le_bytes());
        data.extend_from_slice(key.as_bytes());
        data.push(0);
        data.extend_from_slice(value.as_bytes());
        data.push(0);
        data.resize(align_to::<KVD_ALIGNMENT>(data.len()), 0); // valuePadding
    }
    data
}

pub fn write<W: io::Write>(image: &Image, options: KtxOptions, w: &mut W) -> Result<(), KtxError> {
    validate(image)?;

    let format = image.format();
    let vk_format = vk_format(format).ok_or(KtxError::UnsupportedFormat(format))?;
    let dfd = dfd(format).ok_or(KtxError::UnsupportedFormat(format))?;
    let kvd = key_value_data(&options);

    let (width, height, depth, array_layers, faces) = header_dimensions(image.kind());
    let elements_per_level = cmp::max(1, array_layers) * faces;
    let level_count = image.mip_level_count();

    let level_lengths: Vec<usize> = (0..level_count)
        .map(|level| {
            (0..elements_per_level)
                .map(|element| image.view_at(level, element).byte_len())
                .sum()
        })
        .collect();

    let level_alignment = lcm(format.byte_size(), 4);
    let dfd_offset = HEADER_LENGTH + level_count as usize * LEVEL_INDEX_ENTRY_LENGTH;
    let kvd_offset = dfd_offset + dfd.len();
    // smallest level first
    let mut level_offsets = vec![0; level_count as usize];
    let mut end = kvd_offset + kvd.len();
    for level in (0..level_count as usize).rev() {
        level_offsets[level] = end.next_multiple_of(level_alignment);
        end = level_offsets[level] + level_lengths[level];
    }

    let mut w = Writer::new(w);

    w.write_all(&KTX2_IDENTIFIER)?;
    w.write_u32(vk_format)?; // vkFormat
    w.write_u32(1)?; // typeSize (1 for block compressed formats)
    w.write_u32(width)?; // pixelWidth
    w.write_u32(height)?; // pixelHeight
    w.write_u32(depth)?; // pixelDepth
    w.write_u32(array_layers)?; // layerCount
    w.write_u32(faces)?; // faceCount
    w.write_u32(level_count)?; // levelCount
    w.write_u32(0)?; // supercompressionScheme

    w.write_u32(dfd_offset as u32)?; // dfdByteOffset
    w.write_u32(dfd.len() as u32)?; // dfdByteLength
    w.write_u32(kvd_offset as u32)?; // kvdByteOffset
    w.write_u32(kvd.len() as u32)?; // kvdByteLength
    w.write_u64(0)?; // sgdByteOffset
    w.write_u64(0)?; // sgdByteLength

    for level in 0..level_count as usize {
        w.write_u64(level_offsets[level] as u64)?; // byteOffset
        w.write_u64(level_lengths[level] as u64)?; // byteLength
        w.write_u64(level_lengths[level] as u64)?; // uncompressedByteLength
    }

    w.write_all(&dfd)?;
    w.write_all(&kvd)?;

    for level in (0..level_count).rev() {
        w.align_to(level_alignment)?;
        for element in 0..elements_per_level {
            w.write_all(image.view_at(level, element).as_slice())?;
        }
    }

    assert_eq!(w.len(), end, "KTX2 data length mismatch");

    Ok(())
}

const fn lcm(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::{ImageKind, MipOption};
    use crate::types::PixelFormat;

    fn u32_at(data: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
    }

    fn u64_at(data: &[u8], offset: usize) -> u64 {
        u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap())
    }

    fn written(kind: ImageKind, format: PixelFormat, mip: MipOption, yflipped: bool) -> Vec<u8> {
        let image = Image::new(kind, format, mip).unwrap();
        let mut data = Vec::new();
        write(&image, KtxOptions { yflipped }, &mut data).unwrap();
        data
    }

    struct Level {
        offset: usize,
        length: usize,
        uncompressed_length: usize,
    }

    fn levels(data: &[u8]) -> Vec<Level> {
        (0..u32_at(data, 40) as usize)
            .map(|i| {
                let at = HEADER_LENGTH + i * LEVEL_INDEX_ENTRY_LENGTH;
                Level {
                    offset: u64_at(data, at) as usize,
                    length: u64_at(data, at + 8) as usize,
                    uncompressed_length: u64_at(data, at + 16) as usize,
                }
            })
            .collect()
    }

    #[test]
    fn every_format_is_written_with_its_vk_format_descriptor_and_level_sizes() {
        use crate::test_support::{encoded_image, expected};
        use clap::ValueEnum;

        for &format in PixelFormat::value_variants() {
            let want = expected(format);
            let image = encoded_image(format, 5, 7);
            let mut data = Vec::new();
            write(&image, KtxOptions::default(), &mut data).unwrap();

            assert_eq!(Some(u32_at(&data, 12)), want.vk, "{format:?} vkFormat");
            assert_eq!(u32_at(&data, 20), 5, "{format:?} pixelWidth");
            assert_eq!(u32_at(&data, 24), 7, "{format:?} pixelHeight");
            let dfd_offset = u32_at(&data, 48) as usize;
            let dfd_length = u32_at(&data, 52) as usize;
            assert_eq!(
                data[dfd_offset..dfd_offset + dfd_length],
                dfd(format).unwrap(),
                "{format:?} data format descriptor"
            );

            let levels = levels(&data);
            assert_eq!(levels.len(), 3, "{format:?} levelCount");
            for (level, (w, h)) in levels.iter().zip([(5, 7), (2, 3), (1, 1)]) {
                assert_eq!(level.length, want.level_bytes(w, h), "{format:?} level {w}x{h}");
                assert_eq!(level.uncompressed_length, level.length, "{format:?}");
                assert_eq!(level.offset % lcm(want.bytes, 4), 0, "{format:?} level alignment");
            }
            assert_eq!(
                levels[0].offset + levels[0].length,
                data.len(),
                "{format:?} file length"
            );
        }
    }

    #[test]
    fn lcm_of_block_size_and_four() {
        assert_eq!(lcm(8, 4), 8);
        assert_eq!(lcm(16, 4), 16);
        assert_eq!(lcm(6, 4), 12);
    }

    #[test]
    fn header_of_a_plain_2d_texture() {
        let data = written(
            ImageKind::D2(8, 4),
            PixelFormat::Bc7Srgb,
            MipOption::None,
            false,
        );
        assert_eq!(data[..12], KTX2_IDENTIFIER);
        assert_eq!(u32_at(&data, 12), 146); // vkFormat
        assert_eq!(u32_at(&data, 16), 1); // typeSize
        assert_eq!(u32_at(&data, 20), 8); // pixelWidth
        assert_eq!(u32_at(&data, 24), 4); // pixelHeight
        assert_eq!(u32_at(&data, 28), 0); // pixelDepth
        assert_eq!(u32_at(&data, 32), 0); // layerCount
        assert_eq!(u32_at(&data, 36), 1); // faceCount
        assert_eq!(u32_at(&data, 40), 1); // levelCount
        assert_eq!(u32_at(&data, 44), 0); // supercompressionScheme
        assert_eq!(u64_at(&data, 64), 0); // sgdByteOffset
        assert_eq!(u64_at(&data, 72), 0); // sgdByteLength
    }

    #[test]
    fn index_points_at_descriptor_and_key_value_data() {
        let data = written(
            ImageKind::D2(4, 4),
            PixelFormat::Bc1,
            MipOption::None,
            false,
        );
        let dfd_offset = u32_at(&data, 48) as usize;
        let dfd_length = u32_at(&data, 52) as usize;
        let kvd_offset = u32_at(&data, 56) as usize;
        let kvd_length = u32_at(&data, 60) as usize;
        assert_eq!(dfd_offset, HEADER_LENGTH + LEVEL_INDEX_ENTRY_LENGTH);
        assert_eq!(
            data[dfd_offset..dfd_offset + dfd_length],
            dfd(PixelFormat::Bc1).unwrap()
        );
        assert_eq!(kvd_offset, dfd_offset + dfd_length);
        assert_eq!(kvd_offset % 4, 0);
        assert_eq!(kvd_length % 4, 0);
        let level_alignment = 8; // BC1 block size
        assert_eq!(
            levels(&data)[0].offset,
            (kvd_offset + kvd_length).next_multiple_of(level_alignment)
        );
    }

    #[test]
    fn key_value_data_is_sorted_and_spec_conformant() {
        for (yflipped, orientation) in [(false, "rd"), (true, "ru")] {
            let kvd = key_value_data(&KtxOptions { yflipped });
            let mut entries = Vec::new();
            let mut at = 0;
            while at < kvd.len() {
                let size = u32_at(&kvd, at) as usize;
                let pair = &kvd[at + 4..at + 4 + size];
                let split = pair.iter().position(|&b| b == 0).unwrap();
                assert_eq!(*pair.last().unwrap(), 0, "value is NUL terminated");
                entries.push((
                    String::from_utf8(pair[..split].to_vec()).unwrap(),
                    String::from_utf8(pair[split + 1..size - 1].to_vec()).unwrap(),
                ));
                at += align_to::<4>(4 + size);
            }
            assert_eq!(at, kvd.len());
            let keys: Vec<_> = entries.iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(keys, ["KTXorientation", "KTXwriter"]);
            assert_eq!(entries[0].1, orientation);
            assert!(entries[1].1.starts_with("texgrind "));
        }
    }

    #[test]
    fn levels_are_stored_smallest_first_and_aligned() {
        for (format, alignment) in [(PixelFormat::Bc1, 8), (PixelFormat::Bc7, 16)] {
            let data = written(ImageKind::D2(16, 16), format, MipOption::Full, false);
            let levels = levels(&data);
            assert_eq!(levels.len(), 5);
            for pair in levels.windows(2) {
                assert!(pair[1].offset < pair[0].offset, "smaller levels come first");
            }
            for level in &levels {
                assert_eq!(level.offset % alignment, 0);
                assert_eq!(level.length, level.uncompressed_length);
            }
            let block_bytes = format.byte_size();
            let expected = [16, 4, 1, 1, 1].map(|blocks| blocks * block_bytes);
            let lengths: Vec<_> = levels.iter().map(|l| l.length).collect();
            assert_eq!(lengths, expected);
            assert_eq!(levels[0].offset + levels[0].length, data.len());
        }
    }

    #[test]
    fn faces_and_layers_are_counted_and_stored_per_level() {
        let cube = written(
            ImageKind::Cube(4, 4),
            PixelFormat::Bc1,
            MipOption::None,
            false,
        );
        assert_eq!(u32_at(&cube, 32), 0); // layerCount
        assert_eq!(u32_at(&cube, 36), 6); // faceCount
        assert_eq!(levels(&cube)[0].length, 6 * 8);

        let cube_array = written(
            ImageKind::CubeArray(4, 4, 2),
            PixelFormat::Bc1,
            MipOption::None,
            false,
        );
        assert_eq!(u32_at(&cube_array, 32), 2);
        assert_eq!(u32_at(&cube_array, 36), 6);
        assert_eq!(levels(&cube_array)[0].length, 2 * 6 * 8);

        let array = written(
            ImageKind::D2Array(8, 8, 3),
            PixelFormat::Bc3,
            MipOption::None,
            false,
        );
        assert_eq!(u32_at(&array, 32), 3);
        assert_eq!(u32_at(&array, 36), 1);
        assert_eq!(levels(&array)[0].length, 3 * 4 * 16);
    }

    #[test]
    fn unused_dimensions_are_zero() {
        let d2 = written(
            ImageKind::D2(4, 4),
            PixelFormat::Bc1,
            MipOption::None,
            false,
        );
        assert_eq!(u32_at(&d2, 28), 0); // pixelDepth
        assert_eq!(u32_at(&d2, 32), 0); // layerCount
    }

    #[test]
    fn uncompressed_formats_are_rejected() {
        let image = Image::new(
            ImageKind::D2(4, 4),
            PixelFormat::Rgba8Unorm,
            MipOption::None,
        )
        .unwrap();
        let result = write(&image, KtxOptions::default(), &mut Vec::new());
        assert!(matches!(result, Err(KtxError::UnsupportedFormat(_))));
    }
}
