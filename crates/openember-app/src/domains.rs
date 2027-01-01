//! Stepping the dynamic Simulation domains and feeding their volume to the
//! viewport.
//!
//! One `Main` domain on the full box is the legacy single-grid path and keeps
//! the GPU solver. As soon as the node has more than one domain (or a domain
//! with its own name), the domains run on the CPU `DomainRuntime`, which keeps
//! its solvers and field buffers across steps and steps them cheapest first.
//! The viewport then shows the composite, one picked domain, or no volume for
//! the bounding-box view.

use openember_core::{DomainConfig, DomainRuntime, Volume};
use openember_ui::DomainView;

use crate::app::{AppError, State};
use crate::scene_view::DomainBox;

impl State {
    /// The runtime configuration of the first Simulation node's domains.
    pub(crate) fn domain_configs(&self) -> Vec<DomainConfig> {
        self.document
            .graph
            .domains()
            .iter()
            .map(|domain| domain.config(self.ui.sim.turbulence_seed))
            .collect()
    }

    /// True when the domains run on the CPU domain runtime instead of the
    /// single main GPU solver.
    pub(crate) fn domains_active(&self, configs: &[DomainConfig]) -> bool {
        let main_differs = configs.first().is_some_and(|config| {
            config.pressure_iterations != self.ui.sim.pressure_iterations
                || (config.projection_relax - self.ui.sim.projection_relax).abs() > 1.0e-6
                || config.advection.key()
                    != openember_core::AdvectionScheme::from_flags(
                        self.ui.sim.mac_cormack,
                        self.ui.sim.rk4,
                    )
                    .key()
                || (config.subgrid_strength - self.ui.sim.subgrid_strength).abs() > 1.0e-6
                || (config.subgrid_scale - self.ui.sim.subgrid_scale).abs() > 1.0e-6
                || config.subgrid_octaves != self.ui.sim.subgrid_octaves
        });
        configs.len() > 1
            || configs.first().is_some_and(|config| config.name != "Main")
            || main_differs
            || self.ui.domain_view != DomainView::Composite
    }

    /// Steps every enabled domain once and builds the volume the viewport
    /// draws. Clears the viewport override when the legacy single grid runs.
    pub(crate) fn step_domains(&mut self) -> Result<(), AppError> {
        let configs = self.domain_configs();
        if !self.domains_active(&configs) {
            self.domain_volume = None;
            self.domain_pressure = None;
            self.domain_age = None;
            return Ok(());
        }
        let seed = self.ui.sim.turbulence_seed;
        self.domains
            .step(&configs, &self.ui.sim, self.grid)
            .map_err(|error| AppError::Simulation(error.to_string()))?;
        let volume = match self.ui.domain_view {
            DomainView::Composite => self.domains.composite(&configs, self.grid, seed),
            DomainView::Single(index) => self
                .domains
                .composite_one(&configs, index, self.grid, seed)
                .unwrap_or_else(|| empty_volume(self.grid)),
            DomainView::Boxes => empty_volume(self.grid),
        };
        let pressure = match self.ui.domain_view {
            DomainView::Composite => self.domains.composite_pressure(&configs, self.grid, seed),
            DomainView::Single(index) => self
                .domains
                .composite_one_pressure(&configs, index, self.grid, seed)
                .unwrap_or_else(|| vec![0.0; self.grid.cell_count()]),
            DomainView::Boxes => vec![0.0; self.grid.cell_count()],
        };
        let cells = self.grid.cell_count();
        let age = match self.ui.domain_view {
            DomainView::Composite => self.domains.composite_age(&configs, self.grid, seed),
            DomainView::Single(index) => self
                .domains
                .composite_one_age(&configs, index, self.grid, seed)
                .unwrap_or_else(|| vec![0.0; cells]),
            DomainView::Boxes => vec![0.0; cells],
        };
        self.domain_volume = Some(volume);
        self.domain_pressure = Some(pressure);
        self.domain_age = Some(age);
        Ok(())
    }

    /// Drops the domain solvers and the viewport override. Called when the
    /// scene or the grid changes.
    pub(crate) fn reset_domains(&mut self) {
        self.domains = DomainRuntime::new();
        self.domain_volume = None;
        self.domain_pressure = None;
        self.domain_age = None;
    }

    /// The boxes of the domains the viewport draws in the Boxes view, mapped
    /// from normalised scene bounds to the main grid's world box.
    pub(crate) fn domain_boxes(&self) -> Vec<DomainBox> {
        let domains = self.document.graph.domains();
        let cell = self.grid.cell_size;
        let low = [-0.5 * cell, -0.5 * cell, -0.5 * cell];
        let high = [
            (self.grid.size[0] as f32 - 0.5) * cell,
            (self.grid.size[1] as f32 - 0.5) * cell,
            (self.grid.size[2] as f32 - 0.5) * cell,
        ];
        domains
            .iter()
            .enumerate()
            .map(|(index, domain)| {
                let map = |min: [f32; 3], max: [f32; 3]| {
                    let mut out = [[0.0; 3]; 2];
                    for axis in 0..3 {
                        out[0][axis] = low[axis] + min[axis] * (high[axis] - low[axis]);
                        out[1][axis] = low[axis] + max[axis] * (high[axis] - low[axis]);
                    }
                    out
                };
                let [min, max] = map(domain.bounds_min, domain.bounds_max);
                DomainBox {
                    min,
                    max,
                    enabled: domain.enabled,
                    selected: self.ui.domain_view == DomainView::Single(index),
                }
            })
            .collect()
    }
}

fn empty_volume(grid: openember_core::Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}
