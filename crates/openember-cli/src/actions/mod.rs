//! What each table command does.
//!
//! One file per group of commands: `presets`, `sim_cmds`, `export`, `render`,
//! `bench` and `doctor`. They share the small helpers below.

mod bench;
mod blender;
mod curves;
mod doctor;
mod domains;
mod emitters;
mod export;
mod graph;
mod keys;
mod node;
mod particle_export;
mod presets;
mod prof;
mod project;
mod queue;
mod render;
mod render_farm;
mod render_settings;
mod sim_cmds;
mod timeline;
mod variations;
mod vdb;

use std::path::PathBuf;

use openember_io::{ExportError, Scene};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;
use crate::sim::Backend;

pub use presets::preset_scene;

/// One command result: a text line for humans and a JSON object for agents.
pub struct Output {
    /// Text mode output.
    pub text: String,
    /// JSON mode fields, merged under `version`, `command` and `ok`.
    pub value: Value,
}

/// Runs a parsed command.
pub fn dispatch(parsed: &Parsed) -> Result<Output, CliError> {
    match parsed.spec.name {
        "doctor" => doctor::doctor(),
        "new" => presets::new(parsed),
        "open" => project::open(parsed),
        "save" => project::save(parsed),
        "recent list" => project::recent_list(parsed),
        "preset load" => project::preset_load(parsed),
        "run" => sim_cmds::run(parsed),
        "variations plan" => variations::plan(parsed),
        "variations run" => variations::run(parsed),
        "step" => sim_cmds::step(parsed),
        "set" => sim_cmds::set(parsed),
        "export vdb" => export::export_vdb(parsed),
        "import vdb" => vdb::import_vdb(parsed),
        "vdb" => vdb::vdb(parsed),
        "export flipbook" => export::export_flipbook(parsed),
        "export particles" => particle_export::export_particles(parsed),
        "key set" => keys::set(parsed),
        "key list" => keys::list(parsed),
        "key edit" => keys::edit(parsed),
        "key remove" => keys::remove(parsed),
        "timeline show" => timeline::show(parsed),
        "timeline edit" => timeline::edit(parsed),
        "render still" => render::render_still(parsed),
        "render settings" => render_settings::render_settings(parsed),
        "render animation" => queue::render_animation(parsed),
        "render" => render_farm::render_farm(parsed),
        "queue add" => queue::add(parsed),
        "queue list" => queue::list(parsed),
        "queue start" => queue::start(parsed),
        "queue status" => queue::status(parsed),
        "queue cancel" => queue::cancel(parsed),
        "blender" => blender::blender(parsed),
        "emitters" => emitters::emitters(parsed),
        "curves" => curves::curves(parsed),
        "node" => node::node(parsed),
        "graph tree" => graph::tree(parsed),
        "domains list" => domains::list(parsed),
        "domains set" => domains::set(parsed),
        "params" => doctor::params(),
        "preset list" => presets::preset_list(),
        "preset apply" => presets::preset_apply(parsed),
        "benchmark" => bench::benchmark(parsed),
        "bench" => bench::bench(parsed),
        "profile" => prof::profile(parsed),
        other => Err(CliError::usage(format!("command {other} has no handler"))),
    }
}

/// Reads the scene named by the first argument.
fn read_scene(path: Option<&str>) -> Result<(Scene, PathBuf), CliError> {
    let path = path.ok_or_else(|| CliError::usage("a scene path is required"))?;
    let path = PathBuf::from(path);
    let scene = openember_io::load_scene(&path).map_err(export_error)?;
    Ok((scene, path))
}

/// Turns an export failure into a CLI error with a stable code.
fn export_error(error: ExportError) -> CliError {
    let code = match &error {
        ExportError::SceneVersion { .. } => "version",
        ExportError::UnknownPreset { .. } => "unknown_preset",
        ExportError::Read { .. } | ExportError::Write { .. } => "io",
        ExportError::Json { .. } => "scene",
        ExportError::VdbRead { .. }
        | ExportError::VdbDecode { .. }
        | ExportError::VdbUnsupported { .. } => "vdb",
        _ => "export",
    };
    CliError::new(code, error.to_string())
}

