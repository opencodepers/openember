//! v0.66.0 item 2: GPU `flame_curl` and `flame_tear` parity with the CPU
//! thin-sheet flame solver.
//!
//! The same seeded scene is stepped on the CPU reference solver and the GPU
//! solver with both controls on. On a machine with lavapipe the test runs;
//! without `OPENEMBER_GPU_TESTS=1` it is skipped like the other GPU tests.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

const SIZE: u32 = 16;
const CELL: f32 = 0.05;
/// Stated maximum absolute difference per field between CPU and GPU for this
/// fixed scene after two substeps. Measured differences are printed by the
/// test and recorded in `docs/measurements/v0.66.0-item2.md`.
const TOLERANCE: f32 = 5.0e-3;

fn grid() -> Grid {
    Grid {
        size: [SIZE, SIZE, SIZE],
        cell_size: CELL,
    }
}

fn index(x: u32, y: u32, z: u32) -> usize {
    (x + SIZE * (y + SIZE * z)) as usize
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 8,
        projection_relax: 1.0,
        buoyancy: 0.15,
        vorticity: 0.4,
        confinement: 0.2,
        cooling: 0.1,
        ambient_temperature: 0.0,
        density_dissipation: 0.05,
        velocity_damping: 0.02,
        ignition_temperature: 1.0,
        turbulence: 0.0,
        gravity: [0.0; 3],
        wind: [0.0; 3],
        flame_curl: 4.0,
        flame_tear: 5.0,
        reaction_sheet: 0.0,
        sheet_thickness: 0.35,
        ..SimParams::default()
    }
}

/// A burning, sheared sheet: fuel and temperature above ignition in a slab,
/// with a temperature gradient and a shear flow across it.
fn scene() -> (Volume, Vec<f32>) {
    let cells = (SIZE * SIZE * SIZE) as usize;
    let mut volume = Volume {
        density: vec![0.05; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let mut fuel = vec![0.0f32; cells];
    for z in 0..SIZE {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let i = index(x, y, z);
                let inside = (3..13).contains(&x) && (3..12).contains(&y) && (3..13).contains(&z);
                if inside {
                    volume.temperature[i] = 2.0 + 0.08 * z as f32 - 0.02 * x as f32;
                    fuel[i] = 1.0;
                    // Shear in x with a small vertical velocity so curl and
                    // shear strain both exceed their thresholds.
                    volume.velocity[i] = [
                        0.0,
                        0.4 * (x as f32 - 8.0) / 8.0,
                        0.15 * (z as f32 - 8.0) / 8.0,
                    ];
                }
            }
        }
    }
    (volume, fuel)
}

