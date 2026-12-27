//! `vdb`: read density and temperature from an OpenVDB file, or write a
//! volume JSON file to OpenVDB.
//!
//! `vdb read <file.vdb> [--out volume.json]` decodes the density (or level-set)
//! grid, the optional temperature and velocity grids and prints their metadata
//! and statistics. With `--out`, the decoded volume is saved as
//! `{size, cell_size, density, temperature, velocity?, level_set?}`, which
//! `vdb write` reads back. `vdb write <volume.json> --out <file.vdb>
//! [--compression none|zip|blosc]` writes an OpenVDB file.

use std::path::{Path, PathBuf};

use openember_core::{Grid, Volume};
use openember_graph::{NodeKind, Project, VdbImportParams, VdbSource};
use openember_io::{
    VdbCompression, VdbField, VdbFieldData, VdbGridInfo, VdbVolume, read_vdb,
    write_vdb_with_fields, write_vdb_with_options,
};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

/// Runs the `vdb` command.
pub fn vdb(parsed: &Parsed) -> Result<Output, CliError> {
    let action = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("vdb needs an action: read or write"))?;
    let path = PathBuf::from(
        parsed
            .arg(1)
            .ok_or_else(|| CliError::usage("vdb needs a file path"))?,
    );
    match action {
        "read" => read_command(parsed, &path),
        "write" => write_command(parsed, &path),
        other => Err(CliError::usage(format!(
            "unknown vdb action {other:?}; expected \"read\" or \"write\""
        ))),
    }
}

/// Runs the `import vdb` command: inspect an OpenVDB file and, with
/// `--project`, add a VDB Import source node that seeds density or
/// temperature.
pub fn import_vdb(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("import vdb needs an OpenVDB file path"))?,
    );
    let decoded = read_vdb(&path).map_err(export_error)?;
    let source = VdbSource::from_name(parsed.flag("--source").unwrap_or("density"))
        .ok_or_else(|| CliError::usage("unknown --source; expected density or temperature"))?;
    let parsed_number = |flag: &str, default: f32, what: &str| -> Result<f32, CliError> {
        let text = parsed.flag(flag).unwrap_or("");
        if text.is_empty() {
            return Ok(default);
        }
        let value: f32 = text
            .trim()
            .parse()
            .map_err(|_| CliError::usage(format!("invalid {flag} {text:?}; {what}")))?;
        if !value.is_finite() {
            return Err(CliError::usage(format!("{flag} must be finite")));
        }
        Ok(value)
    };
    let scale = parsed_number("--scale", 1.0, "expected a number")?;
    if scale <= 0.0 {
        return Err(CliError::usage("--scale must be greater than zero"));
    }
    let threshold = parsed_number("--threshold", 0.0, "expected a number")?;
    let offset = match parsed.flag("--offset") {
        None | Some("") => [0.0f32; 3],
        Some(text) => {
            let parts: Vec<&str> = text.split(',').collect();
            if parts.len() != 3 {
                return Err(CliError::usage("--offset needs three numbers: x,y,z"));
            }
            let mut values = [0.0f32; 3];
            for (slot, part) in values.iter_mut().zip(parts) {
                *slot = part.trim().parse().map_err(|_| {
                    CliError::usage(format!("--offset needs three numbers; got {text:?}"))
                })?;
                if !slot.is_finite() {
                    return Err(CliError::usage("--offset values must be finite"));
                }
            }
            values
        }
    };
    let (minimum, maximum) = match source {
        VdbSource::Density => min_max(&decoded.volume.density),
        VdbSource::Temperature => {
            if decoded.temperature.is_none() {
                return Err(CliError::new(
                    "vdb",
                    format!(
                        "{} has no temperature grid; choose --source density or a file with temperature",
                        path.display()
                    ),
                ));
            }
            min_max(&decoded.volume.temperature)
        }
    };
    let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let mut value = json!({
        "file": path,
        "bytes": bytes,
        "grid": { "size": decoded.grid.size, "cell_size": decoded.grid.cell_size },
        "grids": grid_list(&decoded),
        "source": source.name(),
        "stats": scalar_stats(match source {
            VdbSource::Density => &decoded.volume.density,
            VdbSource::Temperature => &decoded.volume.temperature,
        }),
        "minimum": minimum,
        "maximum": maximum,
        "project": Value::Null,
    });
    let project_path = parsed.flag("--project").map(PathBuf::from);
    let Some(project_path) = project_path else {
        let text = format!(
            "{}: {}x{}x{} cells, cell size {:.6}, {} source {:.4}..{:.4}; grids: {}",
            path.display(),
            decoded.grid.size[0],
            decoded.grid.size[1],
            decoded.grid.size[2],
            decoded.grid.cell_size,
            source.name(),
            minimum,
            maximum,
            grid_list_text(&decoded)
        );
        return Ok(Output { text, value });
    };
    let mut project = Project::load(&project_path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;
    let stored_path = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    let node_id = project
        .document
        .graph
        .add_node(NodeKind::VdbImport(VdbImportParams {
            path: stored_path.to_string_lossy().into_owned(),
            source,
            scale,
            threshold,
            offset,
            ..VdbImportParams::default()
        }))
        .map_err(|error| CliError::new("project", error.to_string()))?;
    let out = PathBuf::from(
        parsed
            .flag("--out")
            .unwrap_or_else(|| project_path.to_str().unwrap_or("")),
    );
    project
        .save(&out)
        .map_err(|error| CliError::new("io", error.to_string()))?;
    value["project"] = json!(project_path);
    value["out"] = json!(out);
    value["node_id"] = json!(node_id.0);
    value["node"] = json!("VDB Import");
    value["type"] = json!("vdb_import");
    let text = format!(
        "added VDB Import node #{} ({}, {} source {:.4}..{:.4}) from {} to {}",
        node_id.0,
        source.name(),
        decoded.grid.size[0],
        minimum,
        maximum,
        path.display(),
        out.display()
    );
    Ok(Output { text, value })
}

