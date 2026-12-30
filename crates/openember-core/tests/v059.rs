//! 0.59.0 solver checks: issue #60 fast projection and odd sweeps, issue #61
//! corrected multigrid coarse correction.

use openember_core::{CpuSolver, Grid, ProjectionPreset, SimParams, Solver, Volume};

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

fn grid() -> Grid {
    Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    }
}

fn run_with(p: SimParams, convergence: Option<(f32, u32)>, steps: u32) -> (CpuSolver, Volume) {
    let grid = grid();
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    if let Some((tolerance, cycles)) = convergence {
        solver.set_pressure_convergence(tolerance, cycles);
    }
    let mut volume = seeded(grid);
    for _ in 0..steps {
        solver.step(&mut volume, &p).expect("step");
    }
    (solver, volume)
}

fn peak_pressure(pressure: &[f32]) -> f32 {
    pressure.iter().fold(0.0f32, |m, value| m.max(value.abs()))
}

#[test]
fn fast_preset_projects_pressure_with_its_single_sweep() {
    // Issue #60: the Fast preset runs one sweep per level. Before the fix the
    // only sweep was dropped and the pressure stayed at zero. Check both the
    // recursive preset path and the fast single-level switch.
    for fast_switch in [false, true] {
        let mut p = params();
        ProjectionPreset::Draft.apply(&mut p);
        p.fast_projection = fast_switch;
        let (solver, volume) = run_with(p, Some((0.05, 1)), 3);
        assert!(volume.velocity.iter().flatten().all(|v| v.is_finite()));
        let pressure = solver.pressure();
        let peak = peak_pressure(pressure);
        let nonzero = pressure.iter().filter(|value| **value != 0.0).count();
        assert!(
            nonzero > 0 && peak > 1.0e-6,
            "Fast preset (fast switch {fast_switch}) left pressure at zero: {nonzero} cells, peak {peak:e}"
        );
        if fast_switch {
            assert!(
                solver.pressure_sweeps() > 0,
                "the fast switch must report its performed sweeps"
            );
        }
    }
}

#[test]
fn custom_three_sweep_count_keeps_the_last_sweep() {
    // Issue #60: 25 pressure iterations map to three sweeps. Before the fix,
    // 25 iterations produced the same pressure as 20 bit for bit because the
    // odd last sweep stayed in the second buffer.
    assert_eq!(openember_core::level_sweeps(20, 1.0), 2);
    assert_eq!(openember_core::level_sweeps(25, 1.0), 3);
    let mut two = params();
    two.pressure_iterations = 20;
    two.projection_relax = 1.0;
    let mut three = two;
    three.pressure_iterations = 25;
    let (solver_two, _) = run_with(two, Some((0.0, 1)), 2);
    let (solver_three, _) = run_with(three, Some((0.0, 1)), 2);
    let p2 = solver_two.pressure();
    let p3 = solver_three.pressure();
    assert!(peak_pressure(&p2) > 1.0e-6, "two sweeps projected nothing");
    assert!(
        peak_pressure(&p3) > 1.0e-6,
        "three sweeps projected nothing"
    );
    assert!(
        p2.iter().zip(p3).any(|(a, b)| a != b),
        "a three-sweep count gave the same pressure as two sweeps"
    );
}

#[test]
fn fast_projection_stops_early_and_reports_performed_sweeps() {
    // A huge tolerance stops the fast solve after the first sweep check; an
    // explicit zero tolerance never stops early, so a two-sweep budget runs
    // both sweeps.
    let mut p = params();
    p.fast_projection = true;
    p.pressure_iterations = 20;
    p.projection_relax = 1.0;
    let (early, _) = run_with(p, Some((1.0e30, 1)), 3);
    assert_eq!(early.pressure_sweeps(), 1);
    assert!(early.pressure_residual().is_finite() && early.pressure_residual() <= 1.0e30);
    assert!(peak_pressure(early.pressure()) > 1.0e-6);

    let (full, _) = run_with(p, Some((0.0, 1)), 3);
    assert_eq!(
        full.pressure_sweeps(),
        2,
        "a zero tolerance must run the full two-sweep budget"
    );
    assert_eq!(full.pressure_residual(), 0.0);
    assert!(peak_pressure(full.pressure()) > 1.0e-6);
}

#[test]
fn explicit_zero_tolerance_keeps_all_cycles() {
    // set_pressure_convergence(0.0, 4) promises four cycles without residual
    // measurement; the scene default tolerance must not replace that zero.
    let mut p = params();
    p.pressure_tolerance = 0.05;
    let (solver, _) = run_with(p, Some((0.0, 4)), 1);
    assert_eq!(solver.pressure_cycles(), 4);
    assert_eq!(
        solver.pressure_residual(),
        0.0,
        "a zero tolerance runs no residual measurement"
    );
}

#[test]
fn corrected_multigrid_lowers_the_residual_with_more_cycles() {
    // Issue #61: the corrected restricted residual, h^2 scale and open-top
    // prolongation make repeated V-cycles converge instead of diverging.
    let (solver_one, _) = run_with(params(), Some((1.0e-12, 1)), 3);
    let (solver_eight, _) = run_with(params(), Some((1.0e-12, 8)), 3);
    assert_eq!(solver_one.pressure_cycles(), 1);
    assert_eq!(solver_eight.pressure_cycles(), 8);
    let one = solver_one.pressure_residual();
    let eight = solver_eight.pressure_residual();
    assert!(one.is_finite() && eight.is_finite());
    assert!(
        eight < one,
        "multigrid residual grew: {one:e} after 1 cycle, {eight:e} after 8"
    );
}
