//! `node`: list a project's nodes, read one parameter, or set any parameter
//! of any node by name and save the `.ember` project.
//!
//! Paths are the JSON keys of the node's parameter block, dotted for nested
//! objects. For example `node set project.ember Volume\ Shade ao_intensity=0.4`
//! or `node set project.ember #4 backplate=true backplate_top=[0.1,0.2,0.3]`.
//! The value is read as JSON when it parses, otherwise as a string, and the
//! whole node is deserialized again before the file is saved, so a wrong type
//! or an unknown key is refused with a clear message.

use std::path::PathBuf;

use openember_graph::{NodeKind, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::Output;

/// Runs the `node` command.
pub fn node(parsed: &Parsed) -> Result<Output, CliError> {
    let action = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("node needs an action: list, get or set"))?;
    let project_path = PathBuf::from(
        parsed
            .arg(1)
            .ok_or_else(|| CliError::usage("node needs <project>"))?,
    );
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
    let rest: Vec<String> = parsed.args.iter().skip(2).cloned().collect();
    match action {
        "list" => {
            let target = rest.first().map(String::as_str);
            list(&project, &project_path, target)
        }
        "get" => {
            let target = rest
                .first()
                .ok_or_else(|| CliError::usage("node get needs a node name or #id"))?;
            let path = rest
                .get(1)
                .ok_or_else(|| CliError::usage("node get needs a parameter path"))?;
            let id = resolve(&project, target)?;
            let node = project
                .document
                .graph
                .node(id)
                .ok_or_else(|| CliError::new("node", format!("node {target} is missing")))?;
            let value = node_value(&node.kind);
            let found = lookup(&value, path).ok_or_else(|| {
                CliError::new(
                    "param",
                    format!(
                        "node {} ({}) has no parameter {path:?}; run node list to see its keys",
                        node.name,
                        node.kind.label()
                    ),
                )
            })?;
            Ok(Output {
                text: format!("{path} = {}", text_value(&found)),
                value: json!({
                    "project": project_path.to_string_lossy(),
                    "id": node.id.0,
                    "node": node.name,
                    "type": node.kind.label(),
                    "path": path,
                    "value": found,
                }),
            })
        }
        "set" => {
            let target = rest
                .first()
                .ok_or_else(|| CliError::usage("node set needs a node name or #id"))?;
            let assignments: Vec<&str> = rest.iter().skip(1).map(String::as_str).collect();
            if assignments.is_empty() {
                return Err(CliError::usage(
                    "node set needs at least one path=value assignment",
                ));
            }
            let id = resolve(&project, target)?;
            let node = project
                .document
                .graph
                .node_mut(id)
                .ok_or_else(|| CliError::new("node", format!("node {target} is missing")))?;
            let name = node.name.clone();
            let kind = node.kind.label().to_string();
            let mut value = node_value(&node.kind);
            // The `type` tag is hidden from the parameter paths but is needed
            // again when the edited object is deserialized into a node kind.
            let tag = serde_json::to_value(&node.kind)
                .ok()
                .and_then(|full| full.get("type").cloned());
            let mut changed: Vec<(String, Value)> = Vec::new();
            for assignment in assignments {
                let Some((path, text)) = assignment.split_once('=') else {
                    return Err(CliError::usage(format!(
                        "assignment {assignment:?} needs the form path=value"
                    )));
                };
                let path = path.trim();
                if path.is_empty() {
                    return Err(CliError::usage(format!(
                        "assignment {assignment:?} has no parameter path"
                    )));
                }
                let parsed = parse_value(text.trim());
                set_at(&mut value, path, parsed.clone()).map_err(|message| {
                    CliError::new(
                        "param",
                        format!("node {name} ({kind}): {message}; run node list to see its keys"),
                    )
                })?;
                changed.push((path.to_string(), parsed));
            }
            if let (Some(object), Some(tag)) = (value.as_object_mut(), tag) {
                object.insert("type".to_string(), tag);
            }
            let next: NodeKind = serde_json::from_value(value.clone()).map_err(|error| {
                CliError::new(
                    "param",
                    format!("node {name} ({kind}) rejected the value: {error}"),
                )
            })?;
            node.kind = next;
            let out = match parsed.flag("--out") {
                Some(path) => PathBuf::from(path),
                None => project_path.clone(),
            };
            project.save(&out).map_err(|error| {
                CliError::new("io", format!("cannot save {}: {error}", out.display()))
            })?;
            let mut text = String::new();
            for (path, value) in &changed {
                text.push_str(&format!("{path} = {}\n", text_value(value)));
            }
            text.push_str(&format!("saved {}\n", out.display()));
            Ok(Output {
                text,
                value: json!({
                    "project": project_path.to_string_lossy(),
                    "saved": out.to_string_lossy(),
                    "changed": true,
                    "id": id.0,
                    "node": name,
                    "type": kind,
                    "assignments": changed.iter().map(|(path, value)| json!({
                        "path": path,
                        "value": value,
                    })).collect::<Vec<Value>>(),
                }),
            })
        }
        other => Err(CliError::usage(format!(
            "unknown node action {other:?}; expected list, get or set"
        ))),
    }
}