fn read_command(parsed: &Parsed, path: &Path) -> Result<Output, CliError> {
    let decoded = read_vdb(path).map_err(export_error)?;
    let bytes = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    let out = parsed.flag("--out").map(PathBuf::from);
    if let Some(out) = &out {
        let value = volume_json(&decoded);
        let text = serde_json::to_string(&value)
            .map_err(|error| CliError::new("vdb", error.to_string()))?;
        write_text(out, &text)?;
    }
    let mut value = json!({
        "file": path,
        "bytes": bytes,
        "grid": { "size": decoded.grid.size, "cell_size": decoded.grid.cell_size },
        "grids": grid_list(&decoded),
        "density": scalar_stats(&decoded.volume.density),
        "temperature": if decoded.temperature.is_some() {
            Value::Object(scalar_stats(&decoded.volume.temperature))
        } else {
            Value::Null
        },
        "fuel": match &decoded.fuel_values {
            Some(fuel) => Value::Object(scalar_stats(fuel)),
            None => Value::Null,
        },
        "velocity": if decoded.velocity.is_some() || has_velocity(&decoded.volume) {
            Value::Object(velocity_stats(&decoded.volume.velocity))
        } else {
            Value::Null
        },
        "level_set": match &decoded.level_set {
            Some(level_set) => Value::Object(scalar_stats(&level_set.values)),
            None => Value::Null,
        },
        "other_grids": decoded.other_grids,
    });
    if let Some(out) = &out {
        value["out"] = json!(out);
    }
    let text = format!(
        "{}: {}x{}x{} cells, cell size {:.6}, density {:.4}..{:.4}, {}; wrote {}",
        path.display(),
        decoded.grid.size[0],
        decoded.grid.size[1],
        decoded.grid.size[2],
        decoded.grid.cell_size,
        min_max(&decoded.volume.density).0,
        min_max(&decoded.volume.density).1,
        grid_list_text(&decoded),
        out.as_deref().map_or("no volume JSON".to_string(), |out| {
            format!("volume JSON to {}", out.display())
        })
    );
    Ok(Output { text, value })
}

