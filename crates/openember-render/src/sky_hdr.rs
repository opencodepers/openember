//! Radiance `.hdr` sky loading.
//!
//! The slot accepts a Radiance RGBE image (`.hdr` / `.rgbe`) and turns its
//! upper, middle and lower bands into the three sky colours the shader uses.
//! A missing file or a non-Radiance file is a clear error, never a silent
//! fallback.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use thiserror::Error;

/// A failure while loading a sky HDR slot.
#[derive(Debug, Error)]
pub enum SkyHdrError {
    /// The configured file does not exist.
    #[error("sky HDR file is missing: {path}")]
    Missing {
        /// The path the project asked for.
        path: PathBuf,
    },
    /// The file could not be read.
    #[error("cannot read sky HDR {path}: {source}")]
    Io {
        /// The file path.
        path: PathBuf,
        /// The system error.
        source: std::io::Error,
    },
    /// The file is not a Radiance HDR image.
    #[error("wrong sky HDR format for {path}: expected a Radiance .hdr RGBE image ({reason})")]
    UnsupportedFormat {
        /// The file path.
        path: PathBuf,
        /// What was wrong.
        reason: String,
    },
    /// The Radiance data is damaged.
    #[error("invalid sky HDR {path}: {reason}")]
    Invalid {
        /// The file path.
        path: PathBuf,
        /// What was wrong.
        reason: String,
    },
}

/// The three sky colours read from an HDR image, linear RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyRadiance {
    /// Average radiance of the upper third.
    pub top: [f32; 3],
    /// Average radiance of the middle third near the horizon.
    pub horizon: [f32; 3],
    /// Average radiance of the lower third.
    pub bottom: [f32; 3],
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
}

impl SkyRadiance {
    /// Scales every band by a strength, keeping positive finite values.
    pub fn scaled(self, strength: f32) -> Self {
        let gain = if strength.is_finite() {
            strength.max(0.0)
        } else {
            1.0
        };
        let band = |c: [f32; 3]| [c[0] * gain, c[1] * gain, c[2] * gain];
        Self {
            top: band(self.top),
            horizon: band(self.horizon),
            bottom: band(self.bottom),
            ..self
        }
    }
}

/// Loads a Radiance `.hdr` file and reduces it to the three sky bands.
pub fn load_sky_hdr(path: &Path) -> Result<SkyRadiance, SkyHdrError> {
    if !path.exists() {
        return Err(SkyHdrError::Missing {
            path: path.to_path_buf(),
        });
    }
    let bytes = std::fs::read(path).map_err(|source| SkyHdrError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_sky_hdr(&bytes).map_err(|reason| match reason {
        ParseError::Header(message) => SkyHdrError::UnsupportedFormat {
            path: path.to_path_buf(),
            reason: message,
        },
        ParseError::Data(message) => SkyHdrError::Invalid {
            path: path.to_path_buf(),
            reason: message,
        },
    })
}

#[derive(Debug)]
enum ParseError {
    Header(String),
    Data(String),
}

fn parse_sky_hdr(bytes: &[u8]) -> Result<SkyRadiance, ParseError> {
    // The first line is the Radiance signature.
    let first_end = bytes
        .iter()
        .position(|b| *b == b'\n')
        .ok_or_else(|| ParseError::Header("missing Radiance signature line".to_string()))?;
    let first = String::from_utf8_lossy(&bytes[..first_end]);
    let first = first.trim_end_matches('\r');
    if first != "#?RADIANCE" && first != "#?RGBE" {
        return Err(ParseError::Header(format!(
            "first line is {first:?}, not #?RADIANCE"
        )));
    }
    // Header lines up to the empty line. A FORMAT line must name RGBE.
    let mut cursor = first_end + 1;
    let mut saw_format = false;
    loop {
        let end = bytes[cursor..]
            .iter()
            .position(|b| *b == b'\n')
            .map(|at| cursor + at)
            .ok_or_else(|| ParseError::Header("unterminated HDR header".to_string()))?;
        let line = String::from_utf8_lossy(&bytes[cursor..end]);
        let line = line.trim_end_matches('\r');
        cursor = end + 1;
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("FORMAT=") {
            saw_format = true;
            if value.trim() != "32-bit_rle_rgbe" {
                return Err(ParseError::Header(format!(
                    "FORMAT is {value:?}, not 32-bit_rle_rgbe"
                )));
            }
        }
    }
    if !saw_format {
        return Err(ParseError::Header(
            "no FORMAT=32-bit_rle_rgbe line".to_string(),
        ));
    }
    // Resolution line: -Y height +X width.
    let end = bytes[cursor..]
        .iter()
        .position(|b| *b == b'\n')
        .map(|at| cursor + at)
        .ok_or_else(|| ParseError::Header("missing resolution line".to_string()))?;
    let line = String::from_utf8_lossy(&bytes[cursor..end]);
    let line = line.trim();
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 4 || parts[0] != "-Y" || parts[2] != "+X" {
        return Err(ParseError::Header(format!(
            "unsupported resolution line {line:?}; expected -Y height +X width"
        )));
    }
    let height: u32 = parts[1]
        .parse()
        .map_err(|_| ParseError::Header("bad HDR height".to_string()))?;
    let width: u32 = parts[3]
        .parse()
        .map_err(|_| ParseError::Header("bad HDR width".to_string()))?;
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(ParseError::Header(format!(
            "unsupported HDR size {width}x{height}"
        )));
    }
    cursor = end + 1;
    let third = (height / 3).max(1);
    let mut bands = [[0.0f64; 3]; 3];
    let mut counts = [0u32; 3];
    // Decode one row at a time and fold it into its band; only the nine band
    // sums are kept, not every decoded pixel.
    for y in 0..height {
        let row = read_scanline(bytes, &mut cursor, width)?;
        let band = if y < third {
            0
        } else if y >= height.saturating_sub(third) {
            2
        } else {
            1
        };
        for pixel in &row {
            for c in 0..3 {
                bands[band][c] += f64::from(pixel[c]);
            }
        }
        counts[band] += width;
        drop(row);
    }
    let average = |band: usize| -> [f32; 3] {
        let n = f64::from(counts[band].max(1));
        [
            (bands[band][0] / n) as f32,
            (bands[band][1] / n) as f32,
            (bands[band][2] / n) as f32,
        ]
    };
    // Empty bands (one- or two-row images) take the nearest populated band.
    let populated = |band: usize| counts[band] > 0;
    let nearest = |band: usize| -> [f32; 3] {
        if populated(band) {
            return average(band);
        }
        for distance in 1..3 {
            if band >= distance && populated(band - distance) {
                return average(band - distance);
            }
            if band + distance < 3 && populated(band + distance) {
                return average(band + distance);
            }
        }
        [0.0; 3]
    };
    let top = nearest(0);
    let horizon = nearest(1);
    let bottom = nearest(2);
    if !top
        .iter()
        .chain(horizon.iter())
        .chain(bottom.iter())
        .all(|v| v.is_finite())
    {
        return Err(ParseError::Data("non-finite radiance value".to_string()));
    }
    Ok(SkyRadiance {
        top,
        horizon,
        bottom,
        width,
        height,
    })
}

