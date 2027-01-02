//! Writes one [`Frame`] in the chosen format.

use std::path::{Path, PathBuf};

use super::{Aov, ExportFailure, ExportSettings, Format, Frame, exr, naming};
use crate::{
    VdbField, VdbFieldData, VdbTransform, canonical_fields, write_rgba_png,
    write_vdb_with_fields_transform, write_vdb_with_options_transform,
};

/// Extension of one format.
pub fn extension(format: Format) -> &'static str {
    super::manifest::extension_of(format)
}

/// Writes one frame. A flipbook is written once, from every frame.
pub fn write_frame(
    settings: &ExportSettings,
    frame: &Frame,
    path: &Path,
) -> Result<Vec<PathBuf>, ExportFailure> {
    match settings.format {
        Format::Png | Format::Animation => {
            write_rgba_png(path, frame.width, frame.height, &frame.rgba8)?
        }
        Format::Exr => {
            let rgba = linear(frame);
            exr::write_exr_rgba_with_depth(
                path,
                frame.width,
                frame.height,
                &rgba,
                settings.bit_depth,
            )?;
        }
        Format::ExrLayers => {
            let Some(layers) = frame.layers.as_ref() else {
                return Err(ExportFailure::Frames(
                    "a multi-layer EXR frame needs its layers".to_string(),
                ));
            };
            exr::write_exr_layers(path, frame.width, frame.height, layers)?;
        }
        Format::Vdb => {
            let (Some(volume), Some(grid)) = (frame.volume.as_ref(), frame.grid.as_ref()) else {
                return Err(ExportFailure::Frames(
                    "a VDB frame needs a volume and its grid".to_string(),
                ));
            };
            let fields = canonical_fields(&settings.vdb_fields);
            let zero_fuel;
            let fuel: &[f32] = match &frame.fuel {
                Some(values) => values,
                None if fields.contains(&VdbField::Fuel) => {
                    zero_fuel = vec![0.0; grid.cell_count()];
                    &zero_fuel
                }
                None => &[],
            };
            let zero_age;
            let age: &[f32] = match &frame.age {
                Some(values) if !values.is_empty() => values,
                _ if fields.contains(&VdbField::Age) => {
                    zero_age = vec![0.0; grid.cell_count()];
                    &zero_age
                }
                _ => &[],
            };
            let transform = VdbTransform {
                unit_scale: settings.vdb_unit_scale,
                up_axis: settings.vdb_up_axis,
            };
            write_vdb_with_fields_transform(
                path,
                grid,
                &VdbFieldData {
                    fields: &fields,
                    density: &volume.density,
                    temperature: &volume.temperature,
                    fuel,
                    age,
                    velocity: &volume.velocity,
                },
                settings.vdb_background,
                settings.vdb_compression,
                transform,
            )?;
            // Each extra grid of the node is a file of its own beside this
            // one, named after the grid and written at its own voxel size.
            let mut written = vec![path.to_path_buf()];
            for extra in &frame.extras {
                if !settings.extra_grids.iter().any(|name| name == &extra.name) {
                    continue;
                }
                let beside = path.with_file_name(format!(
                    "{}_{}.{}",
                    path.file_stem().unwrap_or_default().to_string_lossy(),
                    extra.name,
                    path.extension().unwrap_or_default().to_string_lossy()
                ));
                write_vdb_with_options_transform(
                    &beside,
                    &extra.grid,
                    &extra.volume,
                    settings.vdb_background,
                    settings.vdb_compression,
                    transform,
                )?;
                written.push(beside);
            }
            return Ok(written);
        }
        Format::Flipbook => {
            return Err(ExportFailure::Frames(
                "a flipbook is written from every frame at the end of the run".to_string(),
            ));
        }
        Format::Gif => {
            return Err(ExportFailure::Frames(
                "a GIF is written from every frame at the end of the run".to_string(),
            ));
        }
        Format::Mp4 => {
            return Err(ExportFailure::Frames(
                "an MP4 is written from every frame at the end of the run".to_string(),
            ));
        }
    }
    Ok(vec![path.to_path_buf()])
}

/// Writes the requested AOV images of one frame beside the beauty pass, each
/// as an 8-bit PNG. Returns the paths written, in AOV write order.
pub fn write_aovs(
    settings: &ExportSettings,
    frame: &Frame,
    folder: &Path,
    frame_number: u32,
) -> Result<Vec<(Aov, PathBuf)>, ExportFailure> {
    let mut written = Vec::new();
    for aov in settings.resolved_aovs() {
        let Some(image) = frame.aovs.iter().find(|image| image.name == aov.name()) else {
            return Err(ExportFailure::Frames(format!(
                "the frame has no {} AOV image",
                aov.name()
            )));
        };
        let path = folder.join(naming::aov_file_name(
            &settings.pattern,
            &settings.name,
            aov.name(),
            frame_number,
        ));
        write_rgba_png(&path, image.width, image.height, &image.rgba8)?;
        written.push((aov, path));
    }
    Ok(written)
}

/// Linear floats of a frame. Display bytes are raised with display gamma 2.2.
fn linear(frame: &Frame) -> Vec<f32> {
    if let Some(values) = &frame.rgba32 {
        return values.clone();
    }
    let mut out = Vec::with_capacity(frame.rgba8.len());
    for (index, &byte) in frame.rgba8.iter().enumerate() {
        if index % 4 == 3 {
            out.push(byte as f32 / 255.0);
        } else {
            out.push((byte as f32 / 255.0).powf(2.2));
        }
    }
    out
}
