//! Collects the colliders linked to a Simulation node.

use std::path::Path;

use crate::params::{ColliderKind, ColliderParams};
use crate::pin::{Pin, PinKind};
use crate::{Graph, NodeId, NodeKind, PinRef};

/// Every Collider node linked to the Simulation input, by node id.
///
/// A mesh collider with an OBJ file also gets its triangles read into
/// `ColliderParams::triangles`, so particle flight can collide against the
/// real triangles, not just the voxel solid.
pub fn collect_colliders(graph: &Graph, sim: NodeId, root: Option<&Path>) -> Vec<ColliderParams> {
    let input = PinRef::new(sim, Pin::input(PinKind::Collider));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| {
            let mut params = match &graph.node(id)?.kind {
                NodeKind::Collider(params) | NodeKind::CylinderCollider(params) => params.clone(),
                _ => return None,
            };
            // A linked Shape replaces the typed geometry, so the collider
            // follows the shape in the graph.
            if let Some(shape) = linked_shape(graph, id) {
                params.shape = shape;
                params.kind = ColliderKind::Mesh;
                params.mesh = None;
            }
            fill_triangles(&mut params, root);
            Some(params)
        })
        .collect()
}

/// Reads a mesh collider's OBJ into local triangles when it has one.
///
/// A file that cannot be read leaves the triangles empty; the panel and the
/// voxeliser already report that problem, and the scene still runs.
fn fill_triangles(params: &mut ColliderParams, root: Option<&Path>) {
    if params.kind != ColliderKind::Mesh {
        return;
    }
    let Some(relative) = params.mesh.as_deref().filter(|path| !path.is_empty()) else {
        return;
    };
    let path = match root {
        Some(root) => root.join(relative),
        None => Path::new(relative).to_path_buf(),
    };
    let Ok(surface) = openember_mesh::load_surface(&path) else {
        return;
    };
    let scale = if params.mesh_scale.is_finite() && params.mesh_scale > 0.0 {
        params.mesh_scale
    } else {
        1.0
    };
    // A closed shape solid is centred on its bounds before it is scaled, the
    // same placement the voxeliser uses; a shell collider scales in place.
    let centre = if params.inside {
        surface.centre()
    } else {
        [0.0; 3]
    };
    params.triangles = surface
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
        .collect();
}

/// The Shape node linked to a collider's Shape input, when there is one.
fn linked_shape(graph: &Graph, collider: NodeId) -> Option<crate::params::ShapeParams> {
    let input = PinRef::new(collider, Pin::input(PinKind::Shape));
    let links = graph.links_into(input);
    let from = links.first()?.from.node;
    match &graph.node(from)?.kind {
        NodeKind::Shape(shape) => Some(shape.clone()),
        _ => None,
    }
}