fn read_scanline(
    bytes: &[u8],
    cursor: &mut usize,
    width: u32,
) -> Result<Vec<[f32; 3]>, ParseError> {
    let w = width as usize;
    if *cursor + 4 > bytes.len() {
        return Err(ParseError::Data("truncated scanline header".to_string()));
    }
    let head = &bytes[*cursor..*cursor + 4];
    // New-style adaptive RLE scanline: 2 2 hi lo with width in the last two.
    if head[0] == 2 && head[1] == 2 && (head[2] & 0x80) == 0 {
        let scan_width = (usize::from(head[2]) << 8) | usize::from(head[3]);
        if scan_width != w {
            return Err(ParseError::Data(format!(
                "scanline width {scan_width} does not match {w}"
            )));
        }
        *cursor += 4;
        let mut channels = vec![vec![0u8; w]; 4];
        for channel in &mut channels {
            let mut x = 0usize;
            while x < w {
                if *cursor >= bytes.len() {
                    return Err(ParseError::Data("truncated RLE scanline".to_string()));
                }
                let count = bytes[*cursor] as usize;
                *cursor += 1;
                if count > 128 {
                    let run = count - 128;
                    if x + run > w || *cursor >= bytes.len() {
                        return Err(ParseError::Data("bad RLE run".to_string()));
                    }
                    let value = bytes[*cursor];
                    *cursor += 1;
                    for slot in &mut channel[x..x + run] {
                        *slot = value;
                    }
                    x += run;
                } else if count > 0 {
                    if x + count > w || *cursor + count > bytes.len() {
                        return Err(ParseError::Data("bad RLE literal".to_string()));
                    }
                    channel[x..x + count].copy_from_slice(&bytes[*cursor..*cursor + count]);
                    *cursor += count;
                    x += count;
                } else {
                    return Err(ParseError::Data("zero RLE count".to_string()));
                }
            }
        }
        return Ok((0..w)
            .map(|x| {
                rgbe_to_float([
                    channels[0][x],
                    channels[1][x],
                    channels[2][x],
                    channels[3][x],
                ])
            })
            .collect());
    }
    // Old flat RGBE scanline, four bytes per pixel.
    if *cursor + w * 4 > bytes.len() {
        return Err(ParseError::Data("truncated flat scanline".to_string()));
    }
    let mut row = Vec::with_capacity(w);
    for _ in 0..w {
        let pixel = [
            bytes[*cursor],
            bytes[*cursor + 1],
            bytes[*cursor + 2],
            bytes[*cursor + 3],
        ];
        *cursor += 4;
        row.push(rgbe_to_float(pixel));
    }
    Ok(row)
}

