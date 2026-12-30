//! v0.64.0 item 3 timing: 128 cubed CPU and GPU fast projection with and
//! without the residual tolerance early exit.
//!
//! Run with:
//! `VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json cargo run --release -p openember-gpu --example v064_tolerance_timing`
//!
//! The run uses Lavapipe (software Vulkan) and four CPU worker threads.

use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

const FRAMES: usize = 13;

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
                volume.density[i] = (x as f32 * nx as f32).sin().abs() * 0.1;
                volume.temperature[i] = 0.4;
                volume.velocity[i] = [0.2, 0.1, (z as f32 * 0.01).sin()];
            }
        }
    }
    volume
}

fn params(tolerance: f32) -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 128, // eight fast sweeps
        projection_relax: 1.0,
        fast_projection: true,
        pressure_tolerance: tolerance,
        ..SimParams::default()
    }
}

fn report(label: &str, times: &mut [f64], sweeps: u32, residual: f32) {
    times.sort_by(|a, b| a.total_cmp(b));
    let n = times.len();
    let median = if n % 2 == 1 {
        times[n / 2]
    } else {
        (times[n / 2 - 1] + times[n / 2]) / 2.0
    };
    let mean = times.iter().sum::<f64>() / n as f64;
    println!(
        "MEASURE item3 mode={label} frames={n} median_ms={median:.3} min_ms={:.3} max_ms={:.3} mean_ms={mean:.3} last_sweeps={sweeps} last_residual={residual:.6e}",
        times[0],
        times[n - 1]
    );
}

fn main() {
    openember_gpu::test_support::ensure_adapter();
    let grid = Grid {
        size: [128; 3],
        cell_size: 2.16 / 128.0,
    };
    let gpu = headless().expect("GPU adapter");

    let mut cpu_tol = CpuSolver::with_threads(grid, 4).expect("CPU solver");
    let mut cpu_full = CpuSolver::with_threads(grid, 4).expect("CPU solver");
    let mut cpu_tol_volume = seeded(grid);
    let mut cpu_full_volume = seeded(grid);
    let mut gpu_tol =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("GPU solver");
    let mut gpu_full =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("GPU solver");
    gpu_tol
        .step(&mut seeded(grid), &params(1.0e30))
        .expect("warm");
    gpu_full
        .step(&mut seeded(grid), &params(0.0))
        .expect("warm");

    let p_tol = params(1.0e30); // every finite residual is at or below this: one sweep
    let p_full = params(0.0); // zero never stops early: eight sweeps

    // Warm up CPU paths too, with one step each.
    cpu_tol
        .step(&mut cpu_tol_volume, &p_tol)
        .expect("warm cpu tolerance");
    cpu_full
        .step(&mut cpu_full_volume, &p_full)
        .expect("warm cpu full");

    let mut cpu_tol_times = Vec::with_capacity(FRAMES);
    let mut cpu_full_times = Vec::with_capacity(FRAMES);
    let mut gpu_tol_times = Vec::with_capacity(FRAMES);
    let mut gpu_full_times = Vec::with_capacity(FRAMES);
    let mut cpu_tol_sweeps = 0;
    let mut cpu_full_sweeps = 0;
    let mut gpu_tol_sweeps = 0;
    let mut gpu_full_sweeps = 0;
    let mut cpu_residual = 0.0;
    let mut gpu_residual = 0.0;

    for _ in 0..FRAMES {
        let start = Instant::now();
        cpu_tol
            .step(&mut cpu_tol_volume, &p_tol)
            .expect("cpu tolerance");
        cpu_tol_times.push(start.elapsed().as_secs_f64() * 1000.0);
        cpu_tol_sweeps = cpu_tol.pressure_sweeps();
        cpu_residual = cpu_tol.pressure_residual();

        let start = Instant::now();
        gpu_tol.step_device(&p_tol).expect("gpu tolerance");
        gpu_tol_times.push(start.elapsed().as_secs_f64() * 1000.0);
        gpu_tol_sweeps = gpu_tol.pressure_sweeps();
        gpu_residual = gpu_tol.pressure_residual();

        let start = Instant::now();
        cpu_full
            .step(&mut cpu_full_volume, &p_full)
            .expect("cpu full");
        cpu_full_times.push(start.elapsed().as_secs_f64() * 1000.0);
        cpu_full_sweeps = cpu_full.pressure_sweeps();

        let start = Instant::now();
        gpu_full.step_device(&p_full).expect("gpu full");
        gpu_full_times.push(start.elapsed().as_secs_f64() * 1000.0);
        gpu_full_sweeps = gpu_full.pressure_sweeps();
    }

    report(
        "cpu_fast_tolerance",
        &mut cpu_tol_times,
        cpu_tol_sweeps,
        cpu_residual,
    );
    report("cpu_fast_full", &mut cpu_full_times, cpu_full_sweeps, 0.0);
    report(
        "gpu_fast_tolerance",
        &mut gpu_tol_times,
        gpu_tol_sweeps,
        gpu_residual,
    );
    report("gpu_fast_full", &mut gpu_full_times, gpu_full_sweeps, 0.0);
}
