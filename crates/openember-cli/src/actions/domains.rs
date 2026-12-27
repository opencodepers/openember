//! `domains list` and `domains set`: read and edit the ordered simulation
//! domains of an `.ember` project or `.oeg` document.

use std::path::{Path, PathBuf};

use openember_graph::{Document, DomainBlend, DomainProjection, NodeKind, Project, SimDomain};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

/// A loaded project file, or a bare document.
enum Loaded {
    Project(Box<Project>),
    Document { document: Box<Document> },
}

impl Loaded {
    fn document(&self) -> &Document {
        match self {
            Self::Project(project) => &project.document,
            Self::Document { document, .. } => document,
        }
    }

    fn document_mut(&mut self) -> &mut Document {
        match self {
            Self::Project(project) => &mut project.document,
            Self::Document { document, .. } => document,
        }
    }

    fn save(&self, path: &Path) -> Result<(), CliError> {
        match self {
            Self::Project(project) => project.save(path).map_err(|error| {
                CliError::new("io", format!("cannot save {}: {error}", path.display()))
            }),
            Self::Document { document, .. } => document.save(path).map_err(|error| {
                CliError::new("io", format!("cannot save {}: {error}", path.display()))
            }),
        }
    }
}

fn load(path: &Path) -> Result<Loaded, CliError> {
    if !path.is_file() {
        return Err(CliError::io(
            path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        ));
    }
    let text = std::fs::read_to_string(path).map_err(|error| CliError::io(path, error))?;
    let value = serde_json::from_str::<Value>(&text).ok();
    let is_project = value
        .as_ref()
        .and_then(|value| value.get("format"))
        .and_then(Value::as_str)
        == Some(openember_graph::PROJECT_FORMAT);
    let is_document = value
        .as_ref()
        .is_some_and(|value| value.get("graph").is_some());
    if is_project {
        let project = Project::parse_json(&text).map_err(|error| {
            CliError::new(
                "project",
                format!("cannot read project {}: {error}", path.display()),
            )
        })?;
        return Ok(Loaded::Project(Box::new(project)));
    }
    if is_document {
        let document = Document::parse_json(&text).map_err(|error| {
            CliError::new(
                "project",
                format!("cannot read document {}: {error}", path.display()),
            )
        })?;
        return Ok(Loaded::Document {
            document: Box::new(document),
        });
    }
    // A legacy scene file has no domain list. Read it so the preset's graph
    // still answers `domains list`; editing it needs a project save.
    let scene = openember_io::load_scene(path).map_err(export_error)?;
    let document = openember_graph::presets::graph_preset(&scene.preset)
        .or_else(|| openember_graph::presets::graph_preset("vortex_plume"))
        .unwrap_or_else(openember_graph::presets::plume_document);
    Ok(Loaded::Document {
        document: Box::new(document),
    })
}

fn domain_json(index: usize, domain: &SimDomain) -> Value {
    json!({
        "index": index,
        "name": domain.name,
        "resolution": domain.resolution,
        "voxel_size": domain.voxel_size,
        "bounds_min": domain.bounds_min,
        "bounds_max": domain.bounds_max,
        "step_scale": domain.step_scale,
        "substeps": domain.substeps,
        "projection": domain.projection.key(),
        "pressure_iterations": domain.pressure_iterations,
        "projection_relax": domain.projection_relax,
        "advection": domain.advection.key(),
        "subgrid_strength": domain.subgrid_strength,
        "subgrid_scale": domain.subgrid_scale,
        "subgrid_octaves": domain.subgrid_octaves,
        "enabled": domain.enabled,
        "blend": domain.blend.key(),
        "seed": domain.seed,
    })
}

fn domains_json(domains: &[SimDomain]) -> Value {
    let list: Vec<Value> = domains
        .iter()
        .enumerate()
        .map(|(index, domain)| domain_json(index, domain))
        .collect();
    json!({ "count": list.len(), "domains": list })
}

fn simulation_mut(
    document: &mut Document,
) -> Result<&mut openember_graph::SimulationParams, CliError> {
    let Some(id) = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
    else {
        return Err(CliError::new(
            "param",
            "this project has no Simulation node",
        ));
    };
    let Some(node) = document.graph.node_mut(id) else {
        return Err(CliError::new(
            "param",
            "this project has no Simulation node",
        ));
    };
    let NodeKind::Simulation(params) = &mut node.kind else {
        unreachable!("a Simulation node was just found");
    };
    Ok(params)
}