fn write_command(parsed: &Parsed, path: &Path) -> Result<Output, CliError> {
    let out = PathBuf::from(
        parsed
            .flag("--out")
            .ok_or_else(|| CliError::usage("vdb write needs --out <file.vdb>"))?,
    );
    let text = std::fs::read_to_string(path).map_err(|error| CliError::io(path, error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        CliError::new(
            "vdb",
            format!("volume JSON {} is invalid: {error}", path.display()),
        )
    })?;
    let compression = match parsed.flag("--compression") {
        Some(name) => VdbCompression::from_name(name).ok_or_else(|| {
            CliError::usage(format!(
                "unknown compression {name:?}; expected none, zip or blosc"
            ))
        })?,
        None => VdbCompression::None,
    };
    let (grid, volume, fuel, wrote_level_set) = parse_volume_json(&value)?;
    if wrote_level_set {
        return Err(CliError::new(
            "vdb",
            "writing level-set grids is not supported; remove \"level_set\" from the volume JSON",
        ));
    }
    let has_velocity = has_velocity(&volume);
    if let Some(fuel) = &fuel {
        let mut fields = vec![VdbField::Density, VdbField::Temperature, VdbField::Fuel];
        if has_velocity {
            fields.push(VdbField::Velocity);
        }
        write_vdb_with_fields(
            &out,
            &grid,
            &VdbFieldData {
                fields: &fields,
                density: &volume.density,
                temperature: &volume.temperature,
                fuel,
                velocity: &volume.velocity,
            },
            0.0,
            compression,
        )
        .map_err(export_error)?;
    } else {
        write_vdb_with_options(&out, &grid, &volume, 0.0, compression).map_err(export_error)?;
    }
    let bytes = std::fs::metadata(&out).map(|meta| meta.len()).unwrap_or(0);
    let density = min_max(&volume.density);
    let temperature = min_max(&volume.temperature);
    let mut grids = vec!["density".to_string(), "temperature".to_string()];
    if fuel.is_some() {
        grids.push("fuel".to_string());
    }
    if has_velocity {
        grids.push("velocity".to_string());
    }
    let value = json!({
        "in": path,
        "out": out,
        "bytes": bytes,
        "compression": compression.name(),
        "grid": { "size": grid.size, "cell_size": grid.cell_size },
        "grids": grids,
        "density": scalar_stats(&volume.density),
        "temperature": scalar_stats(&volume.temperature),
        "fuel": fuel.as_ref().map(|fuel| Value::Object(scalar_stats(fuel))),
        "velocity": if has_velocity {
            Value::Object(velocity_stats(&volume.velocity))
        } else {
            Value::Null
        },
    });
    let text = format!(
        "wrote {} bytes to {} ({} compression): {}x{}x{} cells, cell size {:.6}, density {:.4}..{:.4}, temperature {:.4}..{:.4}{}",
        bytes,
        out.display(),
        compression.name(),
        grid.size[0],
        grid.size[1],
        grid.size[2],
        grid.cell_size,
        density.0,
        density.1,
        temperature.0,
        temperature.1,
        if has_velocity {
            let speed = speed_range(&volume.velocity);
            format!(", velocity speed {:.4}..{:.4}", speed.0, speed.1)
        } else {
            String::new()
        }
    );
    Ok(Output { text, value })
}

/// The volume JSON schema `vdb read --out` writes and `vdb write` reads.
fn volume_json(decoded: &VdbVolume) -> Value {
    let grid = &decoded.grid;
    let volume = &decoded.volume;
    let mut value = json!({
        "size": grid.size,
        "cell_size": grid.cell_size,
        "density": volume.density,
        "temperature": volume.temperature,
    });
    if let Some(fuel) = &decoded.fuel_values {
        value["fuel"] = json!(fuel);
    }
    if decoded.velocity.is_some() || has_velocity(volume) {
        value["velocity"] = json!(volume.velocity);
    }
    if let Some(level_set) = &decoded.level_set {
        value["level_set"] = json!(level_set.values);
    }
    value
}

type ParsedVolume = (Grid, Volume, Option<Vec<f32>>, bool);

