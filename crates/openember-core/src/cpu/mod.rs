//! CPU reference solver for OpenEmber.
//!
//! This solver is the truth model for the GPU solver. It is single-threaded,
//! deterministic and uses only safe Rust. All buffers are allocated when the
//! solver is built; [`Solver::step`] does not allocate.
//!
//! # Fuel and fire
//!
//! `Volume` has no fuel field. The solver keeps its own fuel vector. An emitter
//! writes fuel into [`CpuSolver::fuel_mut`] and raises the temperature of the
//! same cells above [`SimParams::ignition_temperature`]. Fuel above the
//! ignition temperature burns at 3.0 per second. Burning releases 4.0
//! temperature units and adds 0.5 density units per unit of fuel. The
//! temperature then cools towards [`SimParams::ambient_temperature`] at
//! [`SimParams::cooling`] per second.
//!
//! # Step order
//!
//! One substep runs: advect velocity, advect density, temperature and fuel,
//! add forces (buoyancy, gravity, vorticity, turbulence), project the velocity,
//! remove open-top outflow, combust, cool and damp, then apply boundaries.
//! Solid walls are the x and z faces and the bottom. The top is open.
//!
//! Velocity is in metres per second, temperature and density are unitless
//! simulation units, and every length uses [`Grid::cell_size`] in metres.

mod advect;
mod forces;
mod noise;
mod pool;
mod pressure;
mod solids;
mod subgrid;

use crate::{
    ColliderSolid, Grid, PassTimes, ProfilePass, SimError, SimParams, Solver, Volume, elapsed_ms,
    now,
};
use pool::{Pool, default_threads};
use pressure::{PressureLevel, PressureOptions, PressureOutcome};

/// Fraction of the remaining fuel that burns per second.
const FUEL_BURN_RATE: f32 = 3.0;
/// Temperature units released per unit of burned fuel.
const HEAT_RELEASE: f32 = 4.0;
/// Density units added per unit of burned fuel.
const SMOKE_YIELD: f32 = 0.5;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Dims {
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub sy: usize,
    pub sz: usize,
}

impl Dims {
    fn from_size(size: [u32; 3]) -> Self {
        let nx = size[0] as usize;
        let ny = size[1] as usize;
        let nz = size[2] as usize;
        Self {
            nx,
            ny,
            nz,
            sy: nx,
            sz: nx * ny,
        }
    }

    #[inline(always)]
    pub(crate) fn index(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.sy * y + self.sz * z
    }

    pub(crate) fn cells(&self) -> usize {
        self.nx * self.ny * self.nz
    }

    /// Half-resolution grid used by the coarse pressure solve.
    pub(crate) fn coarse(&self) -> Self {
        let nx = self.nx.div_ceil(2).max(1);
        let ny = self.ny.div_ceil(2).max(1);
        let nz = self.nz.div_ceil(2).max(1);
        Self {
            nx,
            ny,
            nz,
            sy: nx,
            sz: nx * ny,
        }
    }
}

/// Reusable work space. Every vector has one entry per grid cell.
struct Scratch {
    velocity: Vec<[f32; 3]>,
    density: Vec<f32>,
    temperature: Vec<f32>,
    fuel: Vec<f32>,
    age: Vec<f32>,
    grid_velocity: Vec<[f32; 3]>,
    curl: Vec<[f32; 3]>,
    curl_magnitude: Vec<f32>,
    divergence: Vec<f32>,
    pressure_levels: Vec<PressureLevel>,
    potential: Vec<[f32; 3]>,
}

/// Callback the solver runs inside every substep: `(volume, substep_dt)`.
type SubstepHook<'a, 'b> = &'a mut (dyn FnMut(&mut Volume, f32) + 'b);

/// The CPU Eulerian solver.
///
/// Build one solver per grid and call [`Solver::step`] for each frame. The
/// solver owns the fuel field and a seeded, divergence-free turbulence force.
pub struct CpuSolver {
    grid: Grid,
    dims: Dims,
    cells: usize,
    fuel: Vec<f32>,
    age: Vec<f32>,
    noise: Vec<[f32; 3]>,
    noise_seed: Option<(u32, f32, u32)>,
    last_substeps: u32,
    last_peak_velocity: f32,
    last_cfl: f32,
    time: f32,
    scratch: Scratch,
    /// Solids the flow cannot enter. Empty until the app sets them.
    solids: Vec<ColliderSolid>,
    /// Persistent workers for the z-slab passes.
    pool: Pool,
    /// Per-pass times of the last step, summed over its substeps.
    pass_ms: PassTimes,
    /// Pressure control: warm start and convergence limit.
    pressure: PressureOptions,
    /// Pressure V-cycles the last frame ran, summed over substeps.
    last_pressure_cycles: u32,
    /// Pressure residual at the end of the last projection, when measured.
    last_pressure_residual: f32,
    /// Single-level fast sweeps the last step ran, summed over substeps.
    last_pressure_sweeps: u32,
    /// True after an explicit call to [`Self::set_pressure_convergence`], so
    /// an explicit zero tolerance is kept instead of taking the scene default.
    pressure_tolerance_set: bool,
}

impl CpuSolver {
    /// Replaces the collider solids. Applies the next time the solver steps,
    /// and an empty list turns collision off again.
    pub fn set_colliders(&mut self, solids: Vec<ColliderSolid>) {
        self.solids = solids;
    }

    /// The solids the solver currently pushes flow out of.
    pub fn colliders(&self) -> &[ColliderSolid] {
        &self.solids
    }

