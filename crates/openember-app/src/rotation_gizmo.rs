//! The viewport rotation gizmo: three rings around the volume centre drawn
//! with the shared theme tokens, and ring drags that orbit the camera with the
//! same sensitivity as the left-drag orbit controls.

use egui::{ClippedPrimitive, Pos2, Rect, Shape, Stroke};
use glam::Vec3;
use openember_core::Grid;
use openember_render::ViewCamera;
use openember_ui::theme;

use crate::collider_gizmo::project;

/// The three rotation axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Ring about X, tilts the orbit pitch.
    X,
    /// Ring about Y, turns the orbit yaw.
    Y,
    /// Ring about Z, tilts the orbit pitch.
    Z,
}

impl Axis {
    /// Stable code for the drag state kept in egui temp data.
    pub fn code(self) -> u8 {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }
    }

    /// The axis for a stored code.
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Axis::X),
            1 => Some(Axis::Y),
            2 => Some(Axis::Z),
            _ => None,
        }
    }
}

/// The hit tolerance of a ring, in points.
const HIT_POINTS: f32 = 12.0;
const SEGMENTS: usize = 48;

/// The world centre of the volume.
fn centre(grid: Grid) -> Vec3 {
    let cell = grid.cell_size;
    Vec3::new(
        (grid.size[0] as f32 - 1.0) * 0.5 * cell,
        (grid.size[1] as f32 - 1.0) * 0.5 * cell,
        (grid.size[2] as f32 - 1.0) * 0.5 * cell,
    )
}

/// The world radius of the rings.
fn radius(grid: Grid) -> f32 {
    let extent = grid.cell_size * grid.size[0] as f32;
    (extent * 0.42).max(0.05)
}

fn ring_point(axis: Axis, angle: f32, centre: Vec3, radius: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    match axis {
        Axis::X => centre + Vec3::new(0.0, c * radius, s * radius),
        Axis::Y => centre + Vec3::new(c * radius, 0.0, s * radius),
        Axis::Z => centre + Vec3::new(c * radius, s * radius, 0.0),
    }
}

fn axis_colour(axis: Axis) -> egui::Color32 {
    match axis {
        Axis::X => theme::negative(),
        Axis::Y => theme::notice(),
        Axis::Z => theme::accent(),
    }
}

/// The polylines of the three rings in screen space.
pub fn shapes(grid: Grid, camera: &ViewCamera, rect: Rect) -> Vec<Shape> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return Vec::new();
    }
    let centre = centre(grid);
    let radius = radius(grid);
    let mut out = Vec::new();
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let stroke = Stroke::new(1.6, axis_colour(axis));
        let mut previous: Option<Pos2> = None;
        for step in 0..=SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let point = ring_point(axis, angle, centre, radius);
            let at = project(point, camera, rect);
            if let (Some(a), Some(b)) = (previous, at) {
                out.push(Shape::line_segment([a, b], stroke));
            }
            previous = at;
        }
    }
    out
}

/// The ring under the pointer, if any.
pub fn axis_at(grid: Grid, camera: &ViewCamera, rect: Rect, pointer: Pos2) -> Option<Axis> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return None;
    }
    let centre = centre(grid);
    let radius = radius(grid);
    let mut best: Option<(f32, Axis)> = None;
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let mut previous: Option<Pos2> = None;
        for step in 0..=SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let at = project(ring_point(axis, angle, centre, radius), camera, rect);
            if let (Some(a), Some(b)) = (previous, at) {
                let distance = distance_to_segment(pointer, a, b);
                if distance <= HIT_POINTS && best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, axis));
                }
            }
            previous = at;
        }
    }
    best.map(|(_, axis)| axis)
}

fn distance_to_segment(point: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 <= 1.0e-6 {
        return point.distance(a);
    }
    let t = ((point - a).dot(ab) / len2).clamp(0.0, 1.0);
    point.distance(a + ab * t)
}

/// Applies a ring drag to the camera orbit using the same sensitivity as the
/// left-drag orbit: `-delta.x * 0.006` yaw and `-delta.y * 0.006` pitch,
/// clamped to the existing pitch range.
pub fn drag_orbit(axis: Axis, delta: egui::Vec2, yaw: f32, pitch: f32) -> (f32, f32) {
    let yaw = yaw - delta.x * 0.006;
    let pitch = match axis {
        Axis::X | Axis::Z => (pitch - delta.y * 0.006).clamp(-1.2, 1.2),
        Axis::Y => pitch,
    };
    (yaw, pitch)
}

