//! Regression test requested in PR #151 review: smoke moving into a cell that
//! was empty on the previous step must keep the transported smoke age.
//!
//! The age pass must use the advected density (and the old velocity for the
//! backtrace), not the old density at the destination, so a previously empty
//! destination receives the source cell's age plus the substep time.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn index(x: usize, y: usize, z: usize, n: usize) -> usize {
    x + n * (y + n * z)
}

#[test]
fn smoke_moving_into_an_empty_cell_keeps_transported_age() {
    let n = 8;
    let cell_size = 1.0;
    let grid = Grid {
        size: [n as u32; 3],
        cell_size,
    };
    let cells = grid.cell_count();
    let mut solver = CpuSolver::with_threads(grid, 1).expect("solver");
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };

    let dt = 0.1;
    // One substep, no pressure projection (which would alter the uniform
    // velocity), no forces and no dissipation: the smoke moves exactly one
    // cell along +X per step.
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt,
        buoyancy: 0.0,
        cooling: 0.0,
        vorticity: 0.0,
        turbulence: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        pressure_iterations: 1,
        ..SimParams::default()
    };

    let y = n / 2;
    let z = n / 2;
    let source = index(3, y, z, n);
    let destination = index(4, y, z, n);
    volume.density[source] = 1.0;
    solver.age_mut()[source] = 2.0;
    assert_eq!(volume.density[destination], 0.0, "destination starts empty");
    assert_eq!(
        solver.age()[destination],
        0.0,
        "empty destination has no age"
    );

    // k = dt / cell_size = 0.1; velocity * k = 1.0 cell along +X.
    let velocity = 1.0 / (dt / cell_size);
    for v in &mut volume.velocity {
        *v = [velocity, 0.0, 0.0];
    }

    solver.step(&mut volume, &params).expect("step");

    let destination_density = volume.density[destination];
    let destination_age = solver.age()[destination];
    println!(
        "smoke into empty cell: destination density {destination_density:.6}, destination age {destination_age:.6} s (expected {:.6} s)",
        2.0 + dt
    );
    assert!(
        destination_density > 0.9,
        "density should advect into the previously empty cell, got {destination_density}"
    );
    assert!(
        (destination_age - (2.0 + dt)).abs() < 0.01,
        "previously empty cell should keep the transported age plus dt ({}), got {destination_age}",
        2.0 + dt
    );
}
