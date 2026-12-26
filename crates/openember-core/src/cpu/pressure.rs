//! Recursive multigrid pressure projection.
//!
//! Each level smooths with red-black Jacobi (two pre, two post), restricts the
//! residual, solves the next level recursively and prolongs the error back.
//! Red-black passes touch one colour at a time, so a slab split is safe and
//! deterministic: every cell writes only its own output.

use super::Dims;
use super::pool::Pool;

/// Largest divergence, in grid units, that the solver accepts.
const MAX_DIVERGENCE: f32 = 1.0e4;
/// Largest pressure, in grid units, that one iteration may produce.
const MAX_PRESSURE: f32 = 1.0e6;
/// Coarsest grid size; recursion stops at or below this on every axis.
const COARSEST: u32 = 4;
/// Jacobi sweeps before and after the coarse correction at every level.
const SWEEPS: u32 = 2;

/// One preallocated multigrid level.
pub(crate) struct PressureLevel {
    /// Grid dimensions of this level.
    pub(crate) dims: Dims,
    /// Current pressure guess.
    pub(crate) pressure: Vec<f32>,
    /// Second pressure buffer.
    pub(crate) next: Vec<f32>,
    /// Restricted right-hand side (unused at level 0).
    pub(crate) rhs: Vec<f32>,
}

impl PressureLevel {
    /// Builds the levels from `dims` down to at most `COARSEST` per axis.
    pub(crate) fn build(dims: Dims) -> Vec<Self> {
        let mut levels = Vec::new();
        let mut current = dims;
        loop {
            let cells = current.cells();
            levels.push(Self {
                dims: current,
                pressure: vec![0.0; cells],
                next: vec![0.0; cells],
                rhs: vec![0.0; cells],
            });
            if current.nx <= COARSEST as usize
                && current.ny <= COARSEST as usize
                && current.nz <= COARSEST as usize
            {
                break;
            }
            current = current.coarse();
        }
        levels
    }
}

/// Makes `velocity` divergence free with a recursive V-cycle.
///
/// Grid units are used inside the solve: `k` is `dt / cell_size`, so the
/// velocity becomes a displacement of cells per substep. Solid walls use a
/// zero normal velocity and a zero normal pressure gradient. The top uses a
/// zero pressure and an open outflow.
/// Makes `velocity` divergence free, with a relaxation per Jacobi sweep.
#[allow(clippy::too_many_arguments)]
pub(crate) fn project_with_relax(
    velocity: &mut [[f32; 3]],
    grid_velocity: &mut [[f32; 3]],
    divergence: &mut [f32],
    levels: &mut [PressureLevel],
    d: &Dims,
    iterations: u32,
    relax: f32,
    k: f32,
    pool: &Pool,
) {
    let coarse_sweeps = if iterations <= 2 { 1 } else { SWEEPS };
    compute_divergence(velocity, grid_velocity, divergence, d, k, pool);
    levels[0].pressure.fill(0.0);
    vcycle(levels, 0, divergence, SWEEPS, coarse_sweeps, relax, pool);
    subtract_gradient(
        velocity,
        grid_velocity,
        &levels[0].pressure,
        d,
        1.0 / k,
        pool,
    );
}

#[allow(clippy::too_many_arguments)]
fn vcycle(
    levels: &mut [PressureLevel],
    level: usize,
    divergence: &[f32],
    root_sweeps: u32,
    coarse_sweeps: u32,
    relax: f32,
    pool: &Pool,
) {
    let last = levels.len() - 1;
    let sweeps = if level == 0 {
        root_sweeps
    } else {
        coarse_sweeps
    };
    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, sweeps, relax, pool);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, sweeps, relax, pool);
    }

    if level < last {
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let fine = &current[level];
            let rhs = if level == 0 { divergence } else { &fine.rhs };
            restrict_residual(
                &fine.pressure,
                rhs,
                &mut rest[0].rhs,
                &fine.dims,
                &rest[0].dims,
                pool,
            );
        }
        levels[level + 1].pressure.fill(0.0);
        vcycle(
            levels,
            level + 1,
            divergence,
            root_sweeps,
            coarse_sweeps,
            relax,
            pool,
        );
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let fine = &mut current[level];
            let coarse = &rest[0];
            prolong_add(
                &mut fine.pressure,
                &coarse.pressure,
                &fine.dims,
                &coarse.dims,
                pool,
            );
        }
    }

    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, sweeps, relax, pool);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, sweeps, relax, pool);
    }
}

