//! Dynamic simulation domains: several independent solvers in one Simulation
//! node, stepped cheapest first and composited in list order.
//!
//! A domain has its own grid, voxel size, bounds, step scale, substeps,
//! projection preset, seed and blend mode. Every enabled domain advances in
//! one frame step. The runtime keeps its solvers, field buffers and composite
//! buffer across steps, so a steady run does not allocate.
//!
//! Blend modes compare a domain with the result of the domains before it:
//! `replace` writes the domain, `add` sums it, `max` keeps the larger value
//! and `over` alpha-blends it by density. The first enabled domain always
//! starts from the empty field, whatever its blend mode says.

use serde::{Deserialize, Serialize};

use crate::{
    AdvectionScheme, CpuSolver, Grid, ProjectionPreset, SimError, SimParams, Solver, Volume,
};

/// How a domain combines with the result of the previous domains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainBlend {
    /// Replace the result with this domain.
    #[default]
    Replace,
    /// Add this domain to the result.
    Add,
    /// Keep the per-cell maximum of the result and this domain.
    Max,
    /// Alpha-blend this domain over the result by its density.
    Over,
}

impl DomainBlend {
    /// Every blend mode, in menu order.
    pub const ALL: [Self; 4] = [Self::Replace, Self::Add, Self::Max, Self::Over];

    /// The word shown in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::Replace => "Replace",
            Self::Add => "Add",
            Self::Max => "Max",
            Self::Over => "Over",
        }
    }

    /// The lowercase name written to files, used by the CLI and MCP.
    pub fn key(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Add => "add",
            Self::Max => "max",
            Self::Over => "over",
        }
    }

    /// Parses a blend mode name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "replace" => Some(Self::Replace),
            "add" => Some(Self::Add),
            "max" => Some(Self::Max),
            "over" => Some(Self::Over),
            _ => None,
        }
    }
}

/// The settings of one simulation domain, handed to the runtime.
#[derive(Clone, Debug, PartialEq)]
pub struct DomainConfig {
    /// Display name of the domain.
    pub name: String,
    /// Cells along one axis of the domain grid.
    pub resolution: u32,
    /// Edge of one domain cell in metres.
    pub voxel_size: f32,
    /// Minimum corner of the domain box in normalised scene space (0 to 1).
    pub bounds_min: [f32; 3],
    /// Maximum corner of the domain box in normalised scene space (0 to 1).
    pub bounds_max: [f32; 3],
    /// Multiplier on the node's time step.
    pub step_scale: f32,
    /// Substeps per frame, at most the solver ceiling.
    pub substeps: u32,
    /// Pressure projection preset.
    pub projection: ProjectionPreset,
    /// Pressure iteration count, 1 to 128. The preset sets the starting value
    /// and the user's edit is kept for this domain alone.
    pub pressure_iterations: u32,
    /// Projection relaxation per Jacobi sweep, 0.1 to 1.0.
    pub projection_relax: f32,
    /// Advection scheme for this domain.
    pub advection: AdvectionScheme,
    /// Sub-grid curl-noise strength, 0 to 2.
    pub subgrid_strength: f32,
    /// Sub-grid curl-noise wavelength, in cells.
    pub subgrid_scale: f32,
    /// Sub-grid curl-noise octaves, 1 to 4.
    pub subgrid_octaves: u32,
    /// False when the domain is skipped.
    pub enabled: bool,
    /// How the domain blends with the previous domains.
    pub blend: DomainBlend,
    /// Turbulence and ignition seed; zero uses the node's seed.
    pub seed: u32,
}

impl DomainConfig {
    /// A normalised copy: clamp every number to the range the solver takes.
    pub fn normalized(mut self, fallback_seed: u32) -> Self {
        self.resolution = self.resolution.clamp(8, 256);
        if !self.voxel_size.is_finite() || self.voxel_size <= 0.0 {
            self.voxel_size = 2.16 / self.resolution as f32;
        }
        self.voxel_size = self.voxel_size.clamp(1.0e-4, 10.0);
        for axis in 0..3 {
            if !self.bounds_min[axis].is_finite() {
                self.bounds_min[axis] = 0.0;
            }
            if !self.bounds_max[axis].is_finite() {
                self.bounds_max[axis] = 1.0;
            }
            if self.bounds_max[axis] <= self.bounds_min[axis] {
                self.bounds_max[axis] = self.bounds_min[axis] + 1.0e-3;
            }
        }
        if !self.step_scale.is_finite() {
            self.step_scale = 1.0;
        }
        self.step_scale = self.step_scale.clamp(0.05, 8.0);
        self.substeps = self.substeps.clamp(1, 16);
        self.pressure_iterations =
            crate::clamp_pressure_iterations(if self.pressure_iterations == 0 {
                self.projection.iterations()
            } else {
                self.pressure_iterations
            });
        self.projection_relax = if self.projection_relax.is_finite() && self.projection_relax >= 0.1
        {
            self.projection_relax.clamp(0.1, 1.0)
        } else {
            self.projection.relax()
        };
        self.subgrid_strength = if self.subgrid_strength.is_finite() {
            self.subgrid_strength.clamp(0.0, 2.0)
        } else {
            0.0
        };
        self.subgrid_scale = if self.subgrid_scale.is_finite() && self.subgrid_scale > 0.0 {
            self.subgrid_scale.clamp(0.1, 4.0)
        } else {
            4.0
        };
        self.subgrid_octaves = self.subgrid_octaves.clamp(1, 4);
        if self.seed == 0 {
            self.seed = fallback_seed;
        }
        self
    }

    /// Cells in the domain grid and its substeps, the cost used to order the
    /// step from cheap to expensive.
    pub fn cost(&self) -> u64 {
        let cells = self.resolution.clamp(1, 256) as u64;
        cells * cells * cells * self.substeps.clamp(1, 16) as u64
    }

    /// The grid the domain's solver runs on.
    pub fn grid(&self) -> Grid {
        Grid {
            size: [self.resolution; 3],
            cell_size: self.voxel_size,
        }
    }
}