    /// Builds a solver for `grid`, using `OPENEMBER_THREADS` when set and
    /// otherwise the machine's available parallelism.
    pub fn new(grid: Grid) -> Result<Self, SimError> {
        Self::with_threads(grid, default_threads())
    }

    /// Builds a solver for `grid` with an explicit worker count.
    pub fn with_threads(grid: Grid, threads: usize) -> Result<Self, SimError> {
        if grid.size.contains(&0) {
            return Err(SimError::EmptyGrid { size: grid.size });
        }
        if !grid.cell_size.is_finite() || grid.cell_size <= 0.0 {
            return Err(SimError::InvalidParameter {
                field: "grid.cell_size",
            });
        }
        let cells = grid
            .size
            .iter()
            .try_fold(1usize, |total, &n| total.checked_mul(n as usize));
        let cells = cells.ok_or(SimError::InvalidParameter { field: "grid.size" })?;
        let dims = Dims::from_size(grid.size);

        Ok(Self {
            grid,
            dims,
            cells,
            fuel: vec![0.0; cells],
            age: vec![0.0; cells],
            solids: Vec::new(),
            noise: vec![[0.0; 3]; cells],
            noise_seed: None,
            scratch: Scratch {
                velocity: vec![[0.0; 3]; cells],
                density: vec![0.0; cells],
                temperature: vec![0.0; cells],
                fuel: vec![0.0; cells],
                age: vec![0.0; cells],
                grid_velocity: vec![[0.0; 3]; cells],
                curl: vec![[0.0; 3]; cells],
                curl_magnitude: vec![0.0; cells],
                divergence: vec![0.0; cells],
                pressure_levels: PressureLevel::build(dims),
                potential: vec![[0.0; 3]; cells],
            },
            last_substeps: 1,
            last_peak_velocity: 0.0,
            last_cfl: 0.0,
            time: 0.0,
            pool: Pool::new(threads),
            pass_ms: PassTimes::default(),
            pressure: PressureOptions::default(),
            last_pressure_cycles: 0,
            last_pressure_residual: 0.0,
            last_pressure_sweeps: 0,
            pressure_tolerance_set: false,
        })
    }

    /// Turns the opt-in pressure warm start on or off.
    ///
    /// With warm start on, each projection keeps the previous pressure as
    /// its starting guess. The default is off, which reproduces the fixed
    /// zero-initialised solve and keeps every saved scene's output unchanged.
    pub fn set_pressure_warm_start(&mut self, on: bool) {
        self.pressure.warm_start = on;
    }

    /// Sets the convergence control: a residual tolerance in grid divergence
    /// units and the largest number of V-cycles per projection. A tolerance
    /// of zero runs exactly `max_cycles` cycles without measuring a residual.
    pub fn set_pressure_convergence(&mut self, tolerance: f32, max_cycles: u32) {
        self.pressure.tolerance = tolerance.max(0.0);
        self.pressure.max_cycles = max_cycles.max(1);
        self.pressure_tolerance_set = true;
    }

    /// The pressure settings this solver runs with: warm start, tolerance and
    /// maximum cycles.
    pub fn pressure_settings(&self) -> (bool, f32, u32) {
        (
            self.pressure.warm_start,
            self.pressure.tolerance,
            self.pressure.max_cycles,
        )
    }

    /// Per-pass times of the last step, indexed by [`ProfilePass::index`].
    pub fn profile_times(&self) -> [f32; ProfilePass::COUNT] {
        self.pass_ms.ms
    }

    /// Pressure V-cycles the last step ran, summed over its substeps.
    pub fn pressure_cycles(&self) -> u32 {
        self.last_pressure_cycles
    }

    /// Largest pressure residual after the last projection; zero when the
    /// convergence control did not measure one.
    pub fn pressure_residual(&self) -> f32 {
        self.last_pressure_residual
    }

    /// Single-level fast sweeps the last step ran, summed over its substeps.
    /// Zero on the recursive V-cycle path.
    pub fn pressure_sweeps(&self) -> u32 {
        self.last_pressure_sweeps
    }

    /// The grid this solver was built for.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Worker threads the solver runs its passes on.
    pub fn threads(&self) -> usize {
        self.pool.threads()
    }

    /// The internal fuel field, one entry per cell.
    pub fn fuel(&self) -> &[f32] {
        &self.fuel
    }

    /// The smoke age field in seconds, one entry per cell. Smoke starts at
    /// zero at the emitter and gains the substep time as it advects.
    pub fn age(&self) -> &[f32] {
        &self.age
    }

    /// The smoke age field for an emitter to reset where it injects smoke.
    pub fn age_mut(&mut self) -> &mut [f32] {
        &mut self.age
    }

    /// The fuel and smoke age fields together, for a caller that resets both
    /// in the same injection loop.
    pub fn fuel_age_mut(&mut self) -> (&mut [f32], &mut [f32]) {
        (&mut self.fuel, &mut self.age)
    }

    /// The pressure of the last projection, one entry per cell, in grid units.
    ///
    /// The pressure solve writes it, and the pressure pass shows it. Zero
    /// until the first step runs.
    pub fn pressure(&self) -> &[f32] {
        &self.scratch.pressure_levels[0].pressure
    }

    /// The internal fuel field, one entry per cell.
    ///
    /// An emitter writes fuel here and raises the matching temperature. Values
    /// that are not finite are replaced by zero at the start of the next step.
    pub fn fuel_mut(&mut self) -> &mut [f32] {
        &mut self.fuel
    }

