//! v0.67.0 release timing: 256³ CPU step with the thin-sheet curl and tear
//! terms off (0, 0) and on at their defaults (3.2, 6.0), at 1, 2 and 4 threads.
//! Ignored so normal test runs stay fast; run with:
//! `cargo test --release -p openember-core --test v067_sheet_timing -- --ignored --nocapture`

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

fn build(res: u32, threads: usize, on: bool) -> (CpuSolver, Volume, SimParams) {
    let grid = Grid {
        size: [res; 3],
        cell_size: 2.16 / res as f32,
    };
    let mut solver = CpuSolver::with_threads(grid, threads).expect("solver");
    let p = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        reaction_sheet: 6.0,
        sheet_thickness: 0.12,
        flame_curl: if on { 3.2 } else { 0.0 },
        flame_tear: if on { 6.0 } else { 0.0 },
        ..SimParams::default()
    };
    let mut volume = seeded(grid);
    // Seed fuel to match the density so combustion (and the curl/tear sheet
    // terms) are active for every measured step, as in a burning scene.
    let mut fuel = vec![0.0f32; volume.density.len()];
    for (index, density) in volume.density.iter().enumerate() {
        if *density > 0.0 {
            fuel[index] = 1.0;
        }
    }
    solver.fuel_mut().copy_from_slice(&fuel);
    solver.step(&mut volume, &p).expect("warmup");
    (solver, volume, p)
}

#[test]
#[ignore]
fn measure_sheet_cost_at_256() {
    let res = 256u32;
    let rounds = 5usize;
    println!("HOST_SHEET_TIMING res={res} rounds={rounds} defaults curl=3.2 tear=6.0");
    for threads in [1usize, 2, 4] {
        let mut solvers = [build(res, threads, false), build(res, threads, true)];
        let mut times = vec![Vec::new(); 2];
        let mut combust = vec![Vec::new(); 2];
        for round in 0..rounds {
            let order: Vec<usize> = if round % 2 == 0 {
                vec![0, 1]
            } else {
                vec![1, 0]
            };
            for slot in order {
                let (solver, volume, p) = &mut solvers[slot];
                let burning = volume
                    .temperature
                    .iter()
                    .zip(solver.fuel())
                    .any(|(&t, &f)| f > 0.0 && t >= p.ignition_temperature);
                assert!(
                    burning,
                    "precondition: fuel and ignition temperature must be present for the {threads}-thread sheet={} step",
                    if slot == 1 { "on" } else { "off" }
                );
                let start = Instant::now();
                solver.step(volume, p).expect("step");
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                times[slot].push(ms);
                combust[slot].push(
                    solver.profile_times()[ProfilePass::TemperatureCombustion.index()] as f64,
                );
            }
        }
        for (slot, on) in [false, true].iter().enumerate() {
            let mut sorted = times[slot].clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mid = rounds / 2;
            let median = sorted[mid];
            let mut sorted_combust = combust[slot].clone();
            sorted_combust.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let combust_median = sorted_combust[mid];
            let runs_json: Vec<String> = times[slot].iter().map(|v| format!("{v:.3}")).collect();
            println!(
                "SHEET_TIMING threads={threads} sheet={} step_ms={:.3} min={:.3} max={:.3} combust_ms={:.3} runs=[{}]",
                if *on { "on" } else { "off" },
                median,
                sorted[0],
                sorted[rounds - 1],
                combust_median,
                runs_json.join(",")
            );
        }
    }
}
