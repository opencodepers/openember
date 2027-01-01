//! Mesh shapes: reading an OBJ, sampling its surface and colliding with it.

use std::path::Path;

use openember_core::Grid;
use openember_graph::document::Document;
use openember_graph::params::{MeshMode, MeshShape, ShapeParams};
use openember_graph::presets;
use openember_graph::sample::mesh::sample_cells;

/// The repo root, so `assets/meshes/...` resolves from a crate test.
fn root() -> &'static Path {
    Path::new("../..")
}

const TWO_TRIANGLES: &str = "\
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
f 1 2 3
f 1 3 4
";

#[test]
fn an_obj_with_two_triangles_parses_two_faces() {
    let triangles = openember_graph::colliders::parse(TWO_TRIANGLES, "two").expect("parses");
    assert_eq!(triangles.len(), 2);
    // Four vertices become six triangle corners.
    assert_eq!(triangles[1].len(), 3);
    assert_eq!(triangles[0][0], [0.0, 0.0, 0.0]);
    assert_eq!(triangles[1][2], [0.0, 1.0, 0.0]);
}

#[test]
fn sampled_points_sit_on_the_mesh_surface() {
    let surface = openember_mesh::Surface::new(
        openember_graph::colliders::parse(TWO_TRIANGLES, "two").unwrap(),
    );
    let points = surface.sample_surface(300, 11, [0.0, 0.0, 0.0], 1.0, [0.0; 3]);
    assert_eq!(points.len(), 300);
    for point in points {
        assert!(point[2].abs() < 1.0e-5, "off the plane: {point:?}");
        // Centred on its bounds, the unit square runs -0.5..0.5.
        assert!(point[0].abs() <= 0.5 + 1.0e-5);
        assert!(point[1].abs() <= 0.5 + 1.0e-5);
    }
}

#[test]
fn the_same_seed_gives_the_same_points() {
    let surface = openember_mesh::Surface::new(
        openember_graph::colliders::parse(TWO_TRIANGLES, "two").unwrap(),
    );
    let first = surface.sample_surface(64, 5, [0.0, 0.1, 0.0], 2.0, [0.0; 3]);
    let again = surface.sample_surface(64, 5, [0.0, 0.1, 0.0], 2.0, [0.0; 3]);
    assert_eq!(first, again);
}

#[test]
fn a_missing_mesh_gives_a_plain_error_and_the_scene_still_loads() {
    let mut document = presets::funnel_flame_document();
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh.path = "assets/meshes/not-here.obj".to_string();
        }
    }
    // The document still compiles: the shape falls back to its primitive.
    let compiled = document
        .compile_with_root(root())
        .expect("a missing mesh does not fail the document");
    let emitter = compiled.emitters.first().expect("one emitter");
    assert!(emitter.samples.is_empty(), "no samples without a file");
    let error = emitter
        .shape
        .mesh_error
        .as_deref()
        .expect("the shape reports why");
    assert!(error.contains("mesh not found"), "{error}");
    assert!(error.contains("not-here.obj"), "{error}");
    // And the file on disk still round-trips.
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back, document);
}

#[test]
fn a_mesh_shape_saves_its_rotation_and_defaults_to_zero() {
    let mut document = presets::funnel_flame_document();
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh.rotation = [15.0, 30.0, 45.0];
        }
    }
    let text = document.to_json().expect("json");
    assert!(
        text.contains("\"rotation\""),
        "rotation saved in the project"
    );
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back, document);
    let saved = shape_ids(&back).into_iter().find_map(|id| {
        let node = back.graph.node(id)?;
        match &node.kind {
            openember_graph::NodeKind::Shape(shape) => Some(shape.mesh.rotation),
            _ => None,
        }
    });
    assert_eq!(saved, Some([15.0, 30.0, 45.0]));
    let old = MeshShape::emit("assets/meshes/sphere.obj", 10, [0.0; 3], 1.0);
    assert_eq!(
        old.rotation, [0.0; 3],
        "old projects without rotation read zero"
    );
}

#[test]
fn a_mesh_preset_reports_a_non_zero_sample_count() {
    for name in ["funnel_flame", "chalice_smoke"] {
        let document = presets::graph_preset(name).expect("a preset");
        let compiled = document
            .compile_with_root(root())
            .expect("the preset compiles");
        let emitter = compiled.emitters.first().expect("one emitter");
        assert!(
            emitter.samples.len() > 1_000,
            "{name} sampled {} points",
            emitter.samples.len()
        );
        assert!(emitter.shape.mesh_error.is_none(), "{name} read its file");
    }
}

