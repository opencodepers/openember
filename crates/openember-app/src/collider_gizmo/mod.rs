//! Thin outlines of the colliders, drawn over the viewport, and the drag that
//! moves one on the ground plane.
//!
//! The volume is drawn by the renderer's own pass, so the outlines are built as
//! egui shapes in the same camera the renderer uses, then appended to the
//! frame's paint jobs. Nothing here changes the volume look.

mod project;
mod shapes;

use std::path::Path;

use egui::{ClippedPrimitive, Pos2, Rect, Shape, Stroke};
use glam::{Mat4, Vec3};
use openember_core::Grid;
use openember_graph::{ColliderKind, ColliderParams, Graph, NodeId, NodeKind};
use openember_ui::theme;

pub(crate) use project::{drag_axis, drag_delta, frame_camera, project};
use shapes::outline;

/// One draggable handle of a collider gizmo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ColliderHandle {
    /// The centre ring: drag on the ground plane to move the collider.
    #[default]
    Move,
    /// A resize handle: axis 0 x or radius, axis 1 y or height, axis 2 z.
    Axis(usize),
}

/// World position of every drag handle of a collider, in metres.
/// A box has three half-extent handles, a sphere one radius handle and a
/// cylinder a radius and a height handle; every collider has the move ring.
/// Planes and mesh colliders only move.
pub(crate) fn handles(params: &ColliderParams) -> Vec<(ColliderHandle, Vec3)> {
    let centre = Vec3::from(params.position);
    let mut out = vec![(ColliderHandle::Move, centre)];
    match params.kind {
        ColliderKind::Box => {
            let half = Vec3::new(
                params.size[0].abs() * 0.5,
                params.size[1].abs() * 0.5,
                params.size[2].abs() * 0.5,
            );
            out.push((ColliderHandle::Axis(0), centre + Vec3::X * half.x));
            out.push((ColliderHandle::Axis(1), centre + Vec3::Y * half.y));
            out.push((ColliderHandle::Axis(2), centre + Vec3::Z * half.z));
        }
        ColliderKind::Sphere => {
            out.push((
                ColliderHandle::Axis(0),
                centre + Vec3::X * params.radius.abs(),
            ));
        }
        ColliderKind::Cylinder => {
            out.push((
                ColliderHandle::Axis(0),
                centre + Vec3::X * params.radius.abs(),
            ));
            out.push((
                ColliderHandle::Axis(1),
                centre + Vec3::Y * params.size[1].abs() * 0.5,
            ));
        }
        ColliderKind::Plane | ColliderKind::Mesh => {}
    }
    out
}

/// Applies a world drag along one handle axis to the collider's size.
/// Moving a half-extent handle by `delta` changes that half extent by the
/// same distance, so a box size changes by twice the drag.
pub(crate) fn resize(params: &mut ColliderParams, axis: usize, delta: f32) -> bool {
    if !delta.is_finite() {
        return false;
    }
    match params.kind {
        ColliderKind::Box if axis < 3 => {
            let before = params.size[axis];
            params.size[axis] = (before + 2.0 * delta).clamp(0.02, 10.0);
            (params.size[axis] - before).abs() > 1.0e-6
        }
        ColliderKind::Sphere if axis == 0 => {
            let before = params.radius;
            params.radius = (before + delta).clamp(0.01, 5.0);
            (params.radius - before).abs() > 1.0e-6
        }
        ColliderKind::Cylinder if axis == 0 => {
            let before = params.radius;
            params.radius = (before + delta).clamp(0.01, 5.0);
            (params.radius - before).abs() > 1.0e-6
        }
        ColliderKind::Cylinder if axis == 1 => {
            let before = params.size[1];
            params.size[1] = (before + 2.0 * delta).clamp(0.02, 10.0);
            (params.size[1] - before).abs() > 1.0e-6
        }
        _ => false,
    }
}

