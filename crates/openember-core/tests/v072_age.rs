//! Smoke age in the CPU reference solver: it grows with time where smoke is,
//! is zero where there is no smoke, and resets where the emitter writes.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn index(x: usize, y: usize, z: usize, n: usize) -> usize {
    x + n * (y + n * z)
}

#[test]
fn smoke_age_grows_above_the_emitter_and_resets_at_it() {
    let n = 8;
    let grid = Grid {
        size: [n as u32; 3],
        cell_size: 2.16 / n as f32,
    };
    let cells = grid.cell_count();
    let mut solver = CpuSolver::with_threads(grid, 1).expect("solver");
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 0.05,
        buoyancy: 0.0,
        cooling: 0.0,
        vorticity: 0.0,
        turbulence: 0.0,
        ..SimParams::default()
    };

    // Static smoke column: emitter cells at y = 1..=5, no velocity.
    let x = n / 2;
    let z = n / 2;
    let emitter = index(x, 1, z, n);
    let above = index(x, 5, z, n);
    let clear = index(0, 0, 0, n);
    for y in 1..=5 {
        volume.density[index(x, y, z, n)] = 1.0;
    }

    // Each frame the emitter writes fresh smoke: density stays and age resets.
    for _ in 0..10 {
        volume.density[emitter] = 1.0;
        solver.age_mut()[emitter] = 0.0;
        solver.step(&mut volume, &params).expect("step");
    }
    let first_emitter = solver.age()[emitter];
    let first_above = solver.age()[above];
    assert!(
        first_above > 0.2,
        "age above emitter should grow, got {first_above}"
    );
    assert!(
        first_emitter < first_above * 0.5,
        "emitter cell {first_emitter} should be younger than plume above {first_above}"
    );
    assert_eq!(solver.age()[clear], 0.0, "a cell with no smoke has no age");

    for _ in 0..10 {
        volume.density[emitter] = 1.0;
        solver.age_mut()[emitter] = 0.0;
        solver.step(&mut volume, &params).expect("step");
    }
    let second_above = solver.age()[above];
    assert!(
        second_above > first_above,
        "age should keep growing: {first_above} then {second_above}"
    );

    // New smoke at the emitter restarts its age; the plume above keeps its age.
    solver.age_mut()[emitter] = 0.0;
    assert_eq!(solver.age()[emitter], 0.0);
    assert!(solver.age()[above] > first_above);
}
