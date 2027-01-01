//! Solver settings that the Simulation node owns.

use openember_core::SimParams;
use serde::{Deserialize, Serialize};

use crate::params::Quality;
use crate::params::domains::SimDomain;
use crate::params::grids::GridSettings;

/// Everything the Simulation node carries.
///
/// The first nine fields are the ones the node exists for. The rest are solver
/// values that `SimParams` already carries and that no other node owns yet;
/// they are kept here so a compiled graph can reproduce a preset exactly.
/// `domains` is the ordered list of simulation domains; older files without
/// it load with one `Main` domain built from the fields above.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
    /// Enables the four-stage Runge-Kutta advection scheme.
    #[serde(default)]
    pub rk4: bool,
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
    /// Sub-grid turbulence octaves, 1 to 4.
    pub subgrid_octaves: u32,
    /// Courant number the adaptive substep count holds; 0.5 keeps the rule
    /// every older release used.
    pub cfl: f32,
    /// Most substeps one frame may take when adaptive substepping is on.
    /// Zero in an older file means the fixed `substeps` value is the cap.
    #[serde(default = "zero_u32")]
    pub max_substeps: u32,
    /// Spatial frequency of the built-in turbulence force, cycles per cell.
    pub turbulence_frequency: f32,
    /// Octaves of the built-in turbulence force, 1 to 4.
    pub turbulence_octaves: u32,
    /// Time scale of the built-in turbulence force's slow twist and shear.
    pub turbulence_time_scale: f32,
    /// The ordered simulation domains. Missing in older files.
    #[serde(default)]
    pub domains: Vec<SimDomain>,
    /// Strength of the thin reaction sheet in `combust`, 0 is off.
    #[serde(default)]
    pub reaction_sheet: f32,
    /// Temperature width of the reaction sheet, 0.02 to 2.0.
    #[serde(default = "default_sheet_thickness")]
    pub sheet_thickness: f32,
    /// Curl strength of the thin-sheet flame solver, in inverse seconds, 0 to
    /// 8. Zero keeps the old combustion path. 3.2 is the fresh-scene default.
    #[serde(default)]
    pub flame_curl: f32,
    /// Tear threshold of the thin-sheet flame solver, in inverse seconds, 0 to
    /// 50. Zero turns tearing off. 6.0 is the fresh-scene default; tear shapes
    /// the sheet and never quenches it.
    #[serde(default)]
    pub flame_tear: f32,
    /// Fast single-level pressure projection path.
    #[serde(default)]
    pub fast_projection: bool,
    /// Pressure residual threshold for the fast and multi-cycle solves.
    #[serde(default = "default_pressure_tolerance")]
    pub pressure_tolerance: f32,
}

fn default_pressure_tolerance() -> f32 {
    0.05
}

fn default_sheet_thickness() -> f32 {
    0.25
}

fn zero_u32() -> u32 {
    0
}

impl Default for SimulationParams {
    fn default() -> Self {
        let base = SimParams::default();
        let mut params = Self::from_sim_params(&base, 128);
        // 0.68.0 fresh-scene default: a quiet sheet curl and tear that stirs
        // the flame without quenching it (measured in docs/LOOK-REVIEW.md).
        params.flame_curl = 3.2;
        params.flame_tear = 6.0;
        params
    }
}

