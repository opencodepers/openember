//! Viewport hints for the OpenEmber-only Wind, Vortex and Drag forces.
//!
//! The volume is drawn by the renderer's own pass, so the hints are built as
//! egui lines in the same camera the renderer uses, then appended to the
//! frame's paint jobs. Nothing here changes the volume look. Wind draws an
//! arrow along its direction, Vortex draws a ring and its axis, and Drag draws
//! the box where it damps the flow.

use egui::{ClippedPrimitive, Rect, Shape, Stroke};
use glam::Vec3;
use openember_core::Grid;
use openember_graph::params::ForceParams;
use openember_graph::{ForceKind, Graph};
use openember_ui::theme;

use crate::collider_gizmo::{frame_camera, project};

/// A vector turned by the force's Euler degrees, the same way the compiler
/// turns the wind direction and the vortex axis.
fn turned(vector: [f32; 3], rotation: [f32; 3]) -> Vec3 {
    let m = openember_graph::sample::rotation_matrix(rotation);
    Vec3::new(
        m[0][0] * vector[0] + m[0][1] * vector[1] + m[0][2] * vector[2],
        m[1][0] * vector[0] + m[1][1] * vector[1] + m[1][2] * vector[2],
        m[2][0] * vector[0] + m[2][1] * vector[1] + m[2][2] * vector[2],
    )
}

/// The polylines one force draws, in world metres, or empty for other kinds.
pub(crate) fn polylines(force: &ForceParams) -> Vec<Vec<Vec3>> {
    let centre = Vec3::from(force.position);
    match force.kind {
        ForceKind::Wind => {
            let dir = turned(force.direction, force.rotation).normalize_or_zero();
            if dir.length_squared() < 0.5 {
                return Vec::new();
            }
            let reach = force
                .size
                .iter()
                .fold(0.0f32, |a, b| a.max(b.abs()))
                .max(0.3)
                * 0.6;
            let tip = centre + dir * reach;
            let side = dir.cross(Vec3::Y);
            let side = if side.length_squared() < 1.0e-4 {
                dir.cross(Vec3::X)
            } else {
                side
            }
            .normalize_or_zero();
            let back = dir * (reach * 0.24);
            vec![
                vec![centre - dir * reach * 0.6, tip],
                vec![tip, tip - back + side * reach * 0.12],
                vec![tip, tip - back - side * reach * 0.12],
            ]
        }
        ForceKind::Vortex => {
            let axis = turned(force.axis, force.rotation).normalize_or_zero();
            if axis.length_squared() < 0.5 {
                return Vec::new();
            }
            let radius = force.radius.abs().clamp(0.05, 10.0);
            let helper = if axis.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
            let side = axis.cross(helper).normalize_or_zero();
            let up = axis.cross(side).normalize_or_zero();
            let mut ring = Vec::with_capacity(33);
            for step in 0..=32 {
                let angle = step as f32 / 32.0 * std::f32::consts::TAU;
                ring.push(centre + (side * angle.cos() + up * angle.sin()) * radius);
            }
            let reach = radius * 1.3;
            vec![ring, vec![centre - axis * reach, centre + axis * reach]]
        }
        ForceKind::Drag => {
            let half = Vec3::from(force.size) * 0.5;
            if half.x.abs().max(half.y.abs()).max(half.z.abs()) < 1.0e-4 {
                return Vec::new();
            }
            let sign = |index: usize| {
                Vec3::new(
                    if index & 1 == 0 { -1.0 } else { 1.0 },
                    if index & 2 == 0 { -1.0 } else { 1.0 },
                    if index & 4 == 0 { -1.0 } else { 1.0 },
                )
            };
            let corners: Vec<Vec3> = (0..8).map(|i| centre + half * sign(i)).collect();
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
            EDGES
                .iter()
                .map(|(a, b)| vec![corners[*a], corners[*b]])
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Tessellated force hints for the frame's paint jobs.
pub(crate) fn jobs(
    ctx: &egui::Context,
    graph: &Graph,
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let (_eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let stroke = Stroke::new(1.5, theme::accent());
    let mut shapes = Vec::new();
    for node in graph.nodes() {
        let openember_graph::NodeKind::Force(force) = &node.kind else {
            continue;
        };
        for line in polylines(force) {
            let points: Vec<_> = line
                .iter()
                .filter_map(|point| project(*point, view, rect))
                .collect();
            if points.len() >= 2 {
                shapes.push(Shape::line(points, stroke));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_openember_forces_draw_a_hint() {
        for kind in [ForceKind::Wind, ForceKind::Vortex, ForceKind::Drag] {
            let force = ForceParams {
                kind,
                ..ForceParams::default()
            };
            assert!(
                !polylines(&force).is_empty(),
                "{} draws nothing",
                kind.label()
            );
        }
        assert!(polylines(&ForceParams::default()).is_empty());
    }
}