/// Every collider in a graph, with the node that owns it.
pub(crate) fn shapes(graph: &Graph) -> Vec<(NodeId, ColliderParams)> {
    graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Collider(params) | NodeKind::CylinderCollider(params) => {
                Some((node.id, params.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The viewport camera, shared by the outlines and the drag.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera {
    /// Eye position in world space, kept for the drag maths.
    #[allow(dead_code)]
    pub eye: Vec3,
    /// View matrix that looks at the box centre.
    pub view: Mat4,
}

/// Shapes for every collider, clipped to the viewport, in points.
pub(crate) fn shapes_to_draw(
    colliders: &[(NodeId, ColliderParams)],
    cam: Camera,
    rect: Rect,
    root: Option<&Path>,
) -> Vec<Shape> {
    let view = cam.view;
    let mut out = Vec::new();
    for (_, params) in colliders {
        // The preview toggle and the collider's own colour.
        if !params.preview {
            continue;
        }
        let colour = colour_of(params);
        let stroke = Stroke::new(1.6, colour);
        for (from, to) in outline(params, root) {
            let (Some(a), Some(b)) = (project(from, view, rect), project(to, view, rect)) else {
                continue;
            };
            if !rect.contains(a) || !rect.contains(b) {
                continue;
            }
            out.push(Shape::line_segment([a, b], stroke));
        }
        for (handle, at) in handles(params) {
            let Some(point) = project(at, view, rect) else {
                continue;
            };
            if !rect.contains(point) {
                continue;
            }
            match handle {
                ColliderHandle::Move => {
                    out.push(Shape::circle_stroke(point, 5.0, stroke));
                    out.push(Shape::circle_filled(point, 1.8, colour));
                }
                ColliderHandle::Axis(_) => {
                    out.push(Shape::circle_filled(point, 4.2, colour));
                    out.push(Shape::circle_stroke(
                        point,
                        5.2,
                        Stroke::new(1.0, theme::surface()),
                    ));
                }
            }
        }
    }
    out
}

/// The collider's own preview colour, kept visible on the dark panel.
fn colour_of(params: &ColliderParams) -> egui::Color32 {
    let lift = |value: f32| (value.clamp(0.0, 1.0) * 0.55 + 0.45) * 255.0;
    egui::Color32::from_rgb(
        lift(params.colour[0]) as u8,
        lift(params.colour[1]) as u8,
        lift(params.colour[2]) as u8,
    )
}

/// Tessellates the outlines into paint jobs that go on top of the volume.
#[allow(clippy::too_many_arguments)]
pub(crate) fn jobs(
    ctx: &egui::Context,
    colliders: &[(NodeId, ColliderParams)],
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
    root: Option<&Path>,
) -> Vec<ClippedPrimitive> {
    let (eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let shapes = shapes_to_draw(colliders, Camera { eye, view }, rect, root);
    if shapes.is_empty() {
        return Vec::new();
    }
    let clipped: Vec<egui::epaint::ClippedShape> = shapes
        .into_iter()
        .map(|shape| egui::epaint::ClippedShape {
            shape,
            clip_rect: rect,
            transform_after_tessellation: Default::default(),
        })
        .collect();
    ctx.tessellate(clipped, ctx.pixels_per_point())
}

/// The drag handle of one collider under the pointer, and the collider that
/// owns it. Resize handles win over the centre move ring when both are close.
pub(crate) fn grab(
    colliders: &[(NodeId, ColliderParams)],
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
    pointer: Pos2,
) -> Option<(NodeId, ColliderHandle)> {
    let (_eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let mut best: Option<(f32, NodeId, ColliderHandle)> = None;
    for (id, params) in colliders {
        if !params.preview {
            continue;
        }
        for (handle, at) in handles(params) {
            let Some(point) = project(at, view, rect) else {
                continue;
            };
            let distance = point.distance(pointer);
            let radius = match handle {
                ColliderHandle::Move => 18.0,
                ColliderHandle::Axis(_) => 12.0,
            };
            if distance > radius {
                continue;
            }
            let better = match best {
                None => true,
                Some((best_distance, _, best_handle)) => {
                    distance < best_distance - 0.5
                        || ((distance - best_distance).abs() <= 0.5
                            && matches!(handle, ColliderHandle::Axis(_))
                            && matches!(best_handle, ColliderHandle::Move))
                }
            };
            if better {
                best = Some((distance, *id, handle));
            }
        }
    }
    best.map(|(_, id, handle)| (id, handle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_sphere_and_cylinder_handles_resize_the_collider() {
        let mut boxed = ColliderParams::boxed([1.0, 2.0, 3.0], [0.0; 3]);
        assert_eq!(handles(&boxed).len(), 4, "move ring and three axes");
        assert!(resize(&mut boxed, 0, 0.5));
        assert!((boxed.size[0] - 2.0).abs() < 1e-6);
        assert!(resize(&mut boxed, 1, -0.25));
        assert!((boxed.size[1] - 1.5).abs() < 1e-6);
        let before = boxed.size[2];
        assert!(!resize(&mut boxed, 2, 0.0), "zero drag changes nothing");
        assert_eq!(boxed.size[2], before);
        assert!(resize(&mut boxed, 2, 1.0e6));
        assert!((boxed.size[2] - 10.0).abs() < 1e-6, "clamped high");
        assert!(resize(&mut boxed, 2, -1.0e6));
        assert!((boxed.size[2] - 0.02).abs() < 1e-6, "clamped low");

        let mut sphere = ColliderParams::sphere(0.4, [0.0; 3]);
        assert_eq!(handles(&sphere).len(), 2, "move ring and radius");
        assert!(resize(&mut sphere, 0, 0.2));
        assert!((sphere.radius - 0.6).abs() < 1e-6);
        assert!(!resize(&mut sphere, 1, 0.5), "a sphere has no y handle");

        let mut cylinder = ColliderParams::cylinder(0.5, 1.0, [0.0; 3]);
        assert_eq!(handles(&cylinder).len(), 3, "move, radius and height");
        assert!(resize(&mut cylinder, 0, -0.1));
        assert!((cylinder.radius - 0.4).abs() < 1e-6);
        assert!(resize(&mut cylinder, 1, 0.3));
        assert!((cylinder.size[1] - 1.6).abs() < 1e-6);
        assert!(!resize(&mut cylinder, 2, 0.5));

        let mut mesh = ColliderParams {
            kind: ColliderKind::Mesh,
            ..ColliderParams::default()
        };
        assert_eq!(handles(&mesh).len(), 1, "a mesh only moves");
        assert!(!resize(&mut mesh, 0, 0.5));
    }
}