impl SimulationParams {
    /// Copies a frozen `SimParams` into node parameters.
    pub fn from_sim_params(params: &SimParams, grid_resolution: u32) -> Self {
        let projection = openember_core::ProjectionPreset::from_settings(
            params.pressure_iterations,
            params.projection_relax,
        );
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
            rk4: params.rk4,
            adaptive_substeps: params.adaptive_substeps,
            burner_holes: params.burner_holes,
            burner_spacing: params.burner_spacing,
            grids: GridSettings::default(),
            projection_relax: params.projection_relax,
            subgrid_strength: params.subgrid_strength,
            subgrid_scale: params.subgrid_scale,
            subgrid_octaves: params.subgrid_octaves,
            cfl: params.cfl,
            max_substeps: params.max_substeps,
            turbulence_frequency: params.turbulence_frequency,
            turbulence_octaves: params.turbulence_octaves,
            turbulence_time_scale: params.turbulence_time_scale,
            domains: vec![SimDomain::main(
                grid_resolution,
                params.substeps,
                projection,
            )],
            reaction_sheet: params.reaction_sheet,
            sheet_thickness: params.sheet_thickness,
            flame_curl: params.flame_curl,
            flame_tear: params.flame_tear,
            fast_projection: params.fast_projection,
            pressure_tolerance: params.pressure_tolerance,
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

    /// The ordered domains. An old node without a list gets one `Main` domain
    /// copied from its grid resolution, substeps and projection preset.
    pub fn effective_domains(&self) -> Vec<SimDomain> {
        if self.domains.is_empty() {
            let projection = self.projection_preset();
            vec![SimDomain::main(
                self.grid_resolution,
                self.substeps,
                projection,
            )]
        } else {
            self.domains.clone()
        }
    }

    /// Fills an empty domain list from the node's main fields. True when a
    /// domain was added, so an old file can be upgraded silently on load.
    pub fn ensure_domains(&mut self) -> bool {
        if self.domains.is_empty() {
            let projection = self.projection_preset();
            let mut domain = SimDomain::main(self.grid_resolution, self.substeps, projection);
            self.copy_solver_to(&mut domain);
            self.domains = vec![domain];
            true
        } else {
            false
        }
    }

    /// Copies the node's solver controls onto a domain. Used when an old
    /// file gains its first domain and when a new domain is added.
    fn copy_solver_to(&self, domain: &mut SimDomain) {
        domain.pressure_iterations = self.pressure_iterations;
        domain.projection_relax = self.projection_relax;
        domain.advection = self.advection_scheme();
        domain.subgrid_strength = self.subgrid_strength;
        domain.subgrid_scale = self.subgrid_scale;
        domain.subgrid_octaves = self.subgrid_octaves;
    }

    /// The advection scheme the node's MacCormack switch names.
    pub fn advection_scheme(&self) -> DomainAdvection {
        if self.rk4 {
            DomainAdvection::Rk4
        } else {
            DomainAdvection::from_mac_cormack(self.mac_cormack)
        }
    }

    /// Sets the advection scheme of the node.
    pub fn set_advection_scheme(&mut self, scheme: DomainAdvection) {
        self.mac_cormack = scheme.mac_cormack();
        self.rk4 = scheme.key() == "rk4";
    }

    /// Sets the pressure iteration count, clamped to 1 through 128. The
    /// value the user enters stays until a preset is pressed again.
    pub fn set_pressure_iterations(&mut self, iterations: u32) {
        self.pressure_iterations = openember_core::clamp_pressure_iterations(iterations);
    }

    /// Adds a fresh domain after the last one and returns its index.
    pub fn add_domain(&mut self) -> usize {
        self.ensure_domains();
        let resolution = self.grid_resolution.clamp(8, 256);
        let name = format!("Domain {}", self.domains.len() + 1);
        let mut domain = SimDomain::main(resolution, self.substeps, None).with_name(name);
        domain.blend = openember_core::DomainBlend::Add;
        domain.projection = self
            .domains
            .last()
            .map_or(DomainProjection::Balanced, |last| last.projection);
        self.copy_solver_to(&mut domain);
        self.domains.push(domain);
        self.domains.len() - 1
    }

    /// Removes one domain. The last domain cannot be removed, so a node always
    /// keeps at least one.
    pub fn remove_domain(&mut self, index: usize) -> bool {
        self.ensure_domains();
        if index >= self.domains.len() || self.domains.len() <= 1 {
            return false;
        }
        self.domains.remove(index);
        true
    }

    /// Duplicates one domain and inserts the copy after it.
    pub fn duplicate_domain(&mut self, index: usize) -> Option<usize> {
        self.ensure_domains();
        let copy = self.domains.get(index)?.clone();
        self.domains.insert(index + 1, copy);
        Some(index + 1)
    }

    /// Moves one domain to a new list position.
    pub fn move_domain(&mut self, from: usize, to: usize) -> bool {
        self.ensure_domains();
        if from >= self.domains.len() || to >= self.domains.len() || from == to {
            return false;
        }
        let domain = self.domains.remove(from);
        self.domains.insert(to, domain);
        true
    }

    /// Writes a preset's iteration count and relaxation.
    pub fn set_projection_preset(&mut self, preset: openember_core::ProjectionPreset) {
        self.pressure_iterations = preset.iterations();
        self.projection_relax = preset.relax();
    }

    /// Builds the frozen solver parameters. The step is `1 / frame_rate`.
    pub fn to_sim_params(&self) -> SimParams {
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
            rk4: self.rk4,
            reaction_sheet: self.reaction_sheet,
            sheet_thickness: if self.sheet_thickness.is_finite() {
                self.sheet_thickness.clamp(0.02, 2.0)
            } else {
                0.25
            },
            flame_curl: if self.flame_curl.is_finite() {
                self.flame_curl.clamp(0.0, 8.0)
            } else {
                0.0
            },
            flame_tear: if self.flame_tear.is_finite() {
                self.flame_tear.clamp(0.0, 50.0)
            } else {
                0.0
            },
            fast_projection: self.fast_projection,
            pressure_tolerance: if self.pressure_tolerance.is_finite() {
                self.pressure_tolerance.clamp(0.0, 10.0)
            } else {
                0.05
            },
            turbulence_seed: self.turbulence_seed,
            adaptive_substeps: self.adaptive_substeps,
            burner_holes: self.burner_holes,
            burner_spacing: self.burner_spacing,
            confinement: self.confinement,
            projection_relax: self.projection_relax,
            subgrid_strength: self.subgrid_strength,
            subgrid_scale: self.subgrid_scale,
            subgrid_octaves: self.subgrid_octaves,
            cfl: if self.cfl.is_finite() && self.cfl > 0.0 {
                self.cfl
            } else {
                0.5
            },
            max_substeps: if self.max_substeps == 0 {
                self.substeps.max(1)
            } else {
                self.max_substeps.max(1)
            },
            turbulence_frequency: if self.turbulence_frequency.is_finite()
                && self.turbulence_frequency > 0.0
            {
                self.turbulence_frequency
            } else {
                0.25
            },
            turbulence_octaves: self.turbulence_octaves.clamp(1, 4),
            turbulence_time_scale: if self.turbulence_time_scale.is_finite() {
                self.turbulence_time_scale.max(0.0)
            } else {
                1.0
            },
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

    /// Sets the cells on the longest axis, leaving the substeps alone. A single
    /// `Main` domain follows the node grid so the two never disagree.
    pub fn set_resolution(&mut self, cells: u32) {
        self.grid_resolution = cells;
        if self.domains.len() == 1 && self.domains[0].name == "Main" {
            self.domains[0].resolution = cells.clamp(8, 256);
            self.domains[0].voxel_size = 2.16 / self.domains[0].resolution as f32;
        }
    }

    /// Sets the substeps, clamped to the 1 to 4 the panel offers.
    pub fn set_substeps(&mut self, substeps: u32) {
        self.substeps = substeps.clamp(1, 4);
        if self.domains.len() == 1 && self.domains[0].name == "Main" {
            self.domains[0].substeps = self.substeps;
        }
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

use crate::params::domains::{DomainAdvection, DomainProjection};
