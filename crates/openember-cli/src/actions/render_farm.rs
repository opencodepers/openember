//! `render`: headless render farm frames from an `.ember` project.
//!
//! Two ways to call it:
//!
//! ```text
//! openember-cli render --project x.ember --frame 0..120 --out dir --format png
//! openember-cli render --project x.ember --sequence seq.json --out dir --format png
//! openember-cli render --job job.json
//! ```
//!
//! The run simulates from frame 0 up to each target frame with a fixed
//! `1 / frame_rate` step. It uses the GPU device when one is available and a
//! deterministic CPU fallback when no adapter can be created. The same project
//! and job on the same backend give the same PNG bytes.

use std::path::{Path, PathBuf};
use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Volume};
use openember_gpu::{ColliderField, FieldSource, ForceSpec, GpuSolver, HeadlessGpu, MaskField};
use openember_graph::{
    ColliderParams, CompiledForce, CompiledGraph, EmitterSource, ForceKind, MaskGrid, Project,
    Timeline, apply_masks, emitter_fields_over, force_scale, mask_fields,
    volume_forces::apply_volume_forces,
};
use openember_io::export::exr::{Layer, write_exr_layers, write_exr_rgba_with_depth};
use openember_io::export::{Aov, expand_aovs, naming};
use openember_io::{VDB_MAX_AXIS, density_front, write_rgba_png, write_vdb};
use openember_render::{
    LookSettings, Pass, RenderSettings, SpriteInstance, VolumeRenderer, render_frame_to_buffer,
};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;
use crate::sim;

use super::{Output, export_error};

const DEFAULT_WIDTH: u32 = 512;
const DEFAULT_HEIGHT: u32 = 288;
const DEFAULT_PATTERN: &str = "{name}_{frame:04}.{ext}";
const DEFAULT_BIT_DEPTH: u32 = 32;
const DEFAULT_FOV: f32 = 42.0;
const MAX_FRAMES: usize = 100_000;

/// PNG pixels and, for EXR, linear float pixels.
type ImagePixels = (Option<Vec<u8>>, Option<Vec<f32>>);
/// Image pixels plus the volume a frame was rendered from, and the AOV images.
type GpuPixels = (
    Option<Vec<u8>>,
    Option<Vec<f32>>,
    Volume,
    Vec<(Aov, Vec<u8>)>,
    Vec<(String, Vec<f32>)>,
);

/// One supported output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Png,
    Exr,
    ExrLayers,
    Vdb,
}

impl Format {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "exr" => Some(Self::Exr),
            "exr-layers" | "exr_layers" => Some(Self::ExrLayers),
            "vdb" => Some(Self::Vdb),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Exr => "exr",
            Self::ExrLayers => "exr-layers",
            Self::Vdb => "vdb",
        }
    }
}

/// A camera pose. Yaw and pitch are radians, the same as in the project file.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Camera {
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

/// One camera key of a sequence or job file.
#[derive(Clone, Copy, Debug)]
struct CameraKey {
    frame: u32,
    yaw: Option<f32>,
    pitch: Option<f32>,
    zoom: Option<f32>,
}

/// Fields a job JSON file may hold. Paths in it are relative to its folder.
#[derive(Default)]
struct JobFields {
    project: Option<String>,
    sequence: Option<String>,
    out: Option<String>,
    format: Option<String>,
    resolution: Option<(u32, u32)>,
    frames: Option<Vec<u32>>,
    bit_depth: Option<u32>,
    samples: Option<u32>,
    name: Option<String>,
    pattern: Option<String>,
    camera: Option<Vec<CameraKey>>,
}

/// Fields a sequencer JSON file may hold.
#[derive(Default)]
struct SequenceFields {
    name: Option<String>,
    pattern: Option<String>,
    frames: Option<Vec<u32>>,
    resolution: Option<(u32, u32)>,
    camera: Option<Vec<CameraKey>>,
    bit_depth: Option<u32>,
    samples: Option<u32>,
}

/// Everything one render run needs after flags, job and sequence are merged.
struct Config {
    project_path: PathBuf,
    root: PathBuf,
    compiled: CompiledGraph,
    project: Project,
    targets: Vec<u32>,
    out_dir: PathBuf,
    format: Format,
    width: u32,
    height: u32,
    bit_depth: u32,
    samples: u32,
    /// Supersampling factor for PNG stills: the frame renders at this multiple
    /// and is box-filtered down to width x height.
    ssaa: u32,
    /// Ray-march step scale (0.25..4.0). Lower is faster and coarser.
    detail: f32,
    name: String,
    pattern: String,
    camera: Vec<CameraKey>,
    default_camera: Camera,
    /// Grid cells along one axis from `--res`, over the Render node tier.
    grid_override: Option<u32>,
    aovs: Vec<Aov>,
}

/// Runs the `render` command.
pub fn render_farm(parsed: &Parsed) -> Result<Output, CliError> {
    render_inner(parsed, None)
}

/// Runs the `render` command with an optional cube grid size override for
/// VDB output. The Blender bridge uses it so `--res` sets the VDB grid.
pub(super) fn render_with_grid(parsed: &Parsed, grid: u32) -> Result<Output, CliError> {
    render_inner(parsed, Some(grid))
}

fn render_inner(parsed: &Parsed, grid: Option<u32>) -> Result<Output, CliError> {
    let started = Instant::now();
    let mut config = build_config(parsed)?;
    config.grid_override = grid.or(config.grid_override);
    let json_mode = parsed.switch("--json");
    let started_frames = config.targets.len();
    std::fs::create_dir_all(&config.out_dir)
        .map_err(|error| CliError::io(&config.out_dir, error))?;

    let forced_cpu = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    let mut backend = "gpu";
    let mut device = String::new();
    let mut fallback = false;
    let mut note: Option<String> = None;
    let mut files: Vec<Value> = Vec::new();

    let gpu_attempt = if forced_cpu {
        Err("OPENEMBER_CPU=1: CPU fallback forced".to_string())
    } else {
        match openember_gpu::headless() {
            Ok(gpu) => {
                // Said before the solver takes its memory. The CPU fallback has
                // its own lower cap, so it needs no check.
                check_vdb_grid(&config, render_cells(&config))?;
                GpuRunner::new(gpu, &config)
            }
            Err(error) => Err(error.to_string()),
        }
    };

    match gpu_attempt {
        Ok(mut runner) => {
            device = format!(
                "{} | {:?} | {:?}",
                runner.gpu.adapter_info.name,
                runner.gpu.adapter_info.backend,
                runner.gpu.adapter_info.device_type
            );
            run_gpu(&mut runner, &config, json_mode, &mut files)?;
        }
        Err(reason) => {
            backend = "cpu";
            fallback = true;
            note = Some(format!(
                "{reason}; CPU fallback at {}^3 (emitters, masks, colliders, graph Volume Forces and particle sprites)",
                render_cells(&config).min(sim::CPU_FALLBACK_RES)
            ));
            run_cpu(&config, json_mode, &mut files)?;
        }
    }

    let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;
    let total_bytes: u64 = files
        .iter()
        .filter_map(|entry| entry.get("bytes").and_then(Value::as_u64))
        .sum();
    let mut text = format!(
        "rendered {} frame(s) of {} to {} as {} at {}x{} with {} backend in {elapsed_ms:.0} ms; {total_bytes} bytes",
        started_frames,
        config.project_path.display(),
        config.out_dir.display(),
        config.format.name(),
        config.width,
        config.height,
        backend
    );
    if let Some(note) = &note {
        text.push_str("; ");
        text.push_str(note);
    }
    let value = json!({
        "project": config.project_path,
        "root": config.root,
        "out": config.out_dir,
        "format": config.format.name(),
        "frames": config.targets,
        "frame_count": started_frames,
        "resolution": [config.width, config.height],
        "bit_depth": config.bit_depth,
        "samples": config.samples,
        "supersample": config.ssaa,
        "aovs": config.aovs.iter().map(|aov| aov.name()).collect::<Vec<_>>(),
        "files": files,
        "bytes": total_bytes,
        "backend": backend,
        "device": device,
        "fallback": fallback,
        "note": note,
        "elapsed_ms": elapsed_ms,
    });
    Ok(Output { text, value })
}

