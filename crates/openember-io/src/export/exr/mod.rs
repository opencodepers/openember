//! A minimal OpenEXR writer and reader for one linear RGBA float image.
//!
//! The file is a single-part scanline image with `FLOAT` channels, no
//! compression and no tone map, so a value in the scene goes to disk as it was.
//! Channels are stored in the alphabetical order the format asks for: A, B, G, R.

use std::path::Path;

mod file;
pub mod layers;
pub mod read;

pub use layers::{Layer, read_exr_layers, write_exr_layers};
pub use read::read_exr_rgba;

use super::frames::ExportFailure;
use crate::ExportError;

/// Magic of an OpenEXR file.
const MAGIC: u32 = 0x0131_2f76;
/// Version 2, one part, scanline image.
const VERSION: u32 = 2;
/// Pixel type of a 32-bit float channel.
const PIXEL_FLOAT: i32 = 2;
/// No compression.
const NO_COMPRESSION: u8 = 0;
/// Channel order of this writer.
const CHANNELS: [&str; 4] = ["A", "B", "G", "R"];

/// Bytes in front of the pixels of one scanline chunk: the `y` coordinate and
/// the size of the pixel data, both 32-bit integers.
pub(super) const CHUNK_HEADER: usize = 8;

/// Bytes of pixels in one scanline. The file keeps this size as an `i32`, so a
/// longer scanline is an error.
pub(super) fn scanline_size(width: u32, pixel_bytes: usize) -> Result<usize, ExportFailure> {
    (width as usize)
        .checked_mul(pixel_bytes)
        .filter(|size| i32::try_from(*size).is_ok())
        .ok_or_else(|| ExportFailure::Settings("the image is too wide for an EXR file".into()))
}

/// Writes the head of one scanline chunk. With no compression the packed size
/// is the plain size of the scanline.
pub(super) fn chunk_header(out: &mut Vec<u8>, y: usize, scanline_bytes: usize) {
    out.extend_from_slice(&(y as i32).to_le_bytes());
    out.extend_from_slice(&(scanline_bytes as i32).to_le_bytes());
}

/// Pixel type of a 16-bit half channel.
const PIXEL_HALF: i32 = 1;

/// Writes linear RGBA floats as one EXR file, 16 or 32 bits a channel.
///
/// A 16-bit file rounds every value to the nearest half float, which halves the
/// file and keeps a little over three decimal digits of range.
pub fn write_exr_rgba_with_depth(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[f32],
    bit_depth: u32,
) -> Result<(), ExportFailure> {
    if bit_depth != 16 {
        return write_exr_rgba(path, width, height, rgba);
    }
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(ExportError::ImageSize {
            expected,
            found: rgba.len(),
        }
        .into());
    }
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    let bytes = encode_half(width, height, rgba)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|source| ExportFailure::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, &bytes).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// The nearest half float of `value`, as its bits. A tie goes to the even one.
pub fn to_half(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let magnitude = f32::from_bits(bits & 0x7fff_ffff);
    if magnitude.is_nan() {
        return sign | 0x7e00;
    }
    if magnitude < 2f32.powi(-14) {
        // Below the smallest normal half the steps are even, 2^-24 apart. The
        // largest one rounds up into the first normal half by itself.
        return sign | (magnitude * 2f32.powi(24)).round_ties_even() as u16;
    }
    if magnitude >= 65_520.0 {
        // Nearer to the next power of two than to the largest half.
        return sign | 0x7c00;
    }
    // Drop 13 mantissa bits; a carry moves into the exponent by itself.
    let bits = magnitude.to_bits() - ((127 - 15) << 23);
    let kept = bits >> 13;
    let rest = bits & 0x1fff;
    let up = rest > 0x1000 || (rest == 0x1000 && kept & 1 == 1);
    sign | (kept + u32::from(up)) as u16
}

