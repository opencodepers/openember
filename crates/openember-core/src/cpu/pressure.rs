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
    /// Prolongation weights along x, y and z from the next coarser level.
    weights_x: Vec<(usize, usize, f32)>,
    weights_y: Vec<(usize, usize, f32)>,
    weights_z: Vec<(usize, usize, f32)>,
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
                weights_x: Vec::new(),
                weights_y: Vec::new(),
                weights_z: Vec::new(),
            });
            // Coarsen until every axis is small. A one-cell axis stays one
            // cell, and the restriction weights each axis by its own
            // fine/coarse spacing ratio squared, so long axes on thin shaped
            // grids can keep coarsening without the old blanket x4 factor
            // (issue #61 follow-up, v0.64.0 item 4).
            if current.nx <= COARSEST as usize
                && current.ny <= COARSEST as usize
                && current.nz <= COARSEST as usize
            {
                break;
            }
            current = current.coarse();
        }
        // The interpolation weights depend only on the two level sizes, so
        // build them once here instead of on every prolongation.
        for index in 0..levels.len().saturating_sub(1) {
            let fine = levels[index].dims;
            let coarse = levels[index + 1].dims;
            levels[index].weights_x = prolong_weights(coarse.nx, fine.nx);
            levels[index].weights_y = prolong_weights(coarse.ny, fine.ny);
            levels[index].weights_z = prolong_weights(coarse.nz, fine.nz);
        }
        levels
    }
}

/// Weights of one prolongation axis: low index, high index and blend.
fn prolong_weights(count: usize, target: usize) -> Vec<(usize, usize, f32)> {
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
}

/// Options for the CPU pressure projection.
///
/// The default (`warm_start` off, `tolerance` zero, one cycle) is the exact
/// fixed-sweep solve every release before 0.39.0 ran. Turning warm start on
/// keeps the previous pressure as the starting guess; a positive tolerance
/// runs further V-cycles up to `max_cycles` until the largest pressure
/// residual is at or below the tolerance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PressureOptions {
    pub warm_start: bool,
    pub tolerance: f32,
    pub max_cycles: u32,
    /// Fast path: single-level warm-started Jacobi with an early exit when the
    /// largest pressure residual is at or below the tolerance. Skips the
    /// coarse levels; off keeps the recursive V-cycle path.
    pub fast: bool,
}

impl Default for PressureOptions {
    fn default() -> Self {
        Self {
            warm_start: false,
            tolerance: 0.0,
            max_cycles: 1,
            fast: false,
        }
    }
}

/// What one projection did: V-cycles run and the final residual when the
/// convergence control measured it (zero otherwise).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PressureOutcome {
    pub cycles: u32,
    pub residual: f32,
    /// Single-level fast sweeps that ran; zero on the V-cycle path.
    pub fast_sweeps: u32,
}

