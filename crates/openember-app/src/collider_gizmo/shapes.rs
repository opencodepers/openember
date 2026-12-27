//! The local outline of one collider, as world-space line segments.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use glam::{EulerRot, Mat4, Vec3};
use openember_graph::{ColliderKind, ColliderParams};

/// Edges drawn for one OBJ mesh collider, so a dense file stays light.
const MAX_MESH_EDGES: usize = 4_000;

/// Triangles read from disk, by collider path and placement inputs.
type MeshKey = (String, Option<PathBuf>, bool, u32);

thread_local! {
    static MESH_CACHE: RefCell<HashMap<MeshKey, Vec<[[f32; 3]; 3]>>> =
        RefCell::new(HashMap::new());
}

/// Points of the local outline of one collider, in world space pairs.
pub(super) fn outline(params: &ColliderParams, root: Option<&Path>) -> Vec<(Vec3, Vec3)> {
    let rotation = Mat4::from_euler(
        EulerRot::XYZ,
        params.rotation[0].to_radians(),
        params.rotation[1].to_radians(),
        params.rotation[2].to_radians(),
    );
    let place = |local: Vec3| Vec3::from(params.position) + rotation.transform_vector3(local);
    let mut lines = Vec::new();
    let mut ring = |radius: f32, height: f32| {
        let mut last: Option<Vec3> = None;
        for step in 0..=24 {
            let angle = step as f32 / 24.0 * std::f32::consts::TAU;
            let point = place(Vec3::new(
                radius * angle.cos(),
                height,
                radius * angle.sin(),
            ));
            if let Some(from) = last {
                lines.push((from, point));
            }
            last = Some(point);
        }
    };
    match params.kind {
        ColliderKind::Box => {
            let h = Vec3::from(params.size) * 0.5;
            let corner = |x: f32, y: f32, z: f32| place(Vec3::new(x * h.x, y * h.y, z * h.z));
            for (a, b) in [
                (corner(-1., -1., -1.), corner(1., -1., -1.)),
                (corner(1., -1., -1.), corner(1., -1., 1.)),
                (corner(1., -1., 1.), corner(-1., -1., 1.)),
                (corner(-1., -1., 1.), corner(-1., -1., -1.)),
                (corner(-1., 1., -1.), corner(1., 1., -1.)),
                (corner(1., 1., -1.), corner(1., 1., 1.)),
                (corner(1., 1., 1.), corner(-1., 1., 1.)),
                (corner(-1., 1., 1.), corner(-1., 1., -1.)),
                (corner(-1., -1., -1.), corner(-1., 1., -1.)),
                (corner(1., -1., -1.), corner(1., 1., -1.)),
                (corner(1., -1., 1.), corner(1., 1., 1.)),
                (corner(-1., -1., 1.), corner(-1., 1., 1.)),
            ] {
                lines.push((a, b));
            }
        }
        ColliderKind::Sphere => {
            ring(params.radius, 0.0);
            let mut vertical: Option<Vec3> = None;
            for step in 0..=24 {
                let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                let point = place(Vec3::new(
                    params.radius * angle.cos(),
                    params.radius * angle.sin(),
                    0.0,
                ));
                if let Some(from) = vertical {
                    lines.push((from, point));
                }
                vertical = Some(point);
            }
        }
        ColliderKind::Plane => {
            let (w, d) = (
                params.size[0].max(0.05) * 0.5,
                params.size[2].max(0.05) * 0.5,
            );
            let corner = |x: f32, z: f32| place(Vec3::new(x * w, 0.0, z * d));
            lines.push((corner(-1., -1.), corner(1., -1.)));
            lines.push((corner(1., -1.), corner(1., 1.)));
            lines.push((corner(1., 1.), corner(-1., 1.)));
            lines.push((corner(-1., 1.), corner(-1., -1.)));
            let normal = Vec3::from(params.normal).try_normalize().unwrap_or(Vec3::Y);
            lines.push((
                place(Vec3::ZERO),
                place(Vec3::ZERO) + rotation.transform_vector3(normal) * 0.12,
            ));
        }
        ColliderKind::Cylinder => {
            // The rings sit in the plane of the axis, so a cylinder along x
            // reads as a cylinder along x.
            let half = params.size[1].max(0.05) * 0.5;
            let axis = Vec3::from(params.axis).try_normalize().unwrap_or(Vec3::Y);
            let helper = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
            let u = axis.cross(helper).normalize_or_zero();
            let v = axis.cross(u);
            let mut circle = |height: f32| {
                let mut last: Option<Vec3> = None;
                for step in 0..=24 {
                    let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                    let local = u * (params.radius * angle.cos())
                        + v * (params.radius * angle.sin())
                        + axis * height;
                    let point = place(local);
                    if let Some(from) = last {
                        lines.push((from, point));
                    }
                    last = Some(point);
                }
            };
            circle(-half);
            circle(half);
            for step in 0..4 {
                let angle = step as f32 / 4.0 * std::f32::consts::TAU;
                let local = u * (params.radius * angle.cos()) + v * (params.radius * angle.sin());
                lines.push((place(local - axis * half), place(local + axis * half)));
            }
        }
        ColliderKind::Mesh => {
            let mesh = params.mesh.as_deref().filter(|path| !path.is_empty());
            if let Some(relative) = mesh {
                // A mesh collider with an OBJ file draws the wire shape of its
                // triangles; the same loader the Import node uses reads it.
                let key = (
                    relative.to_string(),
                    root.map(Path::to_path_buf),
                    params.inside,
                    params.mesh_scale.to_bits(),
                );
                let triangles = MESH_CACHE.with(|cache| {
                    cache
                        .borrow_mut()
                        .entry(key)
                        .or_insert_with(|| openember_graph::colliders::mesh_triangles(params, root))
                        .clone()
                });
                let mut edges = 0usize;
                for triangle in &triangles {
                    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                        if edges >= MAX_MESH_EDGES {
                            break;
                        }
                        lines.push((
                            place(Vec3::from(triangle[a])),
                            place(Vec3::from(triangle[b])),
                        ));
                        edges += 1;
                    }
                    if edges >= MAX_MESH_EDGES {
                        break;
                    }
                }
            } else {
                lines.extend(primitive(params));
            }
        }
    }
    lines
}