    fn validate(&self, vol: &Volume, p: &SimParams) -> Result<(), SimError> {
        if vol.density.len() != self.cells {
            return Err(SimError::DimensionMismatch {
                expected: self.cells,
                found: vol.density.len(),
            });
        }
        if vol.temperature.len() != self.cells {
            return Err(SimError::DimensionMismatch {
                expected: self.cells,
                found: vol.temperature.len(),
            });
        }
        if vol.velocity.len() != self.cells {
            return Err(SimError::DimensionMismatch {
                expected: self.cells,
                found: vol.velocity.len(),
            });
        }
        if !p.dt.is_finite() || p.dt <= 0.0 {
            return Err(SimError::InvalidParameter { field: "dt" });
        }
        if p.substeps == 0 {
            return Err(SimError::InvalidParameter { field: "substeps" });
        }
        if p.pressure_iterations == 0 {
            return Err(SimError::InvalidParameter {
                field: "pressure_iterations",
            });
        }
        if p.burner_holes == 0 || p.burner_holes > 12 {
            return Err(SimError::InvalidParameter {
                field: "burner_holes",
            });
        }
        for (field, value) in [
            ("buoyancy", p.buoyancy),
            ("vorticity", p.vorticity),
            ("cooling", p.cooling),
            ("ambient_temperature", p.ambient_temperature),
            ("density_dissipation", p.density_dissipation),
            ("ignition_temperature", p.ignition_temperature),
            ("turbulence", p.turbulence),
            ("velocity_damping", p.velocity_damping),
            ("burner_spacing", p.burner_spacing),
            ("confinement", p.confinement),
        ] {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field });
            }
        }
        for value in p.gravity {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field: "gravity" });
            }
        }
        for value in p.wind {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field: "wind" });
            }
        }
        for (field, value) in [
            ("cooling", p.cooling),
            ("density_dissipation", p.density_dissipation),
            ("velocity_damping", p.velocity_damping),
            ("turbulence", p.turbulence),
        ] {
            if value < 0.0 {
                return Err(SimError::InvalidParameter { field });
            }
        }
        Ok(())
    }

    fn substep(
        &mut self,
        vol: &mut Volume,
        p: &SimParams,
        dt: f32,
        fuel_active: bool,
        mut hook: Option<SubstepHook<'_, '_>>,
    ) {
        let dims = self.dims;
        let cell = self.grid.cell_size;
        let k = dt / cell;

        let started = now();
        advect::advect(
            &dims,
            &vol.velocity,
            &vol.density,
            &vol.temperature,
            &self.fuel,
            fuel_active,
            &mut self.scratch.velocity,
            &mut self.scratch.density,
            &mut self.scratch.temperature,
            &mut self.scratch.fuel,
            k,
            p.mac_cormack,
            p.rk4,
            &self.pool,
        );
        // Age uses the fresh density to know where smoke arrived, and the old
        // velocity as the backtrace field (the GPU dispatch order).
        advect::advect_age(
            &dims,
            &vol.velocity,
            &self.scratch.density,
            &self.age,
            &mut self.scratch.age,
            k,
            dt,
            p.rk4,
            &self.pool,
        );
        std::mem::swap(&mut self.age, &mut self.scratch.age);
        std::mem::swap(&mut vol.velocity, &mut self.scratch.velocity);
        std::mem::swap(&mut vol.density, &mut self.scratch.density);
        std::mem::swap(&mut vol.temperature, &mut self.scratch.temperature);
        if fuel_active {
            std::mem::swap(&mut self.fuel, &mut self.scratch.fuel);
        }
        apply_velocity_boundaries(&mut vol.velocity, &dims);
        self.pass_ms
            .add(ProfilePass::Advection, elapsed_ms(started));

        let started = now();
        if p.subgrid_strength != 0.0 {
            subgrid::apply(
                &mut vol.velocity,
                &dims,
                p.subgrid_strength,
                p.subgrid_scale,
                p.subgrid_octaves,
                p.turbulence_seed,
                dt,
                &self.pool,
            );
            apply_velocity_boundaries(&mut vol.velocity, &dims);
        }

        // The GPU solver dispatches its Force-node pass here, after advection
        // and sub-grid turbulence and before curl, vorticity and confinement.
        if let Some(hook) = hook.as_mut() {
            hook(vol, dt);
        }

        forces::buoyancy_and_gravity(
            &mut vol.velocity,
            &vol.temperature,
            &dims,
            p,
            dt,
            &self.pool,
        );
        self.pass_ms
            .add(ProfilePass::BuoyancyForces, elapsed_ms(started));

        // Keep the original order (vorticity, then turbulence, then the
        // boundary rule) so the default CPU output stays bit-identical.
        let started = now();
        if p.vorticity != 0.0 || p.confinement != 0.0 {
            forces::curl(
                &vol.velocity,
                &mut self.scratch.curl,
                &mut self.scratch.curl_magnitude,
                &dims,
                cell,
                &self.pool,
            );
            if p.vorticity != 0.0 {
                forces::vorticity_confinement(
                    &mut vol.velocity,
                    &self.scratch.curl,
                    &self.scratch.curl_magnitude,
                    &dims,
                    cell,
                    p.vorticity,
                    dt,
                    &self.pool,
                );
            }
            if p.confinement != 0.0 {
                forces::vorticity_confinement(
                    &mut vol.velocity,
                    &self.scratch.curl,
                    &self.scratch.curl_magnitude,
                    &dims,
                    cell,
                    p.confinement,
                    dt,
                    &self.pool,
                );
            }
        }
        self.pass_ms
            .add(ProfilePass::Vorticity, elapsed_ms(started));

        let started = now();
        if p.turbulence != 0.0 {
            forces::turbulence(
                &mut vol.velocity,
                &self.noise,
                p.turbulence,
                dt,
                &dims,
                self.time * p.turbulence_time_scale.max(0.0),
                &self.pool,
            );
        }
        self.pass_ms
            .add(ProfilePass::BuoyancyForces, elapsed_ms(started));
        apply_velocity_boundaries(&mut vol.velocity, &dims);

        let started = now();
        let mut opts = self.pressure;
        opts.fast = p.fast_projection;
        // Only an unset override takes the scene's tolerance. An explicit
        // set_pressure_convergence(0.0, n) keeps zero and runs all n cycles.
        if !self.pressure_tolerance_set
            && (p.fast_projection || p.pressure_tolerance > 0.0 && opts.max_cycles > 1)
        {
            opts.tolerance = p.pressure_tolerance.max(0.0);
        }
        if p.fast_projection {
            // The fast path always warm-starts from the previous pressure.
            opts.warm_start = true;
        }
        let outcome: PressureOutcome = pressure::project_with_relax(
            &mut vol.velocity,
            &mut self.scratch.grid_velocity,
            &mut self.scratch.divergence,
            &mut self.scratch.pressure_levels,
            &dims,
            p.pressure_iterations,
            p.projection_relax,
            k,
            &self.pool,
            opts,
        );
        apply_velocity_boundaries(&mut vol.velocity, &dims);
        self.last_pressure_cycles += outcome.cycles;
        self.last_pressure_sweeps += outcome.fast_sweeps;
        if opts.tolerance > 0.0 {
            self.last_pressure_residual = outcome.residual;
        }
        self.pass_ms
            .add(ProfilePass::PressureProjection, elapsed_ms(started));

        let started = now();
        open_top_outflow(
            &mut vol.density,
            &mut vol.temperature,
            &mut self.fuel,
            &vol.velocity,
            &dims,
            k,
        );
        self.pass_ms.add(ProfilePass::Density, elapsed_ms(started));

        let started = now();
        if fuel_active {
            combust(
                &mut vol.density,
                &mut vol.temperature,
                &mut self.fuel,
                &mut vol.velocity,
                &dims,
                cell,
                p,
                dt,
            );
        }
        relax(vol, p, dt, &self.pool);
        if !self.solids.is_empty() {
            solids::apply(
                &mut vol.density,
                &mut vol.temperature,
                &mut self.fuel,
                &mut vol.velocity,
                &self.solids,
                &dims,
            );
        }
        apply_velocity_boundaries(&mut vol.velocity, &dims);
        self.pass_ms
            .add(ProfilePass::TemperatureCombustion, elapsed_ms(started));
    }
}