/// One running domain: its solver, its own fields and the grid it runs on.
struct Slot {
    grid: Grid,
    solver: CpuSolver,
    volume: Volume,
    /// True when the last step left every field zero, so the next step is
    /// dead work until the domain is reset or re-enabled.
    zero: bool,
    /// Identity of the configuration the solver was built from.
    identity: SlotIdentity,
}

#[derive(Clone, Debug, PartialEq)]
struct SlotIdentity {
    name: String,
    resolution: u32,
    voxel_size: f32,
    seed: u32,
    substeps: u32,
    projection: ProjectionPreset,
    step_scale: f32,
}

impl SlotIdentity {
    fn new(config: &DomainConfig) -> Self {
        Self {
            name: config.name.clone(),
            resolution: config.resolution,
            voxel_size: config.voxel_size,
            seed: config.seed,
            substeps: config.substeps,
            projection: config.projection,
            step_scale: config.step_scale,
        }
    }
}

/// What one call to [`DomainRuntime::step`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomainStepStats {
    /// Domains stepped, cheapest first.
    pub stepped: usize,
    /// Enabled domains skipped because they were zero (dead work).
    pub skipped_zero: usize,
    /// Disabled domains skipped.
    pub skipped_disabled: usize,
    /// Domain indices in the order they stepped.
    pub order: Vec<usize>,
}

/// Emitter fields ready to inject into each domain, sampled on the scene grid.
///
/// The runtime samples these fields into each domain's own grid at the
/// domain bounds before the domain steps, so a domain only receives fuel and
/// heat inside its box. Fields are stored on the source grid (the scene grid):
/// density, fuel, temperature, velocity and the blend weight per cell.
#[derive(Clone, Debug)]
pub struct DomainInjection {
    /// Grid the fields were sampled on, normally the scene grid.
    pub grid: Grid,
    /// First cell of the injected box, in cells on the source grid.
    pub min: [u32; 3],
    /// Size of the injected box, in cells. A zero axis means no injection.
    pub size: [u32; 3],
    /// Density target per cell.
    pub density: Vec<f32>,
    /// Fuel target per cell.
    pub fuel: Vec<f32>,
    /// Temperature target per cell.
    pub temperature: Vec<f32>,
    /// Velocity target per cell.
    pub velocity: Vec<[f32; 3]>,
    /// Blend weight per cell, 0 to 1.
    pub weight: Vec<f32>,
}

/// The persistent solvers and buffers of the domains of one Simulation node.
#[derive(Default)]
pub struct DomainRuntime {
    slots: Vec<Slot>,
    /// Composite buffer reused between frames.
    composite: Volume,
    /// Grid the composite buffer was sized for.
    composite_grid: Option<Grid>,
    /// Index of the last frame step, for deterministic resets.
    steps: u64,
    /// Last step statistics.
    last: DomainStepStats,
}

impl DomainRuntime {
    /// An empty runtime, with no solvers built yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Step count since the runtime was built or reset.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Statistics of the last step.
    pub fn last_stats(&self) -> &DomainStepStats {
        &self.last
    }

    /// The domain indices in the order a step runs them: cheap to expensive,
    /// with the list position breaking ties. Disabled domains are left out.
    pub fn step_order(configs: &[DomainConfig], fallback_seed: u32) -> Vec<usize> {
        let mut order: Vec<(usize, u64)> = configs
            .iter()
            .enumerate()
            .filter(|(_, config)| config.enabled)
            .map(|(index, config)| {
                let config = config.clone().normalized(fallback_seed);
                (index, config.cost())
            })
            .collect();
        order.sort_by_key(|(index, cost)| (*cost, *index));
        order.into_iter().map(|(index, _)| index).collect()
    }

    /// Rebuilds the solvers from the configuration. Solvers, volumes and the
    /// composite buffer whose grid and identity did not change are reused, so
    /// a steady step allocates nothing.
    fn sync(&mut self, configs: &[DomainConfig], fallback_seed: u32) -> Result<(), SimError> {
        if self.slots.len() > configs.len() {
            self.slots.truncate(configs.len());
        }
        for (index, raw) in configs.iter().enumerate() {
            let config = raw.clone().normalized(fallback_seed);
            let grid = config.grid();
            let identity = SlotIdentity::new(&config);
            let reuse = self
                .slots
                .get(index)
                .is_some_and(|slot| slot.identity == identity && slot.grid == grid);
            if reuse {
                continue;
            }
            // The same grid keeps its solver and fields across a parameter
            // edit, so changing a domain's step scale or projection does not
            // reset its smoke.
            if let Some(slot) = self.slots.get_mut(index)
                && slot.grid == grid
            {
                slot.identity = identity;
                continue;
            }
            let solver = CpuSolver::new(grid)?;
            let mut volume = Volume {
                density: vec![0.0; grid.cell_count()],
                temperature: vec![0.0; grid.cell_count()],
                velocity: vec![[0.0; 3]; grid.cell_count()],
            };
            ignite(&mut volume, grid, config.seed, index);
            let slot = Slot {
                grid,
                solver,
                volume,
                zero: false,
                identity,
            };
            if index < self.slots.len() {
                self.slots[index] = slot;
            } else {
                self.slots.push(slot);
            }
        }
        Ok(())
    }

    /// Advances every enabled domain once, cheapest to expensive. Returns the
    /// step statistics.
    pub fn step(
        &mut self,
        configs: &[DomainConfig],
        base: &SimParams,
        composite_grid: Grid,
    ) -> Result<DomainStepStats, SimError> {
        self.step_with_injection(configs, base, composite_grid, None)
    }

