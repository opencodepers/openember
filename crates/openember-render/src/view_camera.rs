//! The effective viewport camera.
//!
//! The renderer and the viewport gizmos both project with this one camera, so
//! the keyed camera field of view, the lens zoom and the orbit roll line up
//! with the volume.

use glam::{Mat4, Vec3};
use openember_core::Grid;

use crate::{FAR_PLANE, FIELD_OF_VIEW_DEGREES, LookSettings, NEAR_PLANE};

/// The field of view when no camera node or key sets one, in degrees.
pub const DEFAULT_FOV_DEGREES: f32 = FIELD_OF_VIEW_DEGREES;

/// Inputs for one frame of the viewport camera.
#[derive(Clone, Copy, Debug)]
pub struct ViewCameraParams<'a> {
    /// Grid the volume is solved on.
    pub grid: Grid,
    /// Orbit yaw, in radians.
    pub yaw: f32,
    /// Orbit pitch, in radians.
    pub pitch: f32,
    /// Orbit roll, in radians.
    pub roll: f32,
    /// Effective zoom, including the lens distance scale.
    pub zoom: f32,
    /// Field of view when the look does not override it, in degrees.
    pub fov_degrees: f32,
    /// Pan target in grid units.
    pub target: [f32; 3],
    /// The look, whose `camera_look_*` fields can aim and zoom the lens.
    pub look: &'a LookSettings,
}

/// The resolved camera of one viewport frame.
#[derive(Clone, Copy, Debug)]
pub struct ViewCamera {
    /// Eye position in world space.
    pub eye: Vec3,
    /// Look-at point in world space.
    pub target: Vec3,
    /// View matrix, including the orbit roll.
    pub view: Mat4,
    /// Projection matrix.
    pub projection: Mat4,
    /// Effective field of view, in degrees.
    pub fov_degrees: f32,
    /// Orbit roll, in radians.
    pub roll: f32,
    /// Effective zoom, including the lens distance scale.
    pub zoom: f32,
    /// Viewport aspect (width / height).
    pub aspect: f32,
}

impl ViewCamera {
    /// Resolves the camera for one frame.
    pub fn resolve(params: ViewCameraParams<'_>, aspect: f32) -> Self {
        let aspect = if aspect > 0.0 { aspect } else { 1.0 };
        let grid = params.grid;
        let [nx, ny, nz] = grid.size;
        let cell = grid.cell_size;
        let bounds_min = Vec3::splat(-0.5 * cell);
        let bounds_max = Vec3::new(
            (nx as f32 - 0.5) * cell,
            (ny as f32 - 0.5) * cell,
            (nz as f32 - 0.5) * cell,
        );
        let extent = (bounds_max - bounds_min).max_element();
        let center = (bounds_min + bounds_max) * 0.5;
        let mut camera_position = center + Vec3::new(0.85, 0.55, 1.05) * extent;
        camera_position.y = camera_position.y.max(bounds_min.y + 0.2 * extent);
        let target = Vec3::from_array(params.target);
        let offset = (camera_position - target) * params.zoom.clamp(0.1, 10.0);
        let rotation = Mat4::from_rotation_y(params.yaw) * Mat4::from_rotation_x(params.pitch);
        let mut eye = target + rotation.transform_vector3(offset);
        let mut look_at = target;
        // A Camera: Look At aims the camera at the focus point.
        if params.look.camera_look_on > 0 {
            let center = Vec3::new(
                (nx as f32 - 1.0) * 0.5 * cell,
                (ny as f32 - 1.0) * 0.5 * cell,
                (nz as f32 - 1.0) * 0.5 * cell,
            );
            let metres = Vec3::from_array(params.look.camera_look_at);
            let focus = center + metres;
            if params.look.camera_look_space == 1 {
                let yaw = params.look.camera_look_yaw.to_radians();
                let pitch = params
                    .look
                    .camera_look_pitch
                    .clamp(-89.0, 89.0)
                    .to_radians();
                let radius = params.look.camera_look_radius.max(0.05);
                let horizontal = pitch.cos() * radius;
                eye = focus
                    + Vec3::new(
                        yaw.sin() * horizontal,
                        pitch.sin() * radius,
                        yaw.cos() * horizontal,
                    );
            } else if params.look.camera_look_position[0] != 0.0
                || params.look.camera_look_position[1] != 0.0
                || params.look.camera_look_position[2] != 0.0
            {
                eye = center + Vec3::from_array(params.look.camera_look_position);
            }
            if (focus - eye).length_squared() > 1.0e-6 {
                look_at = focus;
            }
        }
        let roll = if params.roll.is_finite() {
            params.roll.rem_euclid(std::f32::consts::TAU)
        } else {
            0.0
        };
        let view = Mat4::from_rotation_z(roll) * Mat4::look_at_rh(eye, look_at, Vec3::Y);
        let fov = if params.look.camera_look_on > 0 && params.look.camera_look_fov > 0.0 {
            params.look.camera_look_fov
        } else {
            params.fov_degrees
        };
        let fov = fov.clamp(2.0, 150.0);
        let projection = Mat4::perspective_rh(fov.to_radians(), aspect, NEAR_PLANE, FAR_PLANE);
        Self {
            eye,
            target: look_at,
            view,
            projection,
            fov_degrees: fov,
            roll,
            zoom: params.zoom.clamp(0.1, 10.0),
            aspect,
        }
    }

    /// Combined view-projection matrix.
    pub fn view_projection(&self) -> Mat4 {
        self.projection * self.view
    }

    /// Screen position in a viewport rectangle (top-left origin), or `None`
    /// when the point is behind the camera or far outside the frustum.
    pub fn project(&self, point: Vec3, width: f32, height: f32) -> Option<(f32, f32)> {
        let clip = self.view_projection() * point.extend(1.0);
        if !clip.is_finite() || clip.w <= 0.0 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        if !ndc.is_finite() || ndc.x.abs() > 100.0 || ndc.y.abs() > 100.0 {
            return None;
        }
        Some(((ndc.x * 0.5 + 0.5) * width, (0.5 - ndc.y * 0.5) * height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            size: [64, 64, 64],
            cell_size: 2.0 / 64.0,
        }
    }

    #[test]
    fn the_look_overrides_the_field_of_view_and_aims_the_eye() {
        let plain_look = LookSettings::legacy();
        let plain = ViewCamera::resolve(
            ViewCameraParams {
                grid: grid(),
                yaw: 0.4,
                pitch: 0.2,
                roll: 0.0,
                zoom: 1.0,
                fov_degrees: 42.0,
                target: [0.0, 0.0, 0.0],
                look: &plain_look,
            },
            16.0 / 9.0,
        );
        assert!((plain.fov_degrees - 42.0).abs() < 1e-6);
        let mut look = LookSettings::legacy();
        look.camera_look_on = 1;
        look.camera_look_fov = 60.0;
        look.camera_look_position = [0.0, 0.0, 4.0];
        let aimed = ViewCamera::resolve(
            ViewCameraParams {
                grid: grid(),
                yaw: 0.4,
                pitch: 0.2,
                roll: 0.0,
                zoom: 1.0,
                fov_degrees: 42.0,
                target: [0.0, 0.0, 0.0],
                look: &look,
            },
            16.0 / 9.0,
        );
        assert!((aimed.fov_degrees - 60.0).abs() < 1e-6);
        let center = (grid().size[0] as f32 - 1.0) * 0.5 * grid().cell_size;
        let expected = Vec3::new(center, center, center + 4.0);
        assert!((aimed.eye - expected).length() < 1e-5, "{}", aimed.eye);
        assert!(aimed.eye != plain.eye);
    }
}