/// Picks a substep count from the CFL limit and returns it with the peak
/// speed the frame started with. `p.max_substeps` is the ceiling when adaptive
/// substepping is on; `p.substeps` is the fixed count when it is off.
fn cfl_substeps(vol: &Volume, p: &SimParams, cell_size: f32) -> (u32, f32) {
    // Compare squared speeds: one square root per frame instead of one per
    // cell. Peak speed is the largest magnitude of any cell's velocity.
    let max_speed_sq = vol
        .velocity
        .iter()
        .map(|velocity| {
            velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2]
        })
        .fold(0.0f32, f32::max);
    let peak = if max_speed_sq.is_nan() || max_speed_sq <= 1.0e-12 {
        0.0
    } else {
        max_speed_sq.sqrt()
    };
    (p.substeps_for_speed(peak, cell_size).0, peak)
}

impl CpuSolver {
    /// Runs one frame like [`Solver::step`] and calls `hook` inside every
    /// substep after advection (and sub-grid turbulence) and before the
    /// solver's own buoyancy, curl and turbulence forces. `dt` is the substep
    /// length in seconds. Returns the number of substeps that ran.
    ///
    /// The web build uses this to apply graph Force nodes every substep, the
    /// same place the GPU solver dispatches its force pass.
    pub fn step_with_substep_hook<F: FnMut(&mut Volume, f32)>(
        &mut self,
        vol: &mut Volume,
        p: &SimParams,
        mut hook: F,
    ) -> Result<u32, SimError> {
        self.step_inner(vol, p, Some(&mut hook))?;
        Ok(self.last_substeps)
    }

