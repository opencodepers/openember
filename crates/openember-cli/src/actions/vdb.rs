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
use openember_graph::{
    NodeKind, Project, VdbComposite, VdbFieldMap, VdbImportParams, VdbResample, VdbSource,
};
use openember_io::{
    VdbCompression, VdbField, VdbFieldData, VdbGridInfo, VdbTransform, VdbUpAxis, VdbVolume,
    read_vdb, read_vdb_with_transform, write_vdb_with_fields_transform,
    write_vdb_with_options_transform,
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

/// Runs the `import vdb` command: inspect one OpenVDB file or a numbered
/// sequence and, with `--project`, add a VDB Import source node.
pub fn import_vdb(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("import vdb needs an OpenVDB file path"))?,
    );
    let source =
        VdbSource::from_name(parsed.flag("--source").unwrap_or("density")).ok_or_else(|| {
            CliError::usage("unknown --source; expected density, temperature or fuel")
        })?;
    let transform = parse_vdb_transform(parsed)?;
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

    // `--remap` takes nearest or trilinear on its own, or target=grid pairs
    // with an optional resample= row, for example
    // `density=temperature,fuel=temperature,resample=trilinear`.
    let mut field_map = VdbFieldMap::default();
    let mut resample = VdbResample::Nearest;
    if let Some(text) = parsed
        .flag("--remap")
        .filter(|text| !text.trim().is_empty())
    {
        if let Some(mode) = VdbResample::from_name(text) {
            resample = mode;
        } else {
            for part in text.split(',') {
                let (key, value) = part.split_once('=').ok_or_else(|| {
                    CliError::usage(format!(
                        "invalid --remap part {part:?}; use nearest, trilinear or target=grid"
                    ))
                })?;
                let key = key.trim();
                let value = value.trim();
                if key.eq_ignore_ascii_case("resample") {
                    resample = VdbResample::from_name(value).ok_or_else(|| {
                        CliError::usage(format!(
                            "unknown --remap resample {value:?}; expected nearest or trilinear"
                        ))
                    })?;
                } else if let Some(target) = VdbSource::from_name(key) {
                    if value.is_empty() {
                        return Err(CliError::usage(format!("--remap {key}= needs a grid name")));
                    }
                    field_map.set(target, value);
                } else {
                    return Err(CliError::usage(format!(
                        "unknown --remap field {key:?}; expected density, temperature, fuel or resample"
                    )));
                }
            }
        }
    }
    let composite = VdbComposite::from_name(parsed.flag("--composite").unwrap_or("union"))
        .ok_or_else(|| CliError::usage("unknown --composite; expected union, add or max"))?;
    let sequence = parsed.switch("--sequence");
    let explicit_frames = parsed
        .flag("--frames")
        .filter(|text| !text.trim().is_empty())
        .map(parse_import_frames)
        .transpose()?;
    if explicit_frames.is_some() && !sequence {
        return Err(CliError::usage("--frames needs --sequence"));
    }
    let (stored_path, first_frame, last_frame, padding, sequence_files, is_sequence) = if sequence {
        let info = sequence_info(&path, explicit_frames)?;
        (
            info.template,
            info.first,
            info.last,
            info.padding,
            info.files,
            true,
        )
    } else {
        let stored = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        (
            stored.to_string_lossy().into_owned(),
            0,
            0,
            4,
            vec![path.clone()],
            false,
        )
    };

    let mut frames_detail = Vec::new();
    let mut first_grid = None;
    let mut first_range = (0.0f32, 0.0f32);
    let mut first_stats: Option<serde_json::Map<String, Value>> = None;
    let mut first_names = Vec::new();
    for (index, file) in sequence_files.iter().enumerate() {
        let frame = first_frame + index as u32;
        let decoded = read_vdb_with_transform(file, transform).map_err(export_error)?;
        validate_field_map(&decoded, &field_map, source, file)?;
        let grid_name = field_map.grid_for(source);
        let grid_values = named_grid(&decoded, grid_name, file)?;
        let (minimum, maximum) = min_max(grid_values);
        let stats = scalar_stats(grid_values);
        let bytes = std::fs::metadata(file).map(|meta| meta.len()).unwrap_or(0);
        let names = scalar_grid_names(&decoded);
        if index == 0 {
            first_grid = Some(decoded.grid);
            first_range = (minimum, maximum);
            first_stats = Some(stats.clone());
            first_names = names.clone();
        }
        frames_detail.push(json!({
            "frame": frame,
            "file": file,
            "bytes": bytes,
            "grid": { "size": decoded.grid.size, "cell_size": decoded.grid.cell_size },
            "grids": grid_list(&decoded),
            "scalar_grids": names,
            "source_grid": grid_name,
            "stats": Value::Object(stats),
            "minimum": minimum,
            "maximum": maximum,
        }));
    }
    let grid = first_grid.expect("one frame was read");
    let (minimum, maximum) = first_range;
    let total_bytes = frames_detail
        .iter()
        .filter_map(|frame| frame.get("bytes").and_then(Value::as_u64))
        .sum::<u64>();
    let grid_name = field_map.grid_for(source);
    let map_json = json!({
        "density": field_map.grid_for(VdbSource::Density),
        "temperature": field_map.grid_for(VdbSource::Temperature),
        "fuel": field_map.grid_for(VdbSource::Fuel),
    });
    let sequence_value = if is_sequence {
        json!({
            "enabled": true,
            "first_frame": first_frame,
            "last_frame": last_frame,
            "frames": frames_detail.len(),
            "frame_padding": padding,
            "files": sequence_files,
            "detail": frames_detail,
        })
    } else {
        Value::Null
    };
    let mut value = json!({
        "file": path,
        "bytes": if is_sequence { total_bytes } else { std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0) },
        "grid": { "size": grid.size, "cell_size": grid.cell_size },
        "grids": grid_list(
            &read_vdb_with_transform(&sequence_files[0], transform).map_err(export_error)?,
        ),
        "scalar_grids": first_names,
        "unit_scale": transform.unit_scale,
        "up_axis": transform.up_axis.name(),
        "source": source.name(),
        "source_grid": grid_name,
        "field_map": map_json,
        "resample": resample.name(),
        "composite": composite.name(),
        "sequence": sequence_value,
        "stats": Value::Object(first_stats.expect("first frame stats")),
        "minimum": minimum,
        "maximum": maximum,
        "project": Value::Null,
    });
    let project_path = parsed.flag("--project").map(PathBuf::from);
    let Some(project_path) = project_path else {
        let text = if is_sequence {
            format!(
                "{}..{} ({} frames): {}x{}x{} cells, cell size {:.6}, {} source from grid {} {:.4}..{:.4}, {} resample, {} composite; grids: {}",
                first_frame,
                last_frame,
                sequence_files.len(),
                grid.size[0],
                grid.size[1],
                grid.size[2],
                grid.cell_size,
                source.name(),
                grid_name,
                minimum,
                maximum,
                resample.name(),
                composite.name(),
                first_names.join(", ")
            )
        } else {
            format!(
                "{}: {}x{}x{} cells, cell size {:.6}, {} source from grid {} {:.4}..{:.4}, {} resample, {} composite; grids: {}",
                path.display(),
                grid.size[0],
                grid.size[1],
                grid.size[2],
                grid.cell_size,
                source.name(),
                grid_name,
                minimum,
                maximum,
                resample.name(),
                composite.name(),
                grid_list_text(&read_vdb(&sequence_files[0]).map_err(export_error)?)
            )
        };
        return Ok(Output { text, value });
    };
    let mut project = Project::load(&project_path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;
    let node_id = project
        .document
        .graph
        .add_node(NodeKind::VdbImport(VdbImportParams {
            path: stored_path,
            source,
            field_map: field_map.clone(),
            resample,
            composite,
            sequence: is_sequence,
            first_frame,
            last_frame,
            frame_padding: padding,
            scale,
            threshold,
            offset,
            unit_scale: transform.unit_scale,
            up_axis: transform.up_axis.name().to_string(),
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
        "added VDB Import node #{} ({}{}, {} source from grid {} {:.4}..{:.4}) from {} to {}",
        node_id.0,
        source.name(),
        if is_sequence {
            format!(" sequence {}..{}", first_frame, last_frame)
        } else {
            String::new()
        },
        grid.size[0],
        grid_name,
        minimum,
        maximum,
        path.display(),
        out.display()
    );
    Ok(Output { text, value })
}

/// One numbered sequence resolved from a path and optional frame range.
struct SequenceInfo {
    template: String,
    first: u32,
    last: u32,
    padding: u32,
    files: Vec<PathBuf>,
}

/// Parses `start..end`, `start-end`, or one number N as N..N.
fn parse_import_frames(text: &str) -> Result<(u32, u32), CliError> {
    let text = text.trim();
    let parsed = if let Some((start, end)) = text.split_once("..") {
        Some((start, end))
    } else if let Some((start, end)) = text.split_once('-') {
        Some((start, end))
    } else {
        text.parse::<u32>().ok().map(|one| {
            (text, {
                let _ = one;
                text
            })
        })
    };
    let Some((start, end)) = parsed else {
        return Err(CliError::usage(format!(
            "invalid --frames {text:?}; expected start..end, start-end or a number"
        )));
    };
    let start: u32 = start
        .parse()
        .map_err(|_| CliError::usage(format!("invalid --frames start in {text:?}")))?;
    let end: u32 = end
        .parse()
        .map_err(|_| CliError::usage(format!("invalid --frames end in {text:?}")))?;
    if end < start {
        return Err(CliError::usage(format!(
            "--frames {text:?} ends before it starts"
        )));
    }
    if end - start > 100_000 {
        return Err(CliError::usage(
            "--frames range is larger than 100000 frames",
        ));
    }
    Ok((start, end))
}

/// Splits a path's file name into the part before its trailing digits, the
/// digits, and the suffix after them.
fn numbered_parts(text: &str) -> Option<(String, String, u32, u32)> {
    let split = text.rfind(['/', '\\']).map_or(0, |at| at + 1);
    let (folder, name) = text.split_at(split);
    let dot = name.rfind('.').unwrap_or(name.len());
    let (stem, suffix) = name.split_at(dot);
    let digits = stem.len() - stem.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return None;
    }
    let (head, number) = stem.split_at(stem.len() - digits);
    Some((
        format!("{folder}{head}"),
        suffix.to_owned(),
        number.parse().ok()?,
        digits as u32,
    ))
}

fn absolute_template(template: &str) -> String {
    let path = Path::new(template);
    if path.is_absolute() {
        template.to_owned()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path).to_string_lossy().into_owned())
            .unwrap_or_else(|_| template.to_owned())
    }
}