/// The outline of the primitive a mesh collider takes, in world space.
fn primitive(params: &ColliderParams) -> Vec<(Vec3, Vec3)> {
    let shape = &params.shape;
    let rotation = Mat4::from_euler(
        EulerRot::XYZ,
        shape.rotation[0].to_radians(),
        shape.rotation[1].to_radians(),
        shape.rotation[2].to_radians(),
    );
    let place = |local: Vec3| Vec3::from(shape.position) + rotation.transform_vector3(local);
    let scale = shape.scale.abs().max(1.0e-3);
    let mut lines = Vec::new();
    let mut ring = |radius: f32, height: f32| {
        let mut last: Option<Vec3> = None;
        for step in 0..=24 {
            let angle = step as f32 / 24.0 * std::f32::consts::TAU;
            let point = place(Vec3::new(
                radius * angle.cos(),
                height,
                radius * angle.sin(),
            ));
            if let Some(from) = last {
                lines.push((from, point));
            }
            last = Some(point);
        }
    };
    match shape.kind {
        openember_graph::ShapeKind::Box => {
            let h = Vec3::from(shape.size) * 0.5 * scale;
            let corner = |x: f32, y: f32, z: f32| place(Vec3::new(x * h.x, y * h.y, z * h.z));
            for (a, b) in [
                (corner(-1., -1., -1.), corner(1., -1., -1.)),
                (corner(1., -1., -1.), corner(1., -1., 1.)),
                (corner(1., -1., 1.), corner(-1., -1., 1.)),
                (corner(-1., -1., 1.), corner(-1., -1., -1.)),
                (corner(-1., 1., -1.), corner(1., 1., -1.)),
                (corner(1., 1., -1.), corner(1., 1., 1.)),
                (corner(1., 1., 1.), corner(-1., 1., 1.)),
                (corner(-1., 1., 1.), corner(-1., 1., -1.)),
                (corner(-1., -1., -1.), corner(-1., 1., -1.)),
                (corner(1., -1., -1.), corner(1., 1., -1.)),
                (corner(1., -1., 1.), corner(1., 1., 1.)),
                (corner(-1., -1., 1.), corner(-1., 1., 1.)),
            ] {
                lines.push((a, b));
            }
        }
        openember_graph::ShapeKind::Cylinder | openember_graph::ShapeKind::Capsule => {
            let radius = shape.radius * scale;
            let half = shape.height * 0.5 * scale;
            ring(radius, -half);
            ring(radius, half);
            for step in 0..4 {
                let angle = step as f32 / 4.0 * std::f32::consts::TAU;
                let at = Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin());
                lines.push((place(at - Vec3::Y * half), place(at + Vec3::Y * half)));
            }
        }
        openember_graph::ShapeKind::Cone => {
            let radius = shape.radius * scale;
            let half = shape.height * 0.5 * scale;
            ring(radius, -half);
            for step in 0..8 {
                let angle = step as f32 / 8.0 * std::f32::consts::TAU;
                lines.push((
                    place(Vec3::new(radius * angle.cos(), -half, radius * angle.sin())),
                    place(Vec3::new(0.0, half, 0.0)),
                ));
            }
        }
        _ => {
            let radius = shape.radius * scale;
            ring(radius, 0.0);
            let mut last: Option<Vec3> = None;
            for step in 0..=24 {
                let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                let point = place(Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.0));
                if let Some(from) = last {
                    lines.push((from, point));
                }
                last = Some(point);
            }
        }
    }
    lines
}