/// The adapter record every JSON result carries.
pub(crate) fn adapter_value(backend: &Backend) -> Value {
    match &backend.adapter {
        Some(adapter) => json!({
            "name": adapter.name,
            "vendor": adapter.vendor,
            "device": adapter.device,
            "driver": adapter.driver,
            "driver_info": adapter.driver_info,
            "backend": adapter.backend,
            "device_type": adapter.device_type,
        }),
        None => Value::Null,
    }
}

/// The backend fields every JSON result carries.
fn backend_value(backend: &Backend, res: u32) -> Value {
    let adapter = backend.adapter.as_ref();
    json!({
        "backend": backend.name,
        "device": backend.device,
        "fallback": backend.fallback,
        "note": backend.note,
        "res": res,
        "voxels": u64::from(res).pow(3),
        "adapter": adapter_value(backend),
        "adapter_name": adapter.map(|a| a.name.clone()),
        "driver": adapter.map(|a| a.driver.clone()),
        "driver_info": adapter.map(|a| a.driver_info.clone()),
        "graphics_backend": adapter.map(|a| a.backend.clone()),
        "device_type": adapter.map(|a| a.device_type.clone()),
    })
}

/// The backend sentence every text result carries.
fn backend_text(backend: &Backend, res: u32) -> String {
    let mut text = format!("{}^3 on {} ({})", res, backend.name, backend.device);
    if let Some(note) = &backend.note {
        text.push_str("; ");
        text.push_str(note);
    }
    text
}

