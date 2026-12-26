//! `graph tree`: list every node of a project graph by EmberGen section, with
//! its parent section, its parent and child links, and its parameter count.

use std::path::PathBuf;

use openember_graph::{Document, NodeId, NodeKind, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

const SECTIONS: [&str; 6] = ["Emit", "Forces", "Colliders", "Sim", "Render", "Output"];

fn section(kind: &NodeKind) -> &'static str {
    match kind {
        NodeKind::Emitter(_)
        | NodeKind::ParticleEmitter(_)
        | NodeKind::Shape(_)
        | NodeKind::ShapeTransform(_)
        | NodeKind::ShapeBlend(_)
        | NodeKind::ShapeModifier(_)
        | NodeKind::ShapeNoise(_)
        | NodeKind::Import(_)
        | NodeKind::MeshImport(_)
        | NodeKind::VdbImport(_)
        | NodeKind::MidiImport(_)
        | NodeKind::CameraImport(_) => "Emit",
        NodeKind::Force(_) => "Forces",
        NodeKind::Collider(_) | NodeKind::CylinderCollider(_) | NodeKind::VolumeMask(_) => {
            "Colliders"
        }
        NodeKind::Simulation(_)
        | NodeKind::Modulator(_)
        | NodeKind::Oscillator(_)
        | NodeKind::Blur(_)
        | NodeKind::Remap(_)
        | NodeKind::Transform(_)
        | NodeKind::Blend(_)
        | NodeKind::VolumeBlur(_)
        | NodeKind::VolumeRemap(_)
        | NodeKind::VolumeTransform(_)
        | NodeKind::VolumeBlend(_) => "Sim",
        NodeKind::Render(_) => "Output",
        _ => "Render",
    }
}

/// Reads the graph of a project, a bare document or a legacy scene file.
fn read_graph(path: &PathBuf) -> Result<(String, Document), CliError> {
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
        .and_then(|format| format.as_str())
        == Some(openember_graph::PROJECT_FORMAT);
    let is_document = value
        .as_ref()
        .is_some_and(|value| value.get("graph").is_some());
    if is_project && let Ok(project) = Project::parse_json(&text) {
        return Ok((project.document.name.clone(), project.document));
    }
    if is_document && let Ok(document) = Document::parse_json(&text) {
        return Ok((document.name.clone(), document));
    }
    let scene = openember_io::load_scene(path).map_err(export_error)?;
    let document = openember_graph::presets::graph_preset(&scene.preset)
        .or_else(|| openember_graph::presets::graph_preset("vortex_plume"))
        .unwrap_or_else(openember_graph::presets::plume_document);
    Ok((scene.preset.clone(), document))
}

/// Runs `graph tree`.
pub fn tree(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("graph tree needs <project>"))?,
    );
    let (name, document) = read_graph(&path)?;
    let filter = parsed.flag("--filter").unwrap_or("").trim().to_lowercase();
    let graph = &document.graph;
    let keep = |id: NodeId| -> bool {
        filter.is_empty()
            || graph
                .node(id)
                .is_some_and(|node| node.name.to_lowercase().contains(&filter))
    };
    let upstream = |id: NodeId| -> Vec<NodeId> {
        let mut out = Vec::new();
        for link in graph.links() {
            if link.to.node == id && !out.contains(&link.from.node) {
                out.push(link.from.node);
            }
        }
        out
    };
    let downstream = |id: NodeId| -> Vec<NodeId> {
        let mut out = Vec::new();
        for link in graph.links() {
            if link.from.node == id && !out.contains(&link.to.node) {
                out.push(link.to.node);
            }
        }
        out
    };

    let mut text = format!(
        "{name} ({} node(s), {} link(s))\n",
        graph.nodes().len(),
        graph.links().len()
    );
    let mut sections_value = Vec::new();
    let mut total_params = 0usize;
    for section_name in SECTIONS {
        let nodes: Vec<_> = graph
            .nodes()
            .iter()
            .filter(|node| section(&node.kind) == section_name && keep(node.id))
            .collect();
        if nodes.is_empty() {
            continue;
        }
        text.push_str(&format!("{section_name} ({})\n", nodes.len()));
        let mut nodes_value = Vec::new();
        for node in &nodes {
            let params = openember_graph::numeric_paths(&node.kind).len();
            total_params += params;
            let parents = upstream(node.id);
            let feeds = downstream(node.id);
            let parents_text = if parents.is_empty() {
                "none".to_string()
            } else {
                parents
                    .iter()
                    .map(|id| id.0.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            text.push_str(&format!(
                "  {} [{}] parent: {}; params: {}; inputs: {}\n",
                node.name,
                node.kind.label(),
                section_name,
                params,
                parents_text
            ));
            nodes_value.push(json!({
                "id": node.id.0,
                "name": node.name,
                "type": node.kind.label(),
                "section": section_name,
                "parent": section_name,
                "parents": parents.iter().map(|id| id.0).collect::<Vec<_>>(),
                "inputs": parents.iter().map(|id| id.0).collect::<Vec<_>>(),
                "feeds": feeds.iter().map(|id| id.0).collect::<Vec<_>>(),
                "params": params,
            }));
        }
        sections_value.push(json!({
            "section": section_name,
            "parent": section_name,
            "nodes": nodes_value,
        }));
    }
    let nodes_value: Vec<Value> = sections_value
        .iter()
        .flat_map(|section| {
            section["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect();
    let _ = &sections_value;
    Ok(Output {
        text,
        value: json!({
            "path": path,
            "name": name,
            "node_count": nodes_value.len(),
            "link_count": graph.links().len(),
            "parameter_count": total_params,
            "nodes": nodes_value,
            "sections": sections_value,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_match_the_egui_groups() {
        for kind in [
            NodeKind::Emitter(Default::default()),
            NodeKind::Force(Default::default()),
            NodeKind::Collider(Default::default()),
            NodeKind::Simulation(Default::default()),
            NodeKind::PointLight(Default::default()),
            NodeKind::Render(Default::default()),
        ] {
            assert!(SECTIONS.contains(&section(&kind)));
        }
        assert_eq!(section(&NodeKind::Emitter(Default::default())), "Emit");
        assert_eq!(section(&NodeKind::Simulation(Default::default())), "Sim");
        assert_eq!(section(&NodeKind::Render(Default::default())), "Output");
    }
}