#[allow(clippy::too_many_arguments)]
fn smooth(
    pressure: &mut [f32],
    next: &mut [f32],
    rhs: &[f32],
    d: Dims,
    sweeps: u32,
    relax: f32,
    pool: &Pool,
) {
    for sweep in 0..sweeps {
        if sweep.is_multiple_of(2) {
            jacobi(pressure, next, rhs, &d, relax, pool);
        } else {
            jacobi(next, pressure, rhs, &d, relax, pool);
        }
    }
}

fn compute_divergence(
    velocity: &[[f32; 3]],
    w: &mut [[f32; 3]],
    divergence: &mut [f32],
    d: &Dims,
    k: f32,
    pool: &Pool,
) {
    parallel_rows2(d, w, divergence, pool, |z_start, w, divergence| {
        let rows = w.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let scaled = [velocity[i][0] * k, velocity[i][1] * k, velocity[i][2] * k];
                    w[(z - z_start) * d.sz + y * d.sy + x] = if scaled[0].is_finite()
                        && scaled[1].is_finite()
                        && scaled[2].is_finite()
                    {
                        scaled
                    } else {
                        [0.0; 3]
                    };

                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };
                    let ym = if y > 0 { i - d.sy } else { i };
                    let yp = if y + 1 < d.ny { i + d.sy } else { i };
                    let yd = if y > 0 && y + 1 < d.ny { 0.5 } else { 1.0 };
                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };

                    let value = ((velocity[xp][0] - velocity[xm][0]) * xd
                        + (velocity[yp][1] - velocity[ym][1]) * yd
                        + (velocity[zp][2] - velocity[zm][2]) * zd)
                        * k;
                    divergence[(z - z_start) * d.sz + y * d.sy + x] = if value.is_finite() {
                        value.clamp(-MAX_DIVERGENCE, MAX_DIVERGENCE)
                    } else {
                        0.0
                    };
                }
            }
        }
    });
}

/// Red-black Jacobi: each colour writes only its own cells and reads the old
/// pressure, so two colours fill the next buffer without a race.
fn jacobi(pressure: &[f32], next: &mut [f32], rhs: &[f32], d: &Dims, relax: f32, pool: &Pool) {
    // A relaxation below one keeps the sweep from overshooting; one is the
    // plain sweep. Pick the inner loop once per call instead of per cell; the
    // arithmetic is the same either way.
    if relax < 1.0 {
        jacobi_impl::<true>(pressure, next, rhs, d, relax, pool);
    } else {
        jacobi_impl::<false>(pressure, next, rhs, d, relax, pool);
    }
}

#[inline(always)]
fn jacobi_impl<const RELAXED: bool>(
    pressure: &[f32],
    next: &mut [f32],
    rhs: &[f32],
    d: &Dims,
    relax: f32,
    pool: &Pool,
) {
    let (nx, ny, nz) = (d.nx, d.ny, d.nz);
    let (sy, sz) = (d.sy, d.sz);
    // Both colours read the old pressure and write disjoint cells of `next`,
    // so one slab loop fills both and pays one dispatch per sweep.
    parallel_rows(d, next, pool, |z_start, out| {
        let rows = out.len() / sz;
        for local in 0..rows {
            let z = z_start + local;
            let row = local * sz;
            for y in 0..ny {
                let base = row + y * sy;
                // Neighbours are read from the whole-grid pressure and
                // right-hand side, so index those with the global z.
                let global = z * sz + y * sy;
                let has_y_plus = y + 1 < ny;
                let start_red = ((y + z) & 1) & 1;
                for color in 0..2usize {
                    let start = start_red ^ color;
                    for x in (start..nx).step_by(2) {
                        let i = global + x;
                        let xm = if x > 0 { i - 1 } else { i };
                        let xp = if x + 1 < nx { i + 1 } else { i };
                        let ym = if y > 0 { i - sy } else { i };
                        let yp = if has_y_plus { pressure[i + sy] } else { 0.0 };
                        let zm = if z > 0 { i - sz } else { i };
                        let zp = if z + 1 < nz { i + sz } else { i };
                        let sum = pressure[xm]
                            + pressure[xp]
                            + pressure[ym]
                            + yp
                            + pressure[zm]
                            + pressure[zp];
                        let mut value = (sum - rhs[i]) / 6.0;
                        if RELAXED {
                            let old = pressure[i];
                            value = old + relax * (value - old);
                        }
                        out[base + x] = if value.is_finite() {
                            value.clamp(-MAX_PRESSURE, MAX_PRESSURE)
                        } else {
                            0.0
                        };
                    }
                }
            }
        }
    });
}

