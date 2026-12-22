//! The part of an uncompressed scanline EXR file both readers share: the
//! header, its checks and the rows of the channels.
//!
//! Every size in a header comes from the file, so each one is checked against
//! the bytes that are there before it is an offset or reserves memory.

use super::super::frames::ExportFailure;
use super::{CHUNK_HEADER, MAGIC, NO_COMPRESSION, PIXEL_FLOAT, PIXEL_HALF};

/// One channel of the file, in file order.
pub(super) struct Channel {
    /// Full name, for example `R` or `beauty.R`.
    pub name: String,
    half: bool,
}

impl Channel {
    fn bytes(&self) -> usize {
        if self.half { 2 } else { 4 }
    }
}

/// A file whose header was checked.
pub(super) struct ExrFile<'a> {
    bytes: &'a [u8],
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Channels in file order.
    pub channels: Vec<Channel>,
    /// Where the line offset table starts.
    table: usize,
}

/// One reading failure as an export error.
pub(super) fn bad(text: &str) -> ExportFailure {
    ExportFailure::Frames(format!("EXR: {text}"))
}

impl<'a> ExrFile<'a> {
    /// Reads and checks the header.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ExportFailure> {
        if word(bytes, 0) != Some(MAGIC) {
            return Err(bad("not an OpenEXR file"));
        }
        let mut cursor = 8usize;
        let mut window = None;
        let mut channels = Vec::new();
        loop {
            let name = text(bytes, &mut cursor).ok_or_else(|| bad("truncated header"))?;
            if name.is_empty() {
                break;
            }
            text(bytes, &mut cursor).ok_or_else(|| bad("truncated attribute type"))?;
            let size = word(bytes, cursor).ok_or_else(|| bad("truncated size"))? as usize;
            cursor += 4;
            let data = cursor
                .checked_add(size)
                .and_then(|end| bytes.get(cursor..end))
                .ok_or_else(|| bad("truncated attribute"))?;
            cursor += size;
            match name.as_str() {
                "dataWindow" => window = Some(window_size(data)?),
                "channels" => channels = channel_list(data)?,
                "compression" if data != [NO_COMPRESSION] => {
                    return Err(bad("compressed files are not read"));
                }
                _ => {}
            }
        }
        let (width, height) = window.ok_or_else(|| bad("no dataWindow"))?;
        let file = Self {
            bytes,
            width,
            height,
            channels,
            table: cursor,
        };
        // The pixels are not compressed, so the file is at least as big as the
        // image. This keeps a false size from reserving memory.
        let rows = (file.row_bytes() as u64 + 8 + CHUNK_HEADER as u64) * u64::from(height);
        if file.channels.is_empty() || rows > bytes.len() as u64 {
            return Err(bad("the image is larger than the file"));
        }
        Ok(file)
    }

    fn row_bytes(&self) -> usize {
        let pixel: usize = self.channels.iter().map(Channel::bytes).sum();
        pixel * self.width as usize
    }

    /// Calls `put(channel, x, y, value)` for every value in the file.
    pub fn values(
        &self,
        mut put: impl FnMut(usize, usize, usize, f32),
    ) -> Result<(), ExportFailure> {
        for y in 0..self.height as usize {
            let at = self.table + y * 8;
            let offset = self
                .bytes
                .get(at..at + 8)
                .and_then(|slice| slice.try_into().ok())
                .map(u64::from_le_bytes)
                .ok_or_else(|| bad("truncated table"))?;
            let mut row = usize::try_from(offset)
                .ok()
                .and_then(|offset| offset.checked_add(CHUNK_HEADER))
                .and_then(|start| Some(start..start.checked_add(self.row_bytes())?))
                .and_then(|range| self.bytes.get(range))
                .ok_or_else(|| bad("truncated scanline"))?;
            for (index, channel) in self.channels.iter().enumerate() {
                let (values, rest) = row.split_at(channel.bytes() * self.width as usize);
                row = rest;
                for (x, value) in values.chunks_exact(channel.bytes()).enumerate() {
                    let value = match *value {
                        [a, b, c, d] => f32::from_le_bytes([a, b, c, d]),
                        [a, b] => from_half(u16::from_le_bytes([a, b])),
                        _ => return Err(bad("truncated scanline")),
                    };
                    put(index, x, y, value);
                }
            }
        }
        Ok(())
    }
}

/// The value of a half float.
pub(super) fn from_half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let mantissa = f32::from(bits & 0x3ff);
    match (bits >> 10) & 0x1f {
        0 => sign * mantissa * 2f32.powi(-24),
        31 if mantissa == 0.0 => sign * f32::INFINITY,
        31 => f32::NAN,
        exponent => sign * (1.0 + mantissa / 1024.0) * 2f32.powi(i32::from(exponent) - 15),
    }
}

/// Width and height of a `box2i` attribute.
fn window_size(data: &[u8]) -> Result<(u32, u32), ExportFailure> {
    let side = |low: usize, high: usize| {
        let low = i64::from(word(data, low * 4)? as i32);
        let high = i64::from(word(data, high * 4)? as i32);
        u32::try_from(high - low + 1).ok().filter(|side| *side > 0)
    };
    side(0, 2)
        .zip(side(1, 3))
        .ok_or_else(|| bad("the dataWindow has no size"))
}

fn channel_list(data: &[u8]) -> Result<Vec<Channel>, ExportFailure> {
    let mut channels = Vec::new();
    let mut at = 0usize;
    while let Some(name) = text(data, &mut at) {
        if name.is_empty() {
            break;
        }
        let half = match word(data, at).map(|kind| kind as i32) {
            Some(PIXEL_HALF) => true,
            Some(PIXEL_FLOAT) => false,
            _ => return Err(bad(&format!("channel {name} is not half or float"))),
        };
        channels.push(Channel { name, half });
        at += 16;
    }
    Ok(channels)
}

/// The text up to the next zero byte. Moves the cursor past it.
fn text(bytes: &[u8], cursor: &mut usize) -> Option<String> {
    let rest = bytes.get(*cursor..)?;
    let end = rest.iter().position(|&byte| byte == 0)?;
    *cursor += end + 1;
    Some(String::from_utf8_lossy(&rest[..end]).into_owned())
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(slice.try_into().ok()?))
}
