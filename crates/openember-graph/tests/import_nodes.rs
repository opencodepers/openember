//! The three import nodes: a mesh file, a volume grid and a camera file.

use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{
    ColliderKind, Document, Graph, MeshImportParams, MeshShape, NodeKind, PinKind,
};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_three_import_nodes_are_in_the_add_list() {
    let catalogue = NodeKind::catalogue();
    for label in ["Mesh Import", "VDB Import", "Camera Import"] {
        assert!(
            catalogue.iter().any(|kind| kind.label() == label),
            "{label} is missing from the add list"
        );
    }
}

#[test]
fn a_mesh_import_has_a_shape_pin_and_a_collider_pin() {
    let kind = NodeKind::MeshImport(MeshImportParams::default());
    assert_eq!(kind.outputs(), &[PinKind::Shape, PinKind::Collider]);
    assert!(
        kind.inputs().is_empty(),
        "an import reads a file, not a pin"
    );
    let kind = NodeKind::VdbImport(Default::default());
    assert_eq!(kind.outputs(), &[PinKind::Scene]);
    let kind = NodeKind::CameraImport(Default::default());
    assert_eq!(kind.outputs(), &[PinKind::Scene]);
}

#[test]
fn a_mesh_import_is_a_solid_for_the_solver() {
    let document = graph_preset("mesh_stream").expect("the preset");
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    let solid = compiled
        .colliders
        .iter()
        .find(|collider| collider.kind == ColliderKind::Mesh)
        .expect("the sphere is a solid");
    assert_eq!(solid.mesh.as_deref(), Some("assets/meshes/sphere.obj"));
    assert!(solid.inside, "the closed mesh is marked inside");
}

#[test]
fn a_mesh_import_can_be_an_emitter_surface() {
    // A fresh emitter with no shape of its own takes the mesh as its surface.
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one solver");
    let emitter = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("an emitter");
    let params = MeshImportParams {
        mesh: MeshShape::emit("assets/meshes/sphere.obj", 240, [0.0; 3], 0.8),
        ..MeshImportParams::default()
    };
    let import = graph
        .add_node(NodeKind::MeshImport(params))
        .expect("an import");
    let wire = |graph: &mut Graph, from, kind: PinKind, to| {
        graph
            .add_link(
                openember_graph::PinRef::new(from, openember_graph::Pin::output(kind)),
                openember_graph::PinRef::new(to, openember_graph::Pin::input(kind)),
            )
            .expect("a link");
    };
    wire(&mut graph, import, PinKind::Shape, emitter);
    wire(&mut graph, emitter, PinKind::Emitter, simulation);
    let document = Document::new("surface", graph);
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    let source = compiled
        .emitters
        .iter()
        .find(|emitter| !emitter.samples.is_empty())
        .expect("a surface emitter");
    assert_eq!(source.shape.mesh.path, "assets/meshes/sphere.obj");
    assert!(
        source.shape.mesh_error.is_none(),
        "{:?}",
        source.shape.mesh_error
    );
    assert!(
        source.samples.len() >= 240,
        "{} samples",
        source.samples.len()
    );
}

#[test]
fn an_import_saves_its_file_and_not_its_loaded_numbers() {
    let mut graph = Graph::default();
    let import = graph
        .add_node(NodeKind::MeshImport(MeshImportParams {
            mesh: MeshShape::collide("assets/meshes/sphere.obj", [0.1, 0.0, 0.0], 0.8),
            flow: Default::default(),
            triangles: 768,
            source_bytes: 4321,
            bounds_min: [-0.5, -0.5, -0.5],
            bounds_max: [0.5, 0.5, 0.5],
            error: Some("a stale reason".to_string()),
            seed_domain: 0,
        }))
        .expect("fits");
    let document = Document::new("imports", graph);
    let text = document.to_json().expect("json");
    assert!(!text.contains("a stale reason"), "the error is not saved");
    assert!(!text.contains("768"), "the count is not saved");
    assert!(
        !text.contains("4321"),
        "the parsed source bytes are not saved"
    );
    assert!(text.contains("sphere.obj"), "the path is saved");
    let read = Document::parse_json(&text).expect("reads back");
    let node = read.graph.node(import).expect("the node");
    let NodeKind::MeshImport(params) = &node.kind else {
        panic!("the kind changed");
    };
    assert_eq!(params.mesh.path, "assets/meshes/sphere.obj");
    assert_eq!(params.triangles, 0, "a fresh load starts unread");
    assert!(params.error.is_none());
}

#[test]
fn a_camera_import_keeps_its_place_in_the_scene() {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one solver");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render node");
    let camera = graph
        .add_node(NodeKind::CameraImport(Default::default()))
        .expect("an import");
    let wire = |graph: &mut Graph, from, kind: PinKind, to| {
        graph
            .add_link(
                openember_graph::PinRef::new(from, openember_graph::Pin::output(kind)),
                openember_graph::PinRef::new(to, openember_graph::Pin::input(kind)),
            )
            .expect("a link");
    };
    wire(&mut graph, simulation, PinKind::Simulation, render);
    wire(&mut graph, camera, PinKind::Scene, render);
    let document = Document::new("shot", graph);
    let text = document.to_json().expect("json");
    let read = Document::parse_json(&text).expect("reads back");
    assert!(
        read.graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::CameraImport(_)))
    );
}

#[test]
fn the_preset_holds_a_mesh_collider_and_a_stream() {
    assert!(GRAPH_PRESET_NAMES.contains(&"mesh_stream"));
    let document = graph_preset("mesh_stream").expect("the preset");
    let labels: Vec<&str> = document
        .graph
        .nodes()
        .iter()
        .map(|node| node.kind.label())
        .collect();
    assert!(labels.contains(&"Mesh Import"), "{labels:?}");
    assert!(labels.contains(&"Force"), "the stream needs a push");
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    assert!(!compiled.emitters.is_empty());
    assert!(!compiled.colliders.is_empty());
}

#[test]
fn a_scene_with_no_import_is_unchanged() {
    let document = graph_preset("thin_haze").expect("the preset");
    assert!(
        !document.graph.nodes().iter().any(|node| matches!(
            node.kind,
            NodeKind::MeshImport(_) | NodeKind::VdbImport(_) | NodeKind::CameraImport(_)
        )),
        "the older preset gained an import"
    );
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    assert!(
        compiled.colliders.is_empty(),
        "an older scene gained a solid"
    );
}
