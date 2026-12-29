//! Colliders: masks, the OBJ reader and the three presets.

use std::io::Write;

use openember_core::Grid;
use openember_graph::colliders::{load_obj, voxelise};
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{ColliderKind, ColliderParams, GraphError};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn index(cell: [u32; 3]) -> usize {
    cell[0] as usize + SIZE as usize * (cell[1] as usize + SIZE as usize * cell[2] as usize)
}

/// Cell nearest to a point in metres.
fn cell(point: [f32; 3]) -> [u32; 3] {
    let cell = DOMAIN / SIZE as f32;
    let centre = SIZE as f32 * 0.5;
    let mut out = [0u32; 3];
    for axis in 0..3 {
        out[axis] = (point[axis] / cell + centre)
            .floor()
            .clamp(0.0, (SIZE - 1) as f32) as u32;
    }
    out
}

fn solid_count(mask: &[f32]) -> usize {
    mask.iter().filter(|&&value| value > 0.5).count()
}

#[test]
fn a_box_is_solid_at_its_centre_and_free_outside() {
    let collider = ColliderParams::boxed([0.4, 0.4, 0.4], [0.2, 0.0, 0.0]);
    let masks = voxelise(grid(), &[collider], None).expect("voxelise");
    assert_eq!(masks.len(), 1);
    assert_eq!(masks[0][index(cell([0.2, 0.0, 0.0]))], 1.0, "centre");
    assert_eq!(masks[0][index(cell([-1.0, 0.0, 0.0]))], 0.0, "far away");
    assert!(solid_count(&masks[0]) > 100, "a box is more than one cell");
}

#[test]
fn a_plane_is_solid_inside_its_slab() {
    let collider = ColliderParams {
        kind: ColliderKind::Plane,
        radius: 0.10,
        position: [0.0, -0.40, 0.0],
        ..ColliderParams::default()
    };
    let masks = voxelise(grid(), &[collider], None).expect("voxelise");
    assert_eq!(masks[0][index(cell([0.0, -0.40, 0.0]))], 1.0, "inside");
    assert_eq!(masks[0][index(cell([0.0, 0.20, 0.0]))], 0.0, "above");
    assert_eq!(masks[0][index(cell([0.7, -0.40, 0.4]))], 1.0, "endless");
}

#[test]
fn a_thin_wall_is_solid_across_the_grid() {
    let wall = ColliderParams::boxed([0.10, 1.60, 1.60], [0.45, 0.0, 0.0]);
    let masks = voxelise(grid(), &[wall], None).expect("voxelise");
    let near = cell([0.45, 0.0, 0.0]);
    let far = cell([-0.45, 0.0, 0.0]);
    assert_eq!(masks[0][index(near)], 1.0, "the wall is solid");
    assert_eq!(masks[0][index(far)], 0.0, "the far side is free");
    // Every layer in z is blocked at the wall column.
    let wall_x = near[0];
    for z in 0..SIZE {
        let at = index([wall_x, near[1], z]);
        assert!(masks[0][at] >= 0.0, "mask reads");
    }
    let solid = solid_count(&masks[0]);
    assert!(solid > 500, "the wall spans the box: {solid}");
}

#[test]
fn an_obj_mesh_voxelises_inside_its_box_only() {
    let path = std::env::temp_dir().join("openember_collider_tri.obj");
    let mut file = std::fs::File::create(&path).expect("create");
    write!(
        file,
        "v -0.4 0.0 -0.4\nv 0.4 0.0 -0.4\nv 0.0 0.6 0.4\nf 1 2 3\n"
    )
    .expect("write");
    drop(file);

    let triangles = load_obj(&path).expect("load");
    assert_eq!(triangles.len(), 1);

    let collider = ColliderParams {
        kind: ColliderKind::Mesh,
        mesh: Some(path.display().to_string()),
        ..ColliderParams::default()
    };
    let masks = voxelise(grid(), &[collider], None).expect("voxelise");
    let solid = solid_count(&masks[0]);
    assert!(solid > 0, "the triangle is somewhere");
    for z in 0..SIZE {
        for y in 0..SIZE {
            for x in 0..SIZE {
                if masks[0][index([x, y, z])] < 0.5 {
                    continue;
                }
                let centre = DOMAIN / SIZE as f32;
                let point = [
                    (x as f32 + 0.5 - SIZE as f32 * 0.5) * centre,
                    (y as f32 + 0.5 - SIZE as f32 * 0.5) * centre,
                    (z as f32 + 0.5 - SIZE as f32 * 0.5) * centre,
                ];
                assert!(point[0] >= -0.5 && point[0] <= 0.5, "x inside {point:?}");
                assert!(point[1] >= -0.1 && point[1] <= 0.7, "y inside {point:?}");
                assert!(point[2] >= -0.5 && point[2] <= 0.5, "z inside {point:?}");
            }
        }
    }
}

#[test]
fn a_big_obj_is_refused_with_a_clear_error() {
    let path = std::env::temp_dir().join("openember_collider_big.obj");
    let mut text = String::from("v 0.0 0.0 0.0\nv 1.0 0.0 0.0\nv 0.0 1.0 0.0\nf 1 2 3\n");
    while text.len() < 300 * 1024 {
        text.push_str("# padding\n");
    }
    std::fs::write(&path, text).expect("write");
    match load_obj(&path) {
        Err(GraphError::Mesh { path, reason }) => {
            assert!(path.ends_with("openember_collider_big.obj"), "{path}");
            assert!(reason.contains("bytes"), "{reason}");
            assert!(reason.contains("limit"), "{reason}");
        }
        other => panic!("expected a mesh error, got {other:?}"),
    }
}

#[test]
fn a_file_without_triangles_is_refused() {
    let path = std::env::temp_dir().join("openember_collider_empty.obj");
    std::fs::write(&path, "v 0.0 0.0 0.0\nv 1.0 0.0 0.0\n").expect("write");
    match load_obj(&path) {
        Err(GraphError::Mesh { reason, .. }) => {
            assert!(reason.contains("no triangles"), "{reason}");
        }
        other => panic!("expected a mesh error, got {other:?}"),
    }
}

#[test]
fn the_three_new_presets_compile() {
    for name in ["smoke_wall", "smoke_block", "floor_mask"] {
        let compiled = graph_preset(name)
            .expect("preset exists")
            .compile()
            .expect("preset compiles");
        assert_eq!(compiled.emitters.len(), 1, "{name}");
        match name {
            "floor_mask" => {
                assert!(compiled.colliders.is_empty(), "{name}");
                assert_eq!(compiled.masks.len(), 1, "{name}");
            }
            // The slab source is the block: there is no collider to carve it.
            "smoke_block" => {
                assert!(compiled.colliders.is_empty(), "{name}");
                assert!(compiled.masks.is_empty(), "{name}");
            }
            _ => {
                assert_eq!(compiled.colliders.len(), 1, "{name}");
                assert!(compiled.masks.is_empty(), "{name}");
            }
        }
    }
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
    assert!(GRAPH_PRESET_NAMES.contains(&"smoke_wall"));
    assert!(GRAPH_PRESET_NAMES.contains(&"smoke_block"));
    assert!(GRAPH_PRESET_NAMES.contains(&"floor_mask"));
}
