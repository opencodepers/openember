//! The solver side of the state: seeding, rebuilding and resizing.

use crate::solver::AppSolver;
use openember_render::LookSettings;

use crate::app::{AppError, State};
use crate::graph_scene;
use crate::preset_source;

impl State {
    pub(crate) fn seed(&mut self) -> Result<u64, AppError> {
        if self.graph_emitters.is_empty() {
            return preset_source::seed(
                &mut self.solver,
                self.grid,
                self.ui.preset,
                &self.ui.sim,
                self.ui.resolution,
            );
        }
        let split = crate::second_solver::second_simulation(&self.document.graph)
            .and_then(|_| crate::second_solver::first_simulation(&self.document.graph));
        let mine: Vec<openember_graph::EmitterSource> = match split {
            Some(sim) => {
                crate::second_solver::emitters_for(&self.document.graph, sim, &self.graph_emitters)
            }
            None => self.graph_emitters.clone(),
        };
        let scene = graph_scene::GraphScene {
            emitters: &mine,
            timeline: &self.document.timeline,
            forces: &self.graph_forces,
            masks: &self.graph_mask_grids,
            force_scale: self.graph_force_scale,
            colliders: &self.graph_colliders,
        };
        graph_scene::seed(
            &mut self.solver,
            self.grid,
            &scene,
            &self.ui.sim,
            graph_scene::SEED_FRAMES,
        )
        .map_err(AppError::Simulation)?;
        Ok(graph_scene::SEED_FRAMES)
    }

    pub(crate) fn rebuild(&mut self) -> Result<(), AppError> {
        self.graph_emitters.clear();
        self.ui.sim = self.ui.preset.params();
        self.ui.render = self.ui.preset.render();
        self.ui.look = LookSettings::legacy();
        self.grid = self.ui.resolution.grid();
        self.solver = AppSolver::new(
            self.device.clone(),
            self.queue.clone(),
            self.grid,
            self.cpu_mode,
        )
        .map_err(|err| AppError::Simulation(err.to_string()))?;
        self.reset_domains();
        // The grid list warns when the grids it plans would not fit the device.
        self.ui.gpu_budget = self.solver.buffer_limit();
        self.ui.bytes_per_cell = self.solver.bytes_per_cell();
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.upload_volume_import()?;
        self.rebuild_second()?;
        self.rebuild_grids();
        self.reset_domains();
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }

    /// Composes every active imported volume into the live solver fields for
    /// the current frame.
    ///
    /// Each file is sampled at its own voxel size onto the scene grid with
    /// nearest or trilinear sampling, then combined with the live field using
    /// union, add or max. The result is uploaded, so the paused viewport shows
    /// it at once. A scene with no volume import does nothing here.
    pub(crate) fn upload_volume_import(&mut self) -> Result<(), AppError> {
        let root = crate::mesh_root::root_for(self.document_path.as_deref());
        let timeline_frame = self.ui.frame as u32;
        crate::import_files::sync_loaded_frames(&mut self.document, timeline_frame);
        let seeds = crate::import_files::volume_seeds_at(&self.document, &root, timeline_frame);
        for seed in seeds {
            let Some(values) = crate::import_files::seed_source(&seed, self.grid) else {
                continue;
            };
            let mut current = match seed.source {
                openember_graph::VdbSource::Density => self
                    .solver
                    .read_volume()
                    .map(|volume| volume.density)
                    .map_err(|error| AppError::Simulation(error.to_string()))?,
                openember_graph::VdbSource::Temperature => self
                    .solver
                    .read_volume()
                    .map(|volume| volume.temperature)
                    .map_err(|error| AppError::Simulation(error.to_string()))?,
                openember_graph::VdbSource::Fuel => self
                    .solver
                    .read_fuel()
                    .map_err(|error| AppError::Simulation(error.to_string()))?,
            };
            crate::import_files::compose_values(&mut current, &values, seed.composite);
            let uploaded = match seed.source {
                openember_graph::VdbSource::Density => self.solver.upload_density(&current),
                openember_graph::VdbSource::Temperature => self.solver.upload_temperature(&current),
                openember_graph::VdbSource::Fuel => self.solver.upload_fuel(&current),
            };
            uploaded.map_err(|error| AppError::Simulation(error.to_string()))?;
        }
        Ok(())
    }

    /// Applies the adaptive notch: the renderer quality and the sim grid step
    /// down the ladder together, and back up when the rule recovers.
    pub(crate) fn apply_quality_notch(&mut self) {
        let ladder = openember_ui::Resolution::ALL;
        let picked = ladder
            .iter()
            .position(|item| *item == self.picked_resolution)
            .unwrap_or(ladder.len() - 1);
        let taken = usize::from(crate::stats::TOP_NOTCH - self.adaptive.notch());
        let mut wanted = ladder[picked.saturating_sub(taken)];
        // A big grid never steps under 256 cubed: the small presets are there
        // to be picked, not to be forced on someone who asked for a big box.
        if ladder[picked].size() >= 256 && wanted.size() < 256 {
            wanted = ladder
                .iter()
                .copied()
                .find(|item| item.size() == 256)
                .unwrap_or(wanted);
        }
        if wanted != self.ui.resolution {
            self.ui.resolution = wanted;
            if self.resize_grid().is_ok() {
                self.applied_resolution = wanted;
            }
        }
    }

    pub(crate) fn resize_grid(&mut self) -> Result<(), AppError> {
        self.grid = self.ui.resolution.grid();
        self.solver = AppSolver::new(
            self.device.clone(),
            self.queue.clone(),
            self.grid,
            self.cpu_mode,
        )
        .map_err(|err| AppError::Simulation(err.to_string()))?;
        // The grid list warns when the grids it plans would not fit the device.
        self.ui.gpu_budget = self.solver.buffer_limit();
        self.ui.bytes_per_cell = self.solver.bytes_per_cell();
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.upload_volume_import()?;
        self.rebuild_second()?;
        self.rebuild_grids();
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }
}