fn rgbe_to_float(rgbe: [u8; 4]) -> [f32; 3] {
    if rgbe[3] == 0 {
        return [0.0; 3];
    }
    let scale = 2.0f32.powi(i32::from(rgbe[3]) - (128 + 8));
    [
        f32::from(rgbe[0]) * scale,
        f32::from(rgbe[1]) * scale,
        f32::from(rgbe[2]) * scale,
    ]
}

/// Loads an HDR once per file version. The viewport calls this every frame,
/// so a valid file is parsed only when its path, size or modification time
/// changes; a missing or changed file is still checked and reports its error.
pub fn load_sky_hdr_cached(path: &Path) -> Result<SkyRadiance, SkyHdrError> {
    #[derive(Clone, Debug)]
    enum Cached {
        Ok(SkyRadiance),
        Missing,
        UnsupportedFormat(String),
        Invalid(String),
    }
    type Entry = (SystemTime, u64, Cached);
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Entry>>> = OnceLock::new();
    let key = path.to_path_buf();
    let metadata = std::fs::metadata(path);
    let version = metadata
        .as_ref()
        .ok()
        .and_then(|m| Some((m.modified().ok()?, m.len())));
    if let Some((modified, len)) = version
        && let Some(cache) = CACHE.get()
        && let Ok(map) = cache.lock()
        && let Some((saved_modified, saved_len, saved)) = map.get(&key)
        && *saved_modified == modified
        && *saved_len == len
    {
        return match saved {
            Cached::Ok(sky) => Ok(*sky),
            Cached::Missing => Err(SkyHdrError::Missing { path: key.clone() }),
            Cached::UnsupportedFormat(reason) => Err(SkyHdrError::UnsupportedFormat {
                path: key.clone(),
                reason: reason.clone(),
            }),
            Cached::Invalid(reason) => Err(SkyHdrError::Invalid {
                path: key.clone(),
                reason: reason.clone(),
            }),
        };
    }
    match load_sky_hdr(path) {
        Ok(sky) => {
            if let Some((modified, len)) = version {
                let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
                if let Ok(mut map) = cache.lock() {
                    map.insert(key, (modified, len, Cached::Ok(sky)));
                }
            }
            Ok(sky)
        }
        Err(error) => {
            // Deterministic parse/format failures are cached for this file
            // version; transient I/O errors are retried on the next call.
            let cached = match &error {
                SkyHdrError::Missing { .. } => Some(Cached::Missing),
                SkyHdrError::UnsupportedFormat { reason, .. } => {
                    Some(Cached::UnsupportedFormat(reason.clone()))
                }
                SkyHdrError::Invalid { reason, .. } => Some(Cached::Invalid(reason.clone())),
                SkyHdrError::Io { .. } => None,
            };
            if let (Some(cached), Some((modified, len))) = (cached, version) {
                let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
                if let Ok(mut map) = cache.lock() {
                    map.insert(key, (modified, len, cached));
                }
            }
            Err(error)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn flat_hdr(width: u32, height: u32, pixels: &[[u8; 4]]) -> Vec<u8> {
        let mut out = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n".to_vec();
        out.extend_from_slice(format!("-Y {height} +X {width}\n").as_bytes());
        for pixel in pixels {
            out.extend_from_slice(pixel);
        }
        out
    }

    #[test]
    fn a_valid_hdr_is_reduced_to_three_bands() {
        let pixels = [
            [128, 0, 0, 129], // top red, 1.0
            [0, 128, 0, 129], // middle green
            [0, 0, 128, 129], // bottom blue
        ];
        let bytes = flat_hdr(1, 3, &pixels);
        let sky = parse_sky_hdr(&bytes).expect("valid hdr");
        assert_eq!(sky.width, 1);
        assert_eq!(sky.height, 3);
        assert_eq!(sky.top, [1.0, 0.0, 0.0]);
        assert_eq!(sky.horizon, [0.0, 1.0, 0.0]);
        assert_eq!(sky.bottom, [0.0, 0.0, 1.0]);
    }

    #[test]
    fn missing_and_wrong_format_files_have_clear_errors() {
        let dir = std::env::temp_dir();
        let missing = dir.join("openember-no-such-sky.hdr");
        let error = load_sky_hdr(&missing).expect_err("missing file");
        assert!(matches!(error, SkyHdrError::Missing { .. }));
        assert!(error.to_string().contains("missing"));

        let wrong = dir.join(format!("openember-wrong-sky-{}.png", std::process::id()));
        std::fs::write(&wrong, b"\x89PNG\r\n\x1a\nnot a sky").unwrap();
        let error = load_sky_hdr(&wrong).expect_err("wrong format");
        std::fs::remove_file(&wrong).ok();
        assert!(matches!(error, SkyHdrError::UnsupportedFormat { .. }));
        assert!(error.to_string().contains("wrong sky HDR format"));
    }
}
