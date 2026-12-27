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
use openember_graph::{ColliderParams, Graph, NodeId, NodeKind};

pub(crate) use project::{drag_delta, frame_camera, project};
use shapes::outline;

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
        let stroke = Stroke::new(1.6, colour_of(params));
        for (from, to) in outline(params, root) {
            let (Some(a), Some(b)) = (project(from, view, rect), project(to, view, rect)) else {
                continue;
            };
            if !rect.contains(a) || !rect.contains(b) {
                continue;
            }
            out.push(Shape::line_segment([a, b], stroke));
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

/// A drag of one collider on the ground plane at its own height, as a change
/// to its position: the pointer's movement in screen space, and the collider it
/// grabbed when the drag began.
pub(crate) fn grab(
    colliders: &[(NodeId, ColliderParams)],
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
    pointer: Pos2,
) -> Option<NodeId> {
    let (_eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let mut best: Option<(f32, NodeId)> = None;
    for (id, params) in colliders {
        let Some(at) = project(Vec3::from(params.position), view, rect) else {
            continue;
        };
        let distance = at.distance(pointer);
        if distance < 28.0 && best.is_none_or(|(d, _)| distance < d) {
            best = Some((distance, *id));
        }
    }
    best.map(|(_, id)| id)
}
