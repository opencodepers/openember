//! Small conversions and the app tests.

use openember_graph::Document;
use openember_ui::{Resolution, ScenePreset, UiState};

use crate::app::AppError;

pub(crate) fn preset_name(preset: ScenePreset) -> &'static str {
    preset.name()
}

/// The grid preset with this cell count along one axis.
pub(crate) fn resolution_for(size: u32) -> Option<Resolution> {
    Resolution::ALL
        .into_iter()
        .find(|resolution| resolution.size() == size)
}

/// Copies the compiled graph into the live panel state.
///
/// The simulation fields come straight from `SimParams`; the render node owns
/// the four look values the graph carries.
pub(crate) fn apply_compiled(document: &Document, ui: &mut UiState) -> Result<(), AppError> {
    let compiled = document
        .compile()
        .map_err(|error| AppError::Graph(error.to_string()))?;
    ui.sim = compiled.params;
    ui.render.exposure = compiled.render.exposure;
    ui.render.emission = compiled.render.emission_strength;
    ui.render.fire_threshold = compiled.render.blackbody_ramp_position;
    ui.render.render_resolution = compiled.render.render_resolution;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::app::{RenderKey, needs_reset};

    #[test]
    pub(crate) fn accumulation_resets_on_a_camera_move() {
        let ui = UiState::default();
        let grid = ui.resolution.grid();
        let base = RenderKey::new(&ui, grid);
        assert!(!needs_reset(Some(&base), &base));
        let mut moved = ui.clone();
        moved.yaw = 0.4;
        assert!(needs_reset(Some(&base), &RenderKey::new(&moved, grid)));
    }

    #[test]
    pub(crate) fn accumulation_resets_on_a_parameter_change() {
        let ui = UiState::default();
        let grid = ui.resolution.grid();
        let base = RenderKey::new(&ui, grid);
        let mut tuned = ui.clone();
        tuned.render.smoke_sigma = 9.0;
        assert!(needs_reset(Some(&base), &RenderKey::new(&tuned, grid)));
    }

    #[test]
    pub(crate) fn accumulation_resets_on_a_pan_target_change() {
        let ui = UiState::default();
        let grid = ui.resolution.grid();
        let base = RenderKey::new(&ui, grid).with_target([0.0, 0.0, 0.0]);
        assert!(!needs_reset(Some(&base), &base));
        let panned = RenderKey::new(&ui, grid).with_target([0.4, 0.0, -0.2]);
        assert!(needs_reset(Some(&base), &panned));
    }
}
