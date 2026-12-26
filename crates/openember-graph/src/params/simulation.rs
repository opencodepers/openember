//! Solver settings that the Simulation node owns.

use openember_core::SimParams;
use serde::{Deserialize, Serialize};

use crate::params::Quality;
use crate::params::grids::GridSettings;

/// Everything the Simulation node carries.
///
/// The first nine fields are the ones the node exists for. The rest are solver
/// values that `SimParams` already carries and that no other node owns yet;
/// they are kept here so a compiled graph can reproduce a preset exactly.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SimulationParams {
    /// Gravity in metres per second squared.
    pub gravity: [f32; 3],
    /// Upward force per unit of temperature above ambient.
    pub buoyancy: f32,
    /// Vorticity confinement strength.
    pub vorticity_confinement: f32,
    /// Fraction of smoke density removed per second.
    pub smoke_dissipation: f32,
    /// Rate that temperature cools towards ambient.
    pub temperature_dissipation: f32,
    /// Number of pressure solve iterations.
    pub pressure_iterations: u32,
    /// Solver substeps per step.
    pub substeps: u32,
    /// Cells along one axis of the cubic grid.
    pub grid_resolution: u32,
    /// Frames per second; the step is `1 / frame_rate`.
    pub frame_rate: f32,
    /// Strength of the turbulence noise force.
    pub turbulence: f32,
    /// Seed for the turbulence field.
    pub turbulence_seed: u32,
    /// Extra small-eddy confinement on top of the vorticity strength.
    pub confinement: f32,
    /// Constant wind in metres per second.
    pub wind: [f32; 3],
    /// Velocity damping per second.
    pub velocity_damping: f32,
    /// Ambient temperature in simulation units.
    pub ambient_temperature: f32,
    /// Temperature at which fuel ignites.
    pub ignition_temperature: f32,
    /// Enables the second-order MacCormack advection correction.
    pub mac_cormack: bool,
    /// Pick the substep count from the CFL limit; `substeps` is the ceiling.
    pub adaptive_substeps: bool,
    /// Number of burner holes, from 1 to 12.
    pub burner_holes: u32,
    /// Centre-to-centre hole spacing in metres.
    pub burner_spacing: f32,
    /// Which fields get their own grid, and at what resolution.
    pub grids: GridSettings,
    /// How far each pressure sweep moves the pressure, from 0.1 to 1. One is
    /// the plain sweep, and the default every project used before the presets.
    pub projection_relax: f32,
    /// Sub-grid turbulence strength, in metres per second squared. Zero adds
    /// no velocity, so a project without it steps to the same numbers.
    pub subgrid_strength: f32,
    /// Wavelength of the sub-grid turbulence, in cells.
    pub subgrid_scale: f32,
}

impl Default for SimulationParams {
    fn default() -> Self {
        let base = SimParams::default();
        Self::from_sim_params(&base, 128)
    }
}

impl SimulationParams {
    /// Copies a frozen `SimParams` into node parameters.
    pub fn from_sim_params(params: &SimParams, grid_resolution: u32) -> Self {
        Self {
            gravity: params.gravity,
            buoyancy: params.buoyancy,
            vorticity_confinement: params.vorticity,
            smoke_dissipation: params.density_dissipation,
            temperature_dissipation: params.cooling,
            pressure_iterations: params.pressure_iterations,
            substeps: params.substeps,
            grid_resolution,
            frame_rate: if params.dt.is_finite() && params.dt > 0.0 {
                1.0 / params.dt
            } else {
                60.0
            },
            turbulence: params.turbulence,
            turbulence_seed: params.turbulence_seed,
            confinement: params.confinement,
            wind: params.wind,
            velocity_damping: params.velocity_damping,
            ambient_temperature: params.ambient_temperature,
            ignition_temperature: params.ignition_temperature,
            mac_cormack: params.mac_cormack,
            adaptive_substeps: params.adaptive_substeps,
            burner_holes: params.burner_holes,
            burner_spacing: params.burner_spacing,
            grids: GridSettings::default(),
            projection_relax: params.projection_relax,
            subgrid_strength: params.subgrid_strength,
            subgrid_scale: params.subgrid_scale,
        }
    }

