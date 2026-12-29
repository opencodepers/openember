//! Viewport hints for every Force node: the force direction, the falloff
//! shape bounds and, for turbulence, a guide lattice inside the noise domain.
//!
//! The volume is drawn by the renderer's own pass, so the hints are built as
//! egui lines in the same camera the renderer uses, then appended to the
//! frame's paint jobs. Nothing here changes the volume look. Wind draws an
//! arrow along its direction, Vortex draws a ring and its axis, Drag draws
//! nothing extra, and every force draws the box, sphere or cylinder its
//! falloff shape control selects.

use egui::{ClippedPrimitive, Rect, Shape, Stroke};
use glam::Vec3;
use openember_core::Grid;
use openember_graph::params::ForceParams;
use openember_graph::{ForceFalloffShape, ForceKind, Graph, NodeId};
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

/// The force's own direction hint, in world metres: wind arrow and vortex
/// ring. Drag relies on its bounds, and no other kind has a direction hint.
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
        _ => Vec::new(),
    }
}

/// Half extents of a force box, with a floor so a zero size still draws.
fn half_extents(force: &ForceParams) -> Vec3 {
    Vec3::new(
        (force.size[0].abs() * 0.5).max(1.0e-4),
        (force.size[1].abs() * 0.5).max(1.0e-4),
        (force.size[2].abs() * 0.5).max(1.0e-4),
    )
}

fn ring_lines(centre: Vec3, axis_a: Vec3, axis_b: Vec3, radius: f32) -> Vec<Vec<Vec3>> {
    let mut ring = Vec::with_capacity(33);
    for step in 0..=32 {
        let angle = step as f32 / 32.0 * std::f32::consts::TAU;
        ring.push(centre + (axis_a * angle.cos() + axis_b * angle.sin()) * radius);
    }
    vec![ring]
}

/// The wireframe outline of the force's falloff shape, in world metres.
pub(crate) fn bounds(force: &ForceParams) -> Vec<Vec<Vec3>> {
    let centre = Vec3::from(force.position);
    let half = half_extents(force);
    match force.falloff_shape {
        ForceFalloffShape::Box => {
            let corners = [
                Vec3::new(-half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, half.z),
                Vec3::new(-half.x, -half.y, half.z),
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(-half.x, half.y, half.z),
            ];
            const EDGES: [(usize, usize); 12] = [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
            ];
            EDGES
                .iter()
                .map(|(a, b)| vec![centre + corners[*a], centre + corners[*b]])
                .collect()
        }
        ForceFalloffShape::Sphere => {
            let radius = half.x;
            let mut lines = ring_lines(centre, Vec3::X, Vec3::Z, radius);
            lines.extend(ring_lines(centre, Vec3::Y, Vec3::Z, radius));
            lines.extend(ring_lines(centre, Vec3::X, Vec3::Y, radius));
            lines
        }
        ForceFalloffShape::Cylinder => {
            let radius = half.x;
            let top = centre + Vec3::Y * half.y;
            let bottom = centre - Vec3::Y * half.y;
            let mut lines = ring_lines(top, Vec3::X, Vec3::Z, radius);
            lines.extend(ring_lines(bottom, Vec3::X, Vec3::Z, radius));
            for step in 0..4 {
                let angle = step as f32 / 4.0 * std::f32::consts::TAU;
                let at = Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin());
                lines.push(vec![bottom + at, top + at]);
            }
            lines
        }
    }
}

/// True when `local` (metres from the force centre) is inside its shape.
fn inside_shape(force: &ForceParams, local: Vec3) -> bool {
    let half = half_extents(force);
    match force.falloff_shape {
        ForceFalloffShape::Box => {
            local.x.abs() <= half.x && local.y.abs() <= half.y && local.z.abs() <= half.z
        }
        ForceFalloffShape::Sphere => local.length() <= half.x,
        ForceFalloffShape::Cylinder => {
            (local.x * local.x + local.z * local.z).sqrt() <= half.x && local.y.abs() <= half.y
        }
    }
}

