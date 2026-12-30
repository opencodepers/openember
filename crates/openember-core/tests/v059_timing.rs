//! v0.59.0 timing and convergence measurement for issues #60 and #61.
//! Ignored so normal test runs stay fast; run with:
//! `cargo test --release -p openember-core --test v059_timing -- --ignored --nocapture`

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use std::time::Instant;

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
                if x > side(nx) / 8
                    && x < side(nx) * 7 / 8
                    && y > side(ny) / 8
                    && y < side(ny) * 7 / 8
                    && z > side(nz) / 8
                    && z < side(nz) * 7 / 8
                {
                    let i = x + side(nx) * (y + side(ny) * z);
                    volume.density[i] = 1.0;
                    volume.temperature[i] = 2.0;
                    volume.velocity[i] = [0.4, 0.8, -0.3];
                }
            }
        }
    }
    volume
}

#[test]
#[ignore]
fn measure_fast_and_multigrid() {
    for res in [128u32, 256u32] {
        for threads in [1usize, 2, 4] {
            for fast in [false, true] {
                let grid = Grid {
                    size: [res; 3],
                    cell_size: 2.16 / res as f32,
                };
                let mut solver = CpuSolver::with_threads(grid, threads).expect("solver");
                solver.set_pressure_convergence(0.05, 1);
                let mut p = SimParams {
                    substeps: 1,
                    adaptive_substeps: false,
                    buoyancy: 2.0,
                    vorticity: 0.8,
                    turbulence: 1.2,
                    ..SimParams::default()
                };
                p.fast_projection = fast;
                let mut volume = seeded(grid);
                solver.step(&mut volume, &p).expect("warmup");
                let mut times = Vec::new();
                for _ in 0..3 {
                    let start = Instant::now();
                    solver.step(&mut volume, &p).expect("step");
                    times.push(start.elapsed().as_secs_f64() * 1000.0);
                }
                times.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!(
                    "MEASURE res={res} threads={threads} fast={fast} ms={:.3} residual={:.6e} cycles={}",
                    times[1],
                    solver.pressure_residual(),
                    solver.pressure_cycles()
                );
            }
        }
    }
    // Issue #61: residual at the same 32^3 test grid after 1 and 8 V-cycles.
    for cycles in [1u32, 4, 8] {
        let grid = Grid {
            size: [32; 3],
            cell_size: 2.16 / 32.0,
        };
        let mut solver = CpuSolver::with_threads(grid, 2).expect("solver");
        solver.set_pressure_convergence(1.0e-9, cycles);
        let mut p = SimParams {
            substeps: 1,
            adaptive_substeps: false,
            buoyancy: 2.0,
            vorticity: 0.8,
            turbulence: 1.2,
            ..SimParams::default()
        };
        p.fast_projection = false;
        let mut volume = seeded(grid);
        for _ in 0..3 {
            solver.step(&mut volume, &p).expect("step");
        }
        println!(
            "MEASURE mg_cycles={cycles} residual={:.6e} used={}",
            solver.pressure_residual(),
            solver.pressure_cycles()
        );
    }
}
