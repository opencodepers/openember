//! The wire shape of the selected Mask node, drawn over the viewport.
//!
//! A mask that cuts leaves no mark in the volume, so without this outline a
//! user cannot see where the cut sits. The lines use the same camera and style
//! as the collider and mesh gadgets, in the mask colour. An inverted mask (one
//! that keeps the outside) is drawn dashed, so the two cases are told apart.

use egui::{ClippedPrimitive, Rect, Shape, Stroke};
use glam::Vec3;
use openember_graph::{Graph, NodeId, NodeKind};
use openember_render::ViewCamera;
use openember_ui::theme;

use crate::collider_gizmo::project;

/// Points on one circle of `radius`, in the plane of two axes.
fn circle(centre: Vec3, radius: f32, first: usize, second: usize) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(33);
    for step in 0..=32 {
        let angle = step as f32 / 32.0 * std::f32::consts::TAU;
        let mut point = [0.0; 3];
        point[first] = angle.cos() * radius;
        point[second] = angle.sin() * radius;
        out.push(centre + Vec3::from(point));
    }
    out
}

/// Corners of a box, in the order needed by [`edges`].
fn corners(centre: Vec3, size: [f32; 3]) -> Vec<Vec3> {
    let half = Vec3::from(size) * 0.5;
    let mut out = Vec::with_capacity(8);
    for index in 0..8 {
        let sign = Vec3::new(
            if index & 1 == 0 { -1.0 } else { 1.0 },
            if index & 2 == 0 { -1.0 } else { 1.0 },
            if index & 4 == 0 { -1.0 } else { 1.0 },
        );
        out.push(centre + half * sign);
    }
    out
}

/// The twelve edges of a box, as pairs of corner indices.
const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 3),
    (3, 2),
    (2, 0),
    (4, 5),
    (5, 7),
    (7, 6),
    (6, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// The polylines of one mask: the rings of a sphere or the edges of a box.
fn outline(graph: &Graph, id: NodeId) -> Option<(Vec<Vec<Vec3>>, bool)> {
    let node = graph.node(id)?;
    let NodeKind::VolumeMask(mask) = &node.kind else {
        return None;
    };
    let centre = Vec3::from(mask.centre());
    let lines = match mask.mask_shape() {
        openember_graph::MaskShape::Sphere => {
            let radius = mask.size();
            vec![
                circle(centre, radius, 0, 1),
                circle(centre, radius, 0, 2),
                circle(centre, radius, 1, 2),
            ]
        }
        openember_graph::MaskShape::Box => {
            let size = mask.shape.size;
            let point = corners(centre, size);
            EDGES
                .iter()
                .map(|(from, to)| vec![point[*from], point[*to]])
                .collect()
        }
    };
    Some((lines, mask.invert))
}

/// Where the viewport is looking, for the wire shape.
#[derive(Clone, Copy)]
pub(crate) struct View<'a> {
    /// Effective viewport camera.
    pub camera: &'a ViewCamera,
    /// Viewport rectangle, in points.
    pub rect: Rect,
}

/// Tessellated wire shapes for the frame's paint jobs.
pub(crate) fn jobs(
    ctx: &egui::Context,
    graph: &Graph,
    selected: Option<NodeId>,
    view: View<'_>,
) -> Vec<ClippedPrimitive> {
    let Some(id) = selected else {
        return Vec::new();
    };
    let Some((lines, inverted)) = outline(graph, id) else {
        return Vec::new();
    };
    let rect = view.rect;
    let stroke = Stroke::new(1.5, theme::positive());
    let mut shapes = Vec::new();
    for line in &lines {
        let points: Vec<_> = line
            .iter()
            .filter_map(|point| project(*point, view.camera, rect))
            .collect();
        if points.len() < 2 {
            continue;
        }
        if inverted {
            shapes.extend(Shape::dashed_line(&points, stroke, 6.0, 4.0));
        } else {
            shapes.push(Shape::line(points, stroke));
        }
    }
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