fn max_abs(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

#[test]
fn gpu_flame_curl_and_tear_match_cpu_on_the_same_scene() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU adapter");
        return;
    };

    let (initial, initial_fuel) = scene();
    let p = params();

    let mut cpu = CpuSolver::new(grid()).expect("CPU solver builds");
    cpu.fuel_mut().copy_from_slice(&initial_fuel);
    let mut cpu_volume = initial.clone();
    for _ in 0..2 {
        cpu.step(&mut cpu_volume, &p).expect("CPU step");
    }

    let mut gpu_solver = GpuSolver::new(gpu.device, gpu.queue, grid()).expect("GPU solver builds");
    gpu_solver.upload_fuel(&initial_fuel).expect("upload fuel");
    let mut gpu_volume = initial;
    for _ in 0..2 {
        gpu_solver.step(&mut gpu_volume, &p).expect("GPU step");
    }

    let density_diff = max_abs(&cpu_volume.density, &gpu_volume.density);
    let temperature_diff = max_abs(&cpu_volume.temperature, &gpu_volume.temperature);
    let vx_diff: Vec<f32> = cpu_volume.velocity.iter().map(|v| v[0]).collect();
    let gx_diff: Vec<f32> = gpu_volume.velocity.iter().map(|v| v[0]).collect();
    let vy_diff: Vec<f32> = cpu_volume.velocity.iter().map(|v| v[1]).collect();
    let gy_diff: Vec<f32> = gpu_volume.velocity.iter().map(|v| v[1]).collect();
    let vz_diff: Vec<f32> = cpu_volume.velocity.iter().map(|v| v[2]).collect();
    let gz_diff: Vec<f32> = gpu_volume.velocity.iter().map(|v| v[2]).collect();
    let velocity_diff = max_abs(&vx_diff, &gx_diff)
        .max(max_abs(&vy_diff, &gy_diff))
        .max(max_abs(&vz_diff, &gz_diff));
    let cpu_fuel = cpu.fuel().to_vec();
    let gpu_fuel = gpu_solver.read_fuel().expect("read GPU fuel");
    let fuel_diff = max_abs(&cpu_fuel, &gpu_fuel);

    println!(
        "MEASURE flame_sheet CPU vs GPU max_abs: density={density_diff:.6e} temperature={temperature_diff:.6e} velocity={velocity_diff:.6e} fuel={fuel_diff:.6e} tolerance={TOLERANCE:.6e}"
    );
    assert!(cpu_volume.density.iter().all(|v| v.is_finite()));
    assert!(gpu_volume.density.iter().all(|v| v.is_finite()));
    assert!(
        density_diff <= TOLERANCE
            && temperature_diff <= TOLERANCE
            && velocity_diff <= TOLERANCE
            && fuel_diff <= TOLERANCE,
        "CPU/GPU thin-sheet outputs differ beyond tolerance {TOLERANCE}: density={density_diff:e}, temperature={temperature_diff:e}, velocity={velocity_diff:e}, fuel={fuel_diff:e}"
    );
}

#[test]
fn gpu_zero_controls_keep_the_old_path_and_active_controls_change_it() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU adapter");
        return;
    };

    let (initial, initial_fuel) = scene();
    let mut active = params();
    active.flame_curl = 4.0;
    active.flame_tear = 5.0;
    let mut off = active;
    off.flame_curl = 0.0;
    off.flame_tear = 0.0;

    let mut cpu = CpuSolver::new(grid()).expect("CPU solver builds");
    cpu.fuel_mut().copy_from_slice(&initial_fuel);
    let mut cpu_off = initial.clone();
    for _ in 0..2 {
        cpu.step(&mut cpu_off, &off).expect("CPU off step");
    }

    let mut gpu_off_solver =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("GPU solver builds");
    gpu_off_solver
        .upload_fuel(&initial_fuel)
        .expect("upload fuel");
    let mut gpu_off = initial.clone();
    for _ in 0..2 {
        gpu_off_solver
            .step(&mut gpu_off, &off)
            .expect("GPU off step");
    }

    let mut gpu_on_solver =
        GpuSolver::new(gpu.device, gpu.queue, grid()).expect("GPU solver builds");
    gpu_on_solver
        .upload_fuel(&initial_fuel)
        .expect("upload fuel");
    let mut gpu_on = initial;
    for _ in 0..2 {
        gpu_on_solver
            .step(&mut gpu_on, &active)
            .expect("GPU on step");
    }

    let off_density = max_abs(&cpu_off.density, &gpu_off.density);
    let off_temperature = max_abs(&cpu_off.temperature, &gpu_off.temperature);
    let on_density = max_abs(&gpu_off.density, &gpu_on.density);
    let on_temperature = max_abs(&gpu_off.temperature, &gpu_on.temperature);
    println!(
        "MEASURE flame_sheet zero-controls CPU vs GPU max_abs: density={off_density:.6e} temperature={off_temperature:.6e}; controls on vs off GPU max_abs: density={on_density:.6e} temperature={on_temperature:.6e}"
    );
    assert!(off_density <= TOLERANCE && off_temperature <= TOLERANCE);
    assert!(
        on_density > 1.0e-4 || on_temperature > 1.0e-4,
        "flame_curl/flame_tear had no effect on the GPU path"
    );
}
