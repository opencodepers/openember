//! `export flipbook` and `export vdb`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use openember_core::SimParams;
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};
use openember_io::{
    VDB_MAX_AXIS, VdbCompression, VdbFieldData, VdbTransform, VdbUpAxis, density_front,
    parse_vdb_fields, write_sheet_png, write_vdb_with_fields_transform,
};
use serde_json::json;

use crate::CliError;
use crate::parse::{Parsed, parse_range};
use crate::sim;

use super::{Output, backend_text, backend_value, export_error, read_scene};

/// Writes a flipbook atlas, its sidecar and a manifest, through the app exporter.
pub fn export_flipbook(parsed: &Parsed) -> Result<Output, CliError> {
    let (scene, scene_path) = read_scene(parsed.arg(0))?;
    let range_text = parsed.flag("--range").unwrap_or("1-120");
    let (start_frame, end_frame) = parse_range(range_text)
        .ok_or_else(|| CliError::usage(format!("invalid --range {range_text:?}")))?;
    let size = parsed.number("--size");
    if size == 0 {
        return Err(CliError::usage("--size must be at least 1"));
    }
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("flip"));
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let engine = sim::engine(&mut backend, grid)?;

    // The same exporter the app uses: an atlas, its sidecar and a manifest.
    let count = end_frame - start_frame + 1;
    let columns = match parsed.number("--columns") {
        0 => (count as f64).sqrt().ceil().max(1.0) as u32,
        value => value,
    };
    let rows = match parsed.number("--rows") {
        0 => count.div_ceil(columns),
        value => value,
    };
    let folder = out.parent().map(Path::to_path_buf).unwrap_or_default();
    let name = out
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "flip".to_string());
    let settings = ExportSettings {
        name,
        start: start_frame,
        end: end_frame,
        width: size,
        height: size,
        format: Format::Flipbook,
        pattern: "{name}.{ext}".to_string(),
        folder: if folder.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            folder
        },
        columns,
        rows,
        ..Default::default()
    };

    let start = Instant::now();
    let mut source = CliFrames {
        grid,
        engine,
        volume: sim::empty(grid),
        params: scene.sim.to_params(),
        explosion: scene.preset == "explosion",
        size,
        frame: 0,
        seeded: false,
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {})
        .map_err(|error| CliError::usage(error.to_string()))?;
    let bytes: u64 = outcome
        .files
        .iter()
        .map(|file| std::fs::metadata(file).map(|meta| meta.len()).unwrap_or(0))
        .sum();
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
    let atlas = outcome
        .files
        .iter()
        .find(|file| file.extension().is_some_and(|ext| ext == "png"))
        .cloned()
        .unwrap_or_else(|| outcome.folder.clone());

    let text = format!(
        "wrote {} file(s) for frames {start_frame}-{end_frame} from {} at {} in {elapsed:.0} ms; {bytes} bytes, {columns}x{rows} atlas in {}",
        outcome.files.len(),
        scene_path.display(),
        backend_text(&backend, res),
        outcome.folder.display()
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("scene".to_owned(), json!(scene_path));
    fields.insert("range".to_owned(), json!([start_frame, end_frame]));
    fields.insert("frames".to_owned(), json!(count));
    fields.insert("files".to_owned(), json!(outcome.files.len()));
    fields.insert("out".to_owned(), json!(outcome.folder));
    fields.insert("atlas".to_owned(), json!(atlas));
    fields.insert("columns".to_owned(), json!(columns));
    fields.insert("rows".to_owned(), json!(rows));
    fields.insert("frame_bytes".to_owned(), json!(bytes));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    Ok(Output { text, value })
}

/// Steps the command-line solver forward and renders each frame on demand.
struct CliFrames {
    grid: openember_core::Grid,
    engine: sim::Engine,
    volume: openember_core::Volume,
    params: SimParams,
    explosion: bool,
    size: u32,
    frame: u32,
    seeded: bool,
}