/// A 3 by 3 by 3 lattice of small crosses inside a turbulence force's bounds.
/// It shows the noise domain: the region where the curl-noise field is active.
pub(crate) fn guides(force: &ForceParams) -> Vec<Vec<Vec3>> {
    if force.kind != ForceKind::Turbulence {
        return Vec::new();
    }
    let centre = Vec3::from(force.position);
    let half = half_extents(force);
    let arm = (half.x.min(half.y).min(half.z) * 0.09).max(0.004);
    let mut lines = Vec::new();
    for ix in -1..=1 {
        for iy in -1..=1 {
            for iz in -1..=1 {
                let local = Vec3::new(
                    ix as f32 * half.x * 0.55,
                    iy as f32 * half.y * 0.55,
                    iz as f32 * half.z * 0.55,
                );
                if !inside_shape(force, local) {
                    continue;
                }
                let at = centre + local;
                lines.push(vec![at - Vec3::X * arm, at + Vec3::X * arm]);
                lines.push(vec![at - Vec3::Y * arm, at + Vec3::Y * arm]);
                lines.push(vec![at - Vec3::Z * arm, at + Vec3::Z * arm]);
            }
        }
    }
    lines
}

/// Tessellated force hints for the frame's paint jobs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn jobs(
    ctx: &egui::Context,
    graph: &Graph,
    selected: Option<NodeId>,
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let (_eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let mut shapes = Vec::new();
    for node in graph.nodes() {
        let openember_graph::NodeKind::Force(force) = &node.kind else {
            continue;
        };
        let is_selected = selected == Some(node.id);
        let bounds_stroke = Stroke::new(
            if is_selected { 1.8 } else { 1.2 },
            if is_selected {
                theme::accent()
            } else {
                theme::accent().gamma_multiply(0.75)
            },
        );
        let guide_stroke = Stroke::new(1.0, theme::notice());
        for line in bounds(force) {
            let points: Vec<_> = line
                .iter()
                .filter_map(|point| project(*point, view, rect))
                .collect();
            if points.len() >= 2 {
                shapes.push(Shape::line(points, bounds_stroke));
            }
        }
        for line in polylines(force) {
            let points: Vec<_> = line
                .iter()
                .filter_map(|point| project(*point, view, rect))
                .collect();
            if points.len() >= 2 {
                shapes.push(Shape::line(points, bounds_stroke));
            }
        }
        for line in guides(force) {
            let points: Vec<_> = line
                .iter()
                .filter_map(|point| project(*point, view, rect))
                .collect();
            if points.len() >= 2 {
                shapes.push(Shape::line(points, guide_stroke));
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
    fn every_force_draws_bounds_and_turbulence_draws_a_guide() {
        for kind in [
            ForceKind::Wind,
            ForceKind::Vortex,
            ForceKind::Drag,
            ForceKind::Turbulence,
        ] {
            let force = ForceParams {
                kind,
                ..ForceParams::default()
            };
            assert!(!bounds(&force).is_empty(), "{} bounds", kind.label());
        }
        let wind = ForceParams {
            kind: ForceKind::Wind,
            ..ForceParams::default()
        };
        assert!(!polylines(&wind).is_empty(), "wind arrow");
        let steady = ForceParams {
            kind: ForceKind::Drag,
            ..ForceParams::default()
        };
        assert!(polylines(&steady).is_empty(), "drag has no arrow");
        assert!(guides(&steady).is_empty(), "drag has no noise guide");
        let turbulence = ForceParams::default();
        assert!(
            !guides(&turbulence).is_empty(),
            "turbulence draws the noise domain guide"
        );
    }

    #[test]
    fn the_three_falloff_shapes_draw_different_bounds() {
        let box_force = ForceParams {
            falloff_shape: ForceFalloffShape::Box,
            ..ForceParams::default()
        };
        let sphere = ForceParams {
            falloff_shape: ForceFalloffShape::Sphere,
            ..ForceParams::default()
        };
        let cylinder = ForceParams {
            falloff_shape: ForceFalloffShape::Cylinder,
            ..ForceParams::default()
        };
        assert_eq!(bounds(&box_force).len(), 12, "box has 12 edges");
        assert_eq!(bounds(&sphere).len(), 3, "sphere has 3 rings");
        assert_eq!(
            bounds(&cylinder).len(),
            6,
            "cylinder has 2 rings and 4 sides"
        );
        let far = Vec3::new(5.0, 5.0, 5.0);
        assert!(!inside_shape(&box_force, far));
        assert!(!inside_shape(&sphere, far));
        assert!(!inside_shape(&cylinder, far));
        assert!(inside_shape(&sphere, Vec3::ZERO));
        assert!(inside_shape(&cylinder, Vec3::ZERO));
    }
}
