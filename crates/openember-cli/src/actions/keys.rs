//! `key set` and `key list`: keyframes on an `.ember` project.
//!
//! A scalar path stores one value per key. A vector path (`camera.position`,
//! `camera.target`, or any path given a comma separated triple) stores its
//! three components as `<path>.0`, `<path>.1` and `<path>.2`, so playback and
//! export sample them with the same timeline code as every other parameter.

use std::path::{Path, PathBuf};

use openember_graph::{Interpolation, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::Output;

/// Parses an interpolation word.
fn interpolation(text: &str) -> Result<Interpolation, CliError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "linear" => Ok(Interpolation::Linear),
        "smooth" => Ok(Interpolation::Smooth),
        "step" => Ok(Interpolation::Step),
        other => Err(CliError::usage(format!(
            "unknown interpolation {other:?}; use linear, smooth or step"
        ))),
    }
}

/// Parses one number, finite only.
fn number(text: &str, field: &str) -> Result<f32, CliError> {
    let value: f32 = text
        .trim()
        .parse()
        .map_err(|_| CliError::usage(format!("{field} needs a number, got {:?}", text.trim())))?;
    if !value.is_finite() {
        return Err(CliError::usage(format!("{field} must be a finite number")));
    }
    Ok(value)
}

/// Parses a value as a triple. True when the text carries three components.
fn triple(text: &str) -> Result<Option<[f32; 3]>, CliError> {
    let trimmed = text.trim();
    let body = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(trimmed);
    if !body.contains(',') {
        return Ok(None);
    }
    let parts: Vec<&str> = body.split(',').collect();
    if parts.len() != 3 {
        return Err(CliError::usage(format!(
            "a vector value needs three numbers x,y,z, got {trimmed:?}"
        )));
    }
    Ok(Some([
        number(parts[0], "x")?,
        number(parts[1], "y")?,
        number(parts[2], "z")?,
    ]))
}

fn load(parsed: &Parsed) -> Result<(Project, PathBuf), CliError> {
    let raw = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("a project path is required"))?;
    let path = PathBuf::from(raw);
    let project = Project::load(&path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", path.display()),
        )
    })?;
    Ok((project, path))
}

fn save(project: &Project, path: &Path) -> Result<(), CliError> {
    project.save(path).map_err(|error| {
        CliError::new(
            "io",
            format!("cannot write project {}: {error}", path.display()),
        )
    })
}

/// The keys of the project, optionally filtered to one path.
fn key_values(project: &Project, track: Option<&str>) -> Vec<Value> {
    let timeline = &project.document.timeline;
    timeline
        .keys
        .iter()
        .filter(|key| match track {
            Some(track) => {
                key.path == track
                    || openember_graph::camera_keys::is_vector(track)
                        && key
                            .path
                            .strip_prefix(track)
                            .is_some_and(|rest| rest.starts_with('.'))
            }
            None => true,
        })
        .map(|key| {
            json!({
                "path": key.path,
                "frame": key.frame,
                "value": key.value,
                "interpolation": key.interpolation.label(),
            })
        })
        .collect()
}

/// Runs `key set`.
pub fn set(parsed: &Parsed) -> Result<Output, CliError> {
    let (mut project, path) = load(parsed)?;
    let key_path = parsed
        .arg(1)
        .ok_or_else(|| CliError::usage("key set needs a parameter path"))?
        .trim()
        .to_string();
    if key_path.is_empty() {
        return Err(CliError::usage("the parameter path is empty"));
    }
    let frame: u32 = parsed
        .arg(2)
        .ok_or_else(|| CliError::usage("key set needs a frame"))?
        .parse()
        .map_err(|_| CliError::usage("the frame must be a whole number of zero or more"))?;
    let value_text = parsed
        .arg(3)
        .ok_or_else(|| CliError::usage("key set needs a value"))?;
    let kind = interpolation(parsed.flag("--interp").unwrap_or("linear"))?;
    let vector = triple(value_text)?;
    let is_vector_path = openember_graph::camera_keys::is_vector(&key_path);
    if is_vector_path && vector.is_none() {
        return Err(CliError::usage(format!(
            "{key_path} needs a vector value x,y,z, got {value_text:?}"
        )));
    }
    let timeline = &mut project.document.timeline;
    let summary = if let Some(values) = vector {
        timeline.set_vector(&key_path, frame, values);
        for axis in 0..3 {
            timeline.set_interpolation(&format!("{key_path}.{axis}"), frame, kind);
        }
        json!({
            "path": key_path.clone(),
            "frame": frame,
            "vector": values,
            "vector_path": key_path,
            "interpolation": kind.label(),
        })
    } else {
        let value = number(value_text, "value")?;
        timeline.set_key(&key_path, frame, value);
        timeline.set_interpolation(&key_path, frame, kind);
        json!({
            "path": key_path.clone(),
            "frame": frame,
            "value": value,
            "interpolation": kind.label(),
        })
    };
    save(&project, &path)?;
    let timeline = &project.document.timeline;
    let text = format!(
        "set key on {} at frame {frame} and saved {} ({} key(s), {} animated path(s))",
        key_path,
        path.display(),
        timeline.keys.len(),
        timeline.keyed_paths().len()
    );
    Ok(Output {
        text,
        value: json!({
            "project": path,
            "key": summary,
            "timeline": {
                "start": timeline.start,
                "end": timeline.end,
                "fps": timeline.fps,
                "looping": timeline.looping,
                "frames": timeline.frame_count(),
                "keyed_paths": timeline.keyed_paths(),
                "key_count": timeline.keys.len(),
            },
        }),
    })
}

/// Runs `key list`.
pub fn list(parsed: &Parsed) -> Result<Output, CliError> {
    let (project, path) = load(parsed)?;
    let track = parsed.flag("--track");
    let timeline = &project.document.timeline;
    let keys = key_values(&project, track);
    let text = if keys.is_empty() {
        format!(
            "no keys on {} in {} ({} frames at {} fps)",
            track.unwrap_or("the timeline"),
            path.display(),
            timeline.frame_count(),
            timeline.fps
        )
    } else {
        let mut lines = vec![format!(
            "{}: frames {} to {}, {} fps, looping {}",
            path.display(),
            timeline.start,
            timeline.end,
            timeline.fps,
            timeline.looping
        )];
        for key in &keys {
            lines.push(format!(
                "  {} @ {} = {} ({})",
                key["path"].as_str().unwrap_or(""),
                key["frame"],
                key["value"],
                key["interpolation"].as_str().unwrap_or("linear")
            ));
        }
        lines.join("\n")
    };
    let value = json!({
        "project": path,
        "track": track,
        "timeline": {
            "start": timeline.start,
            "end": timeline.end,
            "fps": timeline.fps,
            "looping": timeline.looping,
            "frames": timeline.frame_count(),
            "keyed_paths": timeline.keyed_paths(),
            "key_count": timeline.keys.len(),
        },
        "keys": keys,
    });
    Ok(Output { text, value })
}