fn parse_volume_json(value: &Value) -> Result<ParsedVolume, CliError> {
    let size: [u32; 3] = serde_json::from_value(
        value
            .get("size")
            .cloned()
            .ok_or_else(|| CliError::new("vdb", "volume JSON needs a \"size\" array"))?,
    )
    .map_err(|_| CliError::new("vdb", "volume JSON \"size\" must be three whole numbers"))?;
    if size.contains(&0) {
        return Err(CliError::new(
            "vdb",
            format!("volume JSON size {size:?} has a zero axis"),
        ));
    }
    let cell_size: f32 = serde_json::from_value(
        value
            .get("cell_size")
            .cloned()
            .ok_or_else(|| CliError::new("vdb", "volume JSON needs \"cell_size\""))?,
    )
    .map_err(|_| CliError::new("vdb", "volume JSON \"cell_size\" must be a number"))?;
    if !cell_size.is_finite() || cell_size <= 0.0 {
        return Err(CliError::new(
            "vdb",
            format!("volume JSON cell_size {cell_size} must be positive"),
        ));
    }
    let grid = Grid { size, cell_size };
    let cells = grid.cell_count();
    let values = |name: &str| -> Result<Vec<f32>, CliError> {
        let values: Vec<f32> =
            serde_json::from_value(value.get(name).cloned().ok_or_else(|| {
                CliError::new("vdb", format!("volume JSON needs a \"{name}\" array"))
            })?)
            .map_err(|_| {
                CliError::new(
                    "vdb",
                    format!("volume JSON \"{name}\" must be an array of numbers"),
                )
            })?;
        if values.len() != cells {
            return Err(CliError::new(
                "vdb",
                format!(
                    "volume JSON \"{name}\" has {} values; size {size:?} needs {cells}",
                    values.len()
                ),
            ));
        }
        if !values.iter().all(|value| value.is_finite()) {
            return Err(CliError::new(
                "vdb",
                format!("volume JSON \"{name}\" holds a value that is not finite"),
            ));
        }
        Ok(values)
    };
    let density = values("density")?;
    let temperature = values("temperature")?;
    let fuel = match value.get("fuel") {
        None | Some(Value::Null) => None,
        Some(raw) => {
            let fuel: Vec<f32> = serde_json::from_value(raw.clone()).map_err(|_| {
                CliError::new("vdb", "volume JSON \"fuel\" must be an array of numbers")
            })?;
            if fuel.len() != cells {
                return Err(CliError::new(
                    "vdb",
                    format!(
                        "volume JSON \"fuel\" has {} values; size {size:?} needs {cells}",
                        fuel.len()
                    ),
                ));
            }
            if !fuel.iter().all(|value| value.is_finite()) {
                return Err(CliError::new(
                    "vdb",
                    "volume JSON \"fuel\" holds a value that is not finite",
                ));
            }
            Some(fuel)
        }
    };
    let velocity = match value.get("velocity") {
        None | Some(Value::Null) => vec![[0.0; 3]; cells],
        Some(raw) => {
            let parsed: Vec<[f32; 3]> = serde_json::from_value(raw.clone()).map_err(|_| {
                CliError::new(
                    "vdb",
                    "volume JSON \"velocity\" must be an array of [x, y, z] numbers",
                )
            })?;
            if parsed.len() != cells {
                return Err(CliError::new(
                    "vdb",
                    format!(
                        "volume JSON \"velocity\" has {} values; size {size:?} needs {cells}",
                        parsed.len()
                    ),
                ));
            }
            if !parsed.iter().all(|v| v.iter().all(|axis| axis.is_finite())) {
                return Err(CliError::new(
                    "vdb",
                    "volume JSON \"velocity\" holds a value that is not finite",
                ));
            }
            parsed
        }
    };
    let wrote_level_set = value.get("level_set").is_some_and(|v| !v.is_null());
    let volume = Volume {
        density,
        temperature,
        velocity,
    };
    Ok((grid, volume, fuel, wrote_level_set))
}

fn grid_info(info: &VdbGridInfo) -> Value {
    json!({
        "name": info.name,
        "class": info.grid_class,
        "type": info.grid_type,
        "active_voxels": info.active_voxels,
        "background": info.background,
        "bbox_min": info.bbox_min,
        "bbox_max": info.bbox_max,
    })
}