#[test]
fn a_mesh_shape_fills_cells_around_its_surface_points() {
    let document = presets::funnel_flame_document();
    let compiled = document.compile_with_root(root()).expect("compiles");
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.0 / 32.0,
    };
    let field = openember_graph::sample::emitter_field(grid, &compiled.emitters, 0.0);
    let burning = field.iter().filter(|value| **value > 0.0).count();
    assert!(burning > 20, "the mesh lights {burning} cells");
}

#[test]
fn a_colliding_mesh_shape_adds_a_solid() {
    let mut document = presets::chalice_smoke_document();
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh.mode = MeshMode::Collide;
        }
    }
    let compiled = document.compile_with_root(root()).expect("compiles");
    assert!(
        compiled.colliders.iter().any(|collider| collider.inside),
        "a mesh shape in collide mode adds a solid"
    );
}

#[test]
fn sample_cells_are_inside_the_grid() {
    let grid = Grid {
        size: [16; 3],
        cell_size: 0.1,
    };
    let cells = sample_cells(grid, &[[0.0, 0.0, 0.0], [5.0, 5.0, 5.0]]);
    assert_eq!(cells.len(), 2, "both points clamp into the grid");
    assert!(cells.iter().all(|index| (*index as usize) < 16 * 16 * 16));
    assert!(sample_cells(grid, &[]).is_empty());
}

#[test]
fn a_mesh_shape_saves_its_settings_in_the_scene() {
    let mut document = presets::funnel_flame_document();
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh = MeshShape::emit(presets::FUNNEL, 1_234, [0.0, 0.1, 0.0], 1.5)
                .with_injection(0.4, 1.1);
        }
    }
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    let shape = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            openember_graph::NodeKind::Shape(shape) => Some(shape.clone()),
            _ => None,
        })
        .expect("a shape");
    assert_eq!(shape.mesh.samples, 1_234);
    assert_eq!(shape.mesh.scale, 1.5);
    assert_eq!(shape.mesh.density, 0.4);
    assert_eq!(shape.mesh.temperature, 1.1);
    assert_eq!(shape.mesh.path, presets::FUNNEL);
    // The error field is not saved.
    assert!(shape.mesh_error.is_none());
}

/// Ids of every Shape node in a document.
fn shape_ids(document: &Document) -> Vec<openember_graph::NodeId> {
    document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, openember_graph::NodeKind::Shape(_)))
        .map(|node| node.id)
        .collect()
}

/// A shape built only to keep the primitive fallback honest.
#[allow(dead_code)]
fn primitive() -> ShapeParams {
    ShapeParams::sphere(0.1, [0.0; 3])
}

#[test]
fn a_junk_obj_shows_a_plain_error_and_the_scene_still_loads() {
    let file = std::env::temp_dir().join(format!("openember-junk-{}.obj", std::process::id()));
    std::fs::write(&file, "not an obj at all\njust words\n").expect("write junk");
    let path = file.to_string_lossy().to_string();

    let mut document = presets::funnel_flame_document();
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh.path = path.clone();
        }
    }

    // The compile still succeeds and the shape falls back to its primitive.
    let compiled = document.compile_with_root(root()).expect("compiles");
    let emitter = compiled.emitters.first().expect("one emitter");
    assert!(emitter.samples.is_empty(), "no samples from junk");
    assert_eq!(
        emitter.shape.mesh_error.as_deref(),
        Some(format!("mesh is not a valid OBJ: {path}").as_str())
    );

    // And the document itself carries the line for the panel.
    document.sync_mesh_errors(Some(root()));
    let shape = shape_ids(&document)
        .into_iter()
        .find_map(|id| match &document.graph.node(id)?.kind {
            openember_graph::NodeKind::Shape(shape) => Some(shape.clone()),
            _ => None,
        })
        .expect("a shape");
    assert_eq!(
        shape.mesh_error.as_deref(),
        Some(format!("mesh is not a valid OBJ: {path}").as_str())
    );

    // The line is not saved, so the file round-trips to a shape without it.
    for id in shape_ids(&document) {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            shape.mesh_error = None;
        }
    }
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back, document);
    let _ = std::fs::remove_file(&file);
}