    /// The grids the node runs, main first, from the grid it is set to.
    pub fn grid_plan(&self, main: openember_core::Grid) -> openember_core::GridPlan {
        openember_core::GridPlan::build(main, &self.grids.specs())
    }

    /// One line about the grids, for the details list.
    pub fn grid_summary(&self) -> String {
        self.grids.summary()
    }

    /// Builds the frozen solver parameters. The step is `1 / frame_rate`.
    pub fn to_sim_params(self) -> SimParams {
        let fallback = SimParams::default().dt;
        let dt = if self.frame_rate.is_finite() && self.frame_rate > 0.0 {
            1.0 / self.frame_rate
        } else {
            fallback
        };
        SimParams {
            dt,
            substeps: self.substeps,
            buoyancy: self.buoyancy,
            vorticity: self.vorticity_confinement,
            cooling: self.temperature_dissipation,
            ambient_temperature: self.ambient_temperature,
            density_dissipation: self.smoke_dissipation,
            gravity: self.gravity,
            wind: self.wind,
            ignition_temperature: self.ignition_temperature,
            turbulence: self.turbulence,
            velocity_damping: self.velocity_damping,
            pressure_iterations: self.pressure_iterations,
            mac_cormack: self.mac_cormack,
            turbulence_seed: self.turbulence_seed,
            adaptive_substeps: self.adaptive_substeps,
            burner_holes: self.burner_holes,
            burner_spacing: self.burner_spacing,
            confinement: self.confinement,
            projection_relax: self.projection_relax,
            subgrid_strength: self.subgrid_strength,
            subgrid_scale: self.subgrid_scale,
        }
    }

    /// Sets the resolution and the substep count from one quality level.
    pub fn set_quality(&mut self, quality: Quality) {
        self.grid_resolution = quality.resolution();
        self.substeps = quality.substeps();
    }

    /// The projection preset the two stored numbers name, if any.
    pub fn projection_preset(&self) -> Option<openember_core::ProjectionPreset> {
        openember_core::ProjectionPreset::from_settings(
            self.pressure_iterations,
            self.projection_relax,
        )
    }

    /// Writes a preset's iteration count and relaxation.
    pub fn set_projection_preset(&mut self, preset: openember_core::ProjectionPreset) {
        self.pressure_iterations = preset.iterations();
        self.projection_relax = preset.relax();
    }

    /// Writes a preset's iteration count and relaxation onto this node.
    pub fn apply_node(&mut self, preset: openember_core::ProjectionPreset) {
        self.set_projection_preset(preset);
    }

    /// Sets the relaxation alone, held to 0.1 through 1.
    pub fn set_projection_relax(&mut self, relax: f32) {
        self.projection_relax = if relax.is_finite() {
            relax.clamp(0.1, 1.0)
        } else {
            1.0
        };
    }

    /// The quality level that matches the two stored numbers, if any.
    pub fn quality(&self) -> Option<Quality> {
        Quality::from_settings(self.grid_resolution, self.substeps)
    }

    /// Sets the cells on the longest axis, leaving the substeps alone.
    pub fn set_resolution(&mut self, cells: u32) {
        self.grid_resolution = cells;
    }

    /// Sets the substeps, clamped to the 1 to 4 the panel offers.
    pub fn set_substeps(&mut self, substeps: u32) {
        self.substeps = substeps.clamp(1, 4);
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{}³ at {:+.0} fps, buoyancy {:.2}, vorticity {:.2}, {} iters",
            self.grid_resolution,
            self.frame_rate,
            self.buoyancy,
            self.vorticity_confinement,
            self.pressure_iterations
        )
    }
}
