//! v0.64.0 item 3: GPU residual readback and early exit for
//! `pressure_tolerance` on the fast single-level projection.
//!
//! The tolerance rule matches the CPU path: a positive tolerance measures the
//! largest absolute residual after each sweep and stops when it is at or below
//! the tolerance; zero never stops early and runs the full configured budget.

use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

fn grid() -> Grid {
    Grid {
        size: [32, 32, 32],
        cell_size: 0.05,
    }
}

fn params(fast_projection: bool, pressure_tolerance: f32) -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 128,
        projection_relax: 1.0,
        fast_projection,
        pressure_tolerance,
        ..SimParams::default()
    }
}

/// A smooth right-hand side with a blob, like a rising plume's divergence.
fn rhs() -> Vec<f32> {
    let n = 32usize;
    let mut values = vec![0.0f32; n * n * n];
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let xf = x as f32 - 15.5;
                let yf = y as f32 - 11.0;
                let zf = z as f32 - 15.5;
                let r2 = xf * xf + yf * yf * 0.6 + zf * zf;
                let blob = (-r2 / 28.0).exp();
                values[x + n * (y + n * z)] = blob * (1.2 + 0.35 * (y as f32 / n as f32)) - 0.02;
            }
        }
    }
    values
}

/// The largest absolute presssure residual `-(rhs + (6p - sum))` with clamped
/// x/z/bottom neighbours and zero pressure above the open top. This mirrors the
/// CPU `residual_max` and the WGSL residual pass.
fn residual_max(pressure: &[f32], rhs: &[f32]) -> f32 {
    let n = 32usize;
    let sy = n;
    let sz = n * n;
    let mut max = 0.0f32;
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let i = x + sy * y + sz * z;
                let xm = if x > 0 { i - 1 } else { i };
                let xp = if x + 1 < n { i + 1 } else { i };
                let ym = if y > 0 { i - sy } else { i };
                let yp = if y + 1 < n { pressure[i + sy] } else { 0.0 };
                let zm = if z > 0 { i - sz } else { i };
                let zp = if z + 1 < n { i + sz } else { i };
                let sum =
                    pressure[xm] + pressure[xp] + pressure[ym] + yp + pressure[zm] + pressure[zp];
                let residual = -(rhs[i] + (6.0 * pressure[i] - sum));
                if residual.is_finite() {
                    max = max.max(residual.abs());
                } else {
                    return f32::INFINITY;
                }
            }
        }
    }
    max
}

fn peak(values: &[f32]) -> f32 {
    values.iter().fold(0.0f32, |m, value| m.max(value.abs()))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0e-4 * a.abs().max(b.abs()).max(1.0)
}

fn zeros() -> Vec<f32> {
    vec![0.0f32; 32 * 32 * 32]
}

fn seeded() -> Volume {
    let cells = 32usize.pow(3);
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..32usize {
        for y in 0..32usize {
            for x in 0..32usize {
                let i = x + 32 * (y + 32 * z);
                let inside = (8..24).contains(&x) && (8..24).contains(&y) && (4..20).contains(&z);
                if inside {
                    volume.density[i] = 0.6;
                    volume.temperature[i] = 0.5;
                    volume.velocity[i] = [0.05, 0.02, 0.06];
                }
            }
        }
    }
    volume
}

#[test]
fn gpu_fast_tolerance_stops_early_and_zero_runs_full_budget() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let rhs = rhs();
    let zeros = zeros();

    let mut early =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver builds");
    early.load_pressure(&rhs, &zeros).expect("upload");
    early
        .projection_once(&params(true, 1.0e30))
        .expect("projection");
    let early_pressure = early.pressure().expect("read pressure");
    let early_host = residual_max(&early_pressure, &rhs);
    println!(
        "MEASURE gpu_tolerance=huge sweeps={} reported={:.6e} host={:.6e}",
        early.pressure_sweeps(),
        early.pressure_residual(),
        early_host
    );
    assert_eq!(
        early.pressure_sweeps(),
        1,
        "a huge tolerance stops after the first sweep check"
    );
    assert!(early_host.is_finite() && early_host <= 1.0e30);
    assert!(close(early.pressure_residual(), early_host));
    assert!(peak(&early_pressure) > 1.0e-6);

    let mut full =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver builds");
    full.load_pressure(&rhs, &zeros).expect("upload");
    full.projection_once(&params(true, 0.0))
        .expect("projection");
    let full_pressure = full.pressure().expect("read pressure");
    println!(
        "MEASURE gpu_tolerance=zero sweeps={} reported={:.6e}",
        full.pressure_sweeps(),
        full.pressure_residual()
    );
    assert_eq!(
        full.pressure_sweeps(),
        8,
        "a zero tolerance runs every configured sweep"
    );
    assert_eq!(full.pressure_residual(), 0.0);
    assert!(
        early_pressure
            .iter()
            .zip(&full_pressure)
            .any(|(a, b)| a != b),
        "early exit must leave a different pressure than the full sweep budget"
    );
}

