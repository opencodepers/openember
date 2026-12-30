//! 0.59.0 solver checks: issue #60 fast projection switch and issue #61
//! corrected multigrid coarse correction.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn seeded(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    let side = |n: u32| n as usize;
    for z in 0..side(nz) {
        for y in 0..side(ny) {
            for x in 0..side(nx) {
                if (8..22).contains(&x) && (4..16).contains(&y) && (8..22).contains(&z) {
                    let i = x + side(nx) * (y + side(ny) * z);
                    volume.density[i] = 1.0;
                    volume.temperature[i] = 2.0;
                    volume.velocity[i] = [0.4, 0.2, -0.3];
                }
            }
        }
    }
    volume
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    }
}

fn run(fast: bool, tolerance: f32, cycles: u32) -> (Vec<f32>, f32, u32) {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    solver.set_pressure_convergence(tolerance, cycles);
    let mut p = params();
    p.fast_projection = fast;
    p.pressure_tolerance = 0.05;
    let mut volume = seeded(grid);
    for _ in 0..3 {
        solver.step(&mut volume, &p).expect("step");
    }
    let residual = solver.pressure_residual();
    let used = solver.pressure_cycles();
    let mut out = Vec::with_capacity(volume.velocity.len() * 3);
    for v in &volume.velocity {
        out.extend_from_slice(v);
    }
    (out, residual, used)
}

#[test]
fn fast_projection_runs_and_keeps_the_old_switch() {
    // Fast projection (issue #60) does real work: with one sweep per level it
    // no longer leaves the pressure at zero, so the velocity differs from the
    // zero-pressure path and stays finite.
    let (off, _, _) = run(false, 0.0, 1);
    let (on, residual, used) = run(true, 0.0, 1);
    assert!(on.iter().all(|v| v.is_finite()), "fast projection diverged");
    assert!(residual.is_finite() && residual >= 0.0);
    assert_eq!(used, 1, "the fast path is one bounded pass");
    let diff = off
        .iter()
        .zip(&on)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        diff > 1.0e-5,
        "fast projection changed nothing: max velocity difference {diff:e}"
    );
}

#[test]
fn fast_projection_stops_early_when_the_tolerance_is_met() {
    // A huge tolerance stops the fast solve after the first residual check.
    let (_, residual, used) = run(true, 1.0e30, 1);
    assert_eq!(used, 1);
    assert!(residual.is_finite() && residual <= 1.0e30);
}

#[test]
fn corrected_multigrid_lowers_the_residual_with_more_cycles() {
    // Issue #61: the corrected restricted residual, h^2 scale and open-top
    // prolongation make repeated V-cycles converge instead of diverging.
    let (_, one, used_one) = run(false, 1.0e-9, 1);
    let (_, eight, used_eight) = run(false, 1.0e-9, 8);
    assert_eq!(used_one, 1);
    assert_eq!(used_eight, 8);
    assert!(one.is_finite() && eight.is_finite());
    assert!(
        eight < one,
        "multigrid residual grew: {one:e} after 1 cycle, {eight:e} after 8"
    );
}
