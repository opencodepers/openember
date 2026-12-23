//! A multi-layer EXR: one layer per render pass, in one file.
//!
//! Each layer is a group of four float channels named `<layer>.R`, `<layer>.G`,
//! `<layer>.B` and `<layer>.A`, which is how OpenEXR, Nuke and Blender group
//! channels into layers. The file is one part, scanline, with no compression,
//! so a value goes to disk as it was.

use std::collections::HashSet;
use std::path::Path;

use super::super::frames::ExportFailure;
use super::file::{ExrFile, bad};
use super::{CHUNK_HEADER, chunk_header, scanline_size};
use crate::ExportError;

/// Magic of an OpenEXR file.
const MAGIC: u32 = 0x0131_2f76;
/// Version 2, one part, scanline image.
const VERSION: u32 = 2;
/// Pixel type of a 32-bit float channel.
const PIXEL_FLOAT: i32 = 2;
/// No compression.
const NO_COMPRESSION: u8 = 0;

/// One layer: its name and its RGBA floats, row-major.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// Layer name, for example `beauty`.
    pub name: String,
    /// RGBA floats, `width * height * 4` of them.
    pub rgba: Vec<f32>,
}

impl Layer {
    /// A layer with a zeroed buffer of the given size.
    pub fn new(name: &str, width: u32, height: u32) -> Self {
        Self {
            name: name.to_string(),
            rgba: vec![0.0; width as usize * height as usize * 4],
        }
    }
}

/// The channel suffixes of one layer, in the order the format asks for.
const SUFFIXES: [(&str, usize); 4] = [("A", 3), ("B", 2), ("G", 1), ("R", 0)];

/// Writes every layer into one EXR file.
pub fn write_exr_layers(
    path: &Path,
    width: u32,
    height: u32,
    layers: &[Layer],
) -> Result<(), ExportFailure> {
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    if layers.is_empty() {
        return Err(ExportFailure::Settings("no layers to write".into()));
    }
    let expected = width as usize * height as usize * 4;
    for layer in layers {
        if layer.rgba.len() != expected {
            return Err(ExportError::ImageSize {
                expected,
                found: layer.rgba.len(),
            }
            .into());
        }
    }
    let bytes = encode(width, height, layers)?;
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

/// One channel of the file: its full name and where its values come from.
struct Channel<'a> {
    name: String,
    layer: &'a Layer,
    slot: usize,
}

/// Builds the file in memory.
pub fn encode(width: u32, height: u32, layers: &[Layer]) -> Result<Vec<u8>, ExportFailure> {
    // Two layers with one name would write every channel twice.
    let mut names = HashSet::new();
    if let Some(layer) = layers
        .iter()
        .find(|layer| !names.insert(layer.name.as_str()))
    {
        return Err(ExportFailure::Settings(format!(
            "two layers have the name {}",
            layer.name
        )));
    }
    let mut channels: Vec<Channel<'_>> = Vec::with_capacity(layers.len() * 4);
    for layer in layers {
        for (suffix, slot) in SUFFIXES {
            channels.push(Channel {
                name: format!("{}.{suffix}", layer.name),
                layer,
                slot,
            });
        }
    }
    // The format asks for channels in alphabetical order.
    channels.sort_by(|left, right| left.name.cmp(&right.name));

    let header = header(width, height, &channels);
    let scanline_bytes = scanline_size(width, channels.len() * 4)?;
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
        for channel in &channels {
            for x in 0..width as usize {
                let value = channel.layer.rgba[(y * width as usize + x) * 4 + channel.slot];
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// The header: attributes, then the empty name that ends the list.
fn header(width: u32, height: u32, channels: &[Channel<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    attribute(&mut out, "channels", "chlist", &channel_list(channels));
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

fn channel_list(channels: &[Channel<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    for channel in channels {
        out.extend_from_slice(channel.name.as_bytes());
        out.push(0);
        out.extend_from_slice(&PIXEL_FLOAT.to_le_bytes());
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

/// Reads a multi-layer file back: the size and every layer, in file order.
pub fn read_exr_layers(path: &Path) -> Result<(u32, u32, Vec<Layer>), ExportFailure> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode(&bytes)
}

/// Parses a multi-layer file in memory.
pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<Layer>), ExportFailure> {
    let file = ExrFile::parse(bytes)?;
    // Group the channels by the part before the last dot.
    let mut layers: Vec<Layer> = Vec::new();
    let mut slots: Vec<(usize, usize)> = Vec::new();
    for channel in &file.channels {
        let Some((layer, suffix)) = channel.name.rsplit_once('.') else {
            return Err(bad(&format!("channel {} has no layer", channel.name)));
        };
        let Some((_, slot)) = SUFFIXES.iter().find(|(name, _)| *name == suffix) else {
            return Err(bad(&format!("unknown channel suffix {suffix}")));
        };
        let index = match layers.iter().position(|entry| entry.name == layer) {
            Some(index) => index,
            None => {
                layers.push(Layer {
                    name: layer.to_string(),
                    rgba: vec![0.0; file.rgba_len],
                });
                layers.len() - 1
            }
        };
        slots.push((index, *slot));
    }
    let width = file.width as usize;
    file.values(|channel, x, y, value| {
        let (layer, slot) = slots[channel];
        layers[layer].rgba[(y * width + x) * 4 + slot] = value;
    })?;
    Ok((file.width, file.height, layers))
}
