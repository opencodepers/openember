//! The viewport camera helpers: view presets, framing, depth of field and the
//! preview orbit. The renderer owns the eye; the app only drives yaw, pitch
//! and zoom, so every helper here returns values in those three numbers.

use openember_core::Grid;
use openember_graph::camera::{BASE_EYE, PITCH_LIMIT, ZOOM_MAX, ZOOM_MIN};
use openember_graph::{CameraParams, aim};

/// One of the view buttons in the viewport corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewButton {
    /// Look from the front.
    Front,
    /// Look from the back.
    Back,
    /// Look from the left.
    Left,
    /// Look from the right.
    Right,
    /// Look from above, as far as the pitch clamp allows.
    Top,
    /// The default three-quarter view.
    Perspective,
    /// Fit the whole grid, with a small margin.
    FrameVolume,
}

impl ViewButton {
    /// The row of buttons, in display order.
    pub const ALL: [ViewButton; 7] = [
        Self::Front,
        Self::Back,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Perspective,
        Self::FrameVolume,
    ];

    /// Text on the button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::Perspective => "Persp",
            Self::FrameVolume => "Frame",
        }
    }
}

/// The yaw, pitch and zoom a button asks for.
pub fn view(button: ViewButton, grid: Grid, aspect: f32) -> (f32, f32, f32) {
    let current_zoom = 1.0;
    match button {
        ViewButton::Perspective => (0.0, 0.0, current_zoom),
        ViewButton::Top => {
            let (yaw, _) = aim([0.0, 0.0, 1.0]);
            (yaw, PITCH_LIMIT, current_zoom)
        }
        ViewButton::FrameVolume => (0.0, 0.0, frame_zoom(grid, aspect)),
        other => {
            let direction = match other {
                ViewButton::Front => [0.0, 0.0, 1.0],
                ViewButton::Back => [0.0, 0.0, -1.0],
                ViewButton::Left => [-1.0, 0.0, 0.0],
                _ => [1.0, 0.0, 0.0],
            };
            let (yaw, pitch) = aim(direction);
            (yaw, pitch, current_zoom)
        }
    }
}

/// The distance from the eye to the volume centre, in grid units.
pub fn distance(grid: Grid, zoom: f32) -> f32 {
    let extent = extent(grid);
    let base =
        (BASE_EYE[0] * BASE_EYE[0] + BASE_EYE[1] * BASE_EYE[1] + BASE_EYE[2] * BASE_EYE[2]).sqrt();
    (extent * base * zoom.clamp(ZOOM_MIN, ZOOM_MAX)).max(0.05)
}

/// The zoom that fits the grid in the viewport, with a small margin.
pub fn frame_zoom(grid: Grid, aspect: f32) -> f32 {
    let extent = extent(grid);
    let half = extent * 0.5 * 1.15;
    let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    let fov = 42.0f32.to_radians() * 0.5;
    let vertical = half / fov.tan();
    let horizontal = vertical / aspect.min(1.0);
    let fit = vertical.max(horizontal);
    (fit / distance(grid, 1.0)).clamp(ZOOM_MIN, ZOOM_MAX)
}

/// The depth-of-field focus and strength for the lens.
///
/// The focus is the distance to the volume centre, so the blur follows the
/// camera instead of the old fixed ring. The strength grows with the lens
/// length and with the aperture, and reaches the old 0.6 at 50 mm and half
/// open.
pub fn dof(distance: f32, focal_length: f32, aperture: f32) -> (f32, f32) {
    let focus = distance.max(0.1);
    let strength = aperture.max(0.0) * (focal_length / 50.0).powi(2) * 1.2;
    (focus, strength.clamp(0.0, 4.0))
}

/// The next quarter turn of the viewport camera roll.
pub fn next_roll(roll: f32) -> f32 {
    (roll + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU)
}

/// The yaw of the preview orbit at a frame. Deterministic: same frame, same
/// angle, and it never touches the document camera.
pub fn orbit_yaw(frame: u64) -> f32 {
    frame as f32 * 0.0035
}

/// The camera to save with the document, from the live view.
#[allow(clippy::too_many_arguments)]
pub fn saved_camera(
    yaw: f32,
    pitch: f32,
    zoom: f32,
    focal_length: f32,
    aperture: f32,
    orthographic: bool,
    grid: Grid,
    target: [f32; 3],
) -> CameraParams {
    CameraParams {
        yaw,
        pitch,
        zoom,
        focal_length,
        aperture,
        orthographic,
        target,
        ..CameraParams::default()
    }
    .with_eye(target, distance(grid, zoom))
}

/// The volume centre in grid units.
pub fn centre(grid: Grid) -> [f32; 3] {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    [
        (nx as f32 - 1.0) * 0.5 * cell,
        (ny as f32 - 1.0) * 0.5 * cell,
        (nz as f32 - 1.0) * 0.5 * cell,
    ]
}

