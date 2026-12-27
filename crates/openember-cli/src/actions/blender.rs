//! `blender`: export an `.ember` project as a Blender package.
//!
//! The command renders the project's frame range to a VDB sequence through the
//! same headless render path as `openember render --format vdb`, then writes a
//! Blender Python script that imports that sequence as one animated Volume,
//! builds a Principled Volume material driven by the density and temperature
//! grids, sets the frame range, frame rate and colour management, and frames
//! the domain with a camera. A manifest JSON file records what was written.
//!
//! OpenEmber itself contains no Python: the script is text written for
//! Blender, and Blender runs it with `blender --python openember_to_blender.py`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use openember_core::command;
use openember_graph::{NodeKind, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, render_farm};

/// File name of the generated Blender script inside the output folder.
pub const SCRIPT_NAME: &str = "openember_to_blender.py";
/// File name of the manifest inside the output folder.
pub const MANIFEST_NAME: &str = "blender_bridge.json";
/// Folder of the VDB frames inside the output folder.
pub const VDB_FOLDER: &str = "vdb";

/// Runs the `blender` command.
pub fn blender(parsed: &Parsed) -> Result<Output, CliError> {
    let started = Instant::now();
    let project_path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("blender needs <project>"))?,
    );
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

    let out = PathBuf::from(parsed.flag("--out").unwrap_or("blender_bridge"));
    let res = match parsed.flag("--res") {
        Some(value) => {
            let grid: u32 = value
                .parse()
                .map_err(|_| CliError::usage(format!("--res has an invalid value {value:?}")))?;
            if !(1..=1024).contains(&grid) {
                return Err(CliError::usage("--res must be between 1 and 1024"));
            }
            Some(grid)
        }
        None => None,
    };
    let frame_range = parsed.flag("--frame").map(normalise_frames);

    let vdb_dir = out.join(VDB_FOLDER);
    let render_spec = command("render")
        .ok_or_else(|| CliError::new("usage", "the render command is missing from the table"))?;
    let mut flags = BTreeMap::new();
    flags.insert("--project", project_path.to_string_lossy().to_string());
    flags.insert("--out", vdb_dir.to_string_lossy().to_string());
    flags.insert("--format", "vdb".to_string());
    flags.insert("--json", "true".to_string());
    if let Some(range) = &frame_range {
        flags.insert("--frame", range.clone());
    }
    let render_parsed = Parsed {
        spec: render_spec,
        args: Vec::new(),
        flags,
        repeated: BTreeMap::new(),
    };
    let rendered = match res {
        Some(grid) => render_farm::render_with_grid(&render_parsed, grid)?,
        None => render_farm::render_farm(&render_parsed)?,
    };

    let mut entries: Vec<VdbEntry> = rendered
        .value
        .get("files")
        .and_then(Value::as_array)
        .map(|files| {
            files
                .iter()
                .filter_map(|entry| {
                    let path = PathBuf::from(entry.get("path")?.as_str()?);
                    let frame = entry.get("frame")?.as_u64()? as u32;
                    let bytes = entry.get("bytes").and_then(Value::as_u64).unwrap_or(0);
                    Some(VdbEntry { frame, path, bytes })
                })
                .collect()
        })
        .unwrap_or_default();
    if entries.is_empty() {
        return Err(CliError::new(
            "export",
            "the VDB render wrote no frames for the Blender bridge",
        ));
    }
    entries.sort_by_key(|entry| entry.frame);
    let frame_start = entries[0].frame;
    let frame_end = entries[entries.len() - 1].frame;
    let grid_size = rendered
        .value
        .get("files")
        .and_then(Value::as_array)
        .and_then(|files| files.first())
        .and_then(|entry| entry.get("width"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let frame_rate = project_frame_rate(&project);
    let file_names: Vec<String> = entries
        .iter()
        .map(|entry| {
            entry
                .path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default()
        })
        .collect();

    std::fs::create_dir_all(&out).map_err(|error| CliError::io(&out, error))?;
    let script = blender_script(&file_names, frame_start, frame_end, frame_rate, grid_size);
    let script_path = out.join(SCRIPT_NAME);
    std::fs::write(&script_path, script.as_bytes())
        .map_err(|error| CliError::io(&script_path, error))?;

    let vdb_files: Vec<Value> = entries
        .iter()
        .zip(file_names.iter())
        .map(|(entry, name)| {
            json!({
                "frame": entry.frame,
                "file": format!("{VDB_FOLDER}/{name}"),
                "bytes": entry.bytes,
            })
        })
        .collect();
    let manifest = json!({
        "format": "openember-blender-bridge",
        "version": 1,
        "project": project_path,
        "project_name": project.document.name,
        "out": out,
        "vdb_folder": VDB_FOLDER,
        "script": SCRIPT_NAME,
        "frames": [frame_start, frame_end],
        "frame_count": entries.len(),
        "frame_rate": frame_rate,
        "grid": [grid_size, grid_size, grid_size],
        "vdb_files": vdb_files,
        "blender": {
            "run": format!("blender --python {}", script_path.display()),
            "engine": "CYCLES",
            "view_transform": "AgX",
            "material": "OpenEmber Volume",
        },
    });
    let manifest_path = out.join(MANIFEST_NAME);
    let mut manifest_text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| CliError::new("export", error.to_string()))?;
    manifest_text.push('\n');
    std::fs::write(&manifest_path, manifest_text.as_bytes())
        .map_err(|error| CliError::io(&manifest_path, error))?;

    let elapsed = started.elapsed().as_secs_f64() * 1.0e3;
    let vdb_bytes: u64 = entries.iter().map(|entry| entry.bytes).sum();
    let backend = rendered
        .value
        .get("backend")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let text = format!(
        "wrote Blender bridge for {}: {} VDB frame(s) {}-{} at {}^3 ({vdb_bytes} bytes) in {}, script {} and manifest {} in {elapsed:.0} ms; run: blender --python {}",
        project_path.display(),
        entries.len(),
        frame_start,
        frame_end,
        grid_size,
        vdb_dir.display(),
        script_path.display(),
        manifest_path.display(),
        script_path.display()
    );
    let value = json!({
        "project": project_path,
        "out": out,
        "vdb_dir": vdb_dir,
        "script": script_path,
        "manifest": manifest_path,
        "frames": [frame_start, frame_end],
        "frame_count": entries.len(),
        "frame_rate": frame_rate,
        "grid": grid_size,
        "vdb_bytes": vdb_bytes,
        "vdb_files": vdb_files,
        "backend": backend,
        "elapsed_ms": elapsed,
    });
    Ok(Output { text, value })
}