fn render_frame(template: &str, frame: u32, padding: u32) -> String {
    let width = padding.clamp(1, 8) as usize;
    template.replace("{frame}", &format!("{frame:0width$}"))
}

/// Resolves the template, frame range, padding and file list for `--sequence`.
fn sequence_info(path: &Path, frames: Option<(u32, u32)>) -> Result<SequenceInfo, CliError> {
    let text = path.to_string_lossy();
    let has_token = text.contains("{frame}");
    let numbered = numbered_parts(&text);
    let (raw_template, first, last, padding) = match (frames, numbered.as_ref()) {
        (Some((first, last)), Some((head, suffix, _, width))) if !has_token => {
            (format!("{head}{{frame}}{suffix}"), first, last, *width)
        }
        (Some((first, last)), _) if has_token => (text.to_string(), first, last, 4),
        (Some((first, last)), None) => {
            let (folder, name) = match text.rfind(['/', '\\']) {
                Some(at) => (&text[..=at], &text[at + 1..]),
                None => ("", &*text),
            };
            let dot = name.rfind('.').unwrap_or(name.len());
            let (stem, extension) = name.split_at(dot);
            (
                format!("{folder}{stem}_{{frame}}{extension}"),
                first,
                last,
                4,
            )
        }
        (Some((first, last)), Some(_)) => (text.to_string(), first, last, 4),
        (None, Some((head, suffix, number, width))) if !has_token => {
            // Find the contiguous numbered files around the given one.
            let exists = |frame: u32| {
                Path::new(&render_frame(
                    &format!("{head}{{frame}}{suffix}"),
                    frame,
                    *width,
                ))
                .is_file()
            };
            let number = *number;
            let mut first = number;
            let mut last = number;
            while first > 0 && exists(first - 1) && number - first < 10_000 {
                first -= 1;
            }
            while last < u32::MAX && exists(last + 1) && last - number < 10_000 {
                last += 1;
            }
            (format!("{head}{{frame}}{suffix}"), first, last, *width)
        }
        (None, _) => {
            return Err(CliError::usage(
                "import vdb --sequence needs a numbered file such as loop_0000.vdb, a {frame} path with --frames, or --frames start..end",
            ));
        }
    };
    let template = absolute_template(&raw_template);
    let mut files = Vec::new();
    for frame in first..=last {
        let file = render_frame(&template, frame, padding);
        if !Path::new(&file).is_file() {
            return Err(CliError::new(
                "io",
                format!("sequence frame {frame} is missing: {file}"),
            ));
        }
        files.push(PathBuf::from(file));
    }
    Ok(SequenceInfo {
        template,
        first,
        last,
        padding,
        files,
    })
}