/// Merges CLI flags, a job file, a sequence file and project defaults.
fn build_config(parsed: &Parsed) -> Result<Config, CliError> {
    let job_path = parsed.flag("--job").map(PathBuf::from);
    let job_dir = job_path
        .as_ref()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let job = match &job_path {
        Some(path) => parse_job(path)?,
        None => JobFields::default(),
    };

    let cli_project = parsed.flag("--project").map(PathBuf::from);
    let project_path = if let Some(path) = cli_project {
        path
    } else if let Some(text) = &job.project {
        resolve_relative(job_dir.as_deref(), text)
    } else {
        return Err(CliError::usage(
            "render needs --project <x.ember> or --job <job.json> with a project",
        ));
    };
    if !project_path.is_file() {
        return Err(CliError::io(
            &project_path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "project file not found"),
        ));
    }
    let text = std::fs::read_to_string(&project_path)
        .map_err(|error| CliError::io(&project_path, error))?;
    let project = Project::parse_json(&text).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;
    let root = project_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let compiled = project
        .document
        .compile_with_root(&root)
        .map_err(|error| CliError::new("project", format!("project compile failed: {error}")))?;

    let cli_sequence = parsed.flag("--sequence").map(PathBuf::from);
    let sequence_path = if let Some(path) = cli_sequence {
        Some(path)
    } else {
        job.sequence
            .as_ref()
            .map(|text| resolve_relative(job_dir.as_deref(), text))
    };
    let sequence = match &sequence_path {
        Some(path) => parse_sequence(path)?,
        None => SequenceFields::default(),
    };

    let format_text = parsed
        .flag("--format")
        .map(str::to_owned)
        .or(job.format)
        .unwrap_or_else(|| "png".to_string());
    let format = Format::parse(&format_text).ok_or_else(|| {
        CliError::usage(format!(
            "unknown --format {format_text:?}; use png, exr or vdb"
        ))
    })?;

    let cli_resolution = match parsed.flag("--resolution") {
        Some(text) => Some(parse_resolution_text(text)?),
        None => None,
    };
    let (width, height) = cli_resolution
        .or(job.resolution)
        .or(sequence.resolution)
        .unwrap_or_else(|| project_resolution(&project));

    let cli_frame = match parsed.flag("--frame") {
        Some(text) => Some(parse_frames_text(text)?),
        None => None,
    };
    let raw_frames = cli_frame
        .or(job.frames)
        .or(sequence.frames)
        .unwrap_or_else(|| project_export_frames(&project));
    let mut targets = raw_frames;
    targets.sort_unstable();
    targets.dedup();
    if targets.is_empty() {
        return Err(CliError::usage("the frame range is empty"));
    }
    if targets.len() > MAX_FRAMES {
        return Err(CliError::usage(format!(
            "too many frames: {} (limit {MAX_FRAMES})",
            targets.len()
        )));
    }

    let cli_out = parsed.flag("--out").map(PathBuf::from);
    let out_dir = if let Some(path) = cli_out {
        path
    } else if let Some(text) = &job.out {
        resolve_relative(job_dir.as_deref(), text)
    } else {
        return Err(CliError::usage(
            "render needs --out <dir> or a job file with an out folder",
        ));
    };

    let bit_depth = parsed
        .flag("--bit-depth")
        .and_then(|text| text.parse::<u32>().ok())
        .or(job.bit_depth)
        .or(sequence.bit_depth)
        .or(
            (project.export.bit_depth == 16 || project.export.bit_depth == 32)
                .then_some(project.export.bit_depth),
        )
        .unwrap_or(DEFAULT_BIT_DEPTH);
    if matches!(format, Format::Exr | Format::ExrLayers) && bit_depth != 16 && bit_depth != 32 {
        return Err(CliError::usage(format!(
            "--bit-depth must be 16 or 32 for EXR, found {bit_depth}"
        )));
    }

    let samples = parsed
        .flag("--samples")
        .and_then(|text| text.parse::<u32>().ok())
        .or(job.samples)
        .or(sequence.samples)
        .unwrap_or(compiled.render.render_samples)
        .clamp(1, 1024);

    // 0.52.0: stills supersample. The Render node's own supersample is the
    // default and --ssaa overrides it; the factor is clamped to 1..4.
    let ssaa = parsed
        .flag("--ssaa")
        .and_then(|text| text.parse::<u32>().ok())
        .unwrap_or(compiled.render.supersample)
        .clamp(1, 4);
    let detail = parsed
        .flag("--detail")
        .and_then(|text| text.parse::<f32>().ok())
        .unwrap_or(1.0)
        .clamp(0.25, 4.0);

    let grid_override = match parsed.flag("--res") {
        Some(text) => Some(
            text.parse::<u32>()
                .ok()
                .filter(|cells| (1..=1024).contains(cells))
                .ok_or_else(|| CliError::usage("--res must be between 1 and 1024"))?,
        ),
        None => None,
    };

    let name = parsed
        .flag("--name")
        .map(str::to_owned)
        .or(job.name)
        .or(sequence.name)
        .or((!project.export.name.is_empty()).then_some(project.export.name.clone()))
        .or((!project.document.name.is_empty()).then_some(project.document.name.clone()))
        .unwrap_or_else(|| "frame".to_string());
    let pattern = job
        .pattern
        .or(sequence.pattern)
        .or((!project.export.pattern.trim().is_empty()).then_some(project.export.pattern.clone()))
        .unwrap_or_else(|| DEFAULT_PATTERN.to_string());
    if pattern.trim().is_empty() {
        return Err(CliError::usage("the output pattern is empty"));
    }
    let camera = job.camera.or(sequence.camera).unwrap_or_default();
    validate_camera(&camera)?;
    let default_camera = Camera {
        yaw: project.render.yaw,
        pitch: project.render.pitch,
        zoom: project.render.zoom,
    };
    let asked_aovs = parsed.repeated("--aov").to_vec();
    let expanded = expand_aovs(&asked_aovs).map_err(CliError::usage)?;
    let mut aovs: Vec<Aov> = expanded
        .iter()
        .filter_map(|name| Aov::from_name(name))
        .collect();
    if aovs.is_empty() && format == Format::ExrLayers {
        aovs = Aov::ALL[..10].to_vec();
    }

    let config = Config {
        project_path,
        root,
        compiled,
        project,
        targets,
        out_dir,
        format,
        width,
        height,
        bit_depth,
        samples,
        ssaa,
        detail,
        name,
        pattern,
        camera,
        default_camera,
        grid_override,
        aovs,
    };
    if let Some(name) = parsed.flag("--name") {
        check_name_flag(name, &config.pattern)?;
    }
    validate_output_names(&config)?;
    Ok(config)
}

/// Refuses a VDB run the writer cannot save before any step is simulated, and
/// names the setting that made the grid.
fn check_vdb_grid(config: &Config, cells: u32) -> Result<(), CliError> {
    if config.format != Format::Vdb || cells <= VDB_MAX_AXIS {
        return Ok(());
    }
    let cause = if config.grid_override.is_some() {
        "--res"
    } else {
        "the Render node render_resolution"
    };
    Err(CliError::new(
        "vdb",
        format!(
            "{cause} gives a {cells}^3 grid, but VDB output holds at most {VDB_MAX_AXIS}^3; pass --res {VDB_MAX_AXIS} or lower (the Simulation node uses {})",
            config.compiled.resolution
        ),
    ))
}

/// Refuses a `--name` that would not set the file name: one the pattern never
/// uses, or one whose braces would be read as pattern tokens.
fn check_name_flag(name: &str, pattern: &str) -> Result<(), CliError> {
    if name.contains(['{', '}']) {
        return Err(CliError::usage("--name must not contain { or }"));
    }
    if !pattern.contains("{name}") {
        return Err(CliError::usage(format!(
            "--name has no effect: the output pattern {pattern:?} has no {{name}}"
        )));
    }
    Ok(())
}

fn outside_error(name: &str) -> CliError {
    CliError::usage(format!(
        "the output name {name:?} leaves the output folder or has a part that ends in a dot or a space; use --out to choose another folder"
    ))
}

