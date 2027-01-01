//! Running the Simulation node over several grids.
//!
//! The main solver keeps the grid the window shows. Each extra grid of the node
//! gets a solver of its own at its own resolution, seeded from the same emitters
//! and stepped with its own cell size and time step, so a half grid takes a step
//! twice as long and stays as stable as the main one. The main grid steps first
//! and the extras after it, finest first.
//!
//! Masks and colliders reach the extras too: each grid samples its own, at its
//! own resolution, so a half grid reads the mask at half size and a collider is
//! voxelised at that grid's cell size.

use std::time::Instant;

use openember_core::{Grid, GridPlan, GridSpec, SimParams};

use crate::app::State;
use crate::graph_scene;

/// One extra grid and the solver that runs it.
pub(crate) struct ExtraGrid {
    /// The grid itself.
    pub grid: Grid,
    /// Its own solver on the same device.
    pub solver: crate::solver::AppSolver,
    /// The main parameters with this grid's own step.
    pub params: SimParams,
    /// The mask chains sampled at this grid's own resolution.
    pub masks: Vec<openember_graph::MaskGrid>,
    /// The colliders voxelised at this grid's own cell size.
    pub colliders: Vec<crate::graph_scene::SolidField>,
}

/// Everything the extra grids need between frames.
#[derive(Default)]
pub(crate) struct ExtraGrids {
    /// The extra grids, finest first.
    pub extra: Vec<ExtraGrid>,
    /// What the solvers were built for: the main grid and the specs.
    key: Option<(Grid, Vec<GridSpec>)>,
    /// Milliseconds the extras took on the last step.
    pub last_millis: f32,
    /// Cells the extras stepped on the last step.
    pub last_cells: u64,
}

impl State {
    /// The grid settings of the first Simulation node, or the defaults.
    pub(crate) fn grid_settings(&self) -> openember_graph::GridSettings {
        self.document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                openember_graph::NodeKind::Simulation(params) => Some(params.grids),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The grids the Simulation node asks for, main grid first.
    pub(crate) fn grid_plan(&self) -> GridPlan {
        GridPlan::build(self.grid, &self.grid_settings().specs())
    }

    /// The extra grids the viewport may draw as boxes, with their toggle.
    pub(crate) fn grid_boxes(&self) -> Vec<(Grid, bool)> {
        let settings = self.grid_settings();
        self.grid_plan()
            .extra
            .iter()
            .map(|(spec, grid)| (*grid, settings.shown(spec.role)))
            .collect()
    }

    /// Bytes every grid of the step holds, for the status bar.
    pub(crate) fn grid_memory_bytes(&self) -> u64 {
        self.grid_plan().memory_bytes()
    }

    /// Builds or drops the extra solvers to match the node. Cheap when nothing
    /// changed: the key is the main grid and the specs.
    pub(crate) fn rebuild_grids(&mut self) {
        let plan = self.grid_plan();
        let specs: Vec<GridSpec> = plan.extra.iter().map(|(spec, _)| *spec).collect();
        let key = (plan.main, specs.clone());
        if self.grids.key.as_ref() == Some(&key) {
            return;
        }
        let mut extra = Vec::with_capacity(plan.extra.len());
        for (spec, grid) in plan.extra.iter().copied() {
            let Ok(solver) = crate::solver::AppSolver::new(
                self.device.clone(),
                self.queue.clone(),
                grid,
                self.cpu_mode,
            ) else {
                // A grid the device cannot hold is skipped, not fatal.
                continue;
            };
            // A coarser grid takes a longer step, so the CFL number holds.
            let params = SimParams {
                dt: spec.dt(self.ui.sim.dt),
                ..self.ui.sim
            };
            // This grid's own masks and colliders: the same nodes, sampled at
            // this resolution and voxelised at this cell size.
            let masks = openember_graph::mask_fields(grid, &self.graph_masks);
            let colliders = match crate::mesh_root::compile(
                &mut self.document,
                self.document_path.as_deref(),
            ) {
                Ok(compiled) => {
                    let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
                    crate::graph_scene::load_colliders(grid, &compiled.colliders, Some(&mesh_root))
                        .unwrap_or_default()
                }
                Err(_) => Vec::new(),
            };
            extra.push(ExtraGrid {
                grid,
                solver,
                params,
                masks,
                colliders,
            });
        }
        self.grids.extra = extra;
        self.grids.key = Some(key);
        self.grids.last_millis = 0.0;
        self.grids.last_cells = 0;
    }

    /// Steps every extra grid once, after the main grid has stepped.
    pub(crate) fn step_grids(&mut self, time: f32, frame: f32) -> Result<(), String> {
        self.rebuild_grids();
        if self.grids.extra.is_empty() {
            return Ok(());
        }
        let started = Instant::now();
        let emitters = self.graph_emitters.clone();
        let mut cells = 0;
        for entry in &mut self.grids.extra {
            // The masks and colliders are this grid's own, sampled and
            // voxelised at its resolution, so a half grid is shaped at half
            // size by the same nodes.
            let scene = graph_scene::GraphScene {
                emitters: &emitters,
                timeline: &self.document.timeline,
                forces: &self.graph_forces,
                masks: &entry.masks,
                force_scale: 1.0,
                colliders: &entry.colliders,
            };
            graph_scene::step(
                &mut entry.solver,
                entry.grid,
                &scene,
                &entry.params,
                time,
                frame,
            )?;
            cells += entry.grid.cell_count() as u64;
        }
        self.grids.last_cells = cells;
        self.grids.last_millis = started.elapsed().as_secs_f32() * 1000.0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_core::GridRole;
    use openember_graph::GridSettings;

    /// The plan of one node's grids on a 64³ main grid.
    fn plan(settings: GridSettings) -> GridPlan {
        let main = Grid {
            size: [64, 64, 64],
            cell_size: 0.02,
        };
        GridPlan::build(main, &settings.specs())
    }

    #[test]
    fn the_node_grids_become_a_plan_main_first() {
        let mut settings = GridSettings::default();
        settings.set_divisor(GridRole::Density, 2);
        settings.set_divisor(GridRole::Temperature, 4);
        let plan = plan(settings);
        assert_eq!(plan.extra.len(), 2);
        let all = plan.all();
        assert_eq!(all[0].size, [64, 64, 64], "the main grid leads");
        assert_eq!(all[1].size, [32, 32, 32], "the half grid comes next");
        assert_eq!(all[2].size, [16, 16, 16], "then the quarter grid");
        // The memory of every grid reaches the status figure.
        let cells = 64u64.pow(3) + 32u64.pow(3) + 16u64.pow(3);
        assert_eq!(plan.memory_bytes(), cells * 24);
        assert_eq!(plan.cells(), cells);
    }

    #[test]
    fn a_half_grid_gets_a_longer_step_than_the_main_one() {
        let mut settings = GridSettings::default();
        settings.set_divisor(GridRole::Fuel, 2);
        let plan = plan(settings);
        let (spec, grid) = plan.extra[0];
        let main_dt = 1.0 / 60.0;
        assert!((grid.cell_size - 0.04).abs() < 1.0e-6);
        assert!((spec.dt(main_dt) - 2.0 * main_dt).abs() < 1.0e-6);
    }

    #[test]
    fn a_node_with_no_extra_grids_steps_one_grid() {
        let plan = plan(GridSettings::default());
        assert!(plan.extra.is_empty());
        assert_eq!(plan.memory_bytes(), 64u64.pow(3) * 24);
    }
}
