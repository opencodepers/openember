//! PNG stills and a 4x4 flipbook sheet from density.
//!
//! The flipbook view is an orthographic front view: x runs across, y runs up,
//! and each pixel takes the maximum density through z. Smoke is white with
//! alpha from density.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use openember_core::{Grid, Volume};

use crate::ExportError;

/// Scales density into the 0..255 alpha range. Density 1.5 is fully opaque.
const ALPHA_SCALE: f32 = 170.0;

/// Encodes one RGBA image as PNG bytes in memory. The same encoder serves
/// desktop files and the browser bridge.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, ExportError> {
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(ExportError::ImageSize {
            expected,
            found: rgba.len(),
        });
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(ExportError::Png)?;
        writer.write_image_data(rgba).map_err(ExportError::Png)?;
    }
    Ok(out)
}

/// Writes one RGBA image as a PNG.
pub fn write_rgba_png(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), ExportError> {
    let bytes = encode_rgba_png(width, height, rgba)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let file = File::create(path).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    let mut writer = BufWriter::new(file);
    std::io::Write::write_all(&mut writer, &bytes).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(())
}

/// Builds a front RGBA view of density with an alpha channel.
pub fn density_front(
    grid: &Grid,
    volume: &Volume,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, ExportError> {
    let expected = grid.cell_count();
    if volume.density.len() != expected {
        return Err(ExportError::DimensionMismatch {
            expected,
            found: volume.density.len(),
        });
    }
    if width == 0 || height == 0 {
        return Err(ExportError::ImageSize {
            expected: 1,
            found: 0,
        });
    }
    let [nx, ny, nz] = grid.size;
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    for py in 0..height {
        let y = (((height - 1 - py) as f32 + 0.5) / height as f32 * ny as f32)
            .floor()
            .clamp(0.0, ny as f32 - 1.0) as u32;
        for px in 0..width {
            let x = (((px as f32 + 0.5) / width as f32) * nx as f32)
                .floor()
                .clamp(0.0, nx as f32 - 1.0) as u32;
            let mut peak = 0.0f32;
            for z in 0..nz {
                let index = (x + nx * (y + ny * z)) as usize;
                peak = peak.max(volume.density[index]);
            }
            let alpha = (peak * ALPHA_SCALE).clamp(0.0, 255.0) as u8;
            let offset = (px + py * width) as usize * 4;
            if alpha == 0 {
                rgba[offset..offset + 4].copy_from_slice(&[0, 0, 0, 0]);
            } else {
                rgba[offset..offset + 4].copy_from_slice(&[255, 255, 255, alpha]);
            }
        }
    }
    Ok(rgba)
}

/// Writes one front density frame.
pub fn write_density_png(
    path: &Path,
    grid: &Grid,
    volume: &Volume,
    width: u32,
    height: u32,
) -> Result<(), ExportError> {
    let rgba = density_front(grid, volume, width, height)?;
    write_rgba_png(path, width, height, &rgba)
}

/// Writes a 4x4 sheet of equal RGBA tiles on a dark background.
///
/// Tiles are alpha-blended over the background. Missing tiles stay as the
/// background. The function accepts up to 16 tiles.
pub fn write_sheet_png(
    path: &Path,
    tiles: &[Vec<u8>],
    tile_width: u32,
    tile_height: u32,
) -> Result<(), ExportError> {
    if tiles.len() > 16 {
        return Err(ExportError::SheetTooManyTiles { found: tiles.len() });
    }
    let width = tile_width * 4;
    let height = tile_height * 4;
    let mut sheet = vec![20u8; width as usize * height as usize * 4];
    for pixel in sheet.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&[18, 18, 22, 255]);
    }
    let tile_len = tile_width as usize * tile_height as usize * 4;
    for (index, tile) in tiles.iter().enumerate() {
        if tile.len() != tile_len {
            return Err(ExportError::ImageSize {
                expected: tile_len,
                found: tile.len(),
            });
        }
        let column = index % 4;
        let row = index / 4;
        let origin_x = column * tile_width as usize;
        let origin_y = row * tile_height as usize;
        let row_bytes = tile_width as usize * 4;
        for y in 0..tile_height as usize {
            let target = ((origin_y + y) * width as usize + origin_x) * 4;
            let source = y * row_bytes;
            for x in 0..tile_width as usize {
                let from = source + x * 4;
                let to = target + x * 4;
                let alpha = tile[from + 3] as u32;
                if alpha == 0 {
                    continue;
                }
                for channel in 0..3 {
                    let over = tile[from + channel] as u32 * alpha;
                    let under = sheet[to + channel] as u32 * (255 - alpha);
                    sheet[to + channel] = ((over + under) / 255) as u8;
                }
                sheet[to + 3] = 255;
            }
        }
    }
    write_rgba_png(path, width, height, &sheet)
}
