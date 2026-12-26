//! What each table command does.
//!
//! One file per group of commands: `presets`, `sim_cmds`, `export`, `render`,
//! `bench` and `doctor`. They share the small helpers below.

mod bench;
mod blender;
mod doctor;
mod emitters;
mod export;
mod keys;
mod node;
mod presets;
mod prof;
mod project;
mod queue;
mod render;
mod render_farm;
mod render_settings;
mod sim_cmds;
mod timeline;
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
        "step" => sim_cmds::step(parsed),
        "set" => sim_cmds::set(parsed),
        "export vdb" => export::export_vdb(parsed),
        "vdb" => vdb::vdb(parsed),
        "export flipbook" => export::export_flipbook(parsed),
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
        "node" => node::node(parsed),
        "params" => doctor::params(),
        "preset list" => presets::preset_list(),
        "preset apply" => presets::preset_apply(parsed),
        "benchmark" => bench::benchmark(parsed),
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
