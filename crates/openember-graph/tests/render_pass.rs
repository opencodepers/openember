//! The pass lives in the scene JSON, so a reload draws the same pass.

use openember_graph::document::Document;
use openember_graph::presets;

fn render_params(document: &Document) -> openember_graph::RenderParams {
    document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            openember_graph::NodeKind::Render(params) => Some(params.clone()),
            _ => None,
        })
        .expect("a render node")
}

#[test]
fn a_pass_round_trips_through_scene_json() {
    let mut document = presets::plume_document();
    assert!(document.graph.set_render_pass("temperature"));
    let text = document.to_json().expect("json");
    assert!(text.contains("\"pass\": \"temperature\""));
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(render_params(&back).pass_name(), "temperature");
    assert_eq!(back, document);
}

#[test]
fn a_scene_without_a_pass_loads_as_beauty() {
    let document = presets::plume_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    let nodes = json["graph"]["nodes"].as_array_mut().expect("nodes");
    for node in nodes {
        if node["type"] == "render" {
            node.as_object_mut().expect("object").remove("pass");
        }
    }
    let back = Document::parse_json(&json.to_string()).expect("parse");
    assert_eq!(render_params(&back).pass_name(), "beauty");
}

#[test]
fn an_unknown_pass_name_falls_back_to_beauty() {
    let mut document = presets::plume_document();
    assert!(document.graph.set_render_pass("hologram"));
    assert_eq!(render_params(&document).pass_name(), "beauty");
    assert!(!openember_graph::Graph::default().set_render_pass("matte"));
}

#[test]
fn the_v046_render_settings_round_trip_and_old_files_keep_the_defaults() {
    let document = presets::plume_document();
    let defaults = render_params(&document);
    assert_eq!(defaults.render_resolution, 256);
    assert_eq!(defaults.render_samples, 8);
    assert_eq!(defaults.render_quality, "high");
    assert_eq!(defaults.self_shadow_distance, 0.65);
    assert_eq!(defaults.scatter_albedo, [0.88, 0.92, 0.96]);
    assert!(defaults.emission_temperature_ramp.is_empty());
    assert!(defaults.emission_density_ramp.is_empty());

    // An old document without the new keys loads with those defaults.
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    let old_keys = [
        "render_resolution",
        "render_samples",
        "render_quality",
        "self_shadow_distance",
        "shadow_softness",
        "scatter_albedo",
        "multiple_scattering",
        "emission_temperature_ramp",
        "emission_density_ramp",
    ];
    for node in json["graph"]["nodes"].as_array_mut().expect("nodes") {
        if node["type"] == "render" {
            for key in old_keys {
                node.as_object_mut().expect("object").remove(key);
            }
        }
    }
    let old = Document::parse_json(&json.to_string()).expect("old file loads");
    assert_eq!(
        render_params(&old),
        defaults,
        "old files load with today's defaults"
    );

    // Every new control survives a save and load.
    let mut changed = document.clone();
    let graph = &mut changed.graph;
    let id = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, openember_graph::NodeKind::Render(_)))
        .expect("render node")
        .id;
    let node = graph.node_mut(id).expect("node");
    if let openember_graph::NodeKind::Render(params) = &mut node.kind {
        params.render_resolution = 1920;
        params.render_samples = 64;
        params.render_quality = "draft".to_string();
        params.self_shadow_distance = 1.4;
        params.shadow_softness = 0.7;
        params.scatter_albedo = [0.7, 0.8, 0.9];
        params.multiple_scattering = 0.6;
        params.emission_temperature_ramp =
            vec![[1.0, 0.2, 0.05, 0.0, 0.25], [0.9, 0.95, 1.0, 1.0, 1.5]];
        params.emission_density_ramp = vec![[1.0, 1.0, 1.0, 0.0, 0.5], [1.0, 1.0, 1.0, 1.0, 1.0]];
    }
    let text = changed.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    let read = render_params(&back);
    assert_eq!(read.render_resolution, 1920);
    assert_eq!(read.render_samples, 64);
    assert_eq!(read.render_quality, "draft");
    assert_eq!(read.self_shadow_distance, 1.4);
    assert_eq!(read.shadow_softness, 0.7);
    assert_eq!(read.scatter_albedo, [0.7, 0.8, 0.9]);
    assert_eq!(read.multiple_scattering, 0.6);
    assert_eq!(read.emission_temperature_ramp.len(), 2);
    assert_eq!(read.emission_density_ramp.len(), 2);
    assert_eq!(back, changed);
}

#[test]
fn two_render_nodes_keep_their_own_v046_settings() {
    use openember_graph::{Graph, NodeKind, RenderParams};
    let mut graph = Graph::default();
    let first = graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("first");
    let second = graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("second");
    for (id, resolution, samples, aloof) in [(first, 640, 4, 0.3), (second, 1280, 32, 1.8)] {
        if let NodeKind::Render(params) = &mut graph.node_mut(id).expect("node").kind {
            params.render_resolution = resolution;
            params.render_samples = samples;
            params.self_shadow_distance = aloof;
            params.emission_temperature_ramp = vec![[1.0, 1.0, 1.0, 0.0, aloof]];
        }
    }
    let first_params = match &graph.node(first).expect("node").kind {
        NodeKind::Render(params) => params.clone(),
        _ => panic!("render node"),
    };
    let second_params = match &graph.node(second).expect("node").kind {
        NodeKind::Render(params) => params.clone(),
        _ => panic!("render node"),
    };
    assert_eq!(first_params.render_resolution, 640);
    assert_eq!(second_params.render_resolution, 1280);
    assert_eq!(first_params.render_samples, 4);
    assert_eq!(second_params.render_samples, 32);
    assert_eq!(first_params.self_shadow_distance, 0.3);
    assert_eq!(second_params.self_shadow_distance, 1.8);
    assert_eq!(
        first_params.emission_temperature_ramp,
        vec![[1.0, 1.0, 1.0, 0.0, 0.3]]
    );
    assert_eq!(
        second_params.emission_temperature_ramp,
        vec![[1.0, 1.0, 1.0, 0.0, 1.8]]
    );
}
