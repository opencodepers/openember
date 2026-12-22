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
    let scanline_bytes = width as usize * CHANNELS.len() * 2;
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
    let scanline_bytes = width as usize * CHANNELS.len() * 4;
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
}