/// Scalar grid names present in a decoded file, in canonical order.
fn scalar_grid_names(decoded: &VdbVolume) -> Vec<String> {
    let mut names = vec!["density".to_string()];
    if decoded.temperature.is_some() {
        names.push("temperature".to_string());
    }
    if decoded.fuel.is_some() {
        names.push("fuel".to_string());
    }
    if decoded.age.is_some() {
        names.push("age".to_string());
    }
    names
}

/// Values of a named scalar grid in a decoded file.
fn named_grid<'a>(decoded: &'a VdbVolume, name: &str, path: &Path) -> Result<&'a [f32], CliError> {
    match name.trim() {
        "density" => Ok(&decoded.volume.density),
        "temperature" => decoded
            .temperature
            .as_ref()
            .map(|_| decoded.volume.temperature.as_slice())
            .ok_or_else(|| {
                CliError::new(
                    "vdb",
                    format!(
                        "{} has no temperature grid; scalar grids: {}",
                        path.display(),
                        scalar_grid_names(decoded).join(", ")
                    ),
                )
            }),
        "fuel" => decoded.fuel_values.as_deref().ok_or_else(|| {
            CliError::new(
                "vdb",
                format!(
                    "{} has no fuel grid; scalar grids: {}",
                    path.display(),
                    scalar_grid_names(decoded).join(", ")
                ),
            )
        }),
        "age" => decoded.age_values.as_deref().ok_or_else(|| {
            CliError::new(
                "vdb",
                format!(
                    "{} has no age grid; scalar grids: {}",
                    path.display(),
                    scalar_grid_names(decoded).join(", ")
                ),
            )
        }),
        other => Err(CliError::new(
            "vdb",
            format!(
                "{} has no {other} scalar grid; scalar grids: {}",
                path.display(),
                scalar_grid_names(decoded).join(", ")
            ),
        )),
    }
}

