//! The viewport camera the overlays are drawn in, and the screen maths the
//! drags need. The camera is [`openember_render::ViewCamera`], the same one
//! the volume renderer uses, so the effective field of view, lens zoom and
//! orbit roll line up with the volume.

use egui::{Pos2, Rect, pos2};
use glam::{Vec2, Vec3};
use openember_core::Grid;
use openember_render::{LookSettings, ViewCamera, ViewCameraParams};

/// The viewport camera for one rectangle.
#[allow(clippy::too_many_arguments)]
pub(crate) fn view_camera(
    grid: Grid,
    yaw: f32,
    pitch: f32,
    roll: f32,
    zoom: f32,
    fov_degrees: f32,
    target: [f32; 3],
    look: &LookSettings,
    rect: Rect,
) -> ViewCamera {
    let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
    ViewCamera::resolve(
        ViewCameraParams {
            grid,
            yaw,
            pitch,
            roll,
            zoom,
            fov_degrees,
            target,
            look,
        },
        aspect,
    )
}

/// A world point on the viewport, or `None` when it is behind the camera.
pub(crate) fn project(point: Vec3, camera: &ViewCamera, rect: Rect) -> Option<Pos2> {
    let (x, y) = camera.project(point, rect.width(), rect.height())?;
    Some(pos2(rect.min.x + x, rect.min.y + y))
}

/// World movement of a pointer drag, projected onto the horizontal plane that
/// passes through `height`.
pub(crate) fn drag_delta(
    camera: &ViewCamera,
    rect: Rect,
    from: Pos2,
    to: Pos2,
    height: f32,
) -> Option<Vec2> {
    let inverse = camera.view_projection().inverse();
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
    camera: &ViewCamera,
    rect: Rect,
    from: Pos2,
    to: Pos2,
    origin: Vec3,
    axis: Vec3,
) -> Option<f32> {
    let inverse = camera.view_projection().inverse();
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

/// The effective camera of the app's document, for the overlays.
#[allow(clippy::too_many_arguments)]
pub(crate) fn effective_camera(
    grid: Grid,
    yaw: f32,
    pitch: f32,
    roll: f32,
    zoom: f32,
    fov_degrees: f32,
    target: [f32; 3],
    look: &LookSettings,
    rect: Rect,
) -> ViewCamera {
    view_camera(
        grid,
        yaw,
        pitch,
        roll,
        zoom,
        fov_degrees,
        target,
        look,
        rect,
    )
}