    /// Advances every enabled domain once, cheapest to expensive, after
    /// injecting emitter fields into each domain grid at the domain bounds.
    pub fn step_with_injection(
        &mut self,
        configs: &[DomainConfig],
        base: &SimParams,
        composite_grid: Grid,
        injection: Option<&DomainInjection>,
    ) -> Result<DomainStepStats, SimError> {
        self.sync(configs, base.turbulence_seed)?;
        let mut stats = DomainStepStats::default();
        let order = Self::step_order(configs, base.turbulence_seed);
        for index in order {
            let Some(slot) = self.slots.get_mut(index) else {
                continue;
            };
            if let Some(injection) = injection {
                let config = configs[index].clone().normalized(base.turbulence_seed);
                if inject_domain(slot, &config, injection) {
                    slot.zero = false;
                }
            }
            if slot.zero {
                stats.skipped_zero += 1;
                continue;
            }
            let config = configs[index].clone().normalized(base.turbulence_seed);
            let mut params = *base;
            params.dt = base.dt * config.step_scale;
            params.substeps = config.substeps;
            params.turbulence_seed = config.seed;
            params.pressure_iterations = config.pressure_iterations;
            params.projection_relax = config.projection_relax;
            params.mac_cormack = config.advection.mac_cormack();
            params.rk4 = config.advection.rk4();
            params.subgrid_strength = config.subgrid_strength;
            params.subgrid_scale = config.subgrid_scale;
            params.subgrid_octaves = config.subgrid_octaves;
            slot.solver.step(&mut slot.volume, &params)?;
            if slot.solver.fuel().iter().all(|&value| value == 0.0)
                && slot.volume.density.iter().all(|&value| value == 0.0)
                && slot.volume.temperature.iter().all(|&value| value == 0.0)
                && slot.volume.velocity.iter().all(|value| *value == [0.0; 3])
            {
                slot.zero = true;
                stats.skipped_zero += 1;
            }
            stats.stepped += 1;
            stats.order.push(index);
        }
        stats.skipped_disabled = configs.iter().filter(|config| !config.enabled).count();
        self.steps += 1;
        // Keep the composite buffer in step with the requested grid. The
        // buffer is reused unless the grid changes.
        if self.composite_grid != Some(composite_grid) {
            let cells = composite_grid.cell_count();
            self.composite = Volume {
                density: vec![0.0; cells],
                temperature: vec![0.0; cells],
                velocity: vec![[0.0, 0.0, 0.0]; cells],
            };
            self.composite_grid = Some(composite_grid);
        }
        self.last = stats.clone();
        Ok(stats)
    }

    /// The fields of one domain, or `None` when the index is not built yet.
    pub fn domain_volume(&self, index: usize) -> Option<&Volume> {
        self.slots.get(index).map(|slot| &slot.volume)
    }

    /// The grid of one domain.
    pub fn domain_grid(&self, index: usize) -> Option<Grid> {
        self.slots.get(index).map(|slot| &slot.grid).copied()
    }

    /// Builds or refreshes the solvers for every configured domain without
    /// stepping them, so callers can seed one domain before the next step.
    pub fn prepare(
        &mut self,
        configs: &[DomainConfig],
        fallback_seed: u32,
    ) -> Result<(), SimError> {
        self.sync(configs, fallback_seed)
    }

    /// Replaces one domain's fields with imported data. The three slices must
    /// match that domain's grid cell count. Returns the grid that was written
    /// so callers can report its resolution and voxel size.
    pub fn seed_domain(
        &mut self,
        configs: &[DomainConfig],
        fallback_seed: u32,
        index: usize,
        density: &[f32],
        temperature: &[f32],
        velocity: &[[f32; 3]],
    ) -> Result<Grid, SimError> {
        self.sync(configs, fallback_seed)?;
        let slot = self
            .slots
            .get_mut(index)
            .ok_or(SimError::InvalidParameter {
                field: "seed_domain",
            })?;
        let expected = slot.grid.cell_count();
        for found in [density.len(), temperature.len(), velocity.len()] {
            if found != expected {
                return Err(SimError::DimensionMismatch { expected, found });
            }
        }
        slot.volume.density.copy_from_slice(density);
        slot.volume.temperature.copy_from_slice(temperature);
        slot.volume.velocity.copy_from_slice(velocity);
        slot.zero = density.iter().all(|value| *value == 0.0)
            && temperature.iter().all(|value| *value == 0.0)
            && velocity.iter().all(|value| *value == [0.0; 3]);
        Ok(slot.grid)
    }

    /// The fuel field of one domain, or `None` when the index is not built yet.
    pub fn domain_fuel(&self, index: usize) -> Option<&[f32]> {
        self.slots.get(index).map(|slot| slot.solver.fuel())
    }

    /// The last projection pressure of one domain, or `None` when the index
    /// is not built yet.
    pub fn domain_pressure(&self, index: usize) -> Option<&[f32]> {
        self.slots.get(index).map(|slot| slot.solver.pressure())
    }