/// Makes `velocity` divergence free with a recursive V-cycle.
///
/// Grid units are used inside the solve: `k` is `dt / cell_size`, so the
/// velocity becomes a displacement of cells per substep. Solid walls use a
/// zero normal velocity and a zero normal pressure gradient. The top uses a
/// zero pressure and an open outflow.
///
/// Makes `velocity` divergence free, with a relaxation per Jacobi sweep.
/// With [`PressureOptions::default`] this is the fixed-sweep path and gives
/// the same numbers as before; the options add an opt-in warm start and a
/// residual-driven cycle limit.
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
    options: PressureOptions,
) -> PressureOutcome {
    let sweeps = crate::level_sweeps(iterations, relax).clamp(1, 8);
    // One or two iterations keep the pre-0.45 one coarse sweep, so the
    // low-iteration path used by the physics tests stays bit-identical.
    let coarse_sweeps = if iterations <= 2 { 1 } else { sweeps };
    compute_divergence(velocity, grid_velocity, divergence, d, k, pool);
    let max_cycles = options.max_cycles.max(1);
    let measure = options.tolerance > 0.0;
    if options.fast {
        // Fast projection: one level only (no coarse recursion), warm-started
        // from the previous substep pressure, up to `sweeps` red-black Jacobi
        // sweeps, stopping early when the residual reaches the tolerance.
        let mut residual = 0.0f32;
        let mut fast_sweeps = 0u32;
        for _ in 0..sweeps.max(1) {
            let PressureLevel {
                dims,
                pressure,
                next,
                ..
            } = &mut levels[0];
            smooth(pressure, next, divergence, *dims, 1, relax, pool);
            fast_sweeps += 1;
            if measure {
                residual = residual_max(&levels[0].pressure, divergence, d);
                if residual <= options.tolerance {
                    break;
                }
            }
        }
        subtract_gradient(
            velocity,
            grid_velocity,
            &levels[0].pressure,
            d,
            1.0 / k,
            pool,
        );
        return PressureOutcome {
            cycles: 1,
            residual,
            fast_sweeps,
        };
    }
    if !options.warm_start {
        levels[0].pressure.fill(0.0);
        for level in levels.iter_mut().skip(1) {
            level.pressure.fill(0.0);
        }
    }
    let mut cycles = 0u32;
    let mut residual = 0.0f32;
    // Warm start keeps the fine-grid pressure from the previous frame, but
    // each V-cycle still starts its coarse correction from zero. Measured
    // convergence always clears the coarse levels so the residual falls.
    let clear_levels = !options.warm_start || measure;
    if !options.warm_start && !measure && max_cycles == 1 {
        vcycle(
            levels,
            0,
            divergence,
            sweeps,
            coarse_sweeps,
            relax,
            pool,
            clear_levels,
        );
        cycles = 1;
    } else {
        loop {
            vcycle(
                levels,
                0,
                divergence,
                sweeps,
                coarse_sweeps,
                relax,
                pool,
                clear_levels,
            );
            cycles += 1;
            if !measure {
                if cycles >= max_cycles {
                    break;
                }
                continue;
            }
            residual = residual_max(&levels[0].pressure, divergence, d);
            if residual <= options.tolerance || cycles >= max_cycles {
                break;
            }
        }
    }
    subtract_gradient(
        velocity,
        grid_velocity,
        &levels[0].pressure,
        d,
        1.0 / k,
        pool,
    );
    PressureOutcome {
        cycles,
        residual: if measure { residual } else { 0.0 },
        fast_sweeps: 0,
    }
}

