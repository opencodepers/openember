//! Solid colliders: a small OBJ reader and a voxeliser.
//!
//! The solver takes one solid mask per collider, 1.0 solid and 0.0 free, in
//! the same row-major order as every other field.

mod distance;
mod obj;
mod voxel;

pub use obj::{MAX_BYTES, MAX_TRIANGLES, load_obj, parse};
pub use voxel::voxelise;

use std::path::Path;

use crate::params::{ColliderKind, ColliderParams};

/// Reads the local triangles of a mesh collider from its OBJ file.
///
/// The OBJ goes through the same `openember_mesh` loader the Import node uses.
/// A missing or malformed file gives no triangles, so the scene still runs.
/// A solid-inside collider is centred on its bounds before scaling, matching
/// the voxeliser; a shell collider scales in place.
pub fn mesh_triangles(params: &ColliderParams, root: Option<&Path>) -> Vec<[[f32; 3]; 3]> {
    if params.kind != ColliderKind::Mesh {
        return Vec::new();
    }
    let Some(relative) = params.mesh.as_deref().filter(|path| !path.is_empty()) else {
        return Vec::new();
    };
    let path = match root {
        Some(root) => root.join(relative),
        None => Path::new(relative).to_path_buf(),
    };
    let Ok(surface) = openember_mesh::load_surface(&path) else {
        return Vec::new();
    };
    let scale = if params.mesh_scale.is_finite() && params.mesh_scale > 0.0 {
        params.mesh_scale
    } else {
        1.0
    };
    let centre = if params.inside {
        surface.centre()
    } else {
        [0.0; 3]
    };
    surface
        .triangles
        .iter()
        .map(|triangle| {
            triangle.map(|corner| {
                [
                    (corner[0] - centre[0]) * scale,
                    (corner[1] - centre[1]) * scale,
                    (corner[2] - centre[2]) * scale,
                ]
            })
        })
        .collect()
}