    fn step_inner(
        &mut self,
        vol: &mut Volume,
        p: &SimParams,
        mut hook: Option<SubstepHook<'_, '_>>,
    ) -> Result<(), SimError> {
        self.validate(vol, p)?;
        self.pass_ms.reset();
        self.last_pressure_cycles = 0;
        self.last_pressure_residual = 0.0;
        self.last_pressure_sweeps = 0;
        sanitize(vol, &mut self.fuel, &mut self.age, &self.pool);
        let fuel_active = self.fuel.iter().any(|&value| value != 0.0);

        // Dead or steady-zero work: with every field zero and no force that
        // can create motion from nothing, the whole substep is the identity.
        // The clock and substep count still advance, so the next step sees
        // the same time as a full solve would have, bit for bit.
        let zero_volume = !fuel_active
            && p.turbulence == 0.0
            && p.wind == [0.0; 3]
            && p.ambient_temperature == 0.0
            && p.subgrid_strength == 0.0
            && self.solids.is_empty()
            && hook.is_none()
            && vol.density.iter().all(|&value| value == 0.0)
            && vol.temperature.iter().all(|&value| value == 0.0)
            && vol.velocity.iter().all(|value| *value == [0.0; 3])
            && self.age.iter().all(|&value| value == 0.0);
        if zero_volume {
            let (steps, peak) = cfl_substeps(vol, p, self.grid.cell_size);
            self.last_substeps = steps;
            self.last_peak_velocity = peak;
            self.last_cfl = p.reached_cfl(peak, steps, self.grid.cell_size);
            self.time += p.dt;
            return Ok(());
        }

        let noise_key = (
            p.turbulence_seed,
            p.turbulence_frequency,
            p.turbulence_octaves,
        );
        if p.turbulence != 0.0 && self.noise_seed != Some(noise_key) {
            noise::build_tuned(
                &self.dims,
                p.turbulence_seed,
                p.turbulence_frequency,
                p.turbulence_octaves,
                &mut self.scratch.potential,
                &mut self.noise,
            );
            self.noise_seed = Some(noise_key);
        }

        let (steps, peak) = cfl_substeps(vol, p, self.grid.cell_size);
        self.last_substeps = steps;
        self.last_peak_velocity = peak;
        self.last_cfl = p.reached_cfl(peak, steps, self.grid.cell_size);
        self.time += p.dt;
        let dt = p.dt / self.last_substeps as f32;
        for _ in 0..self.last_substeps {
            self.substep(vol, p, dt, fuel_active, hook.as_deref_mut());
        }
        sanitize(vol, &mut self.fuel, &mut self.age, &self.pool);
        Ok(())
    }
}

impl Solver for CpuSolver {
    fn last_substeps(&self) -> u32 {
        self.last_substeps
    }

    fn last_peak_velocity(&self) -> f32 {
        self.last_peak_velocity
    }

    fn last_cfl(&self) -> f32 {
        self.last_cfl
    }

    fn step(&mut self, vol: &mut Volume, p: &SimParams) -> Result<(), SimError> {
        self.step_inner(vol, p, None)
    }

    fn threads(&self) -> u32 {
        self.pool.threads() as u32
    }
}

fn apply_velocity_boundaries(velocity: &mut [[f32; 3]], d: &Dims) {
    for z in 0..d.nz {
        for y in 0..d.ny {
            velocity[d.index(0, y, z)][0] = 0.0;
            velocity[d.index(d.nx - 1, y, z)][0] = 0.0;
        }
    }
    for z in 0..d.nz {
        for x in 0..d.nx {
            velocity[d.index(x, 0, z)][1] = 0.0;
            let top = d.index(x, d.ny - 1, z);
            if velocity[top][1] < 0.0 {
                velocity[top][1] = 0.0;
            }
        }
    }
    for y in 0..d.ny {
        for x in 0..d.nx {
            velocity[d.index(x, y, 0)][2] = 0.0;
            velocity[d.index(x, y, d.nz - 1)][2] = 0.0;
        }
    }
}