/// Largest absolute pressure residual `rhs - A p` over the grid.
///
/// The stencil matches the Jacobi smoother: clamped x and z neighbours, a
/// zero pressure above the open top, and `rhs` at level 0 is the divergence.
fn residual_max(pressure: &[f32], rhs: &[f32], d: &Dims) -> f32 {
    let mut max = 0.0f32;
    for z in 0..d.nz {
        for y in 0..d.ny {
            for x in 0..d.nx {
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
                let sum =
                    pressure[xm] + pressure[xp] + pressure[ym] + yp + pressure[zm] + pressure[zp];
                // The smoother's fixed point is A p = -rhs with A p = 6p - sum, so the
                // residual of that equation is -rhs - (6p - sum).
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

#[allow(clippy::too_many_arguments)]
fn vcycle(
    levels: &mut [PressureLevel],
    level: usize,
    divergence: &[f32],
    root_sweeps: u32,
    coarse_sweeps: u32,
    relax: f32,
    pool: &Pool,
    clear_coarse: bool,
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
            ..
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
        if clear_coarse {
            levels[level + 1].pressure.fill(0.0);
        }
        vcycle(
            levels,
            level + 1,
            divergence,
            root_sweeps,
            coarse_sweeps,
            relax,
            pool,
            clear_coarse,
        );
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let PressureLevel {
                dims: fine_dims,
                pressure: fine_pressure,
                weights_x,
                weights_y,
                weights_z,
                ..
            } = &mut current[level];
            let coarse = &rest[0];
            prolong_add(
                fine_pressure,
                &coarse.pressure,
                fine_dims,
                &coarse.dims,
                weights_x,
                weights_y,
                weights_z,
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
            ..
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
    // An odd sweep count leaves the newest pressure in `next`. Copy it back
    // so later stages and callers always read the result of the last sweep.
    // Before v0.59.0 this was dropped (issue #60: Fast did nothing).
    if !sweeps.is_multiple_of(2) {
        pressure.copy_from_slice(next);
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

                    // The interior of the grid has every neighbour and a
                    // half-cell central difference on each axis. The branch is
                    // outside the arithmetic, so the value is the same as the
                    // boundary form below.
                    let value = if x > 0
                        && x + 1 < d.nx
                        && y > 0
                        && y + 1 < d.ny
                        && z > 0
                        && z + 1 < d.nz
                    {
                        ((velocity[i + 1][0] - velocity[i - 1][0]) * 0.5
                            + (velocity[i + d.sy][1] - velocity[i - d.sy][1]) * 0.5
                            + (velocity[i + d.sz][2] - velocity[i - d.sz][2]) * 0.5)
                            * k
                    } else {
                        let xm = if x > 0 { i - 1 } else { i };
                        let xp = if x + 1 < d.nx { i + 1 } else { i };
                        let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };
                        let ym = if y > 0 { i - d.sy } else { i };
                        let yp = if y + 1 < d.ny { i + d.sy } else { i };
                        let yd = if y > 0 && y + 1 < d.ny { 0.5 } else { 1.0 };
                        let zm = if z > 0 { i - d.sz } else { i };
                        let zp = if z + 1 < d.nz { i + d.sz } else { i };
                        let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };

                        ((velocity[xp][0] - velocity[xm][0]) * xd
                            + (velocity[yp][1] - velocity[ym][1]) * yd
                            + (velocity[zp][2] - velocity[zm][2]) * zd)
                            * k
                    };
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
fn jacobi_cell<const RELAXED: bool>(old: f32, neighbours: [f32; 6], rhs: f32, relax: f32) -> f32 {
    // Same order of operations as the reference loop: six neighbours in
    // x-, x+, y-, y+, z-, z+ order, then the divide and the finite clamp.
    let sum = neighbours[0]
        + neighbours[1]
        + neighbours[2]
        + neighbours[3]
        + neighbours[4]
        + neighbours[5];
    let mut value = (sum - rhs) / 6.0;
    if RELAXED {
        value = old + relax * (value - old);
    }
    if value.is_finite() {
        value.clamp(-MAX_PRESSURE, MAX_PRESSURE)
    } else {
        0.0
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
            for y in 0..ny {
                // Whole rows are sliced once. The old loop checked x > 0 and
                // x + 1 < nx for every cell; the interior now reads its
                // neighbours straight from the row, and x = 0 and x = nx - 1
                // are peeled below. The arithmetic is unchanged.
                let global = z * sz + y * sy;
                let pressure_row = &pressure[global..global + nx];
                let rhs_row = &rhs[global..global + nx];
                let ym_row = if y > 0 {
                    &pressure[global - sy..global - sy + nx]
                } else {
                    pressure_row
                };
                let yp_row = if y + 1 < ny {
                    &pressure[global + sy..global + sy + nx]
                } else {
                    pressure_row
                };
                let zm_row = if z > 0 {
                    &pressure[global - sz..global - sz + nx]
                } else {
                    pressure_row
                };
                let zp_row = if z + 1 < nz {
                    &pressure[global + sz..global + sz + nx]
                } else {
                    pressure_row
                };
                let top_open = y + 1 >= ny;
                let base = local * sz + y * sy;
                let out_row = &mut out[base..base + nx];

                macro_rules! store {
                    ($x:expr, $xm:expr, $xp:expr) => {{
                        let x = $x;
                        let yp = if top_open { 0.0 } else { yp_row[x] };
                        out_row[x] = jacobi_cell::<RELAXED>(
                            pressure_row[x],
                            [$xm, $xp, ym_row[x], yp, zm_row[x], zp_row[x]],
                            rhs_row[x],
                            relax,
                        );
                    }};
                }

                // Both colours read the old pressure row and write their own
                // cells of `out_row`, so one sequential pass fills the whole
                // row without the two colour loops. The arithmetic per cell is
                // unchanged.
                if nx == 1 {
                    store!(0, pressure_row[0], pressure_row[0]);
                } else {
                    store!(0, pressure_row[0], pressure_row[1]);
                    let mut x = 1;
                    while x + 1 < nx {
                        store!(x, pressure_row[x - 1], pressure_row[x + 1]);
                        x += 1;
                    }
                    let last = nx - 1;
                    store!(last, pressure_row[last - 1], pressure_row[last]);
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
    // Per-axis restriction factor: (fine cell / coarse cell)^2 for each
    // axis. A standard 2:1 coarsening gives 4 on every axis, matching the
    // issue #61 h^2 x4 rule. An axis that stays at one cell has ratio 1 and
    // factor 1, and an uneven axis gets its own factor instead of borrowing
    // the other axes' 4 (v0.64.0 item 4).
    let wx = (d.nx as f32 / c.nx as f32).powi(2);
    let wy = (d.ny as f32 / c.ny as f32).powi(2);
    let wz = (d.nz as f32 / c.nz as f32).powi(2);
    // Standard cubic levels keep the exact issue #61 arithmetic so their
    // golden hashes stay bit-identical.
    let cubic = wx == 4.0 && wy == 4.0 && wz == 4.0;
    parallel_rows(c, coarse, pool, |z_start, out| {
        let rows = out.len() / c.sz;
        for local in 0..rows {
            let cz = z_start + local;
            for cy in 0..c.ny {
                for cx in 0..c.nx {
                    let x0 = cx * 2;
                    let y0 = cy * 2;
                    let z0 = cz * 2;
                    let out_index = (cz - z_start) * c.sz + cy * c.sy + cx;
                    // A coarse cell whose whole 2x2x2 block is away from the
                    // grid faces has all six neighbours inside the grid and
                    // keeps all 8 fine cells. The inner loop then has no
                    // boundary tests and the divisor is the constant 8.
                    if x0 > 0 && x0 + 2 < d.nx && y0 > 0 && y0 + 2 < d.ny && z0 > 0 && z0 + 2 < d.nz
                    {
                        let mut sum = 0.0;
                        for dz in 0..2 {
                            for dy in 0..2 {
                                for dx in 0..2 {
                                    let i = d.index(x0 + dx, y0 + dy, z0 + dz);
                                    let p = pressure[i];
                                    let applied = 6.0 * p
                                        - (pressure[i - 1]
                                            + pressure[i + 1]
                                            + pressure[i - d.sy]
                                            + pressure[i + d.sy]
                                            + pressure[i - d.sz]
                                            + pressure[i + d.sz]);
                                    if cubic {
                                        sum += applied + rhs[i];
                                    } else {
                                        let residual = wx
                                            * (2.0 * p - pressure[i - 1] - pressure[i + 1])
                                            + wy * (2.0 * p
                                                - pressure[i - d.sy]
                                                - pressure[i + d.sy])
                                            + wz * (2.0 * p
                                                - pressure[i - d.sz]
                                                - pressure[i + d.sz])
                                            + rhs[i];
                                        sum += residual;
                                    }
                                }
                            }
                        }
                        out[out_index] = if cubic { (sum / 8.0) * 4.0 } else { sum / 8.0 };
                        continue;
                    }
                    let mut sum = 0.0;
                    let mut count = 0.0;
                    for dz in 0..2 {
                        let z = z0 + dz;
                        if z >= d.nz {
                            continue;
                        }
                        for dy in 0..2 {
                            let y = y0 + dy;
                            if y >= d.ny {
                                continue;
                            }
                            for dx in 0..2 {
                                let x = x0 + dx;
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
                                let p = pressure[i];
                                let applied = 6.0 * p
                                    - (pressure[xm]
                                        + pressure[xp]
                                        + pressure[ym]
                                        + yp
                                        + pressure[zm]
                                        + pressure[zp]);
                                // Issue #61: the smoother equation is
                                // 6p - sum = -rhs, so the restricted residual
                                // is rhs + applied (applied = 6p - sum). On a
                                // standard level the coarse cell is twice as
                                // wide, so the averaged residual is scaled by
                                // h^2 = 4. On a thin level each axis keeps its
                                // own factor (v0.64.0 item 4).
                                if cubic {
                                    sum += applied + rhs[i];
                                } else {
                                    let residual = wx * (2.0 * p - pressure[xm] - pressure[xp])
                                        + wy * (2.0 * p - pressure[ym] - yp)
                                        + wz * (2.0 * p - pressure[zm] - pressure[zp])
                                        + rhs[i];
                                    sum += residual;
                                }
                                count += 1.0;
                            }
                        }
                    }
                    out[out_index] = if cubic {
                        (sum / count) * 4.0
                    } else {
                        sum / count
                    };
                }
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn prolong_add(
    pressure: &mut [f32],
    coarse: &[f32],
    d: &Dims,
    c: &Dims,
    wx: &[(usize, usize, f32)],
    wy: &[(usize, usize, f32)],
    wz: &[(usize, usize, f32)],
    pool: &Pool,
) {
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
                    // Issue #61: pressure is zero above the open top, so the
                    // top fine row is blended toward zero: weight 0.75 when
                    // the fine height is even.
                    let top = d.ny.is_multiple_of(2) && y + 1 == d.ny;
                    let weight = if top { 0.75 } else { 1.0 };
                    out[row + x] += (c0 * (1.0 - tz) + c1 * tz) * weight;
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
                    // Interior cells use the plain half-cell central
                    // difference with no boundary tests. The arithmetic is
                    // the same as the boundary form.
                    let gradient = if x > 0
                        && x + 1 < d.nx
                        && y > 0
                        && y + 1 < d.ny
                        && z > 0
                        && z + 1 < d.nz
                    {
                        [
                            (pressure[i + 1] - pressure[i - 1]) * 0.5,
                            (pressure[i + d.sy] - pressure[i - d.sy]) * 0.5,
                            (pressure[i + d.sz] - pressure[i - d.sz]) * 0.5,
                        ]
                    } else {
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
                        [
                            (pressure[xp] - pressure[xm]) * xd,
                            (yp - pressure[ym]) * yd,
                            (pressure[zp] - pressure[zm]) * zd,
                        ]
                    };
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
    let rows = d.nz.div_ceil(threads * 4).max(1);
    pool.for_each_chunk(out, rows * d.sz, |index, slab| {
        body(index * rows, slab);
    });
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
    let rows = d.nz.div_ceil(threads * 4).max(1);
    pool.for_each_chunk2(first, second, rows * d.sz, |index, a, b| {
        body(index * rows, a, b);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thin_grids_keep_coarsening_their_long_axes() {
        // Before v0.64.0 item 4 the level list stopped as soon as one axis was
        // one cell. The per-axis restriction factor removes that stop.
        let one_cell = PressureLevel::build(Dims::from_size([32, 1, 1]));
        let shapes: Vec<[usize; 3]> = one_cell
            .iter()
            .map(|level| [level.dims.nx, level.dims.ny, level.dims.nz])
            .collect();
        assert_eq!(
            shapes,
            vec![[32, 1, 1], [16, 1, 1], [8, 1, 1], [4, 1, 1]],
            "a one-cell axis must not stop the long axis from coarsening"
        );

        let thin = PressureLevel::build(Dims::from_size([128, 8, 128]));
        let shapes: Vec<[usize; 3]> = thin
            .iter()
            .map(|level| [level.dims.nx, level.dims.ny, level.dims.nz])
            .collect();
        assert_eq!(
            shapes.last().copied(),
            Some([4, 1, 4]),
            "128x8x128 should coarsen down to 4x1x4, got {shapes:?}"
        );
    }

    #[test]
    fn restriction_weights_each_axis_by_its_own_spacing_ratio() {
        // Fine 4x1x2 -> coarse 2x1x1 has spacing ratios (2, 1, 2), so the
        // factors are (4, 1, 4). With constant pressure 1 and zero rhs the
        // x/z differences cancel and only the open-top y term contributes;
        // each coarse value is 1. The old blanket x4 gave 4 here.
        let fine = Dims::from_size([4, 1, 2]);
        let coarse = Dims::from_size([2, 1, 1]);
        let pressure = vec![1.0f32; fine.cells()];
        let rhs = vec![0.0f32; fine.cells()];
        let mut out = vec![0.0f32; coarse.cells()];
        let pool = Pool::new(1);
        restrict_residual(&pressure, &rhs, &mut out, &fine, &coarse, &pool);
        assert!(
            out.iter().all(|value| (*value - 1.0).abs() < 1.0e-6),
            "per-axis restriction should give 1, got {out:?}"
        );

        // A standard 2:1 cubic restriction keeps the issue #61 factor 4:
        // constant pressure 1 on 4x4x4 has zero residual away from the open
        // top, and one residual on each of the four top-row fine cells in a
        // coarse block. Averaged over 8 fine cells and scaled by 4 that is
        // 4 * 4 / 8 = 2 for the y=1 blocks.
        let fine = Dims::from_size([4, 4, 4]);
        let coarse = Dims::from_size([2, 2, 2]);
        let pressure = vec![1.0f32; fine.cells()];
        let rhs = vec![0.0f32; fine.cells()];
        let mut out = vec![0.0f32; coarse.cells()];
        restrict_residual(&pressure, &rhs, &mut out, &fine, &coarse, &pool);
        assert!(
            out.iter()
                .all(|value| (*value - 2.0).abs() < 1.0e-6 || *value == 0.0)
                && out[0] == 0.0
                && out[2] == 2.0,
            "cubic restriction changed: got {out:?}, expected y=1 blocks 2 and others 0"
        );
    }
}