/// Lists the parameters of one node, or of every node when `target` is absent.
fn list(
    project: &Project,
    project_path: &std::path::Path,
    target: Option<&str>,
) -> Result<Output, CliError> {
    let mut rows: Vec<(u64, String, &'static str, Value)> = Vec::new();
    if let Some(target) = target {
        let id = resolve(project, target)?;
        let node = project
            .document
            .graph
            .node(id)
            .ok_or_else(|| CliError::new("node", format!("node {target} is missing")))?;
        rows.push((
            node.id.0,
            node.name.clone(),
            node.kind.label(),
            node_value(&node.kind),
        ));
    } else {
        for node in project.document.graph.nodes() {
            rows.push((
                node.id.0,
                node.name.clone(),
                node.kind.label(),
                node_value(&node.kind),
            ));
        }
    }
    let mut text = String::new();
    let mut nodes = Vec::new();
    for (id, name, kind, value) in &rows {
        let params = value.as_object().cloned().unwrap_or_default();
        if target.is_some() {
            for (key, item) in &params {
                text.push_str(&format!("{key} = {}\n", text_value(item)));
            }
        } else {
            text.push_str(&format!(
                "{id:>4}  {name:<20}  {kind:<18}  {} key(s)\n",
                params.len()
            ));
        }
        nodes.push(json!({
            "id": id,
            "name": name,
            "type": kind,
            "params": params,
        }));
    }
    Ok(Output {
        text,
        value: json!({
            "project": project_path.to_string_lossy(),
            "nodes": nodes,
        }),
    })
}

/// The parameter object of a node kind: every field except the `type` tag.
fn node_value(kind: &NodeKind) -> Value {
    let mut value = serde_json::to_value(kind).unwrap_or(Value::Null);
    if let Some(object) = value.as_object_mut() {
        object.remove("type");
    }
    value
}

/// Resolves a node name, id (`12` or `#12`) to its id.
fn resolve(project: &Project, target: &str) -> Result<openember_graph::NodeId, CliError> {
    use openember_graph::NodeId;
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
        [one] => Ok(*one),
        [] => Err(CliError::new(
            "node",
            format!("no node named {target:?}; run node list to see them"),
        )),
        _ => Err(CliError::new(
            "node",
            format!("more than one node is named {target:?}; use the node id"),
        )),
    }
}

/// Reads one dotted path from a JSON value. Numeric segments index arrays.
fn lookup(value: &Value, path: &str) -> Option<Value> {
    let mut current = value;
    for segment in path.split('.') {
        match current {
            Value::Object(map) => current = map.get(segment)?,
            Value::Array(list) => current = list.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        }
    }
    Some(current.clone())
}

/// Sets one dotted path inside a JSON value, keeping the existing value's type
/// shape where it is an object or array.
fn set_at(value: &mut Value, path: &str, next: Value) -> Result<(), String> {
    let segments: Vec<&str> = path.split('.').collect();
    let (last, parents) = segments.split_last().ok_or("empty path")?;
    let mut current = value;
    for segment in parents {
        match current {
            Value::Object(map) => {
                current = map
                    .get_mut(*segment)
                    .ok_or_else(|| format!("no parameter {segment:?} on the way to {path:?}"))?;
            }
            Value::Array(list) => {
                let index = segment
                    .parse::<usize>()
                    .map_err(|_| format!("{segment:?} is not an array index"))?;
                current = list
                    .get_mut(index)
                    .ok_or_else(|| format!("array index {index} is out of range"))?;
            }
            _ => return Err(format!("{segment:?} is not a group of parameters")),
        }
    }
    match current {
        Value::Object(map) => {
            if !map.contains_key(*last) {
                return Err(format!("no parameter {path:?}"));
            }
            map.insert((*last).to_string(), next);
            Ok(())
        }
        Value::Array(list) => {
            let index = last
                .parse::<usize>()
                .map_err(|_| format!("{last:?} is not an array index"))?;
            if index >= list.len() {
                return Err(format!("array index {index} is out of range"));
            }
            list[index] = next;
            Ok(())
        }
        _ => Err(format!("no parameter {path:?}")),
    }
}

/// Parses a command-line value: JSON first, then a plain string.
fn parse_value(text: &str) -> Value {
    if text.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if text.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        return value;
    }
    Value::String(text.to_string())
}

/// Compact text for a JSON value.
fn text_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}