/// Builds a 16-bit file in memory.
pub fn encode_half(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, ExportFailure> {
    let header = header_with(width, height, PIXEL_HALF);
    let scanline_bytes = scanline_size(width, CHANNELS.len() * 2)?;
    let table_start = 8 + header.len();
    let block_start = table_start + height as usize * 8;
    let block_size = CHUNK_HEADER + scanline_bytes;
    let mut out = Vec::with_capacity(block_start + height as usize * block_size);
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&header);
    for y in 0..height as usize {
        let offset = (block_start + y * block_size) as u64;
        out.extend_from_slice(&offset.to_le_bytes());
    }
    for y in 0..height as usize {
        chunk_header(&mut out, y, scanline_bytes);
        for channel in CHANNELS {
            let slot = match channel {
                "R" => 0,
                "G" => 1,
                "B" => 2,
                _ => 3,
            };
            for x in 0..width as usize {
                let value = rgba[(y * width as usize + x) * 4 + slot];
                out.extend_from_slice(&to_half(value).to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// Writes linear RGBA floats as one EXR file.
pub fn write_exr_rgba(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[f32],
) -> Result<(), ExportFailure> {
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(ExportError::ImageSize {
            expected,
            found: rgba.len(),
        }
        .into());
    }
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    let bytes = encode(width, height, rgba)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|source| ExportFailure::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, &bytes).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Builds the file in memory.
pub fn encode(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, ExportFailure> {
    let header = header(width, height);
    let scanline_bytes = scanline_size(width, CHANNELS.len() * 4)?;
    let table_start = 8 + header.len();
    let block_start = table_start + height as usize * 8;
    let block_size = CHUNK_HEADER + scanline_bytes;

    let mut out = Vec::with_capacity(block_start + height as usize * block_size);
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&header);
    for y in 0..height as usize {
        let offset = (block_start + y * block_size) as u64;
        out.extend_from_slice(&offset.to_le_bytes());
    }
    for y in 0..height as usize {
        chunk_header(&mut out, y, scanline_bytes);
        for channel in CHANNELS {
            let slot = match channel {
                "R" => 0,
                "G" => 1,
                "B" => 2,
                _ => 3,
            };
            for x in 0..width as usize {
                let value = rgba[(y * width as usize + x) * 4 + slot];
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// The header: attributes, then the empty name that ends the list.
fn header(width: u32, height: u32) -> Vec<u8> {
    header_with(width, height, PIXEL_FLOAT)
}

fn header_with(width: u32, height: u32, pixel_type: i32) -> Vec<u8> {
    let mut out = Vec::new();
    attribute(&mut out, "channels", "chlist", &channel_list(pixel_type));
    attribute(&mut out, "compression", "compression", &[NO_COMPRESSION]);
    let window = box2i(width, height);
    attribute(&mut out, "dataWindow", "box2i", &window);
    attribute(&mut out, "displayWindow", "box2i", &window);
    attribute(&mut out, "lineOrder", "lineOrder", &[0]);
    attribute(&mut out, "pixelAspectRatio", "float", &1.0f32.to_le_bytes());
    let mut centre = Vec::new();
    centre.extend_from_slice(&0.0f32.to_le_bytes());
    centre.extend_from_slice(&0.0f32.to_le_bytes());
    attribute(&mut out, "screenWindowCenter", "v2f", &centre);
    attribute(
        &mut out,
        "screenWindowWidth",
        "float",
        &1.0f32.to_le_bytes(),
    );
    out.push(0);
    out
}

fn channel_list(pixel_type: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for name in CHANNELS {
        out.extend_from_slice(name.as_bytes());
        out.push(0);
        out.extend_from_slice(&pixel_type.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&1i32.to_le_bytes());
        out.extend_from_slice(&1i32.to_le_bytes());
    }
    out.push(0);
    out
}

fn box2i(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for value in [0i32, 0, width as i32 - 1, height as i32 - 1] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn attribute(out: &mut Vec<u8>, name: &str, kind: &str, data: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(kind.as_bytes());
    out.push(0);
    out.extend_from_slice(&(data.len() as i32).to_le_bytes());
    out.extend_from_slice(data);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_half_survives_a_trip_through_a_float() {
        for bits in 0..=u16::MAX {
            let value = file::from_half(bits);
            if value.is_nan() {
                assert!(file::from_half(to_half(value)).is_nan(), "{bits:#06x}");
            } else {
                assert_eq!(to_half(value), bits, "{bits:#06x} is {value}");
            }
        }
    }

    #[test]
    fn a_float_goes_to_the_nearest_half() {
        for (value, bits) in [
            (65_519.0f32, 0x7bffu16),
            (65_520.0, 0x7c00),
            (-1.0e9, 0xfc00),
            (1.0e-9, 0x0000),
            (6.0e-8, 0x0001),
            (1.0 + 1.0 / 2048.0, 0x3c00),
            (1.0 + 3.0 / 2048.0, 0x3c02),
        ] {
            assert_eq!(to_half(value), bits, "{value}");
        }
    }

    #[test]
    fn a_half_file_reads_back() {
        let rgba: Vec<f32> = (0..3 * 2 * 4).map(|value| value as f32 * 0.25).collect();
        let bytes = encode_half(3, 2, &rgba).expect("encode");
        assert_eq!(read::decode(&bytes).expect("decode"), (3, 2, rgba));
    }

    #[test]
    fn a_broken_file_is_an_error_and_never_a_panic() {
        let rgba = vec![0.5f32; 4 * 4 * 4];
        let good = encode(4, 4, &rgba).expect("encode");
        for length in 0..good.len() {
            assert!(read::decode(&good[..length]).is_err(), "{length} bytes");
        }
        // Every byte of the header set to the values that break sizes.
        let header = 8 + header(4, 4).len() + 4 * 8;
        for at in 0..header {
            for value in [0x00, 0x7f, 0x80, 0xff] {
                let mut broken = good.clone();
                broken[at] = value;
                let _ = read::decode(&broken);
                let _ = layers::decode(&broken);
            }
        }
    }

    /// A file built by hand: these channels, this data window, these chunks.
    fn by_hand(channels: &[u8], window: [i32; 4], chunks: &[(i32, &[u8])]) -> Vec<u8> {
        let mut out = MAGIC.to_le_bytes().to_vec();
        out.extend_from_slice(&VERSION.to_le_bytes());
        attribute(&mut out, "channels", "chlist", channels);
        attribute(&mut out, "compression", "compression", &[NO_COMPRESSION]);
        let window: Vec<u8> = window.iter().flat_map(|side| side.to_le_bytes()).collect();
        attribute(&mut out, "dataWindow", "box2i", &window);
        out.push(0);
        let mut offset = out.len() + chunks.len() * 8;
        for (_, pixels) in chunks {
            out.extend_from_slice(&(offset as u64).to_le_bytes());
            offset += CHUNK_HEADER + pixels.len();
        }
        for (y, pixels) in chunks {
            out.extend_from_slice(&y.to_le_bytes());
            out.extend_from_slice(&(pixels.len() as i32).to_le_bytes());
            out.extend_from_slice(pixels);
        }
        out
    }

    #[test]
    fn a_file_must_say_it_is_not_compressed() {
        let mut bytes = encode(2, 2, &[0.5; 16]).expect("encode");
        let name = b"compression";
        let at = bytes
            .windows(name.len())
            .position(|window| window == name)
            .expect("the attribute");
        bytes[at] = b'x';
        assert!(read::decode(&bytes).is_err());
    }

    #[test]
    fn only_a_version_2_scanline_file_is_read() {
        let good = encode(2, 2, &[0.5; 16]).expect("encode");
        // Another version, then the tiled, deep and multi-part flags.
        for version in [0u32, 1, 3, 0x202, 0x802, 0x1002] {
            let mut bytes = good.clone();
            bytes[4..8].copy_from_slice(&version.to_le_bytes());
            assert!(read::decode(&bytes).is_err(), "{version:#x}");
        }
        // Long names change nothing else in the file.
        let mut bytes = good;
        bytes[4..8].copy_from_slice(&0x402u32.to_le_bytes());
        assert!(read::decode(&bytes).is_ok());
    }

    #[test]
    fn a_size_that_overflows_is_an_error() {
        // One float channel: (row + chunk header + table entry) * height is 2^64.
        let window = [0, 0, i32::MAX - 4, i32::MAX];
        for name in ["R", "beauty.R"] {
            let mut channels = name.as_bytes().to_vec();
            channels.push(0);
            for word in [PIXEL_FLOAT, 0, 1, 1] {
                channels.extend_from_slice(&word.to_le_bytes());
            }
            channels.push(0);
            let bytes = by_hand(&channels, window, &[]);
            assert!(read::decode(&bytes).is_err());
            assert!(layers::decode(&bytes).is_err());
        }
    }

    #[test]
    fn a_chunk_must_have_its_row_and_its_size() {
        let good = encode(1, 2, &[0.5; 8]).expect("encode");
        let first = good.len() - 2 * (CHUNK_HEADER + 16);
        for size in [0i32, -1, 15, 17] {
            let mut bytes = good.clone();
            bytes[first + 4..first + 8].copy_from_slice(&size.to_le_bytes());
            assert!(read::decode(&bytes).is_err(), "size {size}");
        }
        // Both table entries point at the first chunk.
        let mut bytes = good;
        bytes.copy_within(first - 16..first - 8, first - 8);
        assert!(read::decode(&bytes).is_err());
    }

    #[test]
    fn rows_count_from_the_top_of_the_data_window() {
        let list = channel_list(PIXEL_HALF);
        let chunks: [(i32, &[u8]); 2] = [(-3, &[0; 8]), (-2, &[0; 8])];
        let bytes = by_hand(&list, [5, -3, 5, -2], &chunks);
        assert_eq!(read::decode(&bytes).expect("decode"), (1, 2, vec![0.0; 8]));
        let bytes = by_hand(&list, [5, 0, 5, 1], &chunks);
        assert!(read::decode(&bytes).is_err());
    }

    #[test]
    fn a_cut_channel_list_is_an_error() {
        let list = channel_list(PIXEL_HALF);
        let chunks: [(i32, &[u8]); 1] = [(0, &[0; 8])];
        assert!(read::decode(&by_hand(&list, [0; 4], &chunks)).is_ok());
        // Without the empty name at the end, and cut after the last pixel type.
        for cut in [1, 13] {
            let bytes = by_hand(&list[..list.len() - cut], [0; 4], &chunks);
            assert!(read::decode(&bytes).is_err(), "{cut} bytes less");
        }
    }

    #[test]
    fn a_row_too_long_for_its_packed_size_is_refused() {
        // 2^31 bytes a row, one more than an i32 holds. The size is checked
        // before the pixels are, so none are needed.
        assert!(encode(1 << 27, 1, &[]).is_err());
        assert!(encode_half(1 << 28, 1, &[]).is_err());
        let layer = Layer {
            name: "beauty".into(),
            rgba: Vec::new(),
        };
        assert!(layers::encode(1 << 27, 1, &[layer]).is_err());
    }

    #[test]
    fn an_attribute_must_have_its_type() {
        let good = encode(2, 2, &[0.5; 16]).expect("encode");
        for pair in [
            "channels\0chlist",
            "compression\0compression",
            "dataWindow\0box2i",
        ] {
            let at = good
                .windows(pair.len())
                .position(|window| window == pair.as_bytes())
                .expect("the attribute");
            let mut bytes = good.clone();
            bytes[at + pair.len() - 1] = b'x';
            assert!(read::decode(&bytes).is_err(), "{pair:?}");
        }
    }

    #[test]
    fn a_chunk_in_the_header_is_an_error() {
        // A whole chunk behind the end of the channel list, where no reader looks.
        let mut list = channel_list(PIXEL_HALF);
        let hidden = list.len();
        chunk_header(&mut list, 0, 8);
        list.extend_from_slice(&[0; 8]);
        let mut bytes = by_hand(&list, [0; 4], &[(0, &[0; 8])]);
        assert!(read::decode(&bytes).is_ok());
        let at = bytes
            .windows(list.len())
            .position(|window| window == list)
            .expect("the list");
        let entry = bytes.len() - (CHUNK_HEADER + 8) - 8;
        bytes[entry..entry + 8].copy_from_slice(&((at + hidden) as u64).to_le_bytes());
        assert!(read::decode(&bytes).is_err());
    }

    #[test]
    fn a_channel_must_have_every_pixel() {
        let good = channel_list(PIXEL_HALF);
        // The samplings of the first channel: its name and end are two bytes.
        for at in [2 + 8, 2 + 12] {
            for sampling in [0i32, -1, 2] {
                let mut list = good.clone();
                list[at..at + 4].copy_from_slice(&sampling.to_le_bytes());
                let bytes = by_hand(&list, [0; 4], &[(0, &[0; 8])]);
                assert!(read::decode(&bytes).is_err(), "{sampling} at {at}");
            }
        }
    }

    #[test]
    fn a_channel_name_comes_once() {
        let mut list = channel_list(PIXEL_HALF);
        list[0] = b'R';
        let bytes = by_hand(&list, [0; 4], &[(0, &[0; 8])]);
        assert!(read::decode(&bytes).is_err());
        let layer = Layer {
            name: "beauty".into(),
            rgba: vec![0.0; 4],
        };
        let bytes = layers::encode(1, 1, &[layer.clone(), layer]).expect("encode");
        assert!(layers::decode(&bytes).is_err());
    }
}