#[test]
fn gpu_fast_tolerance_matches_the_host_residual_and_stops_at_the_threshold() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let rhs = rhs();
    let tolerance = 1.21f32;
    let mut solver =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver builds");
    solver.load_pressure(&rhs, &zeros()).expect("upload");
    solver
        .projection_once(&params(true, tolerance))
        .expect("projection");
    let pressure = solver.pressure().expect("read pressure");
    let host = residual_max(&pressure, &rhs);
    let reported = solver.pressure_residual();
    let sweeps = solver.pressure_sweeps();
    println!(
        "MEASURE gpu_tolerance={tolerance} sweeps={sweeps} reported={reported:.6e} host={host:.6e}"
    );
    assert_eq!(
        sweeps, 2,
        "tolerance 1.21 must stop after the second sweep check"
    );
    assert!(close(reported, host), "reported {reported} != host {host}");
    assert!(
        host <= tolerance,
        "the last measured residual {host} is above the tolerance {tolerance}"
    );
    // The sweep count is the first one whose residual reached the tolerance:
    // one sweep from zero must still be above it when more than one ran.
    // One sweep from zero is the first check point; if the solve took more
    // than one sweep, that first residual was necessarily above tolerance.
    if sweeps > 1 {
        let mut one =
            GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver builds");
        one.load_pressure(&rhs, &zeros()).expect("upload");
        let mut p = params(true, 0.0);
        p.pressure_iterations = 6; // level_sweeps(6, 1.0) == 1
        one.projection_once(&p).expect("projection");
        let one_pressure = one.pressure().expect("read pressure");
        let one_residual = residual_max(&one_pressure, &rhs);
        assert!(
            one_residual > tolerance,
            "early stop after {sweeps} sweeps but one sweep already had residual {one_residual}"
        );
    }
}

#[test]
fn gpu_fast_tolerance_runs_inside_device_steps_and_reports_sweeps() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let mut solver =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver builds");
    let mut volume = seeded();
    solver
        .step(&mut volume, &params(false, 0.05))
        .expect("step");
    assert_eq!(
        solver.pressure_sweeps(),
        0,
        "the V-cycle path does not report fast sweeps"
    );

    let mut p = params(true, 1.0e30);
    p.substeps = 2;
    solver.step(&mut volume, &p).expect("step");
    println!(
        "MEASURE gpu_device_step_tolerance=huge substeps=2 sweeps={} residual={:.6e}",
        solver.pressure_sweeps(),
        solver.pressure_residual()
    );
    assert_eq!(
        solver.pressure_sweeps(),
        2,
        "one early-exited sweep per substep"
    );
    assert!(solver.pressure_residual().is_finite() && solver.pressure_residual() <= 1.0e30);
    assert!(
        volume
            .velocity
            .iter()
            .all(|v| v.iter().all(|c| c.is_finite()))
    );
    assert!(
        volume
            .density
            .iter()
            .chain(&volume.temperature)
            .all(|v| v.is_finite())
    );

    let mut zero = params(true, 0.0);
    zero.substeps = 2;
    solver.step(&mut volume, &zero).expect("step");
    println!(
        "MEASURE gpu_device_step_tolerance=zero substeps=2 sweeps={}",
        solver.pressure_sweeps()
    );
    assert_eq!(solver.pressure_sweeps(), 16);
    assert_eq!(solver.pressure_residual(), 0.0);
}

#[test]
fn gpu_fast_tolerance_matches_the_host_residual_with_pressure_slabs() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let rhs = rhs();
    let mut solver =
        GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid(), 64 * 1024)
            .expect("solver builds");
    assert!(solver.pressure_slabs() > 1, "the limit must split pressure");
    solver.load_pressure(&rhs, &zeros()).expect("upload");
    solver
        .projection_once(&params(true, 1.21))
        .expect("projection");
    let pressure = solver.pressure().expect("read pressure");
    let host = residual_max(&pressure, &rhs);
    println!(
        "MEASURE gpu_tolerance=1.21 slabs={} sweeps={} reported={:.6e} host={:.6e}",
        solver.pressure_slabs(),
        solver.pressure_sweeps(),
        solver.pressure_residual(),
        host
    );
    assert!(pressure.iter().all(|value| value.is_finite()));
    assert!(close(solver.pressure_residual(), host));
    assert_eq!(solver.pressure_sweeps(), 2);
    assert!(host <= 1.21);
}