fn grid_list(decoded: &VdbVolume) -> Vec<Value> {
    let mut grids = vec![grid_info(&decoded.density)];
    if let Some(temperature) = &decoded.temperature {
        grids.push(grid_info(temperature));
    }
    if let Some(fuel) = &decoded.fuel {
        grids.push(grid_info(fuel));
    }
    if let Some(velocity) = &decoded.velocity {
        grids.push(grid_info(velocity));
    }
    if let Some(level_set) = &decoded.level_set {
        grids.push(grid_info(&level_set.info));
    }
    grids
}

fn grid_list_text(decoded: &VdbVolume) -> String {
    let mut parts = vec![format!(
        "{} ({}, {} active voxels)",
        decoded.density.name, decoded.density.grid_class, decoded.density.active_voxels
    )];
    if let Some(temperature) = &decoded.temperature {
        parts.push(format!(
            "temperature ({}, {} active voxels)",
            temperature.grid_class, temperature.active_voxels
        ));
    }
    if let Some(fuel) = &decoded.fuel {
        parts.push(format!(
            "fuel ({}, {} active voxels)",
            fuel.grid_class, fuel.active_voxels
        ));
    }
    if let Some(velocity) = &decoded.velocity {
        parts.push(format!(
            "velocity ({}, {} active voxels)",
            velocity.grid_class, velocity.active_voxels
        ));
    }
    if let Some(level_set) = &decoded.level_set {
        parts.push(format!(
            "{} ({}, {} active voxels)",
            level_set.info.name, level_set.info.grid_class, level_set.info.active_voxels
        ));
    }
    if !decoded.other_grids.is_empty() {
        parts.push(format!(
            "other grids not decoded: {}",
            decoded.other_grids.join(", ")
        ));
    }
    parts.join("; ")
}

fn min_max(values: &[f32]) -> (f32, f32) {
    let min = values.iter().copied().fold(f32::INFINITY, f32::min);
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if values.is_empty() {
        (0.0, 0.0)
    } else {
        (min, max)
    }
}

fn scalar_stats(values: &[f32]) -> serde_json::Map<String, Value> {
    let (min, max) = min_max(values);
    let nonzero = values.iter().filter(|value| **value != 0.0).count();
    let mut map = serde_json::Map::new();
    map.insert("min".to_owned(), json!(min));
    map.insert("max".to_owned(), json!(max));
    map.insert("nonzero".to_owned(), json!(nonzero));
    map.insert("cells".to_owned(), json!(values.len()));
    map
}

fn has_velocity(volume: &Volume) -> bool {
    volume
        .velocity
        .iter()
        .any(|value| value.iter().any(|axis| *axis != 0.0))
}

fn speed_range(values: &[[f32; 3]]) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for value in values {
        let speed = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
        min = min.min(speed);
        max = max.max(speed);
    }
    if values.is_empty() {
        (0.0, 0.0)
    } else {
        (min, max)
    }
}

fn velocity_stats(values: &[[f32; 3]]) -> serde_json::Map<String, Value> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let mut nonzero = 0usize;
    for value in values {
        if value.iter().any(|axis| *axis != 0.0) {
            nonzero += 1;
        }
        for axis in 0..3 {
            min[axis] = min[axis].min(value[axis]);
            max[axis] = max[axis].max(value[axis]);
        }
    }
    if values.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    let (min_speed, max_speed) = speed_range(values);
    let mut map = serde_json::Map::new();
    map.insert("min".to_owned(), json!(min));
    map.insert("max".to_owned(), json!(max));
    map.insert("min_speed".to_owned(), json!(min_speed));
    map.insert("max_speed".to_owned(), json!(max_speed));
    map.insert("nonzero".to_owned(), json!(nonzero));
    map.insert("cells".to_owned(), json!(values.len()));
    map
}

fn write_text(path: &Path, text: &str) -> Result<(), CliError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| CliError::io(parent, error))?;
    }
    std::fs::write(path, text).map_err(|error| CliError::io(path, error))
}