impl FrameSource for CliFrames {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        if !self.seeded {
            if self.explosion {
                sim::seed_explosion(&mut self.volume, self.grid);
            }
            for _ in 0..20 {
                if !self.explosion {
                    sim::inject_plume(&mut self.volume, self.grid, &self.params);
                }
                self.engine
                    .step(&mut self.volume, &self.params)
                    .map_err(|error| ExportFailure::Frames(error.message))?;
            }
            self.seeded = true;
        }
        while self.frame < index {
            if !self.explosion {
                sim::inject_plume(&mut self.volume, self.grid, &self.params);
            }
            self.engine
                .step(&mut self.volume, &self.params)
                .map_err(|error| ExportFailure::Frames(error.message))?;
            self.frame += 1;
        }
        let rgba = density_front(&self.grid, &self.volume, self.size, self.size)
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        Ok(Frame {
            width: self.size,
            height: self.size,
            rgba8: rgba,
            ..Default::default()
        })
    }
}

/// Writes a contact sheet of up to 16 frames spread over the run.
pub(super) fn write_sheet(path: &Path, tiles: &[Vec<u8>], size: u32) -> Result<(), CliError> {
    let picks: Vec<Vec<u8>> = picks(tiles.len())
        .into_iter()
        .map(|index| tiles[index].clone())
        .collect();
    write_sheet_png(path, &picks, size, size).map_err(export_error)
}

/// Up to 16 frames spread evenly over the run.
fn picks(len: usize) -> Vec<usize> {
    let count = len.min(16);
    if count == 0 {
        return Vec::new();
    }
    (0..count).map(|index| index * len / count).collect()
}

/// Parses `--frames`: `0..120`, `0-120`, or one number N meaning `0..N`.
fn parse_export_frames(text: &str) -> Option<(u32, u32)> {
    let text = text.trim();
    let pair = if let Some((start, end)) = text.split_once("..") {
        Some((start, end))
    } else {
        text.split_once('-')
    };
    if let Some((start, end)) = pair {
        let start: u32 = start.trim().parse().ok()?;
        let end: u32 = end.trim().parse().ok()?;
        return (end >= start && end <= 100_000).then_some((start, end));
    }
    let end: u32 = text.parse().ok()?;
    (end <= 100_000).then_some((0, end))
}