fn open_top_outflow(
    density: &mut [f32],
    temperature: &mut [f32],
    fuel: &mut [f32],
    velocity: &[[f32; 3]],
    d: &Dims,
    k: f32,
) {
    let y = d.ny - 1;
    for z in 0..d.nz {
        for x in 0..d.nx {
            let i = d.index(x, y, z);
            let outflow = (velocity[i][1] * k).clamp(0.0, 1.0);
            if outflow > 0.0 {
                let keep = 1.0 - outflow;
                density[i] *= keep;
                temperature[i] *= keep;
                fuel[i] *= keep;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn combust(
    density: &mut [f32],
    temperature: &mut [f32],
    fuel: &mut [f32],
    velocity: &mut [[f32; 3]],
    d: &Dims,
    cell_size: f32,
    p: &SimParams,
    dt: f32,
) {
    if p.flame_curl > 0.0 || p.flame_tear > 0.0 {
        combust_sheet(density, temperature, fuel, velocity, d, cell_size, p, dt);
        return;
    }
    let burn = (FUEL_BURN_RATE * dt).min(1.0);
    // 0.58.0 reaction sheet: a Gaussian burn band around ignition + 0.75
    // temperature units. The width is the tunable sheet thickness. Zero
    // strength leaves the rate at the old front term.
    let sheet_on = p.reaction_sheet > 0.0;
    let sheet_centre = p.ignition_temperature + 0.75;
    let sheet_width = p.sheet_thickness.max(0.02);
    for ((d, t), f) in density
        .iter_mut()
        .zip(temperature.iter_mut())
        .zip(fuel.iter_mut())
    {
        if *f > 0.0 && *t >= p.ignition_temperature {
            // 0.55.0 flame front: the burn rate rises with the square of the
            // temperature over ignition (span 0.5, floor 0.25, cap 4 times
            // the base rate) so the reaction settles into a thin front.
            let over = ((*t - p.ignition_temperature) / 0.5).clamp(0.0, 4.0);
            let mut rate = (over * over).clamp(0.25, 4.0);
            if sheet_on {
                let x = (*t - sheet_centre) / sheet_width;
                rate += p.reaction_sheet * (-x * x).exp();
            }
            let burned = (*f * burn * rate).min(*f);
            *f -= burned;
            *t += burned * HEAT_RELEASE;
            *d += burned * SMOKE_YIELD;
        }
    }
}

/// Thin-sheet flame solver for the 0.60.0 look controls.
///
/// The reaction sheet stays a Gaussian band of `sheet_thickness`. Local flow
/// curl (vorticity, 1/s) adds a bounded burn boost and a baroclinic swirl
/// along the temperature gradient that feeds the existing vorticity
/// confinement. Local shear strain above `flame_tear` adds a bounded sideways
/// tear push across shear layers and a bounded 0.925..1.075 modulation of the
/// sheet burn, so the fire tears into wisps without quenching. With both
/// controls zero the old `combust` loop runs and the default numbers stay
/// unchanged.
#[allow(clippy::too_many_arguments)]
fn combust_sheet(
    density: &mut [f32],
    temperature: &mut [f32],
    fuel: &mut [f32],
    velocity: &mut [[f32; 3]],
    d: &Dims,
    cell_size: f32,
    p: &SimParams,
    dt: f32,
) {
    let burn = (FUEL_BURN_RATE * dt).min(1.0);
    let curl_strength = if p.flame_curl.is_finite() {
        p.flame_curl.clamp(0.0, 8.0)
    } else {
        0.0
    };
    let tear = if p.flame_tear.is_finite() {
        p.flame_tear.clamp(0.0, 50.0)
    } else {
        0.0
    };
    let sheet_on = p.reaction_sheet > 0.0;
    let sheet_centre = p.ignition_temperature + 0.75;
    let sheet_width = p.sheet_thickness.max(0.02);
    let inv = 1.0 / cell_size.max(1.0e-4);
    // Gradients and shear read the fields as they were when combustion
    // started, so a cell burned earlier in this pass does not invent a
    // gradient or a swirl for its neighbours.
    let temperature_src = temperature.to_vec();
    let velocity_src = velocity.to_vec();
    for z in 0..d.nz {
        for y in 0..d.ny {
            for x in 0..d.nx {
                let i = d.index(x, y, z);
                let t = temperature[i];
                let f = fuel[i];
                if f <= 0.0 || t < p.ignition_temperature {
                    continue;
                }
                // Central differences, clamped at the grid faces.
                let xm = if x > 0 { i - 1 } else { i };
                let xp = if x + 1 < d.nx { i + 1 } else { i };
                let ym = if y > 0 { i - d.sy } else { i };
                let yp = if y + 1 < d.ny { i + d.sy } else { i };
                let zm = if z > 0 { i - d.sz } else { i };
                let zp = if z + 1 < d.nz { i + d.sz } else { i };
                let gt = [
                    (temperature_src[xp] - temperature_src[xm]) * 0.5 * inv,
                    (temperature_src[yp] - temperature_src[ym]) * 0.5 * inv,
                    (temperature_src[zp] - temperature_src[zm]) * 0.5 * inv,
                ];
                let v = |a: usize, b: usize, c: usize| velocity_src[d.index(a, b, c)];
                let vxm = v(x.saturating_sub(1), y, z);
                let vxp = v((x + 1).min(d.nx - 1), y, z);
                let vym = v(x, y.saturating_sub(1), z);
                let vyp = v(x, (y + 1).min(d.ny - 1), z);
                let vzm = v(x, y, z.saturating_sub(1));
                let vzp = v(x, y, (z + 1).min(d.nz - 1));
                let dvx = [
                    (vxp[0] - vxm[0]) * 0.5 * inv,
                    (vyp[0] - vym[0]) * 0.5 * inv,
                    (vzp[0] - vzm[0]) * 0.5 * inv,
                ];
                let dvy = [
                    (vxp[1] - vxm[1]) * 0.5 * inv,
                    (vyp[1] - vym[1]) * 0.5 * inv,
                    (vzp[1] - vzm[1]) * 0.5 * inv,
                ];
                let dvz = [
                    (vxp[2] - vxm[2]) * 0.5 * inv,
                    (vyp[2] - vym[2]) * 0.5 * inv,
                    (vzp[2] - vzm[2]) * 0.5 * inv,
                ];
                let curl = [dvz[1] - dvy[2], dvx[2] - dvz[0], dvy[0] - dvx[1]];
                let curl_mag = (curl[0] * curl[0] + curl[1] * curl[1] + curl[2] * curl[2]).sqrt();
                // Shear strain magnitude from the symmetric gradient.
                let shear = (dvx[1] + dvy[0]).abs()
                    + (dvx[2] + dvz[0]).abs()
                    + (dvy[2] + dvz[1]).abs()
                    + (dvx[0].abs() + dvy[1].abs() + dvz[2].abs());
                let xb = (t - sheet_centre) / sheet_width;
                // The reaction band stays intact at every tear strength: tear
                // shapes and stirs the flame, it never removes the burn.
                let band = (-xb * xb).exp();
                // Tear acts above its shear threshold as a bounded modulation
                // of the sheet part of the burn (0.925..1.075): high-shear
                // cells burn a little harder and low-shear cells a little
                // softer, so the total heat release stays close to tear off.
                let mut tear_mod = 1.0f32;
                let mut tear_dx = 0.0f32;
                let mut tear_dz = 0.0f32;
                if tear > 0.0 {
                    let excess = (shear - tear).max(0.0);
                    let sat = if excess > 0.0 {
                        excess / (tear + excess)
                    } else {
                        0.0
                    };
                    tear_mod = 1.0 + 0.15 * (sat - 0.5);
                    if sat > 0.0 {
                        // Shear tears tongues sideways: push along the rotated
                        // shear direction, so neighbouring shear layers pull
                        // apart into wisps. Bounded per substep like curl.
                        let sx = dvx[1] + dvy[0];
                        let sz = dvx[2] + dvz[0];
                        let sn = (sx * sx + sz * sz).sqrt();
                        if sn > 1.0e-6 {
                            let push = (tear * sat * band * dt * 0.5).min(0.25);
                            tear_dx = (sz / sn) * push;
                            tear_dz = -(sx / sn) * push;
                        }
                    }
                }
                let over = ((t - p.ignition_temperature) / 0.5).clamp(0.0, 4.0);
                let base_rate = (over * over).clamp(0.25, 4.0);
                let mut sheet_rate = 0.0f32;
                if sheet_on {
                    sheet_rate += p.reaction_sheet * band;
                }
                if curl_strength > 0.0 {
                    // Curling gas burns a little hotter, bounded so curl never
                    // blows out the sheet for a curl sweep.
                    sheet_rate += curl_strength * 0.25 * (curl_mag / (curl_mag + 4.0)) * band;
                }
                let rate = base_rate + sheet_rate * tear_mod;
                let burned = (f * burn * rate).min(f);
                fuel[i] = f - burned;
                temperature[i] = t + burned * HEAT_RELEASE;
                density[i] += burned * SMOKE_YIELD;
                let mut dx = 0.0f32;
                let mut dz = 0.0f32;
                if curl_strength > 0.0 {
                    // Baroclinic swirl: a sideways push along the temperature
                    // gradient cross the vertical. Buoyancy heats the gas and
                    // the existing vorticity confinement then curls it.
                    let swirl = curl_strength * band * dt * 0.35;
                    dx = (-gt[2] * swirl).clamp(-0.25, 0.25);
                    dz = (gt[0] * swirl).clamp(-0.25, 0.25);
                }
                let lateral = if tear > 0.0 { 0.35 } else { 0.25 };
                velocity[i][0] =
                    (velocity[i][0] + (dx + tear_dx).clamp(-lateral, lateral)).clamp(-30.0, 30.0);
                velocity[i][2] =
                    (velocity[i][2] + (dz + tear_dz).clamp(-lateral, lateral)).clamp(-30.0, 30.0);
            }
        }
    }
}

fn relax(vol: &mut Volume, p: &SimParams, dt: f32, pool: &Pool) {
    let cooling = (1.0 - p.cooling * dt).clamp(0.0, 1.0);
    let dissipation = (1.0 - p.density_dissipation * dt).clamp(0.0, 1.0);
    let damping = (1.0 - p.velocity_damping * dt).clamp(0.0, 1.0);

    // Each cell is independent, so a slab split gives the same bits as one
    // loop. Small grids and one worker keep the plain loop, because a
    // dispatch would cost more than the multiply it splits.
    let threads = pool.threads();
    let split = threads > 1 && vol.density.len() >= 4096;
    let stride = if split {
        let rows = (vol.density.len().div_ceil(threads * 4)).max(1);
        rows.min(vol.density.len())
    } else {
        0
    };
    if cooling < 1.0 {
        if split {
            pool.for_each_chunk(&mut vol.temperature, stride, |_, slab| {
                for t in slab {
                    *t = p.ambient_temperature + (*t - p.ambient_temperature) * cooling;
                }
            });
        } else {
            for t in &mut vol.temperature {
                *t = p.ambient_temperature + (*t - p.ambient_temperature) * cooling;
            }
        }
    }
    if dissipation < 1.0 {
        if split {
            pool.for_each_chunk(&mut vol.density, stride, |_, slab| {
                for d in slab {
                    *d *= dissipation;
                }
            });
        } else {
            for d in &mut vol.density {
                *d *= dissipation;
            }
        }
    }
    if damping < 1.0 {
        if split {
            pool.for_each_chunk(&mut vol.velocity, stride, |_, slab| {
                for v in slab {
                    v[0] *= damping;
                    v[1] *= damping;
                    v[2] *= damping;
                }
            });
        } else {
            for v in &mut vol.velocity {
                v[0] *= damping;
                v[1] *= damping;
                v[2] *= damping;
            }
        }
    }
}

fn sanitize(vol: &mut Volume, fuel: &mut [f32], age: &mut [f32], pool: &Pool) {
    let threads = pool.threads();
    let cells = vol.density.len();
    if threads > 1 && cells >= 4096 {
        // Each cell is cleaned on its own, so z slabs give the same field as
        // one loop; the dispatch is skipped on small grids and one worker.
        let stride = (cells.div_ceil(threads * 4)).max(1).min(cells);
        pool.for_each_chunk4(
            &mut vol.density,
            &mut vol.temperature,
            &mut vol.velocity,
            fuel,
            stride,
            |_, density, temperature, velocity, fuel| {
                for index in 0..density.len() {
                    if !density[index].is_finite() {
                        density[index] = 0.0;
                    }
                    if !temperature[index].is_finite() {
                        temperature[index] = 0.0;
                    }
                    for component in velocity[index].iter_mut() {
                        if !component.is_finite() {
                            *component = 0.0;
                        }
                    }
                    if !fuel[index].is_finite() {
                        fuel[index] = 0.0;
                    }
                }
            },
        );
        for value in age.iter_mut() {
            if !value.is_finite() {
                *value = 0.0;
            }
        }
        return;
    }
    let rows = vol
        .density
        .iter_mut()
        .zip(vol.temperature.iter_mut())
        .zip(vol.velocity.iter_mut());
    for (((density, temperature), velocity), fuel) in rows.zip(fuel.iter_mut()) {
        if !density.is_finite() {
            *density = 0.0;
        }
        if !temperature.is_finite() {
            *temperature = 0.0;
        }
        for component in velocity.iter_mut() {
            if !component.is_finite() {
                *component = 0.0;
            }
        }
        if !fuel.is_finite() {
            *fuel = 0.0;
        }
    }
    for value in age.iter_mut() {
        if !value.is_finite() {
            *value = 0.0;
        }
    }
}

#[cfg(test)]
mod sheet_combust_tests {
    use super::*;

    fn dims(n: usize) -> Dims {
        Dims::from_size([n as u32, n as u32, n as u32])
    }

    type Fields = (Dims, Vec<f32>, Vec<f32>, Vec<f32>, Vec<[f32; 3]>);

    fn seeded(n: usize) -> Fields {
        let d = dims(n);
        let count = n * n * n;
        let temp = vec![2.0f32; count];
        let fuel = vec![1.0f32; count];
        let density = vec![0.05f32; count];
        let velocity = vec![[0.0f32; 3]; count];
        (d, density, temp, fuel, velocity)
    }

    #[test]
    fn zero_controls_match_old_path_bit_for_bit() {
        let (d, mut d_new, mut t_new, mut f_new, mut v_new) = seeded(5);
        let mut d_old = d_new.clone();
        let mut t_old = t_new.clone();
        let mut f_old = f_new.clone();
        let p = SimParams::default();
        combust_sheet(
            &mut d_new, &mut t_new, &mut f_new, &mut v_new, &d, 0.05, &p, 0.01,
        );
        // Reference: the original loop body, with the same params.
        let burn = (FUEL_BURN_RATE * 0.01f32).min(1.0);
        for ((dd, tt), ff) in d_old.iter_mut().zip(t_old.iter_mut()).zip(f_old.iter_mut()) {
            if *ff > 0.0 && *tt >= p.ignition_temperature {
                let over = ((*tt - p.ignition_temperature) / 0.5).clamp(0.0, 4.0);
                let rate = (over * over).clamp(0.25, 4.0);
                let burned = (*ff * burn * rate).min(*ff);
                *ff -= burned;
                *tt += burned * HEAT_RELEASE;
                *dd += burned * SMOKE_YIELD;
            }
        }
        assert_eq!(d_new, d_old);
        assert_eq!(t_new, t_old);
        assert_eq!(f_new, f_old);
        assert!(v_new.iter().all(|v| *v == [0.0; 3]));
    }

    #[test]
    fn curl_burns_harder_and_adds_swirl_from_shear() {
        let (d, mut d0, mut t0, mut f0, mut v0) = seeded(5);
        let p = SimParams::default();
        // A linear shear flow u_y = x * 20 gives nonzero curl and shear.
        let inv = 1.0 / 0.05f32;
        for z in 0..d.nz {
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    v0[i] = [0.0, 0.0, (x as f32) * 20.0 * inv * 0.05];
                }
            }
        }
        // A real temperature gradient along z gives the swirl something to
        // push against; the old test only passed because burned cells mutated
        // the neighbours mid-pass.
        t0[d.index(2, 2, 3)] = 2.5;
        t0[d.index(2, 2, 1)] = 1.5;
        let mut d1 = d0.clone();
        let mut t1 = t0.clone();
        let mut f1 = f0.clone();
        let mut v1 = v0.clone();
        combust_sheet(&mut d0, &mut t0, &mut f0, &mut v0, &d, 0.05, &p, 0.01);
        let mut pc = p;
        pc.flame_curl = 4.0;
        combust_sheet(&mut d1, &mut t1, &mut f1, &mut v1, &d, 0.05, &pc, 0.01);
        assert!(t1[d.index(2, 2, 2)] > t0[d.index(2, 2, 2)]);
        assert!(f1[d.index(2, 2, 2)] < f0[d.index(2, 2, 2)]);
        assert!(v1[d.index(2, 2, 2)][0].abs() > 1.0e-4);
        assert!(v1[d.index(2, 2, 2)][0].abs() <= 0.25 + 1.0e-4);
    }

    #[test]
    fn tear_shapes_above_threshold_without_quenching() {
        let (d, mut d0, mut t0, mut f0, mut v0) = seeded(5);
        let p = SimParams {
            reaction_sheet: 8.0,
            sheet_thickness: 0.12,
            ..SimParams::default()
        };
        let inv = 1.0 / 0.05f32;
        for z in 0..d.nz {
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    v0[i] = [0.0, (x as f32) * 400.0 * inv * 0.05, 0.0];
                }
            }
        }
        let mut d1 = d0.clone();
        let mut t1 = t0.clone();
        let mut f1 = f0.clone();
        let mut v1 = v0.clone();
        let mut pt = p;
        pt.flame_tear = 5.0;
        combust_sheet(&mut d0, &mut t0, &mut f0, &mut v0, &d, 0.05, &p, 0.01);
        combust_sheet(&mut d1, &mut t1, &mut f1, &mut v1, &d, 0.05, &pt, 0.01);
        let i = d.index(2, 2, 2);
        // The cell still burns (fuel drops, heat rises); tear adds a bounded
        // sideways push and never quenches the reaction.
        assert!(
            f1[i] < f0[i],
            "tear must not stop the burn: fuel {} vs {}",
            f1[i],
            f0[i]
        );
        assert!(
            t1[i] > t0[i],
            "tear must keep burning: temperature {} vs {}",
            t1[i],
            t0[i]
        );
        assert!(
            v1[i][2].abs() > 1.0e-4 && v1[i][2].abs() <= 0.35 + 1.0e-4,
            "tear should add a bounded lateral push, got {:?}",
            v1[i]
        );
    }
}
