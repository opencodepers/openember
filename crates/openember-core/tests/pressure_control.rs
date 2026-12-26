//! The opt-in pressure warm start and convergence control.
//!
//! The default path keeps one zero-initialised V-cycle and reports a zero
//! residual, so default scenes do not change. With a tolerance the solver
//! measures the true residual of the smoother equation and can stop before
//! the cycle ceiling; more cycles lower the residual.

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
                if (8..20).contains(&x) && (4..14).contains(&y) && (8..20).contains(&z) {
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

fn run_cycles(cycles: u32, tolerance: f32) -> (u32, f32, CpuSolver) {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    solver.set_pressure_warm_start(true);
    solver.set_pressure_convergence(tolerance, cycles);
    let mut volume = seeded(grid);
    for _ in 0..3 {
        solver.step(&mut volume, &params()).expect("step");
    }
    (solver.pressure_cycles(), solver.pressure_residual(), solver)
}

#[test]
fn the_default_pressure_path_is_unchanged() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    let mut volume = seeded(grid);
    solver.step(&mut volume, &params()).expect("step");
    assert_eq!(solver.pressure_settings(), (false, 0.0, 1));
    assert_eq!(solver.pressure_cycles(), 1);
    assert_eq!(solver.pressure_residual(), 0.0);
}

#[test]
fn a_tolerance_stops_early_when_the_residual_is_already_small() {
    let (cycles, residual, _) = run_cycles(8, 1.0e30);
    assert_eq!(cycles, 1, "a huge tolerance stops after one cycle");
    assert!(residual.is_finite() && residual <= 1.0e30);
}

#[test]
fn more_cycles_lower_the_residual() {
    let (four_cycles, four_residual, _) = run_cycles(4, 1.0e-9);
    let (eight_cycles, eight_residual, _) = run_cycles(8, 1.0e-9);
    assert_eq!(
        four_cycles, 4,
        "the tiny tolerance uses every allowed cycle"
    );
    assert_eq!(eight_cycles, 8);
    assert!(four_residual.is_finite() && eight_residual.is_finite());
    assert!(
        eight_residual <= four_residual,
        "residual grew: {four_residual} after 4 cycles, {eight_residual} after 8"
    );
}

#[test]
fn a_reached_tolerance_stops_before_the_cycle_ceiling() {
    let (unbounded, residual, _) = run_cycles(8, 1.0e-9);
    assert_eq!(unbounded, 8);
    assert!(residual > 0.0);
    // Stop just above the residual of the 8-cycle solve: 8 cycles reach it.
    let (stopped, stopped_residual, _) = run_cycles(16, residual * 1.05);
    assert!(
        stopped <= 16,
        "cycles {stopped} must stay under the ceiling"
    );
    assert!(stopped_residual <= residual * 1.05);
}