/// Clipped paint jobs for the viewport overlay.
pub fn jobs(
    ctx: &egui::Context,
    grid: Grid,
    camera: &ViewCamera,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let shapes = shapes(grid, camera, rect);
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
    use openember_render::{LookSettings, ViewCameraParams};

    fn grid() -> Grid {
        Grid {
            size: [64, 64, 64],
            cell_size: 2.0 / 64.0,
        }
    }

    fn rect() -> Rect {
        Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 360.0))
    }

    fn camera(fov: f32, roll: f32, zoom: f32) -> ViewCamera {
        let look = LookSettings::legacy();
        ViewCamera::resolve(
            ViewCameraParams {
                grid: grid(),
                yaw: 0.7,
                pitch: 0.35,
                roll,
                zoom,
                fov_degrees: fov,
                target: [0.0, 0.0, 0.0],
                look: &look,
            },
            640.0 / 360.0,
        )
    }

    #[test]
    fn rings_project_to_the_viewport_with_three_axes() {
        let shapes = shapes(grid(), &camera(42.0, 0.0, 1.0), rect());
        assert!(!shapes.is_empty());
        assert!(shapes.len() >= 3 * SEGMENTS);
    }

    #[test]
    fn a_ring_projects_with_the_effective_field_of_view() {
        let grid = grid();
        let point = ring_point(Axis::Y, 0.0, centre(grid), radius(grid));
        let rect = rect();
        let wide = camera(60.0, 0.0, 1.0);
        let at = project(point, &wide, rect).expect("inside view");
        // The same point projected with an explicit 60 degree lens must match.
        let explicit = glam::Mat4::perspective_rh(60.0f32.to_radians(), 640.0 / 360.0, 0.02, 100.0)
            * wide.view;
        let clip = explicit * point.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        let expected = Pos2::new(
            (ndc.x * 0.5 + 0.5) * rect.width(),
            (0.5 - ndc.y * 0.5) * rect.height(),
        );
        assert!(at.distance(expected) < 0.01, "{at:?} vs {expected:?}");
        // The deleted fixed 42 degree camera would put the ring elsewhere.
        let narrow = camera(42.0, 0.0, 1.0);
        let old = project(point, &narrow, rect).expect("inside view");
        assert!(
            at.distance(old) > 1.0,
            "60 degree view must differ from the fixed 42 degree projection"
        );
    }

    #[test]
    fn a_ring_projects_with_lens_zoom_and_roll() {
        let grid = grid();
        let point = ring_point(Axis::X, 0.4, centre(grid), radius(grid));
        let rect = rect();
        let plain = camera(42.0, 0.0, 1.0);
        let zoomed = camera(42.0, 0.0, 1.6);
        let a = project(point, &plain, rect).expect("inside view");
        let b = project(point, &zoomed, rect).expect("inside view");
        assert!(a.distance(b) > 1.0, "lens zoom moves the ring point");
        // Roll turns the projected ring about the view axis, so a point off
        // the axis moves with the camera roll.
        let rolled = camera(42.0, std::f32::consts::FRAC_PI_2, 1.0);
        let turned = project(point, &rolled, rect).expect("inside view");
        assert!(turned.distance(a) > 1.0, "roll turns the projected ring");
    }

    #[test]
    fn dragging_a_ring_orbits_like_the_camera() {
        let (yaw, pitch) = drag_orbit(Axis::Y, egui::vec2(10.0, 0.0), 0.7, 0.35);
        assert!((yaw - (0.7 - 0.06)).abs() < 1.0e-5);
        assert!((pitch - 0.35).abs() < 1.0e-5);
        let (x_yaw, _) = drag_orbit(Axis::X, egui::vec2(10.0, 0.0), 0.7, 0.35);
        assert!((x_yaw - (0.7 - 0.06)).abs() < 1.0e-5, "X yaw matches orbit");
        let (z_yaw, _) = drag_orbit(Axis::Z, egui::vec2(10.0, 0.0), 0.7, 0.35);
        assert!((z_yaw - (0.7 - 0.06)).abs() < 1.0e-5, "Z yaw matches orbit");
        let (_, pitch) = drag_orbit(Axis::X, egui::vec2(0.0, -1000.0), 0.7, 0.35);
        assert!((pitch - 1.2).abs() < 1.0e-5, "pitch clamps like orbit");
    }

    #[test]
    fn pointer_over_a_ring_picks_an_axis() {
        let grid = grid();
        let rect = rect();
        let camera = camera(42.0, 0.0, 1.0);
        // A ring point at angle 0 on Y is the right edge; project it.
        let point = project(
            ring_point(Axis::Y, 0.0, centre(grid), radius(grid)),
            &camera,
            rect,
        )
        .expect("inside view");
        assert!(axis_at(grid, &camera, rect, point).is_some());
    }
}
