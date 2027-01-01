// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

/// The knobs that drive one simulation step.
///
/// The field order is frozen. New fields are appended at the end, and the
/// defaults stay finite and usable for a small fire.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimParams {
    /// Simulation time step in seconds.
    pub dt: f32,
    /// Number of solver substeps per step.
    pub substeps: u32,
    /// Upward force per unit of temperature above ambient.
    pub buoyancy: f32,
    /// Vorticity confinement strength.
    pub vorticity: f32,
    /// Cooling rate towards the ambient temperature.
    pub cooling: f32,
    /// Ambient temperature in simulation units.
    pub ambient_temperature: f32,
    /// Fraction of density removed per second.
    pub density_dissipation: f32,
    /// Gravity in metres per second squared.
    pub gravity: [f32; 3],
    /// Constant wind velocity in metres per second.
    pub wind: [f32; 3],
    /// Temperature at which fuel ignites.
    pub ignition_temperature: f32,
    /// Strength of the turbulence noise force.
    pub turbulence: f32,
    /// Velocity damping per second.
    pub velocity_damping: f32,
    /// Number of pressure solve iterations.
    pub pressure_iterations: u32,
    /// Enables the second-order MacCormack advection correction.
    pub mac_cormack: bool,
    /// Enables the four-stage Runge-Kutta advection scheme. Velocity and every
    /// scalar use the same RK4 displacement; k is clamped to 0.5 for stability.
    pub rk4: bool,
    /// Seed for the turbulence force field.
    pub turbulence_seed: u32,
    /// Pick the substep count from the CFL limit. `substeps` is the ceiling.
    pub adaptive_substeps: bool,
    /// Number of burner holes, from 1 to 12.
    pub burner_holes: u32,
    /// Centre-to-centre hole spacing in metres.
    pub burner_spacing: f32,
    /// Extra small-eddy confinement strength on top of `vorticity`.
    pub confinement: f32,
    /// How far each Jacobi sweep moves the pressure, from 0 to 1. One is the
    /// plain sweep every release before the projection presets used.
    pub projection_relax: f32,
    /// Sub-grid turbulence strength, in metres per second squared. Zero adds
    /// no velocity, so a project without it steps to the same numbers.
    pub subgrid_strength: f32,
    /// Wavelength of the sub-grid turbulence, in cells.
    pub subgrid_scale: f32,
    /// Number of sub-grid turbulence octaves, from 1 to 4. Each further
    /// octave halves the wavelength and its amplitude. One is the field every
    /// release before the octave control used.
    pub subgrid_octaves: u32,
    /// Courant number the adaptive substep count holds: peak speed times the
    /// substep length divided by the cell size. 0.5 is the rule every release
    /// before this control used.
    pub cfl: f32,
    /// Most substeps one frame may take when adaptive substepping is on.
    /// The fixed `substeps` value is used when adaptive substepping is off.
    pub max_substeps: u32,
    /// Spatial frequency of the built-in turbulence force, in cycles per
    /// cell. 0.25 is one lattice feature every four cells.
    pub turbulence_frequency: f32,
    /// Octaves of the built-in turbulence force, from 1 to 4.
    pub turbulence_octaves: u32,
    /// Time scale of the built-in turbulence force's slow twist and shear.
    /// One is the speed every release before this control used.
    pub turbulence_time_scale: f32,
    /// Strength of the thin reaction sheet: a fast burn band where the gas
    /// crosses the sheet temperature. Zero is off and keeps the old combust
    /// path bit for bit.
    pub reaction_sheet: f32,
    /// Temperature width of the reaction sheet, in simulation temperature
    /// units. Smaller values make a thinner, sharper flame sheet.
    pub sheet_thickness: f32,
    /// Fast pressure projection: single-level warm-started Jacobi with an
    /// early exit at `pressure_tolerance` on the CPU and GPU fast paths, no
    /// coarse levels. Off keeps the multigrid pressure solve. On the CPU, off
    /// runs the recursive V-cycle at the configured sweep count. On the GPU,
    /// the fast path and grids below 256³ use the configured sweep count; at
    /// 256³ and above the coarse-first path runs two fine correction sweeps and
    /// the configured count on the coarse levels.
    pub fast_projection: bool,
    /// Largest pressure residual that stops the fast projection (CPU and GPU)
    /// and the CPU multi-cycle solve, in grid divergence units. Zero never
    /// stops early. On the GPU fast path the residual is read back after each
    /// sweep and the GPU stops when it is at or below this tolerance.
    pub pressure_tolerance: f32,
    /// Curl strength of the thin-sheet flame solver, in inverse seconds. The
    /// solver reads local flow vorticity, adds a bounded burn boost, and adds
    /// a baroclinic swirl along the temperature gradient. Zero leaves the old
    /// combustion path bit for bit.
    pub flame_curl: f32,
    /// Tear threshold of the thin-sheet flame solver, in inverse seconds.
    /// Above this local shear strain the solver adds a bounded sideways tear
    /// push and a bounded 0.925..1.075 modulation of the sheet burn, so the
    /// flame tears into wisps without quenching. Zero turns tearing off.
    pub flame_tear: f32,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            dt: 1.0 / 60.0,
            substeps: 8,
            buoyancy: 1.0,
            vorticity: 0.2,
            cooling: 1.0,
            ambient_temperature: 0.0,
            density_dissipation: 0.0,
            gravity: [0.0, -9.81, 0.0],
            wind: [0.0, 0.0, 0.0],
            ignition_temperature: 1.0,
            turbulence: 0.0,
            velocity_damping: 0.0,
            pressure_iterations: 20,
            mac_cormack: false,
            rk4: false,
            turbulence_seed: 0x9E37_79B9,
            adaptive_substeps: true,
            burner_holes: 1,
            burner_spacing: 0.22,
            confinement: 0.0,
            projection_relax: 1.0,
            subgrid_strength: 0.0,
            subgrid_scale: 4.0,
            subgrid_octaves: 1,
            cfl: 0.5,
            max_substeps: 8,
            turbulence_frequency: 0.25,
            turbulence_octaves: 2,
            turbulence_time_scale: 1.0,
            reaction_sheet: 0.0,
            sheet_thickness: 0.25,
            fast_projection: false,
            pressure_tolerance: 0.05,
            flame_curl: 0.0,
            flame_tear: 0.0,
        }
    }
}