/// Rejects a pattern that leaves the output folder, or that gives two requested
/// frames the same file name.
fn validate_output_names(config: &Config) -> Result<(), CliError> {
    let mut seen = std::collections::BTreeSet::new();
    for &frame in &config.targets {
        let name = frame_name(config, frame);
        if !naming::stays_inside(&config.out_dir, &name) {
            return Err(outside_error(&name));
        }
        // AOV images are written beside the frame, under their own names.
        if config.format != Format::ExrLayers {
            for aov in &config.aovs {
                let name = aov_frame_name(config, frame, aov.name());
                if !naming::stays_inside(&config.out_dir, &name) {
                    return Err(outside_error(&name));
                }
            }
        }
        let path = config.out_dir.join(name);
        if !seen.insert(path.clone()) {
            return Err(CliError::usage(format!(
                "the output pattern gives the same file name for more than one frame: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Image size from the project export window, with safe fallbacks.
fn project_resolution(project: &Project) -> (u32, u32) {
    let width = if project.export.width == 0 {
        DEFAULT_WIDTH
    } else {
        project.export.width.min(16_384)
    };
    let height = if project.export.height == 0 {
        DEFAULT_HEIGHT
    } else {
        project.export.height.min(16_384)
    };
    (width, height)
}

/// Frame range from the project export window.
fn project_export_frames(project: &Project) -> Vec<u32> {
    let start = project.export.start.min(100_000);
    let end = project.export.end.min(100_000);
    if end < start {
        vec![start]
    } else {
        (start..=end).collect()
    }
}

fn resolve_relative(base: Option<&Path>, text: &str) -> PathBuf {
    let path = PathBuf::from(text);
    match (base, path.is_absolute()) {
        (Some(base), false) => base.join(path),
        _ => path,
    }
}

fn parse_job(path: &Path) -> Result<JobFields, CliError> {
    let text = std::fs::read_to_string(path).map_err(|error| CliError::io(path, error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        CliError::new(
            "job",
            format!("invalid job JSON {}: {error}", path.display()),
        )
    })?;
    let object = value.as_object().ok_or_else(|| {
        CliError::new(
            "job",
            format!("job file {} is not a JSON object", path.display()),
        )
    })?;
    let string = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    let number = |key: &str| {
        let value = object.get(key).and_then(Value::as_u64)?;
        Some(u32::try_from(value).unwrap_or(u32::MAX))
    };
    let frames = if let Some(value) = object.get("frame") {
        Some(parse_frames_value(value, "frame")?)
    } else if let Some(value) = object.get("frames") {
        Some(parse_frames_value(value, "frames")?)
    } else {
        None
    };
    let resolution = match object.get("resolution") {
        Some(value) => Some(parse_resolution_value(value, "resolution")?),
        None => None,
    };
    let camera = match object.get("camera") {
        Some(value) => Some(parse_camera(value)?),
        None => None,
    };
    Ok(JobFields {
        project: string("project"),
        sequence: string("sequence"),
        out: string("out"),
        format: string("format"),
        resolution,
        frames,
        bit_depth: number("bit_depth"),
        samples: number("samples"),
        name: string("name"),
        pattern: string("pattern"),
        camera,
    })
}

fn parse_sequence(path: &Path) -> Result<SequenceFields, CliError> {
    let text = std::fs::read_to_string(path).map_err(|error| CliError::io(path, error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        CliError::new(
            "sequence",
            format!("invalid sequence JSON {}: {error}", path.display()),
        )
    })?;
    let object = value.as_object().ok_or_else(|| {
        CliError::new(
            "sequence",
            format!("sequence file {} is not a JSON object", path.display()),
        )
    })?;
    let string = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    let number = |key: &str| {
        let value = object.get(key).and_then(Value::as_u64)?;
        Some(u32::try_from(value).unwrap_or(u32::MAX))
    };
    let frames = if let Some(value) = object.get("frames") {
        Some(parse_frames_value(value, "frames")?)
    } else if let Some(value) = object.get("frame") {
        Some(parse_frames_value(value, "frame")?)
    } else {
        None
    };
    let resolution = match object.get("resolution") {
        Some(value) => Some(parse_resolution_value(value, "resolution")?),
        None => None,
    };
    let mut name = string("name");
    let mut pattern = string("pattern");
    if let Some(output) = object.get("output") {
        match output {
            Value::String(text) => {
                if text.contains('{') || text.contains('.') {
                    pattern = Some(text.clone());
                } else {
                    name = Some(text.clone());
                }
            }
            Value::Object(fields) => {
                if let Some(text) = fields.get("name").and_then(Value::as_str) {
                    name = Some(text.to_owned());
                }
                if let Some(text) = fields.get("pattern").and_then(Value::as_str) {
                    pattern = Some(text.to_owned());
                }
            }
            _ => {
                return Err(CliError::new(
                    "sequence",
                    "sequence output must be a string or an object with name and pattern",
                ));
            }
        }
    }
    let camera = match object.get("camera") {
        Some(value) => Some(parse_camera(value)?),
        None => None,
    };
    Ok(SequenceFields {
        name,
        pattern,
        frames,
        resolution,
        camera,
        bit_depth: number("bit_depth"),
        samples: number("samples"),
    })
}

fn parse_camera(value: &Value) -> Result<Vec<CameraKey>, CliError> {
    let list = value
        .as_array()
        .ok_or_else(|| CliError::new("sequence", "camera must be an array of keyframes"))?;
    let mut keys = Vec::with_capacity(list.len());
    for entry in list {
        let object = entry
            .as_object()
            .ok_or_else(|| CliError::new("sequence", "each camera key must be an object"))?;
        let frame = object
            .get("frame")
            .and_then(Value::as_u64)
            .ok_or_else(|| CliError::new("sequence", "a camera key needs an integer frame"))?
            as u32;
        let float = |name: &str| -> Result<Option<f32>, CliError> {
            match object.get(name) {
                None | Some(Value::Null) => Ok(None),
                Some(value) => value.as_f64().map(|n| Some(n as f32)).ok_or_else(|| {
                    CliError::new(
                        "sequence",
                        format!("camera key {name} must be a number (frame {frame})"),
                    )
                }),
            }
        };
        keys.push(CameraKey {
            frame,
            yaw: float("yaw")?,
            pitch: float("pitch")?,
            zoom: float("zoom")?,
        });
    }
    Ok(keys)
}

fn validate_camera(keys: &[CameraKey]) -> Result<(), CliError> {
    for key in keys {
        for value in [key.yaw, key.pitch, key.zoom].into_iter().flatten() {
            if !value.is_finite() {
                return Err(CliError::new(
                    "sequence",
                    format!("camera key at frame {} is not finite", key.frame),
                ));
            }
        }
        if let Some(zoom) = key.zoom
            && zoom <= 0.0
        {
            return Err(CliError::new(
                "sequence",
                format!("camera zoom at frame {} must be above zero", key.frame),
            ));
        }
    }
    Ok(())
}

fn parse_frames_value(value: &Value, field: &str) -> Result<Vec<u32>, CliError> {
    match value {
        Value::String(text) => parse_frames_text(text),
        Value::Array(items) => {
            let mut frames = Vec::with_capacity(items.len());
            for item in items {
                let frame = item.as_u64().ok_or_else(|| {
                    CliError::new(
                        "frames",
                        format!("{field} must hold non-negative frame numbers"),
                    )
                })?;
                if frame > 1_000_000 {
                    return Err(CliError::new(
                        "frames",
                        format!("frame {frame} is too large"),
                    ));
                }
                frames.push(frame as u32);
            }
            if frames.is_empty() {
                return Err(CliError::new("frames", format!("{field} is empty")));
            }
            Ok(frames)
        }
        _ => Err(CliError::new(
            "frames",
            format!("{field} must be a range string like 0..120 or an array of frame numbers"),
        )),
    }
}

fn parse_frames_text(text: &str) -> Result<Vec<u32>, CliError> {
    let mut frames = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(CliError::usage(format!("invalid frame range {text:?}")));
        }
        let range = part.split_once("..").or_else(|| part.split_once('-'));
        let (start, end) = match range {
            Some((start, end)) => {
                let start = parse_frame_number(start, text)?;
                let end = parse_frame_number(end, text)?;
                if end < start {
                    return Err(CliError::usage(format!(
                        "frame range {part:?} ends before it starts"
                    )));
                }
                (start, end)
            }
            None => {
                let frame = parse_frame_number(part, text)?;
                (frame, frame)
            }
        };
        if frames.len() + (end - start + 1) as usize > MAX_FRAMES {
            return Err(CliError::usage(format!(
                "frame range {text:?} has more than {MAX_FRAMES} frames"
            )));
        }
        for frame in start..=end {
            frames.push(frame);
        }
    }
    if frames.is_empty() {
        return Err(CliError::usage(format!("invalid frame range {text:?}")));
    }
    Ok(frames)
}

fn parse_frame_number(text: &str, whole: &str) -> Result<u32, CliError> {
    let text = text.trim();
    let frame = text
        .parse::<u32>()
        .map_err(|_| CliError::usage(format!("invalid frame range {whole:?}")))?;
    if frame > 1_000_000 {
        return Err(CliError::usage(format!(
            "frame {frame} in {whole:?} is too large"
        )));
    }
    Ok(frame)
}

fn parse_resolution_value(value: &Value, field: &str) -> Result<(u32, u32), CliError> {
    match value {
        Value::String(text) => parse_resolution_text(text),
        Value::Array(items) if items.len() == 2 => {
            let width = items[0]
                .as_u64()
                .filter(|width| *width > 0)
                .ok_or_else(|| {
                    CliError::new("resolution", "resolution width must be a positive integer")
                })?;
            let height = items[1]
                .as_u64()
                .filter(|height| *height > 0)
                .ok_or_else(|| {
                    CliError::new("resolution", "resolution height must be a positive integer")
                })?;
            check_resolution(width.min(16_385) as u32, height.min(16_385) as u32)
        }
        _ => Err(CliError::new(
            "resolution",
            format!("{field} must be WIDTHxHEIGHT or [width, height]"),
        )),
    }
}

fn parse_resolution_text(text: &str) -> Result<(u32, u32), CliError> {
    let (width, height) = text
        .trim()
        .split_once(['x', 'X'])
        .ok_or_else(|| CliError::usage(format!("invalid resolution {text:?}; use WIDTHxHEIGHT")))?;
    let width: u32 = width
        .trim()
        .parse()
        .map_err(|_| CliError::usage(format!("invalid resolution {text:?}; use WIDTHxHEIGHT")))?;
    let height: u32 = height
        .trim()
        .parse()
        .map_err(|_| CliError::usage(format!("invalid resolution {text:?}; use WIDTHxHEIGHT")))?;
    check_resolution(width, height).map_err(|error| CliError::usage(error.message))
}

fn check_resolution(width: u32, height: u32) -> Result<(u32, u32), CliError> {
    if width == 0 || height == 0 {
        return Err(CliError::new(
            "resolution",
            "resolution sides must be at least 1",
        ));
    }
    if width > 16_384 || height > 16_384 {
        return Err(CliError::new(
            "resolution",
            "resolution sides must be at most 16384",
        ));
    }
    Ok((width, height))
}

/// The camera at `frame`: linearly between surrounding keys, clamped at ends.
fn camera_at(keys: &[CameraKey], frame: u32, base: Camera) -> Camera {
    if keys.is_empty() {
        return base;
    }
    let mut sorted = keys.to_vec();
    sorted.sort_by_key(|key| key.frame);
    let resolve = |key: &CameraKey| Camera {
        yaw: key.yaw.unwrap_or(base.yaw),
        pitch: key.pitch.unwrap_or(base.pitch),
        zoom: key.zoom.unwrap_or(base.zoom),
    };
    let first = resolve(&sorted[0]);
    if frame <= sorted[0].frame {
        return first;
    }
    let last = resolve(sorted.last().expect("non-empty"));
    if frame >= sorted.last().expect("non-empty").frame {
        return last;
    }
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if frame >= a.frame && frame <= b.frame {
            let ca = resolve(&a);
            let cb = resolve(&b);
            let span = (b.frame - a.frame) as f32;
            let t = if span <= 0.0 {
                0.0
            } else {
                (frame - a.frame) as f32 / span
            };
            return Camera {
                yaw: ca.yaw + (cb.yaw - ca.yaw) * t,
                pitch: ca.pitch + (cb.pitch - ca.pitch) * t,
                zoom: ca.zoom + (cb.zoom - ca.zoom) * t,
            };
        }
    }
    last
}

/// Expands `{name}`, `{frame}`, `{frame:0N}` and `{ext}` in a file pattern.
fn expand_pattern(pattern: &str, name: &str, frame: u32, ext: &str) -> String {
    let mut out = pattern.replace("{name}", name).replace("{ext}", ext);
    while let Some(start) = out.find("{frame") {
        let Some(relative_end) = out[start..].find('}') else {
            break;
        };
        let end = start + relative_end;
        let token = &out[start + 1..end];
        let replacement = if token == "frame" {
            frame.to_string()
        } else if let Some(spec) = token.strip_prefix("frame:0") {
            match spec.parse::<usize>() {
                Ok(width) => naming::padded(frame, width),
                Err(_) => frame.to_string(),
            }
        } else {
            frame.to_string()
        };
        out.replace_range(start..=end, &replacement);
    }
    if !pattern.contains("{ext}") && !out.to_ascii_lowercase().ends_with(&format!(".{ext}")) {
        out.push('.');
        out.push_str(ext);
    }
    out
}

fn frame_name(config: &Config, frame: u32) -> String {
    expand_pattern(&config.pattern, &config.name, frame, config.format.name())
}

fn frame_path(config: &Config, frame: u32) -> PathBuf {
    config.out_dir.join(frame_name(config, frame))
}

/// The pass one AOV renders.
fn aov_pass(aov: Aov) -> Pass {
    match aov {
        Aov::Beauty => Pass::Beauty,
        Aov::Emission => Pass::Emission,
        Aov::Density => Pass::Density,
        Aov::Temperature => Pass::Temperature,
        Aov::Velocity => Pass::Velocity,
        Aov::MotionVector => Pass::MotionVector,
        Aov::Depth => Pass::Depth,
        Aov::Normal => Pass::Normal,
        Aov::Shadow => Pass::Shadow,
        Aov::Scattering => Pass::Scattering,
        Aov::Fuel => Pass::Fuel,
        Aov::Pressure => Pass::Pressure,
        Aov::SixPoint => Pass::SixPoint,
    }
}

fn aov_frame_name(config: &Config, frame: u32, aov: &str) -> String {
    naming::aov_file_name(&config.pattern, &config.name, aov, frame)
}

fn aov_frame_path(config: &Config, frame: u32, aov: &str) -> PathBuf {
    config.out_dir.join(aov_frame_name(config, frame, aov))
}

fn progress(json_mode: bool, line: String) {
    if json_mode {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
}

/// Writes the image or volume for one frame and records its file entry.
#[allow(clippy::too_many_arguments)]
fn write_frame(
    config: &Config,
    frame: u32,
    path: &Path,
    width: u32,
    height: u32,
    rgba8: Option<&[u8]>,
    rgba32: Option<&[f32]>,
    layers: &[(String, Vec<f32>)],
    grid: Grid,
    volume: &Volume,
) -> Result<Value, CliError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| CliError::io(parent, error))?;
    }
    match config.format {
        Format::Png => {
            let pixels =
                rgba8.ok_or_else(|| CliError::new("render", "no PNG pixels were rendered"))?;
            write_rgba_png(path, width, height, pixels).map_err(export_error)?;
        }
        Format::Exr => {
            let mut values = if let Some(values) = rgba32 {
                values.to_vec()
            } else if let Some(pixels) = rgba8 {
                pixels.iter().map(|byte| f32::from(*byte) / 255.0).collect()
            } else {
                return Err(CliError::new("render", "no EXR pixels were rendered"));
            };
            let gain = 2f32.powf(config.render_exposure());
            if rgba32.is_some() {
                for (slot, value) in values.iter_mut().enumerate() {
                    if slot % 4 != 3 {
                        *value *= gain;
                    }
                }
            }
            write_exr_rgba_with_depth(path, width, height, &values, config.bit_depth)
                .map_err(|error| CliError::new("render", error.to_string()))?;
        }
        Format::ExrLayers => {
            let mut written: Vec<Layer> = Vec::new();
            let mut beauty = rgba32
                .map(|values| values.to_vec())
                .ok_or_else(|| CliError::new("render", "no EXR layers were rendered"))?;
            let gain = 2f32.powf(config.render_exposure());
            for (slot, value) in beauty.iter_mut().enumerate() {
                if slot % 4 != 3 {
                    *value *= gain;
                }
            }
            written.push(Layer {
                name: "beauty".to_string(),
                rgba: beauty,
            });
            for (name, values) in layers {
                if name == "beauty" {
                    continue;
                }
                written.push(Layer {
                    name: name.clone(),
                    rgba: values.clone(),
                });
            }
            write_exr_layers(path, width, height, &written)
                .map_err(|error| CliError::new("render", error.to_string()))?;
        }
        Format::Vdb => {
            write_vdb(path, &grid, volume).map_err(export_error)?;
        }
    }
    let bytes = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    Ok(json!({
        "frame": frame,
        "path": path,
        "bytes": bytes,
        "width": if config.format == Format::Vdb { grid.size[0] } else { width },
        "height": if config.format == Format::Vdb { grid.size[1] } else { height },
    }))
}

impl Config {
    /// Exposure of the Render node, for EXR linear radiance.
    fn render_exposure(&self) -> f32 {
        self.compiled.render.exposure.clamp(-20.0, 20.0)
    }
}

/// Runs the whole sequence on the headless GPU device.
fn run_gpu(
    runner: &mut GpuRunner,
    config: &Config,
    json_mode: bool,
    files: &mut Vec<Value>,
) -> Result<(), CliError> {
    let mut next_frame = 0u32;
    let started = Instant::now();
    for &target in &config.targets {
        while next_frame <= target {
            runner.step(next_frame)?;
            next_frame += 1;
        }
        let frame_started = Instant::now();
        let path = frame_path(config, target);
        let camera = camera_at(&config.camera, target, config.default_camera);
        let (rgba8, rgba32, volume, aov_images, layers) = runner.render(config, camera)?;
        let entry = write_frame(
            config,
            target,
            &path,
            config.width,
            config.height,
            rgba8.as_deref(),
            rgba32.as_deref(),
            &layers,
            runner.grid,
            &volume,
        )?;
        let bytes = entry.get("bytes").and_then(Value::as_u64).unwrap_or(0);
        progress(
            json_mode,
            format!(
                "frame {target}/{} {} {}x{} {} bytes {:.0} ms",
                config.targets.last().copied().unwrap_or(target),
                config.format.name(),
                config.width,
                config.height,
                bytes,
                frame_started.elapsed().as_secs_f64() * 1_000.0
            ),
        );
        files.push(entry);
        for (aov, pixels) in &aov_images {
            let aov_path = aov_frame_path(config, target, aov.name());
            if let Some(parent) = aov_path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent).map_err(|error| CliError::io(parent, error))?;
            }
            write_rgba_png(&aov_path, config.width, config.height, pixels).map_err(export_error)?;
            let bytes = std::fs::metadata(&aov_path)
                .map(|meta| meta.len())
                .unwrap_or(0);
            files.push(json!({
                "frame": target,
                "path": aov_path,
                "bytes": bytes,
                "width": config.width,
                "height": config.height,
                "aov": aov.name(),
            }));
        }
    }
    let elapsed = started.elapsed().as_secs_f64() * 1_000.0;
    progress(
        json_mode,
        format!(
            "done: {} frame(s) in {elapsed:.0} ms on gpu",
            config.targets.len()
        ),
    );
    Ok(())
}

