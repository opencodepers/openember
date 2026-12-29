//! `curves`: read and edit the density and temperature emission curves of an
//! emitter in an `.ember` project.
//!
//! The command lists both curves and, when edit flags are given, applies
//! presets, mirror/reverse and copies from another emitter in one pass. It
//! saves the project in place, or to `--out` when given.

use std::path::PathBuf;

use openember_graph::{EmissionCurve, EmissionPreset, NodeId, NodeKind, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::Output;

/// Runs the `curves` command.
pub fn curves(parsed: &Parsed) -> Result<Output, CliError> {
    let project_path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("curves needs <project> <emitter>"))?,
    );
    let target = parsed
        .arg(1)
        .ok_or_else(|| CliError::usage("curves needs an emitter name or #id"))?;
    if !project_path.is_file() {
        return Err(CliError::io(
            &project_path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "project file not found"),
        ));
    }
    let mut project = Project::load(&project_path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;
    let id = resolve(&project, target)?;
    let copy_density = match parsed.flag("--copy-density-from") {
        Some(name) => Some(resolve(&project, name)?),
        None => None,
    };
    let copy_temperature = match parsed.flag("--copy-temperature-from") {
        Some(name) => Some(resolve(&project, name)?),
        None => None,
    };
    let density_preset = parse_preset(parsed.flag("--density-preset"), "--density-preset")?;
    let temperature_preset =
        parse_preset(parsed.flag("--temperature-preset"), "--temperature-preset")?;
    let mirror_density = parsed.flag("--mirror-density").is_some();
    let reverse_density = parsed.flag("--reverse-density").is_some();
    let mirror_temperature = parsed.flag("--mirror-temperature").is_some();
    let reverse_temperature = parsed.flag("--reverse-temperature").is_some();

    let copy_curves = |source: Option<NodeId>,
                       project: &Project|
     -> Result<Option<(EmissionCurve, EmissionCurve)>, CliError> {
        match source {
            Some(source) => {
                let node =
                    project.document.graph.node(source).ok_or_else(|| {
                        CliError::new("project", "copy source emitter is missing")
                    })?;
                match &node.kind {
                    NodeKind::Emitter(params) => Ok(Some((
                        params.density_curve.clone(),
                        params.temperature_curve.clone(),
                    ))),
                    _ => Err(CliError::usage("copy source is not an Emitter node")),
                }
            }
            None => Ok(None),
        }
    };
    let density_from = copy_curves(copy_density, &project)?;
    let temperature_from = copy_curves(copy_temperature, &project)?;

    let changed = density_preset.is_some()
        || temperature_preset.is_some()
        || density_from.is_some()
        || temperature_from.is_some()
        || mirror_density
        || reverse_density
        || mirror_temperature
        || reverse_temperature;

    if changed {
        let node = project
            .document
            .graph
            .node_mut(id)
            .ok_or_else(|| CliError::new("project", "target emitter is missing"))?;
        let NodeKind::Emitter(params) = &mut node.kind else {
            return Err(CliError::usage(format!(
                "{target:?} is not an Emitter node"
            )));
        };
        if let Some((density, _)) = &density_from {
            params.density_curve = density.clone();
            params.density_curve.enabled = true;
        }
        if let Some((_, temperature)) = &temperature_from {
            params.temperature_curve = temperature.clone();
            params.temperature_curve.enabled = true;
        }
        if let Some(preset) = density_preset {
            params.density_curve = EmissionPreset::curve(preset);
        }
        if let Some(preset) = temperature_preset {
            params.temperature_curve = EmissionPreset::curve(preset);
        }
        if mirror_density {
            params.density_curve.enabled = true;
            params.density_curve.mirror();
        }
        if reverse_density {
            params.density_curve.enabled = true;
            params.density_curve.reverse();
        }
        if mirror_temperature {
            params.temperature_curve.enabled = true;
            params.temperature_curve.mirror();
        }
        if reverse_temperature {
            params.temperature_curve.enabled = true;
            params.temperature_curve.reverse();
        }
    }

    let node = project
        .document
        .graph
        .node(id)
        .ok_or_else(|| CliError::new("project", "target emitter is missing"))?;
    let NodeKind::Emitter(params) = &node.kind else {
        return Err(CliError::usage(format!(
            "{target:?} is not an Emitter node"
        )));
    };
    let density = curve_json(&params.density_curve);
    let temperature = curve_json(&params.temperature_curve);

    let mut saved: Option<String> = None;
    if changed {
        let out = match parsed.flag("--out") {
            Some(path) => PathBuf::from(path),
            None => project_path.clone(),
        };
        project.save(&out).map_err(|error| {
            CliError::new("io", format!("cannot save {}: {error}", out.display()))
        })?;
        saved = Some(out.to_string_lossy().to_string());
    }

    let mut text = String::new();
    text.push_str(&format!(
        "{} (#{}) density: {} · temperature: {}\n",
        node.name,
        node.id.0,
        curve_line(&params.density_curve),
        curve_line(&params.temperature_curve)
    ));
    if let Some(path) = &saved {
        text.push_str(&format!("saved {path}\n"));
    }
    let value = json!({
        "project": project_path.to_string_lossy().to_string(),
        "changed": changed,
        "saved": saved,
        "id": id.0,
        "node": node.name,
        "density": density,
        "temperature": temperature,
    });
    Ok(Output { text, value })
}

fn parse_preset(value: Option<&str>, flag: &str) -> Result<Option<EmissionPreset>, CliError> {
    match value {
        None => Ok(None),
        Some(text) => EmissionPreset::from_name(text).map(Some).ok_or_else(|| {
            CliError::usage(format!(
                "{flag} needs linear, ease-in, ease-out or pulse, got {text:?}"
            ))
        }),
    }
}

fn curve_json(curve: &EmissionCurve) -> Value {
    json!({
        "enabled": curve.enabled,
        "points": curve.points.iter().map(|point| json!({
            "age": point.age,
            "value": point.value,
        })).collect::<Vec<Value>>(),
    })
}

fn curve_line(curve: &EmissionCurve) -> String {
    let points: Vec<String> = curve
        .points
        .iter()
        .map(|point| format!("{:.2}->{:.2}", point.age, point.value))
        .collect();
    format!(
        "{} ({} points: {})",
        if curve.enabled { "on" } else { "off" },
        curve.points.len(),
        if points.is_empty() {
            "constant 1.0".to_owned()
        } else {
            points.join(", ")
        }
    )
}

fn resolve(project: &Project, target: &str) -> Result<NodeId, CliError> {
    let digits = target.strip_prefix('#').unwrap_or(target);
    if let Ok(id) = digits.parse::<u64>()
        && project.document.graph.node(NodeId(id)).is_some()
    {
        return Ok(NodeId(id));
    }
    let named: Vec<NodeId> = project
        .document
        .graph
        .nodes()
        .iter()
        .filter(|node| node.name == target)
        .map(|node| node.id)
        .collect();
    match named.as_slice() {
        [only] => Ok(*only),
        [] => Err(CliError::usage(format!(
            "no emitter named {target:?}; run emitters <project> to list them"
        ))),
        _ => Err(CliError::usage(format!(
            "emitter name {target:?} is not unique; use its #id"
        ))),
    }
}