/// Writes selected simulation fields as OpenVDB files, one file per frame in
/// the range and one grid per selected field in each file. `--out out.vdb`
/// writes only the last frame to that file, keeping the old single-file form;
/// any other `--out` is a folder such as `out/`.
pub fn export_vdb(parsed: &Parsed) -> Result<Output, CliError> {
    let (scene, scene_path) = read_scene(parsed.arg(0))?;
    let out_text = parsed.flag("--out").unwrap_or("out");
    let out = PathBuf::from(out_text);
    let fields = parse_vdb_fields(
        parsed
            .flag("--fields")
            .unwrap_or("density,temperature,fuel,age,velocity"),
    )
    .map_err(CliError::usage)?;
    let frames_text = parsed.flag("--frames").unwrap_or("0..0");
    let (start_frame, end_frame) = parse_export_frames(frames_text).ok_or_else(|| {
        CliError::usage(format!(
            "invalid --frames {frames_text:?}; use a range like 0..120 or one frame number"
        ))
    })?;
    let compression = match parsed.flag("--compression") {
        Some(name) => VdbCompression::from_name(name).ok_or_else(|| {
            CliError::usage(format!(
                "unknown compression {name:?}; expected none, zip or blosc"
            ))
        })?,
        None => VdbCompression::None,
    };
    let unit_scale = match parsed.flag("--unit-scale") {
        None | Some("") => 1.0,
        Some(text) => {
            let value: f32 = text.trim().parse().map_err(|_| {
                CliError::usage(format!(
                    "invalid --unit-scale {text:?}; expected a positive number of metres per VDB unit"
                ))
            })?;
            if !value.is_finite() || value <= 0.0 {
                return Err(CliError::usage(
                    "--unit-scale must be a positive number of metres per VDB unit",
                ));
            }
            value
        }
    };
    let up_axis = match parsed.flag("--up-axis") {
        None | Some("") => VdbUpAxis::Y,
        Some(text) => VdbUpAxis::from_name(text).ok_or_else(|| {
            CliError::usage(format!("unknown --up-axis {text:?}; expected y or z"))
        })?,
    };
    let transform = VdbTransform {
        unit_scale,
        up_axis,
    };
    let single_file = out_text.to_ascii_lowercase().ends_with(".vdb") && !out.is_dir();
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    if res > VDB_MAX_AXIS {
        // Said before the frames are simulated, not after the last one.
        return Err(CliError::new(
            "vdb",
            format!(
                "VDB output holds at most {VDB_MAX_AXIS}^3 cells; pass --res {VDB_MAX_AXIS} or lower"
            ),
        ));
    }
    let mut engine = sim::engine(&mut backend, grid)?;
    let params = scene.sim.to_params();
    let explosion = scene.preset == "explosion";
    let mut volume = sim::empty(grid);
    if explosion {
        sim::seed_explosion(&mut volume, grid);
    }
    for _ in 0..20 {
        if !explosion {
            sim::inject_plume(&mut volume, grid, &params);
        }
        engine.step(&mut volume, &params)?;
    }
    let stem = scene_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("openember")
        .to_string();
    let started = Instant::now();
    let mut written: Vec<PathBuf> = Vec::new();
    let mut bytes = 0u64;
    let mut frame = 0u32;
    loop {
        let selected = frame >= start_frame && frame <= end_frame;
        let write_this = selected && (!single_file || frame == end_frame);
        if write_this {
            let fuel = engine.read_fuel()?;
            let age = engine.read_age()?;
            let path = if single_file {
                out.clone()
            } else {
                out.join(format!("{stem}_{frame:04}.vdb"))
            };
            write_vdb_with_fields_transform(
                &path,
                &grid,
                &VdbFieldData {
                    fields: &fields,
                    density: &volume.density,
                    temperature: &volume.temperature,
                    fuel: &fuel,
                    age: &age,
                    velocity: &volume.velocity,
                },
                0.0,
                compression,
                transform,
            )
            .map_err(export_error)?;
            bytes += std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            written.push(path);
        }
        if frame == end_frame {
            break;
        }
        if !explosion {
            sim::inject_plume(&mut volume, grid, &params);
        }
        engine.step(&mut volume, &params)?;
        frame += 1;
    }
    let elapsed = started.elapsed().as_secs_f64() * 1.0e3;
    let grid_names: Vec<&str> = fields.iter().map(|field| field.name()).collect();
    let text = format!(
        "wrote {} VDB file(s) ({} bytes) for frames {start_frame}..{end_frame} with grids {} to {} from {} at {} in {elapsed:.0} ms",
        written.len(),
        bytes,
        grid_names.join(", "),
        out.display(),
        scene_path.display(),
        backend_text(&backend, res)
    );
    let mut value = backend_value(&backend, res);
    let object = value.as_object_mut().expect("object");
    object.insert("scene".to_owned(), json!(scene_path));
    object.insert("out".to_owned(), json!(out));
    object.insert("bytes".to_owned(), json!(bytes));
    object.insert("frame_range".to_owned(), json!([start_frame, end_frame]));
    object.insert("frames".to_owned(), json!(written.len()));
    object.insert("fields".to_owned(), json!(grid_names));
    object.insert("grids".to_owned(), json!(grid_names));
    object.insert(
        "grid".to_owned(),
        json!({ "size": grid.size, "cell_size": grid.cell_size }),
    );
    object.insert("compression".to_owned(), json!(compression.name()));
    object.insert("unit_scale".to_owned(), json!(unit_scale));
    object.insert("up_axis".to_owned(), json!(up_axis.name()));
    object.insert("files".to_owned(), json!(written));
    object.insert("elapsed_ms".to_owned(), json!(elapsed));
    Ok(Output { text, value })
}
