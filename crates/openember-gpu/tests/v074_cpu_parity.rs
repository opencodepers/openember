//! v0.74.0 item 2c: desktop GPU solver parity with the CPU reference on one
//! shared fixture and one comparison method.
//!
//! The desktop GPU solver (`GpuSolver`) and the CPU reference solver
//! (`CpuSolver`) start from the same 32-cubed grid, the same seeded volume,
//! the same fuel field and the same `SimParams`. They step the same number of
//! frames and then read back every field both solvers expose: density,
//! temperature, velocity x/y/z, fuel and pressure. Both solver paths are then
//! compared with the same metric, in the fields' own units (density 0..1,
//! temperature simulation units, velocity m/s, fuel 0..1, pressure grid
//! units). No normalization or scaling is applied.
//!
//! The existing `gpu.rs` harness checks max absolute differences of density,
//! temperature and velocity on a seeded volume. This test adds fuel and
//! pressure, mean absolute difference, relative L2 error, and an explicit
//! record of what still differs: the runs here are software Vulkan
//! (llvmpipe/lavapipe), not hardware; only the solver step fields are compared
//! (emitters, forces, colliders, masks and render textures are separate
//! passes); and the pressure comparison is the final projection state, so an
//! early-exit tolerance path is not exercised by the default fixture.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, HeadlessGpu, headless};

fn index(x: usize, y: usize, z: usize, n: usize) -> usize {
    x + n * (y + n * z)
}

fn grid() -> Grid {
    Grid {
        size: [32, 32, 32],
        cell_size: 0.05,
    }
}

/// The fixture both solvers receive: a warm buoyant puff in the middle and a
/// fuel layer near the bottom. Every value is deterministic.
fn fixture(grid: Grid) -> (Volume, Vec<f32>) {
    let [nx, ny, nz] = grid.size;
    let n = nx as usize;
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let mut fuel = vec![0.0; cells];
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let i = index(x, y, z, n);
                let dx = x as f32 - nx as f32 * 0.5;
                let dy = y as f32 - 10.0;
                let dz = z as f32 - nz as f32 * 0.5;
                let falloff = (-(dx * dx + dy * dy + dz * dz) / 60.0).exp();
                volume.density[i] = falloff;
                volume.temperature[i] = falloff * 3.0;
                volume.velocity[i] = [
                    0.4 * (y as f32 / ny as f32),
                    0.2 * dz / nz as f32,
                    -0.3 * (x as f32 / nx as f32),
                ];
                // Fuel sits in the hot lower part so combustion runs while the
                // plume rises; its transport and burn are compared below.
                let fuel_falloff = (-(dx * dx + (y as f32 - 4.0) * (y as f32 - 4.0)) / 24.0).exp();
                if fuel_falloff > 0.05 {
                    fuel[i] = fuel_falloff;
                    volume.temperature[i] = volume.temperature[i].max(2.8 + fuel_falloff);
                }
            }
        }
    }
    (volume, fuel)
}

fn params(fast_projection: bool) -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        buoyancy: 2.0,
        vorticity: 0.5,
        cooling: 0.2,
        density_dissipation: 0.01,
        turbulence: 0.5,
        velocity_damping: 0.02,
        pressure_iterations: 8,
        turbulence_seed: 0x5EED_1234,
        fast_projection,
        ..SimParams::default()
    }
}

/// Max absolute difference, mean absolute difference and relative L2 error
/// `||cpu - gpu||_2 / ||cpu||_2` (zero when the reference field is all zero).
#[derive(Clone)]
struct Diff {
    max_abs: f32,
    mean_abs: f32,
    rel_l2: f32,
    cpu_max: f32,
}

fn diff(cpu: &[f32], gpu: &[f32]) -> Diff {
    assert_eq!(cpu.len(), gpu.len(), "field lengths differ");
    let mut max_abs = 0.0f32;
    let mut sum_abs = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut ref_sq = 0.0f64;
    let mut cpu_max = 0.0f32;
    for (a, b) in cpu.iter().zip(gpu) {
        assert!(
            a.is_finite() && b.is_finite(),
            "non-finite value in comparison"
        );
        let d = (a - b).abs();
        max_abs = max_abs.max(d);
        sum_abs += d as f64;
        sum_sq += (d as f64) * (d as f64);
        ref_sq += (*a as f64) * (*a as f64);
        cpu_max = cpu_max.max(a.abs());
    }
    let count = cpu.len() as f64;
    Diff {
        max_abs,
        mean_abs: (sum_abs / count) as f32,
        rel_l2: if ref_sq > 0.0 {
            (sum_sq.sqrt() / ref_sq.sqrt()) as f32
        } else {
            0.0
        },
        cpu_max,
    }
}

fn print_field(name: &str, d: &Diff) {
    println!(
        "  {name}: cpu max {:.6e} | max abs {:.6e} | mean abs {:.6e} | relative L2 {:.6e}",
        d.cpu_max, d.max_abs, d.mean_abs, d.rel_l2
    );
}

