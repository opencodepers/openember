//! Reading an EXR file back, so a test can prove the writer is correct.

use std::path::Path;

use super::super::frames::ExportFailure;
use super::file::{ExrFile, bad};
use crate::ExportError;

/// Reads an EXR file written by [`write_exr_rgba`] back into RGBA floats.
pub fn read_exr_rgba(path: &Path) -> Result<(u32, u32, Vec<f32>), ExportFailure> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode(&bytes)
}

/// Parses an EXR file in memory. A 16-bit file is widened to floats.
pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<f32>), ExportFailure> {
    let file = ExrFile::parse(bytes)?;
    let slots = file
        .channels
        .iter()
        .map(|channel| match channel.name.as_str() {
            "R" => Ok(0),
            "G" => Ok(1),
            "B" => Ok(2),
            "A" => Ok(3),
            other => Err(bad(&format!("unknown channel {other}"))),
        })
        .collect::<Result<Vec<usize>, _>>()?;
    let width = file.width as usize;
    let mut out = vec![0.0f32; width * file.height as usize * 4];
    file.values(|channel, x, y, value| out[(y * width + x) * 4 + slots[channel]] = value)?;
    Ok((file.width, file.height, out))
}
