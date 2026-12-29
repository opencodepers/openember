//! The viewport camera the outlines are drawn in, and the screen maths the
//! drag needs.

use egui::{Pos2, Rect, pos2};
use glam::{Mat4, Vec2, Vec3};
use openember_core::Grid;

/// Camera constants that match `openember_render`'s viewport camera.
const FIELD_OF_VIEW_DEGREES: f32 = 42.0;
const NEAR_PLANE: f32 = 0.02;
const FAR_PLANE: f32 = 100.0;

/// Camera eye and view matrix for one frame of the viewport.
pub(crate) fn frame_camera(grid: Grid, yaw: f32, pitch: f32, zoom: f32) -> (Vec3, Mat4) {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    let bounds_min = Vec3::splat(-0.5 * cell);
    let bounds_max = Vec3::new(
        (nx as f32 - 0.5) * cell,
        (ny as f32 - 0.5) * cell,
        (nz as f32 - 0.5) * cell,
    );
    let extent = (bounds_max - bounds_min).max_element();
    let target = (bounds_min + bounds_max) * 0.5;
    let mut position = target + Vec3::new(0.85, 0.55, 1.05) * extent;
    position.y = position.y.max(bounds_min.y + 0.2 * extent);
    let offset = (position - target) * zoom.clamp(0.1, 10.0);
    let rotation = Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(pitch);
    let eye = target + rotation.transform_vector3(offset);
    (eye, Mat4::look_at_rh(eye, target, Vec3::Y))
}

/// A world point on the viewport, or `None` when it is behind the camera.
pub(crate) fn project(point: Vec3, view: Mat4, rect: Rect) -> Option<Pos2> {
    let (projection, _) = matrices(view, rect);
    let clip = projection * view * point.extend(1.0);
    if !clip.is_finite() || clip.w <= 0.0 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if !ndc.is_finite() || ndc.x.abs() > 100.0 || ndc.y.abs() > 100.0 {
        return None;
    }
    Some(pos2(
        rect.min.x + (ndc.x * 0.5 + 0.5) * rect.width(),
        rect.min.y + (0.5 - ndc.y * 0.5) * rect.height(),
    ))
}

/// Projection and inverse view-projection for a viewport rectangle.
fn matrices(view: Mat4, rect: Rect) -> (Mat4, Mat4) {
    let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
    let projection = Mat4::perspective_rh(
        FIELD_OF_VIEW_DEGREES.to_radians(),
        aspect,
        NEAR_PLANE,
        FAR_PLANE,
    );
    (projection, (projection * view).inverse())
}

/// World movement of a pointer drag, projected onto the horizontal plane that
/// passes through `height`.
pub(crate) fn drag_delta(
    camera: super::Camera,
    rect: Rect,
    from: Pos2,
    to: Pos2,
    height: f32,
) -> Option<Vec2> {
    let (_, inverse) = matrices(camera.view, rect);
    let ground = |pointer: Pos2| -> Option<Vec3> {
        let ndc = Vec3::new(
            (pointer.x - rect.min.x) / rect.width() * 2.0 - 1.0,
            1.0 - (pointer.y - rect.min.y) / rect.height() * 2.0,
            0.0,
        );
        let near = inverse * ndc.extend(0.0);
        let far = inverse * ndc.extend(1.0);
        let (near, far) = (near.truncate() / near.w, far.truncate() / far.w);
        let direction = (far - near).normalize_or_zero();
        if direction.y.abs() < 1e-4 {
            return None;
        }
        let t = (height - near.y) / direction.y;
        (t > 0.0).then_some(near + direction * t)
    };
    let (a, b) = (ground(from)?, ground(to)?);
    Some(Vec2::new(b.x - a.x, b.z - a.z))
}

/// Movement of a pointer drag along one world axis through `origin`.
/// The pointer ray is intersected with the axis line for both positions; the
/// difference of the two line parameters is the world distance dragged.
pub(crate) fn drag_axis(
    camera: super::Camera,
    rect: Rect,
    from: Pos2,
    to: Pos2,
    origin: Vec3,
    axis: Vec3,
) -> Option<f32> {
    let (_, inverse) = matrices(camera.view, rect);
    let direction = axis.normalize_or_zero();
    if direction.length_squared() < 0.5 {
        return None;
    }
    let along = |pointer: Pos2| -> Option<f32> {
        let ndc = Vec3::new(
            (pointer.x - rect.min.x) / rect.width() * 2.0 - 1.0,
            1.0 - (pointer.y - rect.min.y) / rect.height() * 2.0,
            0.0,
        );
        let near = inverse * ndc.extend(0.0);
        let far = inverse * ndc.extend(1.0);
        let (near, far) = (near.truncate() / near.w, far.truncate() / far.w);
        let ray_dir = (far - near).normalize_or_zero();
        let w0 = camera.eye - origin;
        let a = ray_dir.dot(ray_dir);
        let b = ray_dir.dot(direction);
        let c = direction.dot(direction);
        let d = ray_dir.dot(w0);
        let e = direction.dot(w0);
        let denom = a * c - b * b;
        if denom.abs() < 1.0e-6 {
            return None;
        }
        let t = (a * e - b * d) / denom;
        t.is_finite().then_some(t)
    };
    Some(along(to)? - along(from)?)
}
