//! Headless project actions: open, save, recent list and load a preset by
//! name. They use the same library and recent store as the app windows.

use std::path::{Path, PathBuf};

use openember_graph::Project;
use openember_io::{load_scene, save_scene};
use openember_library::{Library, Recents, Settings};
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

/// A file's name without its extension.
fn title_of(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("untitled")
        .to_string()
}

/// `project`, `scene` or `preset`.
fn kind_of(path: &Path) -> &'static str {
    if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
        "scene"
    } else {
        "project"
    }
}

/// Reads a project, document or legacy scene and prints what it holds.
pub fn open(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(parsed.arg(0).unwrap_or(""));
    if !path.is_file() {
        return Err(CliError::io(
            &path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        ));
    }
    let text = std::fs::read_to_string(&path).map_err(|error| CliError::io(&path, error))?;
    let kind = kind_of(&path);
    let (name, nodes, links, frames, description) = if let Ok(project) = Project::parse_json(&text)
    {
        let document = project.document;
        (
            document.name.clone(),
            document.graph.nodes().len(),
            document.graph.links().len(),
            document.timeline.frame_count(),
            document.description.clone(),
        )
    } else {
        let scene = load_scene(&path).map_err(export_error)?;
        (scene.preset.clone(), 0, 0, 0, String::new())
    };
    let title = title_of(&path);
    let mut recents = Recents::load(&openember_library::recents_path());
    recents.touch(&path, &title, kind);
    recents
        .save(&openember_library::recents_path())
        .map_err(|error| CliError::new("io", error))?;
    let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    Ok(Output {
        text: format!(
            "opened {} ({kind} {name}): {nodes} node(s), {links} link(s), {frames} frame(s), {bytes} bytes",
            path.display()
        ),
        value: json!({
            "path": path,
            "kind": kind,
            "name": name,
            "nodes": nodes,
            "links": links,
            "frames": frames,
            "bytes": bytes,
            "description": description,
        }),
    })
}

/// Saves a project or scene, in place or to `--out`, in the canonical format.
pub fn save(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(parsed.arg(0).unwrap_or(""));
    if !path.is_file() {
        return Err(CliError::io(
            &path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        ));
    }
    let out = PathBuf::from(
        parsed
            .flag("--out")
            .unwrap_or_else(|| path.to_str().unwrap_or("")),
    );
    let text = std::fs::read_to_string(&path).map_err(|error| CliError::io(&path, error))?;
    let kind = kind_of(&out);
    let name = if let Ok(mut project) = Project::parse_json(&text) {
        project.document.name = title_of(&out);
        project
            .save(&out)
            .map_err(|error| CliError::new("io", error.to_string()))?;
        project.document.name
    } else {
        let scene = load_scene(&path).map_err(export_error)?;
        save_scene(&out, &scene).map_err(export_error)?;
        scene.preset
    };
    let mut recents = Recents::load(&openember_library::recents_path());
    recents.touch(&out, &title_of(&out), kind);
    recents
        .save(&openember_library::recents_path())
        .map_err(|error| CliError::new("io", error))?;
    let bytes = std::fs::metadata(&out).map(|meta| meta.len()).unwrap_or(0);
    Ok(Output {
        text: format!("saved {name} ({kind}) to {} ({bytes} bytes)", out.display()),
        value: json!({
            "path": path,
            "out": out,
            "kind": kind,
            "name": name,
            "bytes": bytes,
        }),
    })
}

/// Lists the recent projects and scenes, newest first.
pub fn recent_list(_parsed: &Parsed) -> Result<Output, CliError> {
    let recents = Recents::load(&openember_library::recents_path());
    let entries = openember_library::project_entries(&recents);
    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "path": entry.path,
                "title": entry.title,
                "kind": entry.kind,
                "size_bytes": entry.size_bytes,
                "size_text": entry.size_text(),
                "modified_at": entry.modified_at,
                "modified": entry.modified_text(),
                "missing": entry.missing,
            })
        })
        .collect();
    let text = if entries.is_empty() {
        "recent: no projects or scenes yet".to_string()
    } else {
        let lines: Vec<String> = entries
            .iter()
            .map(|entry| {
                format!(
                    "{}  {}  {}  {}",
                    entry.title,
                    entry.kind,
                    entry.size_text(),
                    entry.path.display()
                )
            })
            .collect();
        lines.join("\n")
    };
    let count = items.len();
    Ok(Output {
        text,
        value: json!({ "recent": items, "count": count }),
    })
}

/// Loads a built-in preset or shipped example by name and writes a project.
pub fn preset_load(parsed: &Parsed) -> Result<Output, CliError> {
    let name = parsed.arg(0).unwrap_or("");
    if name.trim().is_empty() {
        return Err(CliError::usage("preset load needs a preset name"));
    }
    let folder = openember_library::presets_folder();
    let settings = Settings::load(&openember_library::settings_path());
    let library = Library::load(&folder, &settings);
    let (preset, document) = library
        .document_by_name(name)
        .map_err(|error| CliError::new("unknown_preset", error))?;
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("preset.ember"));
    let out = if out.extension().is_none() {
        out.with_extension("ember")
    } else {
        out
    };
    Project::new(document.clone())
        .save(&out)
        .map_err(|error| CliError::new("io", error.to_string()))?;
    let mut recents = Recents::load(&openember_library::recents_path());
    recents.touch(&out, &preset.title, "project");
    recents
        .save(&openember_library::recents_path())
        .map_err(|error| CliError::new("io", error))?;
    let bytes = std::fs::metadata(&out).map(|meta| meta.len()).unwrap_or(0);
    Ok(Output {
        text: format!(
            "loaded preset {} ({}) to {} ({} node(s), {bytes} bytes)",
            preset.title,
            preset.id,
            out.display(),
            document.graph.nodes().len()
        ),
        value: json!({
            "out": out,
            "id": preset.id,
            "title": preset.title,
            "name": document.name,
            "nodes": document.graph.nodes().len(),
            "links": document.graph.links().len(),
            "frames": document.timeline.frame_count(),
            "bytes": bytes,
        }),
    })
}
