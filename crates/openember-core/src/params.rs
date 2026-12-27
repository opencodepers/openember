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
            turbulence_seed: 0x9E37_79B9,
            adaptive_substeps: true,
            burner_holes: 1,
            burner_spacing: 0.22,
            confinement: 0.0,
            projection_relax: 1.0,
            subgrid_strength: 0.0,
            subgrid_scale: 4.0,
            subgrid_octaves: 1,
        }
    }
}