/// Runs `domains list`.
pub fn list(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("domains list needs <project>"))?,
    );
    let loaded = load(&path)?;
    let domains = loaded.document().graph.domains();
    let mut text = format!("{} domain(s) in {}\n", domains.len(), path.display());
    for (index, domain) in domains.iter().enumerate() {
        text.push_str(&format!("{index}: {}\n", domain.summary()));
    }
    let mut value = domains_json(&domains);
    if let Some(fields) = value.as_object_mut() {
        fields.insert("project".to_owned(), json!(path));
    }
    Ok(Output { text, value })
}

fn parse_f32(value: &str, field: &str) -> Result<f32, CliError> {
    value
        .trim()
        .parse::<f32>()
        .map_err(|_| CliError::usage(format!("{field} needs a number, got {value:?}")))
}

fn parse_u32(value: &str, field: &str) -> Result<u32, CliError> {
    value
        .trim()
        .parse::<u32>()
        .map_err(|_| CliError::usage(format!("{field} needs a whole number, got {value:?}")))
}

fn parse_bool(value: &str, field: &str) -> Result<bool, CliError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err(CliError::usage(format!(
            "{field} needs true or false, got {value:?}"
        ))),
    }
}

fn parse_vec3(value: &str, field: &str) -> Result<[f32; 3], CliError> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != 3 {
        return Err(CliError::usage(format!(
            "{field} needs three comma-separated numbers, got {value:?}"
        )));
    }
    Ok([
        parse_f32(parts[0], field)?,
        parse_f32(parts[1], field)?,
        parse_f32(parts[2], field)?,
    ])
}

fn set_field(domain: &mut SimDomain, field: &str, value: &str) -> Result<String, CliError> {
    match field {
        "name" => {
            let name = value.trim();
            if name.is_empty() {
                return Err(CliError::usage("name cannot be empty"));
            }
            domain.name = name.to_string();
        }
        "resolution" => {
            domain.resolution = parse_u32(value, field)?.clamp(8, 256);
            domain.voxel_size = 2.16 / domain.resolution as f32;
        }
        "voxel_size" | "voxel" => domain.voxel_size = parse_f32(value, field)?.max(1.0e-4),
        "bounds_min" | "min" => domain.bounds_min = parse_vec3(value, field)?,
        "bounds_max" | "max" => domain.bounds_max = parse_vec3(value, field)?,
        "step_scale" | "step" => domain.step_scale = parse_f32(value, field)?.clamp(0.05, 8.0),
        "substeps" => domain.substeps = parse_u32(value, field)?.clamp(1, 16),
        "projection" | "quality" => {
            let preset = DomainProjection::parse(value).ok_or_else(|| {
                CliError::usage(format!(
                    "projection needs fast, balanced or quality, got {value:?}"
                ))
            })?;
            domain.set_projection(preset.preset());
        }
        "pressure_iterations" => {
            domain.pressure_iterations =
                openember_core::clamp_pressure_iterations(parse_u32(value, field)?);
        }
        "projection_relax" => {
            domain.projection_relax = parse_f32(value, field)?.clamp(0.1, 1.0);
        }
        "advection" => {
            domain.advection = openember_core::AdvectionScheme::parse(value).ok_or_else(|| {
                CliError::usage(format!(
                    "advection needs semi-lagrangian or mac-cormack, got {value:?}"
                ))
            })?;
        }
        "subgrid_strength" => {
            domain.subgrid_strength = parse_f32(value, field)?.clamp(0.0, 2.0);
        }
        "subgrid_scale" => {
            domain.subgrid_scale = parse_f32(value, field)?.clamp(0.1, 4.0);
        }
        "subgrid_octaves" => {
            domain.subgrid_octaves = parse_u32(value, field)?.clamp(1, 4);
        }
        "enabled" | "enable" => domain.enabled = parse_bool(value, field)?,
        "blend" | "blend_mode" => {
            domain.blend = DomainBlend::parse(value).ok_or_else(|| {
                CliError::usage(format!(
                    "blend needs replace, add, max or over, got {value:?}"
                ))
            })?;
        }
        "seed" => domain.seed = parse_u32(value, field)?,
        other => {
            return Err(CliError::usage(format!(
                "unknown domain field {other:?}; expected name, resolution, voxel_size, bounds_min, bounds_max, step_scale, substeps, projection, pressure_iterations, projection_relax, advection, subgrid_strength, subgrid_scale, subgrid_octaves, enabled, blend or seed"
            )));
        }
    }
    Ok(field.to_string())
}