    /// Composite of the domain pressure fields in list order on the composite
    /// grid, using the same bounds and blend order as [`Self::composite`].
    pub fn composite_pressure(
        &self,
        configs: &[DomainConfig],
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Vec<f32> {
        let cells = composite_grid.cell_count();
        let mut out = vec![0.0; cells];
        let mut first = true;
        for (index, raw) in configs.iter().enumerate() {
            if !raw.enabled {
                continue;
            }
            let Some(slot) = self.slots.get(index) else {
                continue;
            };
            let config = raw.clone().normalized(fallback_seed);
            let blend = if first {
                DomainBlend::Replace
            } else {
                config.blend
            };
            first = false;
            blend_pressure(
                &mut out,
                composite_grid,
                slot.solver.pressure(),
                &slot.volume,
                slot.grid,
                &config,
                blend,
            );
        }
        out
    }

    /// Pressure of one picked domain on the composite grid, zero outside its
    /// bounds. Used by the viewport picker to show a single domain in place.
    pub fn composite_one_pressure(
        &self,
        configs: &[DomainConfig],
        index: usize,
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Option<Vec<f32>> {
        let cells = composite_grid.cell_count();
        let mut out = vec![0.0; cells];
        let raw = configs.get(index)?;
        let slot = self.slots.get(index)?;
        let config = raw.clone().normalized(fallback_seed);
        blend_pressure(
            &mut out,
            composite_grid,
            slot.solver.pressure(),
            &slot.volume,
            slot.grid,
            &config,
            DomainBlend::Replace,
        );
        Some(out)
    }

    /// Builds the composite of every enabled domain in list order into the
    /// composite grid, and returns it. Every domain is sampled directly into
    /// the composite in one pass, so no per-domain temporary grid is made.
    pub fn composite(
        &mut self,
        configs: &[DomainConfig],
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Volume {
        let cells = composite_grid.cell_count();
        if self.composite_grid != Some(composite_grid) || self.composite.density.len() != cells {
            self.composite = Volume {
                density: vec![0.0; cells],
                temperature: vec![0.0; cells],
                velocity: vec![[0.0, 0.0, 0.0]; cells],
            };
            self.composite_grid = Some(composite_grid);
        }
        self.composite.density.fill(0.0);
        self.composite.temperature.fill(0.0);
        self.composite.velocity.fill([0.0, 0.0, 0.0]);
        let mut first = true;
        for (index, raw) in configs.iter().enumerate() {
            if !raw.enabled {
                continue;
            }
            let Some(slot) = self.slots.get(index) else {
                continue;
            };
            let config = raw.clone().normalized(fallback_seed);
            let blend = if first {
                DomainBlend::Replace
            } else {
                config.blend
            };
            first = false;
            blend_domain(
                &mut self.composite,
                composite_grid,
                &slot.volume,
                slot.grid,
                &config,
                blend,
            );
        }
        self.composite.clone()
    }

    /// Copies only one domain into a grid the size of the composite. Used by
    /// the viewport picker to show a single domain in place.
    pub fn composite_one(
        &mut self,
        configs: &[DomainConfig],
        index: usize,
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Option<Volume> {
        let cells = composite_grid.cell_count();
        if self.composite_grid != Some(composite_grid) || self.composite.density.len() != cells {
            self.composite = Volume {
                density: vec![0.0; cells],
                temperature: vec![0.0; cells],
                velocity: vec![[0.0, 0.0, 0.0]; cells],
            };
            self.composite_grid = Some(composite_grid);
        }
        self.composite.density.fill(0.0);
        self.composite.temperature.fill(0.0);
        self.composite.velocity.fill([0.0, 0.0, 0.0]);
        let raw = configs.get(index)?;
        let slot = self.slots.get(index)?;
        let config = raw.clone().normalized(fallback_seed);
        blend_domain(
            &mut self.composite,
            composite_grid,
            &slot.volume,
            slot.grid,
            &config,
            DomainBlend::Replace,
        );
        Some(self.composite.clone())
    }

    /// Composite of the domain smoke age fields in list order on the composite
    /// grid, using the same bounds, blend order and Over alpha as
    /// [`Self::composite`].
    pub fn composite_age(
        &self,
        configs: &[DomainConfig],
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Vec<f32> {
        let cells = composite_grid.cell_count();
        let mut out = vec![0.0; cells];
        let mut first = true;
        for (index, raw) in configs.iter().enumerate() {
            if !raw.enabled {
                continue;
            }
            let Some(slot) = self.slots.get(index) else {
                continue;
            };
            let config = raw.clone().normalized(fallback_seed);
            let blend = if first {
                DomainBlend::Replace
            } else {
                config.blend
            };
            first = false;
            blend_age(
                &mut out,
                composite_grid,
                slot.solver.age(),
                &slot.volume,
                slot.grid,
                &config,
                blend,
            );
        }
        out
    }

    /// Smoke age of one picked domain on the composite grid, zero outside its
    /// bounds. Used by the viewport picker to show a single domain in place.
    pub fn composite_one_age(
        &self,
        configs: &[DomainConfig],
        index: usize,
        composite_grid: Grid,
        fallback_seed: u32,
    ) -> Option<Vec<f32>> {
        let cells = composite_grid.cell_count();
        let mut out = vec![0.0; cells];
        let raw = configs.get(index)?;
        let slot = self.slots.get(index)?;
        let config = raw.clone().normalized(fallback_seed);
        blend_age(
            &mut out,
            composite_grid,
            slot.solver.age(),
            &slot.volume,
            slot.grid,
            &config,
            DomainBlend::Replace,
        );
        Some(out)
    }

    /// Drops every solver and buffer, so the next step starts from ignition.
    pub fn reset(&mut self) {
        self.slots.clear();
        self.composite = Volume::default();
        self.composite_grid = None;
        self.steps = 0;
        self.last = DomainStepStats::default();
    }
}

/// A deterministic ignition puff scaled by the domain seed. The same seed and
/// grid always write the same bytes, so two runs with the same seed agree cell
/// for cell.
fn ignite(volume: &mut Volume, grid: Grid, seed: u32, index: usize) {
    let n = grid.size[0].max(1);
    let mut state = if seed == 0 { 1 } else { seed } ^ (index as u32).wrapping_mul(0x9E37_79B9);
    if state == 0 {
        state = 0x1234_5678;
    }
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((state >> 8) & 0xFFFF) as f32 / 65535.0
    };
    let cx = 0.5 + (next() - 0.5) * 0.24;
    let cz = 0.5 + (next() - 0.5) * 0.24;
    let radius = 0.16 + next() * 0.08;
    let strength = 0.7 + next() * 0.5;
    let center = [
        cx * (n.saturating_sub(1)) as f32,
        0.22 * (n.saturating_sub(1)) as f32,
        cz * (n.saturating_sub(1)) as f32,
    ];
    let r2 = (radius * n as f32).max(1.0).powi(2);
    let cells = grid.cell_count();
    for z in 0..grid.size[2] {
        for y in 0..grid.size[1] {
            for x in 0..grid.size[0] {
                let dx = x as f32 - center[0];
                let dy = y as f32 - center[1];
                let dz = z as f32 - center[2];
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 > r2 {
                    continue;
                }
                let falloff = (1.0 - d2 / r2).max(0.0);
                let falloff = falloff * falloff;
                let i = x as usize
                    + grid.size[0] as usize * (y as usize + grid.size[1] as usize * z as usize);
                if i >= cells {
                    continue;
                }
                volume.density[i] = (strength * falloff).min(1.0);
                volume.temperature[i] = 2.4 * falloff;
                volume.velocity[i] = [0.0, 1.4 * falloff, 0.0];
            }
        }
    }
}

/// Samples the source fields into one domain grid at the domain's bounds and
/// blends them into the domain's volume and fuel. Returns true when any cell
/// received a non-zero weight.
fn inject_domain(slot: &mut Slot, config: &DomainConfig, source: &DomainInjection) -> bool {
    let grid = slot.grid;
    let src = source.grid;
    if source.size.contains(&0) {
        return false;
    }
    let box_cells = source.size[0] as usize * source.size[1] as usize * source.size[2] as usize;
    if source.density.len() != box_cells
        || source.fuel.len() != box_cells
        || source.temperature.len() != box_cells
        || source.velocity.len() != box_cells
        || source.weight.len() != box_cells
    {
        return false;
    }
    let [nx, ny, nz] = grid.size;
    let extent = [
        (config.bounds_max[0] - config.bounds_min[0]).max(1.0e-6),
        (config.bounds_max[1] - config.bounds_min[1]).max(1.0e-6),
        (config.bounds_max[2] - config.bounds_min[2]).max(1.0e-6),
    ];
    let mut touched = false;
    for z in 0..nz {
        let wz = config.bounds_min[2] + (z as f32 + 0.5) / nz as f32 * extent[2];
        let cz = (wz * src.size[2] as f32).floor() as i64;
        for y in 0..ny {
            let wy = config.bounds_min[1] + (y as f32 + 0.5) / ny as f32 * extent[1];
            let cy = (wy * src.size[1] as f32).floor() as i64;
            for x in 0..nx {
                let wx = config.bounds_min[0] + (x as f32 + 0.5) / nx as f32 * extent[0];
                if !(0.0..1.0).contains(&wx)
                    || !(0.0..1.0).contains(&wy)
                    || !(0.0..1.0).contains(&wz)
                {
                    continue;
                }
                let cx = (wx * src.size[0] as f32).floor() as i64;
                let lx = cx - source.min[0] as i64;
                let ly = cy - source.min[1] as i64;
                let lz = cz - source.min[2] as i64;
                if lx < 0
                    || ly < 0
                    || lz < 0
                    || lx >= source.size[0] as i64
                    || ly >= source.size[1] as i64
                    || lz >= source.size[2] as i64
                {
                    continue;
                }
                let si = lx as usize
                    + source.size[0] as usize
                        * (ly as usize + source.size[1] as usize * lz as usize);
                let w = source.weight[si].clamp(0.0, 1.0);
                if w <= 0.0 {
                    continue;
                }
                let di = x as usize + nx as usize * (y as usize + ny as usize * z as usize);
                slot.volume.density[di] += (source.density[si] - slot.volume.density[di]) * w;
                slot.solver.fuel_mut()[di] += (source.fuel[si] - slot.solver.fuel_mut()[di]) * w;
                slot.volume.temperature[di] +=
                    (source.temperature[si] - slot.volume.temperature[di]) * w;
                for axis in 0..3 {
                    slot.volume.velocity[di][axis] +=
                        (source.velocity[si][axis] - slot.volume.velocity[di][axis]) * w;
                }
                touched = true;
            }
        }
    }
    touched
}

/// Blends one domain volume into the composite grid at the domain bounds.
/// Sampling outside the bounds writes zero for `Replace` and leaves the
/// composite unchanged for the other modes.
fn blend_domain(
    composite: &mut Volume,
    composite_grid: Grid,
    domain: &Volume,
    domain_grid: Grid,
    config: &DomainConfig,
    blend: DomainBlend,
) {
    let size = composite_grid.size;
    let dsize = domain_grid.size;
    if domain.density.len() != domain_grid.cell_count()
        || composite.density.len() != composite_grid.cell_count()
    {
        return;
    }
    let extent = [
        (config.bounds_max[0] - config.bounds_min[0]).max(1.0e-6),
        (config.bounds_max[1] - config.bounds_min[1]).max(1.0e-6),
        (config.bounds_max[2] - config.bounds_min[2]).max(1.0e-6),
    ];
    for z in 0..size[2] {
        let wz = (z as f32 + 0.5) / size[2] as f32;
        let tz = (wz - config.bounds_min[2]) / extent[2];
        for y in 0..size[1] {
            let wy = (y as f32 + 0.5) / size[1] as f32;
            let ty = (wy - config.bounds_min[1]) / extent[1];
            for x in 0..size[0] {
                let wx = (x as f32 + 0.5) / size[0] as f32;
                let tx = (wx - config.bounds_min[0]) / extent[0];
                let cell =
                    x as usize + size[0] as usize * (y as usize + size[1] as usize * z as usize);
                if !(0.0..=1.0).contains(&tx)
                    || !(0.0..=1.0).contains(&ty)
                    || !(0.0..=1.0).contains(&tz)
                {
                    if blend == DomainBlend::Replace {
                        composite.density[cell] = 0.0;
                        composite.temperature[cell] = 0.0;
                        composite.velocity[cell] = [0.0; 3];
                    }
                    continue;
                }
                let sample = sample_domain(domain, dsize, [tx, ty, tz]);
                match blend {
                    DomainBlend::Replace => {
                        composite.density[cell] = sample[0];
                        composite.temperature[cell] = sample[1];
                        composite.velocity[cell] = [sample[2], sample[3], sample[4]];
                    }
                    DomainBlend::Add => {
                        composite.density[cell] += sample[0];
                        composite.temperature[cell] += sample[1];
                        composite.velocity[cell][0] += sample[2];
                        composite.velocity[cell][1] += sample[3];
                        composite.velocity[cell][2] += sample[4];
                    }
                    DomainBlend::Max => {
                        composite.density[cell] = composite.density[cell].max(sample[0]);
                        composite.temperature[cell] = composite.temperature[cell].max(sample[1]);
                        for (axis, value) in sample[2..5].iter().enumerate() {
                            composite.velocity[cell][axis] =
                                composite.velocity[cell][axis].max(*value);
                        }
                    }
                    DomainBlend::Over => {
                        let alpha = sample[0].clamp(0.0, 1.0);
                        let keep = 1.0 - alpha;
                        composite.density[cell] = sample[0] + composite.density[cell] * keep;
                        composite.temperature[cell] =
                            sample[1] * alpha + composite.temperature[cell] * keep;
                        for axis in 0..3 {
                            composite.velocity[cell][axis] =
                                sample[2 + axis] * alpha + composite.velocity[cell][axis] * keep;
                        }
                    }
                }
            }
        }
    }
}

/// Trilinear sample of one scalar field at normalised point `t` in the
/// domain grid. Out-of-range coordinates clamp to the edge.
fn sample_scalar_field(field: &[f32], size: [u32; 3], t: [f32; 3]) -> f32 {
    let cells = size[0] as usize * size[1] as usize * size[2] as usize;
    if field.len() < cells {
        return 0.0;
    }
    let n = [
        size[0].saturating_sub(1).max(1) as f32,
        size[1].saturating_sub(1).max(1) as f32,
        size[2].saturating_sub(1).max(1) as f32,
    ];
    let p = [t[0] * n[0], t[1] * n[1], t[2] * n[2]];
    let base = [
        (p[0] as usize).min(size[0].saturating_sub(1) as usize),
        (p[1] as usize).min(size[1].saturating_sub(1) as usize),
        (p[2] as usize).min(size[2].saturating_sub(1) as usize),
    ];
    let upper = [
        (base[0] + 1).min(size[0].saturating_sub(1) as usize),
        (base[1] + 1).min(size[1].saturating_sub(1) as usize),
        (base[2] + 1).min(size[2].saturating_sub(1) as usize),
    ];
    let f = [
        (p[0] - base[0] as f32).clamp(0.0, 1.0),
        (p[1] - base[1] as f32).clamp(0.0, 1.0),
        (p[2] - base[2] as f32).clamp(0.0, 1.0),
    ];
    let sx = size[0] as usize;
    let sy = size[1] as usize;
    let index = |x: usize, y: usize, z: usize| x + sx * (y + sy * z);
    let i000 = index(base[0], base[1], base[2]);
    let i100 = index(upper[0], base[1], base[2]);
    let i010 = index(base[0], upper[1], base[2]);
    let i110 = index(upper[0], upper[1], base[2]);
    let i001 = index(base[0], base[1], upper[2]);
    let i101 = index(upper[0], base[1], upper[2]);
    let i011 = index(base[0], upper[1], upper[2]);
    let i111 = index(upper[0], upper[1], upper[2]);
    let c00 = field[i000] + (field[i100] - field[i000]) * f[0];
    let c10 = field[i010] + (field[i110] - field[i010]) * f[0];
    let c01 = field[i001] + (field[i101] - field[i001]) * f[0];
    let c11 = field[i011] + (field[i111] - field[i011]) * f[0];
    let c0 = c00 + (c10 - c00) * f[1];
    let c1 = c01 + (c11 - c01) * f[1];
    c0 + (c1 - c0) * f[2]
}

/// Blends one domain's pressure into the composite pressure buffer with the
/// same bounds, blend order and Over alpha (domain density) as `blend_domain`.
fn blend_pressure(
    composite: &mut [f32],
    composite_grid: Grid,
    pressure: &[f32],
    domain: &Volume,
    domain_grid: Grid,
    config: &DomainConfig,
    blend: DomainBlend,
) {
    let size = composite_grid.size;
    let dsize = domain_grid.size;
    let cells = composite_grid.cell_count();
    if composite.len() != cells || domain.density.len() != domain_grid.cell_count() {
        return;
    }
    let extent = [
        (config.bounds_max[0] - config.bounds_min[0]).max(1.0e-6),
        (config.bounds_max[1] - config.bounds_min[1]).max(1.0e-6),
        (config.bounds_max[2] - config.bounds_min[2]).max(1.0e-6),
    ];
    for z in 0..size[2] {
        let wz = (z as f32 + 0.5) / size[2] as f32;
        let tz = (wz - config.bounds_min[2]) / extent[2];
        for y in 0..size[1] {
            let wy = (y as f32 + 0.5) / size[1] as f32;
            let ty = (wy - config.bounds_min[1]) / extent[1];
            for x in 0..size[0] {
                let wx = (x as f32 + 0.5) / size[0] as f32;
                let tx = (wx - config.bounds_min[0]) / extent[0];
                let cell =
                    x as usize + size[0] as usize * (y as usize + size[1] as usize * z as usize);
                if !(0.0..=1.0).contains(&tx)
                    || !(0.0..=1.0).contains(&ty)
                    || !(0.0..=1.0).contains(&tz)
                {
                    if blend == DomainBlend::Replace {
                        composite[cell] = 0.0;
                    }
                    continue;
                }
                let p = sample_scalar_field(pressure, dsize, [tx, ty, tz]);
                match blend {
                    DomainBlend::Replace => composite[cell] = p,
                    DomainBlend::Add => composite[cell] += p,
                    DomainBlend::Max => composite[cell] = composite[cell].max(p),
                    DomainBlend::Over => {
                        let alpha = sample_scalar_field(&domain.density, dsize, [tx, ty, tz])
                            .clamp(0.0, 1.0);
                        composite[cell] = p * alpha + composite[cell] * (1.0 - alpha);
                    }
                }
            }
        }
    }
}

/// Blends one domain's smoke age into the composite age buffer with the same
/// bounds, blend order and Over alpha (domain density) as `blend_domain`.
fn blend_age(
    composite: &mut [f32],
    composite_grid: Grid,
    age: &[f32],
    domain: &Volume,
    domain_grid: Grid,
    config: &DomainConfig,
    blend: DomainBlend,
) {
    let size = composite_grid.size;
    let dsize = domain_grid.size;
    let cells = composite_grid.cell_count();
    if composite.len() != cells || age.len() != domain_grid.cell_count() {
        return;
    }
    let extent = [
        (config.bounds_max[0] - config.bounds_min[0]).max(1.0e-6),
        (config.bounds_max[1] - config.bounds_min[1]).max(1.0e-6),
        (config.bounds_max[2] - config.bounds_min[2]).max(1.0e-6),
    ];
    for z in 0..size[2] {
        let wz = (z as f32 + 0.5) / size[2] as f32;
        let tz = (wz - config.bounds_min[2]) / extent[2];
        for y in 0..size[1] {
            let wy = (y as f32 + 0.5) / size[1] as f32;
            let ty = (wy - config.bounds_min[1]) / extent[1];
            for x in 0..size[0] {
                let wx = (x as f32 + 0.5) / size[0] as f32;
                let tx = (wx - config.bounds_min[0]) / extent[0];
                let cell =
                    x as usize + size[0] as usize * (y as usize + size[1] as usize * z as usize);
                if !(0.0..=1.0).contains(&tx)
                    || !(0.0..=1.0).contains(&ty)
                    || !(0.0..=1.0).contains(&tz)
                {
                    if blend == DomainBlend::Replace {
                        composite[cell] = 0.0;
                    }
                    continue;
                }
                let a = sample_scalar_field(age, dsize, [tx, ty, tz]);
                match blend {
                    DomainBlend::Replace => composite[cell] = a,
                    DomainBlend::Add => composite[cell] += a,
                    DomainBlend::Max => composite[cell] = composite[cell].max(a),
                    DomainBlend::Over => {
                        let alpha = sample_scalar_field(&domain.density, dsize, [tx, ty, tz])
                            .clamp(0.0, 1.0);
                        composite[cell] = a * alpha + composite[cell] * (1.0 - alpha);
                    }
                }
            }
        }
    }
}

/// Trilinear sample of density, temperature and velocity at normalised point
/// `t` in the domain grid. Out-of-range coordinates clamp to the edge.
fn sample_domain(domain: &Volume, size: [u32; 3], t: [f32; 3]) -> [f32; 5] {
    let n = [
        size[0].saturating_sub(1).max(1) as f32,
        size[1].saturating_sub(1).max(1) as f32,
        size[2].saturating_sub(1).max(1) as f32,
    ];
    let p = [t[0] * n[0], t[1] * n[1], t[2] * n[2]];
    let base = [
        (p[0] as usize).min(size[0].saturating_sub(1) as usize),
        (p[1] as usize).min(size[1].saturating_sub(1) as usize),
        (p[2] as usize).min(size[2].saturating_sub(1) as usize),
    ];
    let upper = [
        (base[0] + 1).min(size[0].saturating_sub(1) as usize),
        (base[1] + 1).min(size[1].saturating_sub(1) as usize),
        (base[2] + 1).min(size[2].saturating_sub(1) as usize),
    ];
    let f = [
        (p[0] - base[0] as f32).clamp(0.0, 1.0),
        (p[1] - base[1] as f32).clamp(0.0, 1.0),
        (p[2] - base[2] as f32).clamp(0.0, 1.0),
    ];
    let sx = size[0] as usize;
    let sy = size[1] as usize;
    let index = |x: usize, y: usize, z: usize| x + sx * (y + sy * z);
    let i000 = index(base[0], base[1], base[2]);
    let i100 = index(upper[0], base[1], base[2]);
    let i010 = index(base[0], upper[1], base[2]);
    let i110 = index(upper[0], upper[1], base[2]);
    let i001 = index(base[0], base[1], upper[2]);
    let i101 = index(upper[0], base[1], upper[2]);
    let i011 = index(base[0], upper[1], upper[2]);
    let i111 = index(upper[0], upper[1], upper[2]);
    let scalar = |field: &[f32]| {
        let c00 = field[i000] + (field[i100] - field[i000]) * f[0];
        let c10 = field[i010] + (field[i110] - field[i010]) * f[0];
        let c01 = field[i001] + (field[i101] - field[i001]) * f[0];
        let c11 = field[i011] + (field[i111] - field[i011]) * f[0];
        let c0 = c00 + (c10 - c00) * f[1];
        let c1 = c01 + (c11 - c01) * f[1];
        c0 + (c1 - c0) * f[2]
    };
    let vector = |axis: usize| {
        let get = |i: usize| domain.velocity.get(i).map_or(0.0, |v| v[axis]);
        let c00 = get(i000) + (get(i100) - get(i000)) * f[0];
        let c10 = get(i010) + (get(i110) - get(i010)) * f[0];
        let c01 = get(i001) + (get(i101) - get(i001)) * f[0];
        let c11 = get(i011) + (get(i111) - get(i011)) * f[0];
        let c0 = c00 + (c10 - c00) * f[1];
        let c1 = c01 + (c11 - c01) * f[1];
        c0 + (c1 - c0) * f[2]
    };
    [
        scalar(&domain.density),
        scalar(&domain.temperature),
        vector(0),
        vector(1),
        vector(2),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(name: &str, resolution: u32, seed: u32) -> DomainConfig {
        DomainConfig {
            name: name.to_string(),
            resolution,
            voxel_size: 2.16 / resolution as f32,
            bounds_min: [0.0; 3],
            bounds_max: [1.0; 3],
            step_scale: 1.0,
            substeps: 1,
            projection: ProjectionPreset::Draft,
            pressure_iterations: ProjectionPreset::Draft.iterations(),
            projection_relax: ProjectionPreset::Draft.relax(),
            advection: AdvectionScheme::SemiLagrangian,
            subgrid_strength: 0.0,
            subgrid_scale: 4.0,
            subgrid_octaves: 1,
            enabled: true,
            blend: DomainBlend::Replace,
            seed,
        }
    }

    fn grid(resolution: u32) -> Grid {
        Grid {
            size: [resolution; 3],
            cell_size: 2.16 / resolution as f32,
        }
    }

    #[test]
    fn the_step_order_is_cheap_to_expensive() {
        let configs = vec![
            config("heavy", 32, 1),
            config("light", 8, 2),
            config("medium", 16, 3),
        ];
        assert_eq!(DomainRuntime::step_order(&configs, 7), vec![1, 2, 0]);
    }

    #[test]
    fn disabled_domains_do_not_step() {
        let mut configs = vec![config("a", 8, 1), config("b", 8, 2)];
        configs[1].enabled = false;
        let mut runtime = DomainRuntime::new();
        let base = SimParams::default();
        let stats = runtime.step(&configs, &base, grid(8)).unwrap();
        assert_eq!(stats.stepped, 1);
        assert_eq!(stats.skipped_disabled, 1);
        assert_eq!(stats.order, vec![0]);
    }

    #[test]
    fn the_same_seed_gives_the_same_voxels() {
        let configs = vec![config("a", 12, 42), {
            let mut b = config("b", 12, 42);
            b.bounds_min = [0.0, 0.0, 0.0];
            b
        }];
        let base = SimParams::default();
        let mut first = DomainRuntime::new();
        let mut second = DomainRuntime::new();
        for _ in 0..3 {
            first.step(&configs, &base, grid(12)).unwrap();
            second.step(&configs, &base, grid(12)).unwrap();
        }
        for index in 0..2 {
            let a = first.domain_volume(index).unwrap();
            let b = second.domain_volume(index).unwrap();
            assert_eq!(a.density, b.density);
            assert_eq!(a.temperature, b.temperature);
            assert_eq!(a.velocity, b.velocity);
        }
    }

    #[test]
    fn changing_the_seed_changes_the_voxels() {
        let a = vec![config("a", 12, 1)];
        let b = vec![config("a", 12, 2)];
        let base = SimParams::default();
        let mut first = DomainRuntime::new();
        let mut second = DomainRuntime::new();
        first.step(&a, &base, grid(12)).unwrap();
        second.step(&b, &base, grid(12)).unwrap();
        assert_ne!(
            first.domain_volume(0).unwrap().density,
            second.domain_volume(0).unwrap().density
        );
    }

    #[test]
    fn the_composite_order_changes_the_image() {
        let base = SimParams::default();
        let a = config("a", 12, 3);
        let mut b = config("b", 12, 9);
        b.bounds_min = [0.25, 0.0, 0.25];
        b.bounds_max = [0.75, 1.0, 0.75];
        let mut ab = vec![a.clone(), b.clone()];
        let mut ba = vec![b.clone(), a.clone()];
        ab[1].blend = DomainBlend::Add;
        ba[1].blend = DomainBlend::Add;
        let mut first = DomainRuntime::new();
        let mut second = DomainRuntime::new();
        first.step(&ab, &base, grid(12)).unwrap();
        second.step(&ba, &base, grid(12)).unwrap();
        let left = first.composite(&ab, grid(12), base.turbulence_seed);
        let right = second.composite(&ba, grid(12), base.turbulence_seed);
        assert_ne!(left.density, right.density);
    }

    #[test]
    fn every_blend_mode_runs_and_differs() {
        let base = SimParams::default();
        let a = config("a", 8, 1);
        let mut b = config("b", 8, 2);
        b.bounds_min = [0.25, 0.25, 0.25];
        b.bounds_max = [0.75, 0.75, 0.75];
        let mut images = Vec::new();
        for blend in DomainBlend::ALL {
            b.blend = blend;
            let configs = vec![a.clone(), b.clone()];
            let mut runtime = DomainRuntime::new();
            runtime.step(&configs, &base, grid(8)).unwrap();
            let volume = runtime.composite(&configs, grid(8), base.turbulence_seed);
            images.push(volume.density);
        }
        for i in 0..images.len() {
            for j in i + 1..images.len() {
                assert_ne!(images[i], images[j], "modes {i} and {j} differ");
            }
        }
    }

    #[test]
    fn the_composite_buffer_is_reused_between_steps() {
        let base = SimParams::default();
        let configs = vec![config("a", 8, 1)];
        let mut runtime = DomainRuntime::new();
        runtime.step(&configs, &base, grid(8)).unwrap();
        let first = runtime.composite(&configs, grid(8), base.turbulence_seed);
        runtime.step(&configs, &base, grid(8)).unwrap();
        let second = runtime.composite(&configs, grid(8), base.turbulence_seed);
        assert_eq!(first.density.len(), second.density.len());
        assert_eq!(runtime.steps(), 2);
    }

    #[test]
    fn blend_names_round_trip() {
        for blend in DomainBlend::ALL {
            assert_eq!(DomainBlend::parse(blend.key()), Some(blend));
        }
    }

    #[test]
    fn pressure_composite_carries_each_domain_and_peaks() {
        let base = SimParams::default();
        let a = config("main", 12, 1);
        let mut b = config("embers", 8, 2);
        b.bounds_min = [0.25, 0.0, 0.25];
        b.bounds_max = [0.75, 1.0, 0.75];
        b.blend = DomainBlend::Add;
        let configs = vec![a, b];
        let mut runtime = DomainRuntime::new();
        for _ in 0..6 {
            runtime
                .step(&configs, &base, grid(12))
                .expect("domain step");
        }
        let peak = |values: &[f32]| values.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let first = runtime.domain_pressure(0).expect("main pressure");
        let second = runtime.domain_pressure(1).expect("embers pressure");
        assert!(peak(first) > 0.0, "main pressure peak was {}", peak(first));
        assert!(
            peak(second) > 0.0,
            "embers pressure peak was {}",
            peak(second)
        );
        let composite = runtime.composite_pressure(&configs, grid(12), base.turbulence_seed);
        assert_eq!(composite.len(), grid(12).cell_count());
        assert!(
            peak(&composite) > 0.0,
            "composite pressure peak was {}",
            peak(&composite)
        );
        let only_main = runtime
            .composite_one_pressure(&configs, 0, grid(12), base.turbulence_seed)
            .expect("picked main pressure");
        let only_embers = runtime
            .composite_one_pressure(&configs, 1, grid(12), base.turbulence_seed)
            .expect("picked embers pressure");
        assert!(peak(&only_main) > 0.0);
        assert!(peak(&only_embers) > 0.0);
        assert_ne!(only_main, only_embers);
        assert_ne!(composite, only_main, "the composite adds the second domain");
        println!(
            "pressure peaks: main {:.6} embers {:.6} composite {:.6}",
            peak(first),
            peak(second),
            peak(&composite)
        );
    }
}