/// One written VDB frame.
struct VdbEntry {
    frame: u32,
    path: PathBuf,
    bytes: u64,
}

/// Normalises an inclusive frame range: `0-120` becomes `0..120`, while
/// `0..120` and comma lists pass through unchanged for the render command.
fn normalise_frames(text: &str) -> String {
    let trimmed = text.trim();
    if !trimmed.contains("..") && !trimmed.contains(',') && trimmed.contains('-') {
        trimmed.replacen('-', "..", 1)
    } else {
        trimmed.to_string()
    }
}

/// Frames per second of the project: the Simulation node's frame rate, or the
/// preferences frame rate when the graph has no Simulation node.
fn project_frame_rate(project: &Project) -> u32 {
    let sim = project
        .document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Simulation(params) => Some(params.frame_rate),
            _ => None,
        });
    let rate = sim.unwrap_or(project.preferences.frame_rate as f32);
    if rate.is_finite() && rate >= 1.0 {
        rate.round().clamp(1.0, 240.0) as u32
    } else {
        60
    }
}

/// Builds the Blender Python script text. The script is text only: OpenEmber
/// writes it, Blender runs it.
fn blender_script(
    files: &[String],
    frame_start: u32,
    frame_end: u32,
    frame_rate: u32,
    grid_size: u32,
) -> String {
    let files_literal = serde_json::to_string(files).unwrap_or_else(|_| "[]".to_string());
    let template = include_str!("blender_bridge.py.in");
    template
        .replace("__VDB_FILES__", &files_literal)
        .replace("__FRAME_START__", &frame_start.to_string())
        .replace("__FRAME_END__", &frame_end.to_string())
        .replace("__FRAME_RATE__", &frame_rate.to_string())
        .replace("__GRID_SIZE__", &grid_size.to_string())
}