/// Cells along one axis for a headless render. The Render node owns the tier,
/// so a preset can preview at 128³ and still publish at 256³.
fn render_cells(config: &Config) -> u32 {
    config
        .grid_override
        .unwrap_or(config.compiled.render.render_resolution)
        .clamp(1, 1024)
}

/// A GPU project run: solver on device, look mapped from the Render node.
struct GpuRunner {
    gpu: HeadlessGpu,
    solver: GpuSolver,
    renderer: VolumeRenderer,
    grid: Grid,
    sim: SimParams,
    emitters: Vec<EmitterSource>,
    forces: Vec<CompiledForce>,
    mask_grids: Vec<MaskGrid>,
    force_scale: f32,
    colliders: Vec<SolidField>,
    timeline: Timeline,
    look: LookSettings,
    render: RenderSettings,
    pass: Pass,
    /// Simulation time of the last solved frame, in seconds, for sprites.
    sprite_time: f32,
}

impl GpuRunner {
    fn new(gpu: HeadlessGpu, config: &Config) -> Result<Self, String> {
        let resolution = render_cells(config);
        let grid = sim::grid(resolution);
        let solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid)
            .map_err(|error| error.to_string())?;
        let renderer =
            VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
                .map_err(|error| error.to_string())?;
        let compiled = &config.compiled;
        let pass = Pass::from_name(compiled.render.pass_name()).unwrap_or_default();
        // The same look mapping the viewport and export use: the Render node
        // plus every Scene node wired into it (lights, camera, sky, ground,
        // shade, tone curve and volume lights), so the farm matches the app.
        let mut look = crate::look_map::look_from(&compiled.render);
        crate::scene_map::apply(&config.project.document.graph, &mut look);
        look.pass = pass.id();
        look.quality = 1;
        // Camera keys of a sequence or job drive the camera, so the saved
        // showcase camera steps aside for them.
        if !config.camera.is_empty() {
            look.camera_look_on = 0;
        }
        let render = RenderSettings {
            exposure: compiled.render.exposure,
            white_point: 8.0,
            bloom: compiled.render.bloom_strength,
            bloom_threshold: compiled.render.bloom_threshold,
            smoke_sigma: 5.0,
            emission: compiled.render.emission_strength,
            fire_threshold: compiled.render.blackbody_ramp_position,
            zoom: 1.0,
            detail: config.detail,
            solid: 0,
        };
        let colliders = load_colliders(grid, &compiled.colliders, &config.root)?;
        Ok(Self {
            gpu,
            solver,
            renderer,
            grid,
            sim: compiled.params,
            emitters: compiled.emitters.clone(),
            forces: compiled.forces.clone(),
            mask_grids: mask_fields(grid, &compiled.masks),
            force_scale: force_scale(&compiled.masks),
            colliders,
            timeline: config.project.document.timeline.clone(),
            look,
            render,
            pass,
            sprite_time: 0.0,
        })
    }

    fn step(&mut self, frame: u32) -> Result<(), CliError> {
        self.apply_keys(frame as f32);
        let time = frame as f32 * self.sim.dt;
        self.sprite_time = time;
        self.renderer.set_time(time);
        let fields = emitter_fields_over(
            self.grid,
            &self.emitters,
            &self.timeline,
            frame as f32,
            self.sim.substeps,
            time,
        );
        let source = FieldSource {
            min: fields.min,
            size: fields.size,
            density: &fields.density,
            temperature: &fields.temperature,
            velocity: &fields.velocity,
            weight: &fields.weight,
        };
        self.solver
            .inject_fields(&source)
            .map_err(|error| CliError::new("sim", error.to_string()))?;
        let masks: Vec<MaskField<'_>> = self
            .mask_grids
            .iter()
            .filter(|mask| mask.channels != 0)
            .map(|mask| MaskField {
                factor: &mask.factor,
                channels: mask.channels,
            })
            .collect();
        self.solver
            .apply_masks(&masks)
            .map_err(|error| CliError::new("sim", error.to_string()))?;
        let solid: Vec<ColliderField<'_>> = self.colliders.iter().map(SolidField::field).collect();
        self.solver
            .apply_colliders(&solid)
            .map_err(|error| CliError::new("sim", error.to_string()))?;
        let mut specs: Vec<ForceSpec> = self
            .forces
            .iter()
            .map(|force| force_spec(force, time, self.force_scale))
            .collect();
        for emitter in self
            .emitters
            .iter()
            .filter(|emitter| emitter.is_active(time))
        {
            let (min, max) = openember_graph::sample::bounds(&emitter.shape);
            let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
            for force in &emitter.forces {
                let mut regional = force.clone();
                regional.centre = emitter.shape.position;
                regional.size = size;
                regional.falloff = 0.6;
                specs.push(force_spec(&regional, time, self.force_scale));
            }
        }
        self.solver
            .step_with_forces(&self.sim, &specs)
            .map_err(|error| CliError::new("sim", error.to_string()))
    }

    /// Writes keyed simulation, render and camera values for one frame before
    /// the solver steps. The app samples the same timeline paths.
    fn apply_keys(&mut self, frame: f32) {
        let timeline = &self.timeline;
        if let Some(value) = timeline.value("sim.buoyancy", frame) {
            self.sim.buoyancy = value;
        }
        if let Some(value) = timeline.value("sim.vorticity", frame) {
            self.sim.vorticity = value;
        }
        for (axis, slot) in self.sim.gravity.iter_mut().enumerate() {
            if let Some(value) = timeline.value(&format!("sim.gravity[{axis}]"), frame) {
                *slot = value;
            }
        }
        if let Some(value) = timeline.value("sim.dt", frame)
            && value > 0.0
        {
            self.sim.dt = value;
        }
        if let Some(value) = timeline.value("sim.cooling", frame) {
            self.sim.cooling = value;
        }
        if let Some(value) = timeline.value("sim.turbulence", frame) {
            self.sim.turbulence = value;
        }
        if let Some(value) = timeline.value("render.exposure", frame) {
            self.render.exposure = value;
            self.look.exposure = value;
        }
        if let Some(value) = timeline.value("render.bloom_strength", frame) {
            self.render.bloom = value;
            self.look.bloom = value;
        }
        if let Some(value) = timeline.value("render.bloom_threshold", frame) {
            self.render.bloom_threshold = value;
            self.look.bloom_threshold = value;
        }
        if let Some(value) = timeline.value("render.smoke_sigma", frame) {
            self.render.smoke_sigma = value;
        }
        if let Some(value) = timeline.value("render.emission", frame) {
            self.render.emission = value;
        }
        if let Some(value) = timeline.value("render.fire_threshold", frame) {
            self.render.fire_threshold = value;
        }
        let sample = openember_graph::camera_keys::sample(timeline, frame);
        if sample.has_pose() {
            self.look.camera_look_on = 1;
            self.look.camera_look_space = 0;
            for axis in 0..3 {
                if let Some(value) = sample.position[axis] {
                    self.look.camera_look_position[axis] = value;
                }
                if let Some(value) = sample.target[axis] {
                    self.look.camera_look_at[axis] = value;
                }
            }
        }
        if let Some(fov) = sample.fov {
            self.look.camera_look_fov = fov;
        }
    }

    /// Returns the PNG pixels, the linear EXR pixels (when wanted) and the volume.
    fn render(&mut self, config: &Config, camera: Camera) -> Result<GpuPixels, CliError> {
        let volume = self
            .solver
            .read_volume()
            .map_err(|error| CliError::new("render", error.to_string()))?;
        let wants_image = config.format != Format::Vdb || !config.aovs.is_empty();
        if !wants_image {
            return Ok((None, None, volume, Vec::new(), Vec::new()));
        }
        let pressure = self
            .solver
            .pressure()
            .map_err(|error| CliError::new("render", error.to_string()))?;
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        self.renderer.set_look(self.look);
        self.renderer.set_pass(self.pass);
        let fov = if self.look.camera_look_fov > 0.0 {
            self.look.camera_look_fov
        } else {
            DEFAULT_FOV
        };
        self.renderer.set_fov_degrees(fov);
        self.renderer
            .set_volume(device, queue, self.grid, &volume)
            .map_err(|error| CliError::new("render", error.to_string()))?;
        self.renderer
            .set_aux(device, queue, self.grid, &volume.velocity, &pressure)
            .map_err(|error| CliError::new("render", error.to_string()))?;
        self.renderer.set_orbit(camera.yaw, camera.pitch);
        self.render.zoom = camera.zoom;
        let half = [
            self.grid.cell_size * self.grid.size[0] as f32 * 0.5,
            self.grid.cell_size * self.grid.size[1] as f32 * 0.5,
            self.grid.cell_size * self.grid.size[2] as f32 * 0.5,
        ];
        let sprites = if self.pass == Pass::Beauty {
            crate::sprite_map::sprites_of(
                &self.emitters,
                &self.forces,
                &config.compiled.colliders,
                Some(half),
                self.sprite_time,
                true,
            )
        } else {
            None
        };
        if let Some(list) = &sprites {
            self.renderer.set_sprites(device, queue, list);
        } else {
            self.renderer.clear_sprites();
        }
        let wants_layers = config.format == Format::ExrLayers;
        let hdr = config.format == Format::Exr || wants_layers;
        let supersample = if config.format == Format::Png {
            config.ssaa.max(1)
        } else {
            1
        };
        let render_width = config.width * supersample;
        let render_height = config.height * supersample;
        let (rgba8, radiance) = render_frame_to_buffer(
            device,
            queue,
            &mut self.renderer,
            render_width,
            render_height,
            &self.render,
            config.samples,
            hdr,
        )
        .map_err(|error| CliError::new("render", error.to_string()))?;
        let rgba8 = if supersample > 1 {
            downsample_rgba8(
                &rgba8,
                render_width,
                render_height,
                config.width,
                config.height,
            )
        } else {
            rgba8
        };
        let mut aov_images = Vec::new();
        let mut exr_layers: Vec<(String, Vec<f32>)> = Vec::new();
        let mut asked = config.aovs.clone();
        if wants_layers && asked.is_empty() && config.compiled.render.export_all_passes {
            asked = Aov::ALL.to_vec();
        }
        if !asked.is_empty() {
            // Each AOV reuses the same volume, camera and look settings and only
            // swaps the pass, so every image matches the beauty frame.
            self.renderer.set_age_gpu(device, self.solver.age_texture());
            let fuel = self
                .solver
                .read_fuel()
                .map_err(|error| CliError::new("render", error.to_string()))?;
            self.renderer
                .set_fuel(device, queue, self.grid, &fuel)
                .map_err(|error| CliError::new("render", error.to_string()))?;
            for aov in &asked {
                if wants_layers && *aov == Aov::Beauty {
                    continue;
                }
                let pass = aov_pass(*aov);
                self.look.pass = pass.id();
                self.renderer.set_look(self.look);
                self.renderer.set_pass(pass);
                self.renderer.set_orbit(camera.yaw, camera.pitch);
                self.render.zoom = camera.zoom;
                if pass == Pass::Beauty {
                    if let Some(list) = &sprites {
                        self.renderer.set_sprites(device, queue, list);
                    }
                } else {
                    self.renderer.clear_sprites();
                }
                let (pixels, values) = render_frame_to_buffer(
                    device,
                    queue,
                    &mut self.renderer,
                    config.width,
                    config.height,
                    &self.render,
                    config.samples,
                    wants_layers,
                )
                .map_err(|error| CliError::new("render", error.to_string()))?;
                if wants_layers {
                    exr_layers.push((aov.layer_name().to_string(), values.unwrap_or_default()));
                } else {
                    aov_images.push((*aov, pixels));
                }
            }
            // Put the renderer back on the beauty pass for the next frame.
            self.look.pass = self.pass.id();
            self.renderer.set_look(self.look);
            self.renderer.set_pass(self.pass);
            self.renderer.set_orbit(camera.yaw, camera.pitch);
            self.render.zoom = camera.zoom;
        }
        Ok((Some(rgba8), radiance, volume, aov_images, exr_layers))
    }
}

