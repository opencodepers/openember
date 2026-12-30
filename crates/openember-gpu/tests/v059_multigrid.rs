//! v0.59.0 GPU pressure checks for issues #60 and #61:
//! - an odd sweep count keeps its last sweep in pressure[0] (multigrid.wgsl);
//! - the corrected residual restriction, h^2 scale and open-top prolongation
//!   in multigrid.wgsl lower the residual across repeated V-cycles and stay
//!   stable.

use openember_core::{Grid, SimParams};
use openember_gpu::{GpuSolver, headless};

fn grid() -> Grid {
    Grid {
        size: [32, 32, 32],
        cell_size: 0.05,
    }
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        projection_relax: 1.0,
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
                // A non-zero mean plus a gentle tilt so every level has work.
                values[x + n * (y + n * z)] = blob * (1.2 + 0.35 * (y as f32 / n as f32)) - 0.02;
            }
        }
    }
    values
}

/// The largest absolute presssure residual `-(rhs + (6p - sum))` with clamped
/// x/z/bottom neighbours and zero pressure above the open top.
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

#[test]
fn fast_projection_keeps_the_pressure_of_an_odd_sweep_count() {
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
    let rhs = rhs();
    let zeros = vec![0.0f32; rhs.len()];
    solver.load_pressure(&rhs, &zeros).expect("upload");
    // The Fast preset: 6 iterations and relaxation 1.0 select one sweep.
    let p = SimParams {
        pressure_iterations: 6,
        projection_relax: 1.0,
        fast_projection: true,
        ..params()
    };
    assert_eq!(openember_core::level_sweeps(6, 1.0), 1);
    solver.projection_once(&p).expect("projection");
    let pressure = solver.pressure().expect("read pressure");
    let nonzero = pressure.iter().filter(|value| **value != 0.0).count();
    let max = peak(&pressure);
    println!("MEASURE gpu_fast_sweeps=1 pressure_nonzero_cells={nonzero} pressure_max={max:.6e}");
    assert!(pressure.iter().all(|value| value.is_finite()));
    assert!(
        nonzero > 0 && max > 1.0e-6,
        "the single fast sweep was dropped: {nonzero} cells, peak {max:e}"
    );
}

#[test]
fn multigrid_vcycles_drop_the_residual_and_stay_stable() {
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
    let rhs = rhs();
    let zeros = vec![0.0f32; rhs.len()];
    solver.load_pressure(&rhs, &zeros).expect("upload");
    solver.set_pressure_warm_start(true);
    let p = params();
    let mut residuals = Vec::new();
    let mut maxima = Vec::new();
    for cycle in 1..=8 {
        solver.projection_once(&p).expect("projection");
        let pressure = solver.pressure().expect("read pressure");
        let residual = residual_max(&pressure, &rhs);
        let max = peak(&pressure);
        println!(
            "MEASURE gpu_multigrid cycle={cycle} residual={residual:.6e} pressure_max={max:.6e}"
        );
        assert!(
            pressure.iter().all(|value| value.is_finite()),
            "pressure is not finite after cycle {cycle}"
        );
        assert!(max < 1.0e5, "pressure blew up after cycle {cycle}: {max:e}");
        residuals.push(residual);
        maxima.push(max);
    }
    let first = residuals[0];
    let last = residuals[residuals.len() - 1];
    assert!(
        first.is_finite() && last.is_finite(),
        "residual is not finite: {residuals:?}"
    );
    assert!(
        last < first,
        "multigrid residual grew over 8 cycles: {first:e} -> {last:e}"
    );
    assert!(
        residuals.iter().all(|value| *value <= first * 4.0),
        "multigrid residual diverged: {residuals:?}"
    );
    // TEMPORARY measurement dump; reverted before merge.
    if residuals.len() == 8 {
        panic!("MEASURE_DUMP residuals={residuals:?} maxima={maxima:?}");
    }
}