/// Runs both solvers on the shared fixture and returns the field metrics.
fn run_case(gpu: HeadlessGpu, fast_projection: bool, steps: u32) -> Vec<(&'static str, Diff)> {
    let grid = grid();
    let params = params(fast_projection);
    let (cpu_initial, fuel) = fixture(grid);
    let gpu_initial = cpu_initial.clone();

    let mut cpu = CpuSolver::with_threads(grid, 1).expect("CPU solver");
    let mut gpu_solver = GpuSolver::new(gpu.device, gpu.queue, grid).expect("GPU solver");
    cpu.fuel_mut().copy_from_slice(&fuel);
    gpu_solver.upload_fuel(&fuel).expect("upload GPU fuel");

    let mut cpu_volume = cpu_initial;
    let mut gpu_volume = gpu_initial;
    for step in 0..steps {
        cpu.step(&mut cpu_volume, &params).expect("CPU step");
        gpu_solver.step(&mut gpu_volume, &params).expect("GPU step");
        assert!(
            cpu_volume.density.iter().all(|v| v.is_finite())
                && gpu_volume.density.iter().all(|v| v.is_finite()),
            "non-finite density after step {step}"
        );
    }

    let gpu_fuel = gpu_solver.read_fuel().expect("GPU fuel readback");
    let gpu_pressure = gpu_solver.pressure().expect("GPU pressure readback");
    let cpu_fuel = cpu.fuel();
    let cpu_pressure = cpu.pressure();

    // Flatten velocity components so the comparison is one metric over the
    // same cells for every field.
    let flatten = |volume: &Volume, axis: usize| -> Vec<f32> {
        volume.velocity.iter().map(|v| v[axis]).collect()
    };
    let fields = vec![
        ("density", diff(&cpu_volume.density, &gpu_volume.density)),
        (
            "temperature",
            diff(&cpu_volume.temperature, &gpu_volume.temperature),
        ),
        (
            "velocity_x",
            diff(&flatten(&cpu_volume, 0), &flatten(&gpu_volume, 0)),
        ),
        (
            "velocity_y",
            diff(&flatten(&cpu_volume, 1), &flatten(&gpu_volume, 1)),
        ),
        (
            "velocity_z",
            diff(&flatten(&cpu_volume, 2), &flatten(&gpu_volume, 2)),
        ),
        ("fuel", diff(cpu_fuel, &gpu_fuel)),
        ("pressure", diff(cpu_pressure, &gpu_pressure)),
    ];
    println!(
        "parity fixture: {}^3, {steps} steps, substeps {}, fast_projection {fast_projection}, pressure_iterations {}, CPU threads 1",
        grid.size[0], params.substeps, params.pressure_iterations
    );
    for (name, d) in &fields {
        print_field(name, d);
    }
    fields
}

fn check_bounds(fields: &[(&str, Diff)]) {
    let by_name = |name: &str| fields.iter().find(|(n, _)| *n == name).unwrap().1.clone();
    // Density, temperature and velocity keep the same 1e-3 bound as gpu.rs;
    // fuel and pressure have their own measured bounds below because the two
    // paths do not use identical algorithms for pressure (see doc comment).
    for name in [
        "density",
        "temperature",
        "velocity_x",
        "velocity_y",
        "velocity_z",
    ] {
        let d = by_name(name);
        assert!(
            d.max_abs <= 1.0e-3,
            "{name} max abs {} is above 1e-3",
            d.max_abs
        );
    }
    let fuel_diff = by_name("fuel");
    assert!(
        fuel_diff.max_abs <= 1.0e-6,
        "fuel max abs {} is above 1e-6",
        fuel_diff.max_abs
    );
    let pressure_diff = by_name("pressure");
    assert!(
        pressure_diff.max_abs <= 1.0e-5,
        "pressure max abs {} is above 1e-5",
        pressure_diff.max_abs
    );
}

fn gpu_for_test() -> Option<HeadlessGpu> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    openember_gpu::test_support::ensure_adapter();
    match headless() {
        Ok(gpu) => Some(gpu),
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            println!("      the parity test did not run and did not pass");
            None
        }
    }
}

#[test]
fn desktop_gpu_solver_matches_cpu_reference_on_the_shared_fixture() {
    let Some(gpu) = gpu_for_test() else {
        return;
    };
    println!(
        "adapter: {} | {:?} | {:?}",
        gpu.adapter_info.name, gpu.adapter_info.backend, gpu.adapter_info.device_type
    );
    let fields = run_case(gpu, false, 20);
    check_bounds(&fields);
}

#[test]
fn desktop_gpu_solver_matches_cpu_reference_on_the_fast_projection_path() {
    let Some(gpu) = gpu_for_test() else {
        return;
    };
    println!(
        "adapter: {} | {:?} | {:?}",
        gpu.adapter_info.name, gpu.adapter_info.backend, gpu.adapter_info.device_type
    );
    let fields = run_case(gpu, true, 20);
    check_bounds(&fields);
}
