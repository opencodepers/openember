//! v0.60.0 item 1: thin shaped grids with a one-cell axis keep the pressure
//! solve bounded. Before the fix the V-cycle kept coarsening the long axes
//! after another axis stayed at one cell, while the restriction multiplied
//! every coarse cell by h^2 x4, so the residual grew on every cycle.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn seeded(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    for z in 0..nz as usize {
        for y in 0..ny as usize {
            for x in 0..nx as usize {
                let i = x + nx as usize * (y + ny as usize * z);
                let fx = x as f32 / nx.max(1) as f32;
                let fy = y as f32 / ny.max(1) as f32;
                let fz = z as f32 / nz.max(1) as f32;
                volume.density[i] = 0.2 + 0.8 * fx;
                volume.temperature[i] = 0.5 + fy;
                volume.velocity[i] = [0.4 + 0.2 * fx, 0.1 * fy, -0.3 * fz];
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

fn residual_after(grid: Grid, cycles: u32) -> f32 {
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    solver.set_pressure_convergence(1.0e-12, cycles);
    let mut volume = seeded(grid);
    solver.step(&mut volume, &params()).expect("step");
    assert!(
        volume
            .velocity
            .iter()
            .all(|v| v.iter().all(|c| c.is_finite())),
        "velocity is not finite on {:?}",
        grid.size
    );
    solver.pressure_residual()
}

#[test]
fn thin_grids_keep_the_pressure_residual_bounded_over_eight_cycles() {
    let grids = [
        Grid {
            size: [32, 1, 1],
            cell_size: 0.05,
        },
        Grid {
            size: [128, 8, 128],
            cell_size: 0.02,
        },
        Grid {
            size: [256, 16, 16],
            cell_size: 0.02,
        },
    ];
    let mut grew = Vec::new();
    for grid in grids {
        let one = residual_after(grid, 1);
        let eight = residual_after(grid, 8);
        println!(
            "V060_THIN grid={}x{}x{} one={one:.6e} eight={eight:.6e}",
            grid.size[0], grid.size[1], grid.size[2]
        );
        assert!(
            one.is_finite() && eight.is_finite(),
            "residual is not finite on {:?}: {one:e}, {eight:e}",
            grid.size
        );
        if eight > one * 1.5 {
            grew.push(format!(
                "{:?} {one:e} -> {eight:e}",
                grid.size
            ));
        }
    }
    assert!(
        grew.is_empty(),
        "thin grids grew their residual over 8 cycles: {}",
        grew.join("; ")
    );
}
