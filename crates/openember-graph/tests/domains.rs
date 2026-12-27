//! v0.44.0 simulation domains: list controls, `.ember` round trip and the
//! silent migration of an older project without a domain list.

use openember_graph::{
    DOCUMENT_VERSION, DomainBlend, DomainProjection, Graph, NodeKind, PROJECT_VERSION, Project,
    RenderParams, SimDomain, SimulationParams,
};

fn project_with_sim() -> Project {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("render");
    Project::new(openember_graph::Document::new("domains", graph))
}

fn temp_root(label: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-graph-domains-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    root
}

#[test]
fn the_simulation_node_has_one_main_domain_by_default() {
    let params = SimulationParams::default();
    assert_eq!(params.domains.len(), 1);
    assert_eq!(params.domains[0].name, "Main");
    assert_eq!(params.domains[0].resolution, params.grid_resolution);
    let mut graph = Graph::default();
    graph.add_node(NodeKind::Simulation(params)).expect("sim");
    assert_eq!(graph.domains().len(), 1);
}

#[test]
fn every_list_control_changes_the_ordered_list() {
    let mut params = SimulationParams::default();
    let first = params.add_domain();
    assert_eq!(params.domains.len(), 2);
    assert_eq!(first, 1);
    params.domains[first].name = "Embers".to_string();
    params.domains[first].blend = DomainBlend::Add;

    let copy = params.duplicate_domain(0).expect("copy");
    assert_eq!(copy, 1);
    assert_eq!(params.domains.len(), 3);
    assert_eq!(params.domains[1].name, "Main");

    assert!(params.move_domain(1, 2));
    assert_eq!(params.domains[2].name, "Main");
    assert_eq!(params.domains[2].blend, DomainBlend::Replace);

    assert!(params.remove_domain(0));
    assert_eq!(params.domains.len(), 2);
    assert!(params.remove_domain(0));
    assert_eq!(params.domains.len(), 1);
    assert!(!params.remove_domain(0), "the last domain stays");
}

#[test]
fn a_domain_clamps_its_fields_and_keeps_its_blend_and_projection() {
    let domain = SimDomain {
        name: "  ".to_string(),
        resolution: 4096,
        voxel_size: -2.0,
        bounds_min: [2.0, 0.0, 0.0],
        bounds_max: [2.0, 1.0, 1.0],
        step_scale: 99.0,
        substeps: 99,
        projection: DomainProjection::Accurate,
        enabled: false,
        blend: DomainBlend::Over,
        seed: 17,
    }
    .normalized();
    assert_eq!(domain.name, "Domain");
    assert_eq!(domain.resolution, 256);
    assert!(domain.voxel_size > 0.0);
    assert!(domain.bounds_max[0] > domain.bounds_min[0]);
    assert_eq!(domain.step_scale, 8.0);
    assert_eq!(domain.substeps, 16);
    assert_eq!(domain.projection, DomainProjection::Accurate);
    assert_eq!(domain.blend, DomainBlend::Over);
    assert!(!domain.enabled);
    assert_eq!(domain.seed, 17);
    assert_eq!(domain.projection.preset().iterations(), 64);
    assert_eq!(
        DomainProjection::parse("accurate"),
        Some(DomainProjection::Accurate)
    );
    assert_eq!(DomainBlend::parse("max"), Some(DomainBlend::Max));
}

#[test]
fn every_domain_survives_save_load_and_reopen() {
    let root = temp_root("roundtrip");
    let mut project = project_with_sim();
    let id = project
        .document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .expect("sim");
    let params = SimulationParams {
        domains: vec![
            SimDomain {
                name: "Core".to_string(),
                resolution: 32,
                voxel_size: 0.05,
                bounds_min: [0.1, 0.0, 0.1],
                bounds_max: [0.9, 1.0, 0.9],
                step_scale: 1.0,
                substeps: 2,
                projection: DomainProjection::Fast,
                enabled: true,
                blend: DomainBlend::Replace,
                seed: 11,
            },
            SimDomain {
                name: "Embers".to_string(),
                resolution: 16,
                voxel_size: 0.1,
                bounds_min: [0.3, 0.2, 0.3],
                bounds_max: [0.7, 0.8, 0.7],
                step_scale: 1.25,
                substeps: 1,
                projection: DomainProjection::Accurate,
                enabled: false,
                blend: DomainBlend::Over,
                seed: 29,
            },
        ],
        ..SimulationParams::default()
    };
    if let Some(node) = project.document.graph.node_mut(id)
        && let NodeKind::Simulation(slot) = &mut node.kind
    {
        *slot = params.clone();
    }
    let path = root.join("domains.ember");
    project.save(&path).expect("save");
    let loaded = Project::load(&path).expect("load");
    assert_eq!(loaded.version, PROJECT_VERSION);
    assert_eq!(loaded.version, 6);
    assert_eq!(loaded.document.graph.domains(), params.domains);
    // Saving the loaded file again is stable.
    let text = loaded.to_json().expect("json");
    let reopened = Project::parse_json(&text).expect("reopen");
    assert_eq!(reopened.document.graph.domains(), params.domains);
    let _ = std::fs::remove_dir_all(&root);
}

fn strip_domains(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("type").and_then(|kind| kind.as_str()) == Some("simulation") {
                map.remove("domains");
            }
            for child in map.values_mut() {
                strip_domains(child);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                strip_domains(item);
            }
        }
        _ => {}
    }
}

#[test]
fn an_old_project_without_domains_loads_and_is_upgraded_silently() {
    let mut project = project_with_sim();
    let id = project
        .document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .expect("sim");
    if let Some(node) = project.document.graph.node_mut(id)
        && let NodeKind::Simulation(params) = &mut node.kind
    {
        params.grid_resolution = 48;
        params.substeps = 3;
        params.domains.clear();
    }
    let mut value = serde_json::to_value(&project).expect("value");
    strip_domains(&mut value);
    value["version"] = serde_json::json!(5);
    value["document"]["version"] = serde_json::json!(DOCUMENT_VERSION);
    let old_text = serde_json::to_string_pretty(&value).expect("old json");
    assert!(
        !old_text.contains("\"domains\": ["),
        "the old file has no domain list"
    );
    let loaded = Project::parse_json(&old_text).expect("old file loads");
    assert_eq!(loaded.version, PROJECT_VERSION);
    let domains = loaded.document.graph.domains();
    assert_eq!(domains.len(), 1);
    assert_eq!(domains[0].name, "Main");
    assert_eq!(domains[0].resolution, 48);
    assert_eq!(domains[0].substeps, 3);
    // The next save carries the migrated list.
    let saved = loaded.to_json().expect("saved");
    assert!(saved.contains("\"domains\": ["));
    assert!(saved.contains("\"Main\""));
    assert!(saved.contains("\"version\": 6"));
}

#[test]
fn an_old_bare_document_without_domains_also_loads() {
    let mut document = project_with_sim().document;
    let id = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .expect("sim");
    if let Some(node) = document.graph.node_mut(id)
        && let NodeKind::Simulation(params) = &mut node.kind
    {
        params.grid_resolution = 64;
        params.domains.clear();
    }
    let mut value = serde_json::to_value(&document).expect("value");
    strip_domains(&mut value);
    let old_text = serde_json::to_string_pretty(&value).expect("old json");
    let loaded = openember_graph::Document::parse_json(&old_text).expect("document loads");
    let domains = loaded.graph.domains();
    assert_eq!(domains.len(), 1);
    assert_eq!(domains[0].name, "Main");
    assert_eq!(domains[0].resolution, 64);
}