fn parse_index(text: &str, what: &str) -> Result<usize, CliError> {
    text.trim()
        .parse::<usize>()
        .map_err(|_| CliError::usage(format!("{what} needs a domain index, got {text:?}")))
}

fn reorder(domains: &mut Vec<SimDomain>, order: &str) -> Result<(), CliError> {
    let indices: Result<Vec<usize>, CliError> = order
        .split(',')
        .map(|part| parse_index(part, "order"))
        .collect();
    let indices = indices?;
    if indices.len() != domains.len() {
        return Err(CliError::usage(format!(
            "order must list every domain once; got {} index(es) for {} domain(s)",
            indices.len(),
            domains.len()
        )));
    }
    let mut sorted = indices.clone();
    sorted.sort_unstable();
    let all: Vec<usize> = (0..domains.len()).collect();
    if sorted != all {
        return Err(CliError::usage(format!(
            "order must list every domain index 0..{} once",
            domains.len().saturating_sub(1)
        )));
    }
    let old = domains.clone();
    *domains = indices
        .into_iter()
        .map(|index| old[index].clone())
        .collect();
    Ok(())
}

/// Runs `domains set`.
pub fn set(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("domains set needs <project>"))?,
    );
    if !path.is_file() {
        return Err(CliError::io(
            &path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        ));
    }
    let text = std::fs::read_to_string(&path).map_err(|error| CliError::io(&path, error))?;
    let value = serde_json::from_str::<Value>(&text).ok();
    let is_project = value
        .as_ref()
        .and_then(|value| value.get("format"))
        .and_then(Value::as_str)
        == Some(openember_graph::PROJECT_FORMAT);
    let is_document = value
        .as_ref()
        .is_some_and(|value| value.get("graph").is_some());
    if !is_project && !is_document {
        return Err(CliError::usage(format!(
            "domains set needs an .ember project or .oeg document; {} is a legacy scene without domains",
            path.display()
        )));
    }
    let mut loaded = if is_project {
        Loaded::Project(Box::new(Project::parse_json(&text).map_err(|error| {
            CliError::new(
                "project",
                format!("cannot read project {}: {error}", path.display()),
            )
        })?))
    } else {
        Loaded::Document {
            document: Box::new(Document::parse_json(&text).map_err(|error| {
                CliError::new(
                    "project",
                    format!("cannot read document {}: {error}", path.display()),
                )
            })?),
        }
    };
    let mut applied: Vec<String> = Vec::new();
    {
        let params = simulation_mut(loaded.document_mut())?;
        params.ensure_domains();
        let mut domains = std::mem::take(&mut params.domains);

        for name in parsed.repeated("--add") {
            let mut domain = SimDomain::main(params.grid_resolution, params.substeps, None)
                .with_name(name.trim());
            domain.blend = DomainBlend::Add;
            domains.push(domain);
            applied.push(format!("add={name}"));
        }
        for index in parsed.repeated("--remove") {
            let index = parse_index(index, "--remove")?;
            if index >= domains.len() || domains.len() <= 1 {
                return Err(CliError::usage(format!(
                    "cannot remove domain {index}; the last domain stays"
                )));
            }
            domains.remove(index);
            applied.push(format!("remove={index}"));
        }
        for index in parsed.repeated("--duplicate") {
            let index = parse_index(index, "--duplicate")?;
            let copy = domains
                .get(index)
                .ok_or_else(|| CliError::usage(format!("no domain at index {index}")))?
                .clone();
            domains.insert(index + 1, copy);
            applied.push(format!("duplicate={index}"));
        }
        for pair in parsed.repeated("--move") {
            let Some((from, to)) = pair.split_once(':') else {
                return Err(CliError::usage(format!(
                    "--move needs from:to, got {pair:?}"
                )));
            };
            let from = parse_index(from, "--move")?;
            let to = parse_index(to, "--move")?;
            if from >= domains.len() || to >= domains.len() {
                return Err(CliError::usage(format!(
                    "--move {from}:{to} is outside the {} domain(s)",
                    domains.len()
                )));
            }
            if from != to {
                let domain = domains.remove(from);
                domains.insert(to, domain);
            }
            applied.push(format!("move={pair}"));
        }
        if let Some(order) = parsed.flag("--order") {
            reorder(&mut domains, order)?;
            applied.push(format!("order={order}"));
        }

        for assignment in parsed.args.iter().skip(1) {
            let Some((raw_key, raw_value)) = assignment.split_once('=') else {
                return Err(CliError::usage(format!(
                    "assignment {assignment:?} needs the form field=value"
                )));
            };
            let key = raw_key.trim();
            let value = raw_value.trim();
            match key {
                "add" => {
                    let mut domain = SimDomain::main(params.grid_resolution, params.substeps, None)
                        .with_name(value);
                    domain.blend = DomainBlend::Add;
                    domains.push(domain);
                    applied.push(assignment.clone());
                }
                "remove" => {
                    let index = parse_index(value, "remove")?;
                    if index >= domains.len() || domains.len() <= 1 {
                        return Err(CliError::usage(format!(
                            "cannot remove domain {index}; the last domain stays"
                        )));
                    }
                    domains.remove(index);
                    applied.push(assignment.clone());
                }
                "duplicate" => {
                    let index = parse_index(value, "duplicate")?;
                    let copy = domains
                        .get(index)
                        .ok_or_else(|| CliError::usage(format!("no domain at index {index}")))?
                        .clone();
                    domains.insert(index + 1, copy);
                    applied.push(assignment.clone());
                }
                "move" => {
                    let Some((from, to)) = value.split_once(':') else {
                        return Err(CliError::usage(format!(
                            "move needs from:to, got {value:?}"
                        )));
                    };
                    let from = parse_index(from, "move")?;
                    let to = parse_index(to, "move")?;
                    if from >= domains.len() || to >= domains.len() {
                        return Err(CliError::usage(format!(
                            "move {from}:{to} is outside the {} domain(s)",
                            domains.len()
                        )));
                    }
                    if from != to {
                        let domain = domains.remove(from);
                        domains.insert(to, domain);
                    }
                    applied.push(assignment.clone());
                }
                "order" => {
                    reorder(&mut domains, value)?;
                    applied.push(assignment.clone());
                }
                _ => {
                    // Accept `0.field`, `domain.0.field`, `domains[0].field`
                    // and a bare field for the first domain.
                    let (index, field) = split_field(key)?;
                    let Some(domain) = domains.get_mut(index) else {
                        return Err(CliError::usage(format!(
                            "no domain at index {index}; the list has {} domain(s)",
                            domains.len()
                        )));
                    };
                    let field = set_field(domain, &field, value)?;
                    applied.push(format!("{index}.{field}"));
                }
            }
        }
        for domain in &mut domains {
            *domain = domain.clone().normalized();
        }
        params.domains = domains;
    }
    if !applied.is_empty() || parsed.flag("--out").is_some() {
        let out = parsed
            .flag("--out")
            .map(PathBuf::from)
            .unwrap_or_else(|| path.clone());
        loaded.save(&out)?;
    }
    let domains = loaded.document().graph.domains();
    let mut text = format!("{} domain(s) in {}\n", domains.len(), path.display());
    for (index, domain) in domains.iter().enumerate() {
        text.push_str(&format!("{index}: {}\n", domain.summary()));
    }
    let mut value = domains_json(&domains);
    if let Some(fields) = value.as_object_mut() {
        fields.insert("project".to_owned(), json!(path));
        fields.insert("set".to_owned(), json!(applied));
    }
    Ok(Output { text, value })
}

/// Splits `0.blend`, `domain.0.blend`, `domains[0].blend` or `blend` into the
/// domain index and the field name.
fn split_field(key: &str) -> Result<(usize, String), CliError> {
    let key = key.trim();
    if let Some(rest) = key.strip_prefix("domains[")
        && let Some((index, field)) = rest.split_once("].")
    {
        return Ok((parse_index(index, "domain index")?, field.to_string()));
    }
    for prefix in ["domains.", "domain."] {
        if let Some(rest) = key.strip_prefix(prefix)
            && let Some((index, field)) = rest.split_once('.')
        {
            return Ok((parse_index(index, "domain index")?, field.to_string()));
        }
    }
    if let Some((index, field)) = key.split_once('.') {
        return Ok((parse_index(index, "domain index")?, field.to_string()));
    }
    Ok((0, key.to_string()))
}