/// Checks the mapped source grid and every explicit mapping in the file.
fn validate_field_map(
    decoded: &VdbVolume,
    field_map: &VdbFieldMap,
    source: VdbSource,
    path: &Path,
) -> Result<(), CliError> {
    for target in VdbSource::ALL {
        let explicit = match target {
            VdbSource::Density => !field_map.density.trim().is_empty(),
            VdbSource::Temperature => !field_map.temperature.trim().is_empty(),
            VdbSource::Fuel => !field_map.fuel.trim().is_empty(),
        };
        if target == source || explicit {
            named_grid(decoded, field_map.grid_for(target), path)?;
        }
    }
    Ok(())
}

/// Reads `--unit-scale` and `--up-axis` from a command line.
fn parse_vdb_transform(parsed: &Parsed) -> Result<VdbTransform, CliError> {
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
    Ok(VdbTransform {
        unit_scale,
        up_axis,
    })
}

fn read_command(parsed: &Parsed, path: &Path) -> Result<Output, CliError> {
    let transform = parse_vdb_transform(parsed)?;
    let decoded = read_vdb_with_transform(path, transform).map_err(export_error)?;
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
        "unit_scale": transform.unit_scale,
        "up_axis": transform.up_axis.name(),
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
        "age": match &decoded.age_values {
            Some(age) => Value::Object(scalar_stats(age)),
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
    let transform = parse_vdb_transform(parsed)?;
    let (grid, volume, fuel, age, wrote_level_set) = parse_volume_json(&value)?;
    if wrote_level_set {
        return Err(CliError::new(
            "vdb",
            "writing level-set grids is not supported; remove \"level_set\" from the volume JSON",
        ));
    }
    let has_velocity = has_velocity(&volume);
    if fuel.is_some() || age.is_some() {
        let mut fields = vec![VdbField::Density, VdbField::Temperature];
        if fuel.is_some() {
            fields.push(VdbField::Fuel);
        }
        if age.is_some() {
            fields.push(VdbField::Age);
        }
        if has_velocity {
            fields.push(VdbField::Velocity);
        }
        write_vdb_with_fields_transform(
            &out,
            &grid,
            &VdbFieldData {
                fields: &fields,
                density: &volume.density,
                temperature: &volume.temperature,
                fuel: fuel.as_deref().unwrap_or(&[]),
                age: age.as_deref().unwrap_or(&[]),
                velocity: &volume.velocity,
            },
            0.0,
            compression,
            transform,
        )
        .map_err(export_error)?;
    } else {
        write_vdb_with_options_transform(&out, &grid, &volume, 0.0, compression, transform)
            .map_err(export_error)?;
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
        "unit_scale": transform.unit_scale,
        "up_axis": transform.up_axis.name(),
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
    if let Some(age) = &decoded.age_values {
        value["age"] = json!(age);
    }
    if decoded.velocity.is_some() || has_velocity(volume) {
        value["velocity"] = json!(volume.velocity);
    }
    if let Some(level_set) = &decoded.level_set {
        value["level_set"] = json!(level_set.values);
    }
    value
}

type ParsedVolume = (Grid, Volume, Option<Vec<f32>>, Option<Vec<f32>>, bool);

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
    let age = match value.get("age") {
        None | Some(Value::Null) => None,
        Some(raw) => {
            let age: Vec<f32> = serde_json::from_value(raw.clone()).map_err(|_| {
                CliError::new("vdb", "volume JSON \"age\" must be an array of numbers")
            })?;
            if age.len() != cells {
                return Err(CliError::new(
                    "vdb",
                    format!(
                        "volume JSON \"age\" has {} values; size {size:?} needs {cells}",
                        age.len()
                    ),
                ));
            }
            if !age.iter().all(|value| value.is_finite()) {
                return Err(CliError::new(
                    "vdb",
                    "volume JSON \"age\" holds a value that is not finite",
                ));
            }
            Some(age)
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
    Ok((grid, volume, fuel, age, wrote_level_set))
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