/// Applies the solver tuning flags shared by `run` and `benchmark` to a
/// mutable set of simulation fields, described by closures.
pub(crate) fn apply_solver_flags(
    parsed: &Parsed,
    sim: &mut openember_core::SimParams,
) -> Result<(), CliError> {
    if let Some(text) = parsed.flag("--projection") {
        let preset = openember_core::ProjectionPreset::parse(text).ok_or_else(|| {
            CliError::usage(format!(
                "--projection must be fast, balanced or quality, got {text:?}"
            ))
        })?;
        sim.pressure_iterations = preset.iterations();
        sim.projection_relax = preset.relax();
    }
    if let Some(text) = parsed.flag("--pressure-iterations") {
        let value: u32 = text.parse().map_err(|_| {
            CliError::usage("--pressure-iterations needs a whole number from 1 to 128")
        })?;
        sim.pressure_iterations = openember_core::clamp_pressure_iterations(value);
    }
    if let Some(text) = parsed.flag("--projection-relax") {
        let value = parse_tuning_f32("--projection-relax", text)?;
        if !(0.1..=1.0).contains(&value) {
            return Err(CliError::usage(
                "--projection-relax must be from 0.1 to 1.0",
            ));
        }
        sim.projection_relax = value;
    }
    if let Some(text) = parsed.flag("--advection") {
        let scheme = openember_core::AdvectionScheme::parse(text).ok_or_else(|| {
            CliError::usage(format!(
                "--advection must be semi-lagrangian, mac-cormack or rk4, got {text:?}"
            ))
        })?;
        sim.mac_cormack = scheme.mac_cormack();
        sim.rk4 = scheme.rk4();
    }
    if parsed.switch("--mac-cormack") && parsed.switch("--no-mac-cormack") {
        return Err(CliError::usage(
            "--mac-cormack and --no-mac-cormack cannot be used together",
        ));
    }
    if parsed.switch("--mac-cormack") {
        sim.mac_cormack = true;
    }
    if parsed.switch("--no-mac-cormack") {
        sim.mac_cormack = false;
    }
    if let Some(text) = parsed.flag("--subgrid-strength") {
        let value = parse_tuning_f32("--subgrid-strength", text)?;
        if !(0.0..=2.0).contains(&value) {
            return Err(CliError::usage("--subgrid-strength must be from 0 to 2"));
        }
        sim.subgrid_strength = value;
    }
    if let Some(text) = parsed.flag("--subgrid-scale") {
        let value = parse_tuning_f32("--subgrid-scale", text)?;
        if !(0.1..=4.0).contains(&value) {
            return Err(CliError::usage("--subgrid-scale must be from 0.1 to 4"));
        }
        sim.subgrid_scale = value;
    }
    if let Some(text) = parsed.flag("--subgrid-octaves") {
        let value: u32 = text
            .parse()
            .map_err(|_| CliError::usage("--subgrid-octaves needs a whole number from 1 to 4"))?;
        if !(1..=4).contains(&value) {
            return Err(CliError::usage("--subgrid-octaves must be from 1 to 4"));
        }
        sim.subgrid_octaves = value;
    }
    if parsed.switch("--adaptive-substeps") && parsed.switch("--no-adaptive-substeps") {
        return Err(CliError::usage(
            "--adaptive-substeps and --no-adaptive-substeps cannot be used together",
        ));
    }
    if parsed.switch("--adaptive-substeps") {
        sim.adaptive_substeps = true;
    }
    if parsed.switch("--no-adaptive-substeps") {
        sim.adaptive_substeps = false;
    }
    if let Some(text) = parsed.flag("--cfl") {
        let value = parse_tuning_f32("--cfl", text)?;
        if !(0.01..=2.0).contains(&value) {
            return Err(CliError::usage("--cfl must be from 0.01 to 2.0"));
        }
        sim.cfl = value;
    }
    if let Some(text) = parsed.flag("--max-substeps") {
        let value: u32 = text
            .parse()
            .map_err(|_| CliError::usage("--max-substeps needs a whole number from 1 to 64"))?;
        if !(1..=64).contains(&value) {
            return Err(CliError::usage("--max-substeps must be from 1 to 64"));
        }
        sim.max_substeps = value;
    }
    if let Some(text) = parsed.flag("--turbulence-field-strength") {
        let value = parse_tuning_f32("--turbulence-field-strength", text)?;
        if !(0.0..=100.0).contains(&value) {
            return Err(CliError::usage(
                "--turbulence-field-strength must be from 0 to 100",
            ));
        }
        sim.turbulence = value;
    }
    if let Some(text) = parsed.flag("--turbulence-field-frequency") {
        let value = parse_tuning_f32("--turbulence-field-frequency", text)?;
        if !(0.01..=4.0).contains(&value) {
            return Err(CliError::usage(
                "--turbulence-field-frequency must be from 0.01 to 4",
            ));
        }
        sim.turbulence_frequency = value;
    }
    if let Some(text) = parsed.flag("--turbulence-field-octaves") {
        let value: u32 = text.parse().map_err(|_| {
            CliError::usage("--turbulence-field-octaves needs a whole number from 1 to 4")
        })?;
        if !(1..=4).contains(&value) {
            return Err(CliError::usage(
                "--turbulence-field-octaves must be from 1 to 4",
            ));
        }
        sim.turbulence_octaves = value;
    }
    if let Some(text) = parsed.flag("--turbulence-field-seed") {
        let value: u32 = text
            .parse()
            .map_err(|_| CliError::usage("--turbulence-field-seed needs a whole number"))?;
        sim.turbulence_seed = value;
    }
    if let Some(text) = parsed.flag("--turbulence-field-time-scale") {
        let value = parse_tuning_f32("--turbulence-field-time-scale", text)?;
        if !(0.0..=100.0).contains(&value) {
            return Err(CliError::usage(
                "--turbulence-field-time-scale must be from 0 to 100",
            ));
        }
        sim.turbulence_time_scale = value;
    }
    Ok(())
}

/// Parses a finite tuning number.
pub(crate) fn parse_tuning_f32(flag: &str, text: &str) -> Result<f32, CliError> {
    let value: f32 = text
        .parse()
        .map_err(|_| CliError::usage(format!("{flag} needs a number, got {text:?}")))?;
    if !value.is_finite() {
        return Err(CliError::usage(format!("{flag} must be finite")));
    }
    Ok(value)
}