/// One collider as the solver takes it.
struct SolidField {
    solid: Vec<f32>,
    one_way: Option<[f32; 3]>,
    feel: (f32, f32, bool),
    gravity: f32,
}

impl SolidField {
    fn field(&self) -> ColliderField<'_> {
        ColliderField::new(&self.solid, self.one_way)
            .with_feel(self.feel.0, self.feel.1, self.feel.2)
            .with_gravity(self.gravity)
    }
}

fn load_colliders(
    grid: Grid,
    colliders: &[ColliderParams],
    root: &Path,
) -> Result<Vec<SolidField>, String> {
    let masks = openember_graph::colliders::voxelise(grid, colliders, Some(root))
        .map_err(|error| error.to_string())?;
    Ok(colliders
        .iter()
        .zip(masks)
        .map(|(collider, solid)| SolidField {
            solid,
            one_way: collider.one_way.then_some(collider.normal),
            feel: (collider.bounce, collider.friction, collider.kill_on_contact),
            gravity: collider.gravity,
        })
        .collect())
}

fn force_kind_code(kind: ForceKind) -> u32 {
    match kind {
        ForceKind::Turbulence => 0,
        ForceKind::Wind => 1,
        ForceKind::Vortex => 2,
        ForceKind::Drag => 3,
        ForceKind::Line => 4,
        ForceKind::Toroidal => 5,
        ForceKind::Point => 6,
        ForceKind::VectorField => 7,
        ForceKind::Vorticles => 8,
    }
}