fn restrict_residual(
    pressure: &[f32],
    rhs: &[f32],
    coarse: &mut [f32],
    d: &Dims,
    c: &Dims,
    pool: &Pool,
) {
    parallel_rows(c, coarse, pool, |z_start, out| {
        let rows = out.len() / c.sz;
        for local in 0..rows {
            let cz = z_start + local;
            for cy in 0..c.ny {
                for cx in 0..c.nx {
                    let mut sum = 0.0;
                    let mut count = 0.0;
                    for dz in 0..2 {
                        let z = cz * 2 + dz;
                        if z >= d.nz {
                            continue;
                        }
                        for dy in 0..2 {
                            let y = cy * 2 + dy;
                            if y >= d.ny {
                                continue;
                            }
                            for dx in 0..2 {
                                let x = cx * 2 + dx;
                                if x >= d.nx {
                                    continue;
                                }
                                let i = d.index(x, y, z);
                                let xm = if x > 0 { i - 1 } else { i };
                                let xp = if x + 1 < d.nx { i + 1 } else { i };
                                let ym = if y > 0 { i - d.sy } else { i };
                                let yp = if y + 1 < d.ny {
                                    pressure[i + d.sy]
                                } else {
                                    0.0
                                };
                                let zm = if z > 0 { i - d.sz } else { i };
                                let zp = if z + 1 < d.nz { i + d.sz } else { i };
                                let applied = 6.0 * pressure[i]
                                    - (pressure[xm]
                                        + pressure[xp]
                                        + pressure[ym]
                                        + yp
                                        + pressure[zm]
                                        + pressure[zp]);
                                sum += rhs[i] - applied;
                                count += 1.0;
                            }
                        }
                    }
                    out[(cz - z_start) * c.sz + cy * c.sy + cx] = sum / count;
                }
            }
        }
    });
}

fn prolong_add(pressure: &mut [f32], coarse: &[f32], d: &Dims, c: &Dims, pool: &Pool) {
    // The interpolation weights depend only on the axis, so build the three
    // tables once per call instead of per cell.
    let weights = |count: usize, target: usize| -> Vec<(usize, usize, f32)> {
        (0..target)
            .map(|position| {
                let g = position as f32 * 0.5 - 0.25;
                let low = g.floor();
                let high = low + 1.0;
                let t = (g - low).clamp(0.0, 1.0);
                let low = (low.max(0.0) as usize).min(count - 1);
                let high = (high.max(0.0) as usize).min(count - 1);
                (low, high, t)
            })
            .collect()
    };
    let wx = weights(c.nx, d.nx);
    let wy = weights(c.ny, d.ny);
    let wz = weights(c.nz, d.nz);
    parallel_rows(d, pressure, pool, |z_start, out| {
        let rows = out.len() / d.sz;
        let (sy, sz) = (d.sy, d.sz);
        for local in 0..rows {
            let z = z_start + local;
            let (z0, z1, tz) = wz[z];
            let z0 = z0 * c.sz;
            let z1 = z1 * c.sz;
            for (y, &(y0, y1, ty)) in wy.iter().enumerate() {
                let y0 = y0 * c.sy;
                let y1 = y1 * c.sy;
                let row = (z - z_start) * sz + y * sy;
                for (x, &(x0, x1, tx)) in wx.iter().enumerate() {
                    let s0 = coarse[z0 + y0 + x0];
                    let s1 = coarse[z0 + y0 + x1];
                    let c00 = s0 * (1.0 - tx) + s1 * tx;
                    let s2 = coarse[z0 + y1 + x0];
                    let s3 = coarse[z0 + y1 + x1];
                    let c10 = s2 * (1.0 - tx) + s3 * tx;
                    let s4 = coarse[z1 + y0 + x0];
                    let s5 = coarse[z1 + y0 + x1];
                    let c01 = s4 * (1.0 - tx) + s5 * tx;
                    let s6 = coarse[z1 + y1 + x0];
                    let s7 = coarse[z1 + y1 + x1];
                    let c11 = s6 * (1.0 - tx) + s7 * tx;
                    let c0 = c00 * (1.0 - ty) + c10 * ty;
                    let c1 = c01 * (1.0 - ty) + c11 * ty;
                    out[row + x] += c0 * (1.0 - tz) + c1 * tz;
                }
            }
        }
    });
}