impl SimParams {
    /// Largest substep count allowed for this frame: the fixed count when
    /// adaptive substepping is off, otherwise the maximum substeps control.
    pub fn substep_cap(&self) -> u32 {
        if self.adaptive_substeps {
            self.max_substeps.max(1)
        } else {
            self.substeps.max(1)
        }
    }

    /// Substep count and peak speed for one frame from the CFL rule.
    ///
    /// With adaptive substepping off the fixed `substeps` count is returned.
    /// Otherwise the count is `ceil(peak * dt / (cfl * cell))`, clamped to
    /// one and to `max_substeps`. A CFL number at or below zero falls back to
    /// 0.5 so a bad value can never divide by zero.
    pub fn substeps_for_speed(&self, peak_speed: f32, cell_size: f32) -> (u32, f32) {
        let peak = if peak_speed.is_finite() && peak_speed > 0.0 {
            peak_speed
        } else {
            0.0
        };
        if !self.adaptive_substeps {
            return (self.substeps.max(1), peak);
        }
        let cfl = if self.cfl.is_finite() && self.cfl > 0.0 {
            self.cfl
        } else {
            0.5
        };
        if peak <= 1.0e-12
            || !(self.dt.is_finite() && self.dt > 0.0)
            || !(cell_size.is_finite() && cell_size > 0.0)
        {
            return (1, peak);
        }
        let ratio = peak * self.dt / (cfl * cell_size);
        let count = (ratio.ceil() as u32).clamp(1, self.max_substeps.max(1));
        (count, peak)
    }

    /// CFL number actually reached by a substep count, for reporting.
    pub fn reached_cfl(&self, peak_speed: f32, substeps: u32, cell_size: f32) -> f32 {
        let peak = if peak_speed.is_finite() && peak_speed > 0.0 {
            peak_speed
        } else {
            0.0
        };
        let steps = substeps.max(1) as f32;
        if !(cell_size.is_finite() && cell_size > 0.0) || !(self.dt.is_finite() && self.dt > 0.0) {
            return 0.0;
        }
        peak * (self.dt / steps) / cell_size
    }
}