/// One compiled force in the solver's layout, matching the app.
fn force_spec(force: &CompiledForce, time: f32, scale: f32) -> ForceSpec {
    ForceSpec {
        kind: force_kind_code(force.kind),
        mask: force.mask.bits(),
        octaves: force.octaves.clamp(1, 4),
        pull: force.pull,
        size: [force.size[0], force.size[1], force.size[2], force.falloff],
        strength: force.strength * scale,
        scale: force.scale,
        speed: force.speed,
        radius: force.radius,
        centre: [force.centre[0], force.centre[1], force.centre[2], 0.0],
        axis: [force.axis[0], force.axis[1], force.axis[2], 0.0],
        seed: force.seed,
        time,
        dt: 0.0,
        cell: 0.0,
        falloff_mode: force.falloff_mode.code(),
        region_kind: force.region.kind,
        vorticles: force.vorticles,
        spin: force.spin,
        length: force.length,
        swirl: force.swirl,
        vorticle_size: force.vorticle_size,
        pad2: 0.0,
        region_centre: [
            force.region.centre[0],
            force.region.centre[1],
            force.region.centre[2],
            0.0,
        ],
        region_size: [
            force.region.size[0],
            force.region.size[1],
            force.region.size[2],
            force.region.softness,
        ],
        region_axis: [
            force.region.axis[0],
            force.region.axis[1],
            force.region.axis[2],
            0.0,
        ],
    }
}

/// Wires the Volumetric Light nodes into the look, in the same order the app's
/// scene map uses. Other lights keep the look the Render node gives, so
/// existing CLI renders do not change.
fn apply_volume_lights(graph: &Graph, look: &mut LookSettings) {
    let Some(render) = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id)
    else {
        return;
    };
    let mut count = 0usize;
    for link in graph.links() {
        if link.to.node != render
            || link.to.pin.kind != PinKind::Scene
            || link.to.pin.direction != Direction::Input
            || count >= MAX_VOLUME_LIGHTS
        {
            continue;
        }
        let Some(node) = graph.node(link.from.node) else {
            continue;
        };
        let NodeKind::VolumeLight(light) = &node.kind else {
            continue;
        };
        if !light.enabled {
            continue;
        }
        look.volume_lights[count] = LookVolumeLight {
            enabled: true,
            directional: light.directional(),
            position: light.position,
            direction: light.unit_direction(),
            intensity: light.intensity.max(0.0),
            color: light.color,
            falloff: light.falloff.max(1.0e-3),
            angle: light.angle.clamp(0.0, 89.0),
            shadow_density: light.shadow_density.clamp(0.0, 4.0),
        };
        count += 1;
    }
}