fn subtract_gradient(
    velocity: &mut [[f32; 3]],
    w: &[[f32; 3]],
    pressure: &[f32],
    d: &Dims,
    inverse: f32,
    pool: &Pool,
) {
    parallel_rows(d, velocity, pool, |z_start, out| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };
                    let ym = if y > 0 { i - d.sy } else { i };
                    let (yp, yd) = if y + 1 == d.ny {
                        (0.0, 1.0)
                    } else {
                        (pressure[i + d.sy], if y > 0 { 0.5 } else { 1.0 })
                    };
                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };
                    let gradient = [
                        (pressure[xp] - pressure[xm]) * xd,
                        (yp - pressure[ym]) * yd,
                        (pressure[zp] - pressure[zm]) * zd,
                    ];
                    let corrected = [
                        (w[i][0] - gradient[0]) * inverse,
                        (w[i][1] - gradient[1]) * inverse,
                        (w[i][2] - gradient[2]) * inverse,
                    ];
                    out[(z - z_start) * d.sz + y * d.sy + x] = if corrected[0].is_finite()
                        && corrected[1].is_finite()
                        && corrected[2].is_finite()
                    {
                        corrected
                    } else {
                        [0.0; 3]
                    };
                }
            }
        }
    });
}

/// Runs `body` over contiguous z slabs. Every slab writes a disjoint range of
/// `out`, so the result does not depend on the thread count.
fn parallel_rows<T: Copy + Default + Send>(
    d: &Dims,
    out: &mut [T],
    pool: &Pool,
    body: impl Fn(usize, &mut [T]) + Sync,
) {
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        body(0, out);
        return;
    }
    let rows = d.nz.div_ceil(threads.saturating_mul(4)).max(1);
    let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
    for (index, slab) in out.chunks_mut(rows * d.sz).enumerate() {
        let body = &body;
        jobs.push(Box::new(move || body(index * rows, slab)));
    }
    pool.run(jobs);
}

/// The same split for two outputs that share one z-slab range.
fn parallel_rows2<A: Copy + Default + Send, B: Copy + Default + Send>(
    d: &Dims,
    first: &mut [A],
    second: &mut [B],
    pool: &Pool,
    body: impl Fn(usize, &mut [A], &mut [B]) + Sync,
) {
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        body(0, first, second);
        return;
    }
    let rows = d.nz.div_ceil(threads.saturating_mul(4)).max(1);
    let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
    let mut first_chunks = first.chunks_mut(rows * d.sz);
    let mut second_chunks = second.chunks_mut(rows * d.sz);
    let mut index = 0usize;
    while let (Some(a), Some(b)) = (first_chunks.next(), second_chunks.next()) {
        let body = &body;
        let start = index * rows;
        jobs.push(Box::new(move || body(start, a, b)));
        index += 1;
    }
    pool.run(jobs);
}
