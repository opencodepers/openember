//! Shared helpers for the force tests. Cargo does not treat this as a target.
#![allow(dead_code)]

use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{ForceSpec, GpuSolver, headless};

pub const CELL: f32 = 0.05;
pub const SIZE: u32 = 32;

pub fn grid() -> Grid {
    Grid {
        size: [SIZE, SIZE, SIZE],
        cell_size: CELL,
    }
}

/// Only the force acts: no buoyancy, no damping, no burn, one substep.
pub fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 0.0,
        ambient_temperature: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        ignition_temperature: 1.0e9,
        turbulence: 0.0,
        confinement: 0.0,
        pressure_iterations: 8,
        gravity: [0.0; 3],
        wind: [0.0; 3],
        dt: 1.0 / 60.0,
        ..SimParams::default()
    }
}

pub fn empty() -> Volume {
    let cells = (SIZE * SIZE * SIZE) as usize;
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

pub fn index(x: u32, y: u32, z: u32) -> usize {
    (x + SIZE * (y + SIZE * z)) as usize
}

/// A solver with a seeded volume, stepped once so the state lives on the device.
pub fn seeded(volume: &Volume) -> Result<GpuSolver, String> {
    openember_gpu::test_support::ensure_adapter();
    let gpu = headless().map_err(|error| error.to_string())?;
    let mut solver =
        GpuSolver::new(gpu.device, gpu.queue, grid()).map_err(|error| error.to_string())?;
    let mut volume = volume.clone();
    solver
        .step(&mut volume, &params())
        .map_err(|error| error.to_string())?;
    Ok(solver)
}

pub fn run(forces: &[ForceSpec]) -> Result<Volume, String> {
    let mut solver = seeded(&empty())?;
    // These files measure the force pass alone. Zero relaxation keeps the
    // pressure solve from cancelling the uniform test wind (the corrected
    // multigrid now propagates the wall pressure into the whole box).
    let mut p = params();
    p.projection_relax = 0.0;
    solver
        .step_with_forces(&p, forces)
        .map_err(|error| error.to_string())?;
    solver.read_volume().map_err(|error| error.to_string())
}

pub fn wind(axis: [f32; 3], strength: f32, mask: u32) -> ForceSpec {
    ForceSpec {
        kind: 1,
        mask,
        strength,
        axis: [axis[0], axis[1], axis[2], 0.0],
        ..ForceSpec::default()
    }
}

/// True when a device exists and the GPU tests were asked for. A test returns
/// early when either is false: the tests are opt-in with
/// `OPENEMBER_GPU_TESTS=1`, so a runner without a driver never fails.
pub fn has_gpu() -> bool {
    if openember_gpu::test_support::skip_without_gpu() {
        return false;
    }
    openember_gpu::test_support::ensure_adapter();
    match headless() {
        Ok(_) => true,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            false
        }
    }
}