/// The look the renderer uses for one Render node, copied from the app map.
fn look_from(params: &RenderParams) -> LookSettings {
    let mut look = LookSettings::fire();
    look.enabled = !params.legacy();
    look.ramp = ramp_by_name(&params.ramp);
    look.ramp_blackbody = u32::from(ramp_is_blackbody(&params.ramp));
    look.tonemap = match params.tonemap.as_str() {
        "filmic" => 1,
        "linear" => 2,
        "reinhard" => 3,
        _ => 0,
    };
    look.exposure = params.exposure;
    look.gamma = params.gamma;
    look.bloom = params.bloom_strength;
    look.bloom_threshold = params.bloom_threshold;
    look.dof_focus = params.dof_focus;
    look.dof_strength = params.dof_strength;
    look.background = u32::from(params.background == "gradient");
    look.background_top = params.background_top;
    look.background_bottom = params.background_bottom;
    for (slot, light) in look.lights.iter_mut().zip(params.used_lights()) {
        *slot = LookLight {
            position: light.position,
            radius: light.radius,
            color: light.color,
            strength: light.strength,
        };
    }
    look.iso_threshold = params.iso_threshold;
    look.shadows_on = u32::from(params.shadows);
    look.shadow_strength = params.shadow_strength;
    look.self_shadow = u32::from(params.self_shadow);
    look.self_shadow_strength = params.self_shadow_strength;
    look.self_shadow_distance = params.self_shadow_distance;
    look.smoke_absorption = params.smoke_absorption;
    look.scatter_on = u32::from(params.scattering);
    look.scatter_amount = params.scatter_amount;
    look.scatter_color = params.scatter_color;
    look.shade_albedo = params.scatter_albedo;
    look.scatter_anisotropy = params.scatter_anisotropy;
    look.light_steps = params.shadow_steps;
    look.multiple_scattering = params.multiple_scattering;
    look.emission_ramp_on = u32::from(params.emission_ramp_on);
    look.emission_source = u32::from(params.emission_source == "density");
    look.emission_ramp = params.emission_ramp;
    for (slot, stop) in look
        .emission_temperature_ramp
        .iter_mut()
        .zip(params.emission_temperature_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_temperature_count = params.emission_temperature_ramp.len().min(8) as u32;
    for (slot, stop) in look
        .emission_density_ramp
        .iter_mut()
        .zip(params.emission_density_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_density_count = params.emission_density_ramp.len().min(8) as u32;
    look.density_ramp_on = u32::from(params.density_ramp_on);
    look.density_ramp = params.density_ramp;
    let direction = params.key_direction;
    look.key_direction = if direction.iter().any(|value| *value != 0.0) {
        let length = (direction[0] * direction[0]
            + direction[1] * direction[1]
            + direction[2] * direction[2])
            .sqrt()
            .max(1.0e-5);
        [
            direction[0] / length,
            direction[1] / length,
            direction[2] / length,
        ]
    } else {
        direction_from_angles(params.light_azimuth, params.light_elevation)
    };
    look.key_color = if params.key_color.iter().any(|value| *value != 0.0) {
        params.key_color
    } else {
        kelvin_color(params.key_temperature)
    };
    look.ambient = params.ambient_light.max(0.0);
    look.ambient_color = if params.ambient_color.iter().any(|value| *value != 0.0) {
        params.ambient_color
    } else {
        kelvin_color(8000.0)
    };
    look.rim_on = u32::from(params.rim_on);
    look.rim_direction = direction_from_angles(params.rim_azimuth, params.rim_elevation);
    look.rim_color = kelvin_color(params.rim_temperature);
    look.rim_intensity = look.key_intensity * params.rim_ratio.max(0.0);
    look.stage_on = u32::from(params.stage_on);
    look.stage_ground_on = u32::from(params.stage_ground);
    look.stage_ground_color = params.stage_ground_color;
    look.stage_ground_roughness = params.stage_ground_roughness;
    look.stage_contact_shadow = params.stage_contact_shadow;
    look.stage_environment = params.stage_environment;
    // The saved 3/4 low showcase camera for headless renders.
    look.camera_look_on = u32::from(params.camera_on);
    look.camera_look_at = params.camera_target;
    look.camera_look_fov = params.camera_fov;
    look.camera_look_space = 1;
    look.camera_look_radius = params.camera_radius.max(0.05);
    look.camera_look_yaw = params.camera_yaw;
    look.camera_look_pitch = params.camera_pitch;
    look.quality = if params.render_quality == "draft" {
        0
    } else {
        1
    };
    look.vibrance = params.vibrance;
    look.brightness = params.brightness;
    look.saturation = params.saturation;
    look.swizzle = params.swizzle;
    look.vignette_width = params.vignette_width;
    look.vignette_offset = params.vignette_offset;
    look.vignette_roundness = params.vignette_roundness;
    look.vignette_intensity = params.vignette_intensity;
    look.dithering = params.dithering;
    look.style = params.style;
    look.pixel_size = params.pixel_size;
    look.quantize_levels = params.quantize_levels;
    look.bloom_radius = params.bloom_radius;
    look.alpha_blend = params.alpha_blend;
    look.emissive_alpha = params.emissive_alpha;
    look.invert_alpha = params.invert_alpha;
    look.shapes_rendering = params.shapes_rendering;
    look.shapes_masking = params.shapes_masking;
    look.invert_shapes_alpha = params.invert_shapes_alpha;
    look.volume_occlude_particles = params.volume_occlude_particles;
    look.particles_occlude_volume = params.particles_occlude_volume;
    look.render_volume = params.render_volume;
    look.render_particles = params.render_particles;
    look.smoke_range_min = params.smoke_range_min;
    look.smoke_range_max = params.smoke_range_max;
    look.flames_range_min = params.flames_range_min;
    look.flames_range_max = params.flames_range_max;
    look.temperature_range_min = params.temperature_range_min;
    look.temperature_range_max = params.temperature_range_max;
    look.depth_min = params.depth_min;
    look.depth_max = params.depth_max;
    look.mv_outer_blur = params.mv_outer_blur;
    look.mv_inner_blur = params.mv_inner_blur;
    look.render_fuel = params.render_fuel;
    look.fuel_min_limit = params.fuel_min_limit;
    look.fuel_density_scale = params.fuel_density_scale;
    look.fuel_range_min = params.fuel_range_min;
    look.fuel_range_max = params.fuel_range_max;
    look.fuel_color = params.fuel_color;
    look.motion_blur = params.motion_blur;
    look.motion_shutter = params.motion_shutter;
    look.motion_samples = params.motion_samples;
    look.fire_model = u32::from(params.physical_fire);
    look.fuel_burn_rate = params.fuel_burn_rate;
    look.soot_density = params.soot_density;
    look.soot_emission = params.soot_emission;
    look.blue_emission = params.blue_emission;
    look.blue_temperature = params.blue_temperature;
    look.temperature_min_k = params.temperature_min_k;
    look.temperature_max_k = params.temperature_max_k;
    look.detail_warp = params.detail_warp;
    look.scene_on = u32::from(params.scene_on);
    look.scene_checker = params.scene_checker;
    look.scene_ground_size = params.scene_ground_size;
    look.scene_fog = params.scene_fog;
    look.scene_ground_a = params.scene_ground_a;
    look.scene_ground_b = params.scene_ground_b;
    look.scene_horizon = params.scene_horizon;
    look.scene_sun = params.scene_sun;
    look.self_shadow_steps = params.self_shadow_steps;
    look.volumetric_shadow_intensity = params.volumetric_shadow_intensity;
    look.shapes_shadow_intensity = params.shapes_shadow_intensity;
    look.shadow_density_clamp = params.shadow_density_clamp;
    look.smoke_shadow_density = params.smoke_shadow_density;
    look.smoke_shadow_intensity = params.smoke_shadow_intensity;
    look.flames_contribution = params.flames_contribution;
    look.scattering_radius = params.scattering_radius;
    look.scattering_occlusion = params.scattering_occlusion;
    look.shadow_softness = params.shadow_softness;
    look.cloud_powder = params.cloud_powder;
    look.ao_active = params.ao_active;
    look.ao_intensity = params.ao_intensity;
    look.ao_radius = params.ao_radius;
    look.ao_direct_scale = params.ao_direct_scale;
    look.ao_direct_max = params.ao_direct_max;
    look.ao_emissive_scale = params.ao_emissive_scale;
    look.flames_min_limit = params.flames_min_limit;
    look.flames_density_scale = params.flames_density_scale;
    look.flames_opacity = params.flames_opacity;
    look.render_smoke = params.render_smoke;
    look.smoke_remap_temperature = params.smoke_remap_temperature;
    look.smoke_remap_min = params.smoke_remap_min;
    look.smoke_remap_max = params.smoke_remap_max;
    look.smoke_remap_ramp = params.smoke_remap_ramp;
    look.smoke_coloring = params.smoke_coloring;
    look.smoke_colour = params.smoke_colour;
    look.smoke_min_limit = params.smoke_min_limit;
    look.smoke_density_clamp = params.smoke_density_clamp;
    look.smoke_density_scale = params.smoke_density_scale;
    look.pass = Pass::from_name(params.pass_name()).unwrap_or_default().id();
    look
}

/// Box-filters an RGBA8 image rendered at a supersampled size down to the
/// output size. Every output pixel is the mean of its ss x ss block.
fn downsample_rgba8(
    source: &[u8],
    source_width: u32,
    source_height: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    if width == 0 || height == 0 || source_width < width || source_height < height {
        return source.to_vec();
    }
    let mut out = vec![0u8; (width * height * 4) as usize];
    let scale_x = source_width / width;
    let scale_y = source_height / height;
    let count = (scale_x * scale_y).max(1);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0u32; 4];
            for sy in 0..scale_y {
                for sx in 0..scale_x {
                    let px = x * scale_x + sx;
                    let py = y * scale_y + sy;
                    let at = ((py * source_width + px) * 4) as usize;
                    if at + 3 < source.len() {
                        for channel in 0..4 {
                            sum[channel] += u32::from(source[at + channel]);
                        }
                    }
                }
            }
            let at = ((y * width + x) * 4) as usize;
            for channel in 0..4 {
                out[at + channel] = ((sum[channel] + count / 2) / count) as u8;
            }
        }
    }
    out
}

/// Runs the whole sequence on the deterministic CPU fallback.
fn run_cpu(config: &Config, json_mode: bool, files: &mut Vec<Value>) -> Result<(), CliError> {
    if !config.aovs.is_empty() {
        return Err(CliError::new(
            "render",
            "--aov needs a GPU or software Vulkan adapter; the CPU fallback cannot render AOV passes",
        ));
    }
    let resolution = render_cells(config).clamp(1, sim::CPU_FALLBACK_RES);
    let grid = sim::grid(resolution);
    let solver = CpuSolver::new(grid).map_err(|error| CliError::new("sim", error.to_string()))?;
    let mut runner = CpuRunner {
        solver,
        grid,
        sim: config.compiled.params,
        emitters: config.compiled.emitters.clone(),
        forces: config.compiled.forces.clone(),
        force_scale: force_scale(&config.compiled.masks),
        masks: config.compiled.masks.clone(),
        colliders: load_colliders(grid, &config.compiled.colliders, &config.root)
            .map_err(|error| CliError::new("project", error))?,
        timeline: config.project.document.timeline.clone(),
        volume: sim::empty(grid),
        frame: 0,
        show_particles: {
            let mut look = crate::look_map::look_from(&config.compiled.render);
            crate::scene_map::apply(&config.project.document.graph, &mut look);
            look.render_particles > 0
        },
    };
    let started = Instant::now();
    for &target in &config.targets {
        while runner.frame <= target {
            runner.step()?;
        }
        let frame_started = Instant::now();
        let path = frame_path(config, target);
        let camera = camera_at(&config.camera, target, config.default_camera);
        let (rgba8, rgba32) = runner.render(config, camera)?;
        let entry = write_frame(
            config,
            target,
            &path,
            config.width,
            config.height,
            rgba8.as_deref(),
            rgba32.as_deref(),
            &[],
            grid,
            &runner.volume,
        )?;
        let bytes = entry.get("bytes").and_then(Value::as_u64).unwrap_or(0);
        progress(
            json_mode,
            format!(
                "frame {target}/{} {} {}x{} {} bytes {:.0} ms",
                config.targets.last().copied().unwrap_or(target),
                config.format.name(),
                config.width,
                config.height,
                bytes,
                frame_started.elapsed().as_secs_f64() * 1_000.0
            ),
        );
        files.push(entry);
    }
    let elapsed = started.elapsed().as_secs_f64() * 1_000.0;
    progress(
        json_mode,
        format!(
            "done: {} frame(s) in {elapsed:.0} ms on cpu",
            config.targets.len()
        ),
    );
    Ok(())
}

/// A CPU fallback run: no display, no adapter, deterministic bytes.
struct CpuRunner {
    solver: CpuSolver,
    grid: Grid,
    sim: SimParams,
    emitters: Vec<EmitterSource>,
    forces: Vec<CompiledForce>,
    force_scale: f32,
    masks: Vec<openember_graph::CompiledMask>,
    colliders: Vec<SolidField>,
    timeline: Timeline,
    volume: Volume,
    frame: u32,
    show_particles: bool,
}

