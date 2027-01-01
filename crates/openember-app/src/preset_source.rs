//! The classic preset path: the device burner for plume, explosion, candle and
//! chimney. The graph presets use [`crate::graph_scene`] instead.

use crate::solver::AppSolver;
use openember_core::{Grid, SimParams};
use openember_ui::{Resolution, ScenePreset};

use crate::app::AppError;

/// Runs the frames a preset needs before the window shows it.
pub(crate) fn seed(
    solver: &mut AppSolver,
    grid: Grid,
    preset: ScenePreset,
    sim: &SimParams,
    resolution: Resolution,
) -> Result<u64, AppError> {
    let steps = match preset {
        ScenePreset::Plume => match resolution {
            Resolution::Draft => 30,
            Resolution::Small => 24,
            Resolution::Preview => 20,
            Resolution::Large => 10,
            Resolution::Final => 3,
            // A big grid is slow to seed, so one step is enough to show smoke.
            Resolution::Double | Resolution::Quad | Resolution::Heavy | Resolution::Max => 1,
        },
        ScenePreset::Explosion => 8,
        ScenePreset::Candle | ScenePreset::Chimney => 3,
    };
    for frame in 0..steps {
        inject(solver, preset, frame, grid, sim);
        solver
            .step_device(sim)
            .map_err(|err| AppError::Simulation(err.to_string()))?;
    }
    Ok(steps)
}

/// Sends one frame of the preset's burner to the device. Explosion frames 0
/// to 7 are the burst; later frames use a smaller and cooler burner.
pub(crate) fn inject(
    solver: &mut AppSolver,
    preset: ScenePreset,
    frame: u64,
    grid: Grid,
    sim: &SimParams,
) {
    let [nx, ny, nz] = grid.size;
    let cell = grid.cell_size;
    let half = [nx as f32 * 0.5, ny as f32 * 0.5, nz as f32 * 0.5];
    for source in std::iter::once(preset.source(frame)).chain(preset.extra_source(frame)) {
        let origin = [
            (half[0] + source.origin[0] / cell).clamp(1.0, nx as f32 - 2.0),
            (half[1] + source.origin[1] / cell).clamp(1.0, ny as f32 - 2.0),
            (half[2] + source.origin[2] / cell).clamp(1.0, nz as f32 - 2.0),
            source.axis as f32,
        ];
        solver.inject_source(sim, source.noise, source.heat, source.radius, origin);
    }
}