fn extent(grid: Grid) -> f32 {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    (nx.max(ny).max(nz) as f32 * cell).max(0.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            size: [128, 128, 128],
            cell_size: 2.0 / 128.0,
        }
    }

    #[test]
    fn the_lens_changes_the_depth_of_field() {
        let (focus, close) = dof(2.0, 28.0, 0.5);
        let (_, far) = dof(2.0, 85.0, 0.5);
        assert!((focus - 2.0).abs() < 1e-6);
        assert!(far > close, "{far} should exceed {close}");
        let (_, wide) = dof(2.0, 85.0, 1.0);
        assert!(wide > far);
    }

    #[test]
    fn the_focus_follows_the_camera_distance() {
        let (near, _) = dof(1.0, 50.0, 0.5);
        let (far, _) = dof(6.0, 50.0, 0.5);
        assert!(far > near);
    }

    #[test]
    fn the_front_view_aims_along_the_front_axis() {
        let (yaw, pitch, _) = view(ViewButton::Front, grid(), 16.0 / 9.0);
        let direction = openember_graph::camera::orbit_direction(yaw, pitch);
        assert!((direction[2] - 1.0).abs() < 1e-3, "{direction:?}");
        assert!(direction[1].abs() < 1e-3);
    }

    #[test]
    fn framing_fits_the_volume() {
        let zoom = frame_zoom(grid(), 16.0 / 9.0);
        assert!((ZOOM_MIN..=ZOOM_MAX).contains(&zoom), "{zoom}");
        assert!(distance(grid(), zoom) > 1.0);
    }

    #[test]
    fn roll_turns_in_quarter_cycles() {
        let quarter = next_roll(0.0);
        assert!((quarter - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        let full = next_roll(next_roll(next_roll(quarter)));
        assert!(full.abs() < 1e-5 || (full - std::f32::consts::TAU).abs() < 1e-5);
    }

    #[test]
    fn the_orbit_moves_with_the_frame() {
        assert!(orbit_yaw(120) > orbit_yaw(0));
        assert!(orbit_yaw(60) > orbit_yaw(30));
    }

    #[test]
    fn the_saved_camera_keeps_the_pan_target() {
        let target = [0.4, 0.0, -0.3];
        let saved = saved_camera(0.6, 0.35, 1.0, 28.0, 2.0, false, grid(), target);
        assert!((saved.target[0] - target[0]).abs() < 1e-6);
        assert!((saved.target[2] - target[2]).abs() < 1e-6);
        let centre = centre(grid());
        let dx = saved.position[0] - saved.target[0];
        let dy = saved.position[1] - saved.target[1];
        let dz = saved.position[2] - saved.target[2];
        let d = (dx * dx + dy * dy + dz * dz).sqrt();
        assert!((d - distance(grid(), 1.0)).abs() < 1e-4);
        assert!((saved.target[0] - centre[0]).abs() > 0.1);
    }
}

/// Moves the target by a screen drag across the ground plane.
///
/// `drag` is in points, `extent` is the widest side of the grid in grid units,
/// and `yaw` turns the screen axes with the camera.
pub fn pan_target(target: [f32; 3], drag: egui::Vec2, yaw: f32, extent: f32) -> [f32; 3] {
    let scale = (extent / 600.0).max(1e-4);
    let (sin, cos) = yaw.sin_cos();
    let dx = drag.x * scale;
    let dz = drag.y * scale;
    let limit = extent * 2.0;
    [
        (target[0] + dx * cos - dz * sin).clamp(-limit, limit),
        target[1],
        (target[2] + dx * sin + dz * cos).clamp(-limit, limit),
    ]
}

impl crate::app::State {
    /// The mouse controls of the viewport, in EmberGen's mapping.
    ///
    /// Alt with the left button pans, Ctrl zooms, Shift tilts, the middle
    /// button pans, and the wheel zooms. The left button alone orbits the view,
    /// which `openember_ui::camera` records when no modifier is held.
    pub(crate) fn view_controls(&mut self, viewport: egui::Rect) {
        let (middle, primary, delta, modifiers, hover, scroll, released) =
            self.egui_ctx.input(|input| {
                (
                    input.pointer.button_down(egui::PointerButton::Middle),
                    input.pointer.button_down(egui::PointerButton::Primary),
                    input.pointer.delta(),
                    input.modifiers,
                    input.pointer.hover_pos().unwrap_or_default(),
                    input.smooth_scroll_delta.y,
                    input.pointer.primary_released(),
                )
            });
        // The ring picked on the press owns the drag until release, even when
        // the button is released outside the viewport.
        let ring_slot = egui::Id::unique("rotation_gizmo_drag");
        if released {
            self.egui_ctx
                .data_mut(|data| data.remove_temp::<u8>(ring_slot));
        }
        if !viewport.contains(hover) {
            return;
        }
        // Any pointer drag or wheel motion in the viewport makes the viewport
        // interactive for a short time, which can switch it to the picked
        // lower render resolution.
        let dragging = self.egui_ctx.input(|input| input.pointer.any_down());
        if dragging || delta != egui::Vec2::ZERO || scroll != 0.0 {
            self.mark_interacting();
        }
        // A click on an axis dot of the camera gizmo looks down that axis, and
        // a click on an entity dot picks the node it marks.
        if self.viewport_tab == crate::app::ViewportTab::Scene {
            let clicked = self.egui_ctx.input(|input| input.pointer.primary_clicked());
            let view = self.library.settings.view;
            if clicked {
                if view.camera_gizmo
                    && let Some(command) = crate::scene_view::axis_at(viewport, hover)
                {
                    self.run_shortcut(command);
                    return;
                }
                if view.entity_icons {
                    let (shapes, entities) = crate::scene_view::scene_lists(&self.document.graph);
                    let scene = crate::scene_view::Scene {
                        grid: self.grid,
                        shapes: &shapes,
                        entities: &entities,
                        volume: None,
                        grids: &[],
                        domains: &[],
                    };
                    let camera = self.overlay_camera(viewport);
                    if let Some(id) = crate::scene_view::pick_icon(&scene, &camera, viewport, hover)
                    {
                        self.selected_node = Some(id);
                        return;
                    }
                }
            }
        }
        if scroll != 0.0 {
            self.zoom_by((-scroll * 0.0015).exp());
        }
        // The rotation gizmo rings orbit the camera like a left drag on the
        // viewport, with the same sensitivity and pitch clamp. The ring picked
        // on the press owns the whole drag; middle-button pan and an active
        // collider drag keep priority, and hidden rings (other tabs or the
        // Performance panel) cannot capture a gesture.
        let pressed = self.egui_ctx.input(|input| input.pointer.primary_pressed());
        let collider_busy = self.egui_ctx.data(|data| {
            data.get_temp::<u64>(egui::Id::unique("collider_drag"))
                .is_some()
        });
        let rings_visible = self.ui.look.rotation_gizmo > 0
            && self.viewport_tab == crate::app::ViewportTab::Scene
            && !self.floating_window_open();
        if rings_visible
            && primary
            && !middle
            && !collider_busy
            && !modifiers.alt
            && !modifiers.ctrl
            && !modifiers.command
            && !modifiers.shift
        {
            let mut axis = self
                .egui_ctx
                .data(|data| data.get_temp::<u8>(ring_slot))
                .and_then(crate::rotation_gizmo::Axis::from_code);
            if axis.is_none()
                && pressed
                && let Some(picked) = crate::rotation_gizmo::axis_at(
                    self.grid,
                    &self.overlay_camera(viewport),
                    viewport,
                    hover,
                )
            {
                axis = Some(picked);
                self.egui_ctx
                    .data_mut(|data| data.insert_temp(ring_slot, picked.code()));
            }
            if let Some(axis) = axis
                && delta != egui::Vec2::ZERO
            {
                let (yaw, pitch) =
                    crate::rotation_gizmo::drag_orbit(axis, delta, self.ui.yaw, self.ui.pitch);
                self.ui.yaw = yaw;
                self.ui.pitch = pitch;
                self.egui_ctx.request_repaint();
                return;
            }
        }
        let alt = modifiers.alt;
        let ctrl = modifiers.ctrl || modifiers.command;
        let shift = modifiers.shift;
        if middle || (alt && primary) {
            let extent = self.grid.cell_size * self.grid.size[0] as f32;
            self.document.camera.target = pan_target(
                self.document.camera.target,
                egui::vec2(delta.x, delta.y),
                self.ui.yaw,
                extent,
            );
        } else if ctrl && primary {
            self.zoom_by((delta.y * 0.005).exp());
        } else if shift && primary {
            // A tilt: up and down turns the view over the horizon.
            self.ui.pitch = (self.ui.pitch - delta.y * 0.006).clamp(-1.2, 1.2);
        }
        self.egui_ctx.request_repaint();
    }

    /// Multiplies the camera distance, held in the same range as the wheel.
    pub(crate) fn zoom_by(&mut self, factor: f32) {
        if factor.is_finite() {
            self.ui.zoom = (self.ui.zoom * factor).clamp(0.4, 4.0);
        }
    }
}

#[cfg(test)]
mod pan_tests {
    use super::*;

    #[test]
    fn pan_moves_the_target() {
        let start = [0.0, 0.0, 0.0];
        let moved = pan_target(start, egui::vec2(60.0, 0.0), 0.0, 600.0);
        assert!(moved[0] > start[0], "a right drag moves x: {moved:?}");
        assert_eq!(moved[1], start[1], "pan stays on the ground plane");
        assert_eq!(moved[2], start[2]);
        let back = pan_target(moved, egui::vec2(-60.0, 0.0), 0.0, 600.0);
        assert!((back[0] - start[0]).abs() < 1e-5, "pan is reversible");
    }
}
