//! v0.59.0 release timing: whole step and pressure projection at 128³, 256³
//! and 512³, V-cycle against the fast single-level path.
//! Ignored so normal test runs stay fast; run with:
//! `V059_RES=256 V059_THREADS=4 V059_FAST=0 cargo test --release -p openember-core --test v059_release_timing -- --ignored --nocapture`

use openember_core::{CpuSolver, Grid, ProfilePass, SimParams, Solver, Volume};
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

fn env_u32(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn build(res: u32, threads: usize, fast: bool) -> (CpuSolver, Volume, SimParams) {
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
    (solver, volume, p)
}

fn timed_step(solver: &mut CpuSolver, volume: &mut Volume, p: &SimParams) -> (f64, f64) {
    let start = Instant::now();
    solver.step(volume, p).expect("step");
    let step = start.elapsed().as_secs_f64() * 1000.0;
    let projection = solver.profile_times()[ProfilePass::PressureProjection.index()] as f64;
    (step, projection)
}

#[test]
#[ignore]
fn measure_release_step_and_projection() {
    let res = env_u32("V059_RES", 128);
    let threads = env_u32("V059_THREADS", 4) as usize;
    let rounds = env_u32("V059_RUNS", 5) as usize;
    let mode = std::env::var("V059_FAST").unwrap_or_else(|_| "both".to_string());
    let modes: Vec<bool> = match mode.as_str() {
        "0" => vec![false],
        "1" => vec![true],
        _ => vec![false, true],
    };
    let mut solvers = Vec::new();
    for fast in &modes {
        solvers.push(build(res, threads, *fast));
    }
    let mut times = vec![Vec::new(); modes.len()];
    let mut projections = vec![Vec::new(); modes.len()];
    for round in 0..rounds {
        let order: Vec<usize> = if round % 2 == 0 {
            (0..modes.len()).collect()
        } else {
            (0..modes.len()).rev().collect()
        };
        for slot in order {
            let (solver, volume, p) = &mut solvers[slot];
            let (step, projection) = timed_step(solver, volume, p);
            times[slot].push(step);
            projections[slot].push(projection);
        }
    }
    for (slot, fast) in modes.iter().enumerate() {
        times[slot].sort_by(|a, b| a.partial_cmp(b).unwrap());
        projections[slot].sort_by(|a, b| a.partial_cmp(b).unwrap());
        let middle = rounds / 2;
        let (solver, _, _) = &solvers[slot];
        println!(
            "RELEASE_MEASURE res={res} threads={threads} fast={fast} rounds={rounds} step_ms={:.3} step_min={:.3} step_max={:.3} projection_ms={:.3} residual={:.6e} cycles={} sweeps={}",
            times[slot][middle],
            times[slot][0],
            times[slot][rounds - 1],
            projections[slot][middle],
            solver.pressure_residual(),
            solver.pressure_cycles(),
            solver.pressure_sweeps()
        );
    }
}