impl CpuRunner {
    fn step(&mut self) -> Result<(), CliError> {
        let frame = self.frame;
        let time = frame as f32 * self.sim.dt;
        let mut fields = emitter_fields_over(
            self.grid,
            &self.emitters,
            &self.timeline,
            frame as f32,
            self.sim.substeps,
            time,
        );
        apply_masks(&mut fields, self.grid, &self.masks);
        let [nx, ny, nz] = self.grid.size;
        if !fields.size.contains(&0) {
            for z in 0..fields.size[2] {
                for y in 0..fields.size[1] {
                    for x in 0..fields.size[0] {
                        let cx = fields.min[0] + x;
                        let cy = fields.min[1] + y;
                        let cz = fields.min[2] + z;
                        if cx >= nx || cy >= ny || cz >= nz {
                            continue;
                        }
                        let source = x as usize
                            + fields.size[0] as usize
                                * (y as usize + fields.size[1] as usize * z as usize);
                        let index = (cx + nx * (cy + ny * cz)) as usize;
                        let w = fields.weight[source].clamp(0.0, 1.0);
                        self.volume.density[index] +=
                            (fields.density[source] - self.volume.density[index]) * w;
                        self.volume.temperature[index] +=
                            (fields.temperature[source] - self.volume.temperature[index]) * w;
                        for axis in 0..3 {
                            self.volume.velocity[index][axis] += (fields.velocity[source][axis]
                                - self.volume.velocity[index][axis])
                                * w;
                        }
                    }
                }
            }
        }
        for collider in &self.colliders {
            for (index, solid) in collider.solid.iter().enumerate() {
                if *solid > 0.5 {
                    self.volume.density[index] = 0.0;
                    self.volume.temperature[index] = 0.0;
                    self.volume.velocity[index] = [0.0; 3];
                }
            }
        }
        // Apply every graph Volume Force each substep, the same CPU port the
        // web build uses and the same rules as the GPU solver's force pass.
        // Emitter-pin forces of active emitters get the same regional box the
        // GPU runner gives them.
        let mut active_forces = self.forces.clone();
        for emitter in self
            .emitters
            .iter()
            .filter(|emitter| emitter.is_active(time))
        {
            let (min, max) = openember_graph::sample::bounds(&emitter.shape);
            let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
            for force in &emitter.forces {
                let mut regional = force.clone();
                regional.centre = emitter.shape.position;
                regional.size = size;
                regional.falloff = 0.6;
                active_forces.push(regional);
            }
        }
        let forces = &active_forces;
        let force_scale = self.force_scale;
        let cell = self.grid.cell_size;
        let size = [nx as usize, ny as usize, nz as usize];
        self.solver
            .step_with_substep_hook(&mut self.volume, &self.sim, |vol, dt| {
                let _ = apply_volume_forces(vol, forces, force_scale, time, dt, cell, size);
            })
            .map_err(|error| CliError::new("sim", error.to_string()))?;
        self.frame += 1;
        Ok(())
    }

    fn render(&self, config: &Config, camera: Camera) -> Result<ImagePixels, CliError> {
        if config.format == Format::Vdb {
            return Ok((None, None));
        }
        let rgba = density_front(&self.grid, &self.volume, config.width, config.height)
            .map_err(export_error)?;
        let _ = camera;
        let mut composed = compose_dark(&rgba);
        let half = [
            self.grid.cell_size * self.grid.size[0] as f32 * 0.5,
            self.grid.cell_size * self.grid.size[1] as f32 * 0.5,
            self.grid.cell_size * self.grid.size[2] as f32 * 0.5,
        ];
        let time = self.frame.saturating_sub(1) as f32 * self.sim.dt;
        if let Some(sprites) = crate::sprite_map::sprites_of(
            &self.emitters,
            &self.forces,
            &config.compiled.colliders,
            Some(half),
            time,
            self.show_particles,
        ) {
            draw_cpu_sprites(
                &mut composed,
                self.grid,
                &sprites,
                config.width,
                config.height,
            );
        }
        if config.format == Format::Png {
            return Ok((Some(composed), None));
        }
        let rgba32: Vec<f32> = composed
            .iter()
            .map(|byte| f32::from(*byte) / 255.0)
            .collect();
        Ok((None, Some(rgba32)))
    }
}

/// Draws particle sprites over the CPU fallback's front view as additive or
/// alpha-blended puffs. World positions are metres from the box centre, the
/// same coordinates the GPU sprite pass takes.
fn draw_cpu_sprites(
    image: &mut [u8],
    grid: Grid,
    sprites: &[SpriteInstance],
    width: u32,
    height: u32,
) {
    let box_w = (grid.cell_size * grid.size[0] as f32).max(1.0e-6);
    let box_h = (grid.cell_size * grid.size[1] as f32).max(1.0e-6);
    for sprite in sprites {
        if sprite.opacity <= 0.0 || sprite.brightness <= 0.0 || sprite.radius <= 0.0 {
            continue;
        }
        let u = sprite.position[0] / box_w + 0.5;
        let v = sprite.position[1] / box_h + 0.5;
        if !(-0.25..=1.25).contains(&u) || !(-0.25..=1.25).contains(&v) {
            continue;
        }
        let cx = u * width as f32;
        let cy = (1.0 - v) * height as f32;
        let radius = (sprite.radius / box_w * width as f32).clamp(0.75, 96.0);
        let x0 = (cx - radius).floor().max(0.0) as i32;
        let x1 = (cx + radius).ceil().min(width as f32 - 1.0) as i32;
        let y0 = (cy - radius).floor().max(0.0) as i32;
        let y1 = (cy + radius).ceil().min(height as f32 - 1.0) as i32;
        let opacity = sprite.opacity.clamp(0.0, 1.0);
        let gain = sprite.brightness * opacity;
        let colour = [
            (sprite.colour[0].clamp(0.0, 1.0) * gain).min(1.0),
            (sprite.colour[1].clamp(0.0, 1.0) * gain).min(1.0),
            (sprite.colour[2].clamp(0.0, 1.0) * gain).min(1.0),
        ];
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx) / radius;
                let dy = (py as f32 + 0.5 - cy) / radius;
                let distance = if sprite.roundness > 0.5 {
                    (dx * dx + dy * dy).sqrt()
                } else {
                    dx.abs().max(dy.abs())
                };
                if distance >= 1.0 {
                    continue;
                }
                let edge = (1.0 - distance).powf(1.0 + sprite.sharpness * 3.0);
                let coverage = opacity * edge;
                let offset = (px as usize + py as usize * width as usize) * 4;
                for channel in 0..3 {
                    let add = colour[channel] * edge;
                    let dst = f32::from(image[offset + channel]) / 255.0;
                    let blended = match (sprite.blend.round() as i32).clamp(0, 2) {
                        // Translucent: cover what is behind by opacity * edge.
                        0 => dst * (1.0 - coverage) + colour[channel] * edge,
                        // Translucent additive: fade behind by alpha, then add.
                        2 => dst * (1.0 - coverage) + add,
                        // Additive: add light only.
                        _ => dst + add,
                    };
                    image[offset + channel] = (blended.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
    }
}

/// Front-view RGBA over the same dark background as `render still`.
fn compose_dark(rgba: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; rgba.len()];
    for (source, target) in rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<4>().0)
    {
        let alpha = u32::from(source[3]);
        for channel in 0..3 {
            let over = u32::from(source[channel]) * alpha;
            let under = [18u32, 18, 22][channel] * (255 - alpha);
            target[channel] = ((over + under) / 255) as u8;
        }
        target[3] = 255;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sprite(position: [f32; 3], radius: f32) -> SpriteInstance {
        let mut sprite = SpriteInstance::new(position, radius, 0.5, 2.0, 1.0, 0.2);
        sprite.colour = [1.0, 0.5, 0.1];
        sprite.blend = 1.0;
        sprite
    }

    #[test]
    fn cpu_sprites_add_light_inside_their_radius_only() {
        let grid = Grid {
            size: [16, 16, 16],
            cell_size: 0.1,
        };
        let mut image = vec![0u8; 32 * 18 * 4];
        for pixel in image.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[18, 18, 22, 255]);
        }
        let centre = [0.0, 0.0, 0.0];
        let mut sprites = vec![sprite(centre, 0.3)];
        // A puff outside the box is clipped and changed nothing.
        sprites.push(sprite([9.0, 0.0, 0.0], 0.3));
        draw_cpu_sprites(&mut image, grid, &sprites, 32, 18);
        let middle = (16 + 9 * 32) * 4;
        assert!(image[middle] > 100, "centre lit: {}", image[middle]);
        assert!(image[middle + 1] > 40, "green from the sprite colour");
        let corner = 0;
        assert_eq!(&image[corner..corner + 3], &[18, 18, 22]);
    }

    #[test]
    fn a_force_spec_carries_the_mode_and_channel_mask() {
        let mut graph = openember_graph::Graph::default();
        let sim = graph
            .add_node(openember_graph::NodeKind::Simulation(Default::default()))
            .expect("sim");
        let force = graph
            .add_node(openember_graph::NodeKind::Force(
                openember_graph::ForceParams {
                    kind: ForceKind::Wind,
                    strength: 2.0,
                    ..Default::default()
                },
            ))
            .expect("force");
        graph
            .add_link(
                openember_graph::PinRef::new(
                    force,
                    openember_graph::Pin::output(openember_graph::PinKind::Force),
                ),
                openember_graph::PinRef::new(
                    sim,
                    openember_graph::Pin::input(openember_graph::PinKind::Force),
                ),
            )
            .expect("link");
        let compiled = openember_graph::Document::new("force", graph)
            .compile()
            .expect("compiles");
        let spec = force_spec(&compiled.forces[0], 1.0, 1.0);
        assert_eq!(spec.kind, force_kind_code(ForceKind::Wind));
        assert_eq!(spec.mask, compiled.forces[0].mask.bits());
        assert_eq!(spec.strength, 2.0);
    }
}
