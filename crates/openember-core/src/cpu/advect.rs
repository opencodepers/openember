//! Semi-Lagrangian advection with an optional MacCormack correction.
//!
//! Velocity, density, temperature and fuel share one backtrace per cell, so the
//! grid coordinates and interpolation weights are computed once per cell.

use super::Dims;
use super::pool::Pool;

/// Advects all fields by one substep.
#[allow(clippy::too_many_arguments)]
pub(crate) fn advect(
    d: &Dims,
    velocity: &[[f32; 3]],
    density: &[f32],
    temperature: &[f32],
    fuel: &[f32],
    fuel_active: bool,
    out_velocity: &mut [[f32; 3]],
    out_density: &mut [f32],
    out_temperature: &mut [f32],
    out_fuel: &mut [f32],
    mut k: f32,
    mac_cormack: bool,
    rk4: bool,
    pool: &Pool,
) {
    // RK4 has a four-stage explicit backtrace; a stable clamp keeps a large
    // user dt from stepping more than half a cell per stage.
    let rk4_k = if rk4 { k.min(0.5) } else { k };
    let _ = &mut k;
    let work = |z_start: usize,
                out_velocity: &mut [[f32; 3]],
                out_density: &mut [f32],
                out_temperature: &mut [f32],
                out_fuel: &mut [f32]| {
        let rows = out_density.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let o = local * d.sz + y * d.sy + x;
                    let v = velocity[i];
                    let mut back = [
                        x as f32 - v[0] * k,
                        y as f32 - v[1] * k,
                        z as f32 - v[2] * k,
                    ];
                    if rk4 {
                        let p = [x as f32, y as f32, z as f32];
                        let stage = |q: [f32; 3]| {
                            [
                                q[0].clamp(p[0] - 1.0, p[0] + 1.0),
                                q[1].clamp(p[1] - 1.0, p[1] + 1.0),
                                q[2].clamp(p[2] - 1.0, p[2] + 1.0),
                            ]
                        };
                        let v1 = sample_vector(velocity, d, p);
                        let p2 = stage([
                            p[0] - 0.5 * rk4_k * v1[0],
                            p[1] - 0.5 * rk4_k * v1[1],
                            p[2] - 0.5 * rk4_k * v1[2],
                        ]);
                        let v2 = sample_vector(velocity, d, p2);
                        let p3 = stage([
                            p[0] - 0.5 * rk4_k * v2[0],
                            p[1] - 0.5 * rk4_k * v2[1],
                            p[2] - 0.5 * rk4_k * v2[2],
                        ]);
                        let v3 = sample_vector(velocity, d, p3);
                        let p4 = stage([
                            p[0] - rk4_k * v3[0],
                            p[1] - rk4_k * v3[1],
                            p[2] - rk4_k * v3[2],
                        ]);
                        let v4 = sample_vector(velocity, d, p4);
                        back = stage([
                            p[0] - rk4_k / 6.0 * (v1[0] + 2.0 * v2[0] + 2.0 * v3[0] + v4[0]),
                            p[1] - rk4_k / 6.0 * (v1[1] + 2.0 * v2[1] + 2.0 * v3[1] + v4[1]),
                            p[2] - rk4_k / 6.0 * (v1[2] + 2.0 * v2[2] + 2.0 * v3[2] + v4[2]),
                        ]);
                        out_velocity[o] = sample_vector(velocity, d, back);
                        out_density[o] = sample_scalar(density, d, back);
                        out_temperature[o] = sample_scalar(temperature, d, back);
                        if fuel_active {
                            out_fuel[o] = sample_scalar(fuel, d, back);
                        }
                        continue;
                    }

                    if mac_cormack {
                        let (first, low, high) = sample_vector_limited(velocity, d, back);
                        let rewind = [
                            back[0] + first[0] * k,
                            back[1] + first[1] * k,
                            back[2] + first[2] * k,
                        ];
                        let second = sample_vector(velocity, d, rewind);
                        out_velocity[o] = [
                            (first[0] + 0.5 * (v[0] - second[0])).clamp(low[0], high[0]),
                            (first[1] + 0.5 * (v[1] - second[1])).clamp(low[1], high[1]),
                            (first[2] + 0.5 * (v[2] - second[2])).clamp(low[2], high[2]),
                        ];

                        let (rho, low, high) = sample_scalar_limited(density, d, back);
                        let rho_second = sample_scalar(density, d, rewind);
                        out_density[o] = (rho + 0.5 * (density[i] - rho_second)).clamp(low, high);

                        let (heat, low, high) = sample_scalar_limited(temperature, d, back);
                        let heat_second = sample_scalar(temperature, d, rewind);
                        out_temperature[o] =
                            (heat + 0.5 * (temperature[i] - heat_second)).clamp(low, high);

                        if fuel_active {
                            let (mass, low, high) = sample_scalar_limited(fuel, d, back);
                            let mass_second = sample_scalar(fuel, d, rewind);
                            out_fuel[o] = (mass + 0.5 * (fuel[i] - mass_second)).clamp(low, high);
                        }
                    } else {
                        let (base, upper, t) = cell_coordinates(back, d);
                        let b = d.index(base[0], base[1], base[2]);
                        let ox = upper[0] - base[0];
                        let oy = (upper[1] - base[1]) * d.sy;
                        let oz = (upper[2] - base[2]) * d.sz;
                        let o1 = b + ox;
                        let o2 = b + oy;
                        let o3 = b + oz;
                        let o12 = o2 + ox;
                        let o13 = o3 + ox;
                        let o23 = o3 + oy;
                        let o123 = o23 + ox;

                        // Load the eight corners of each field once and blend
                        // them with the same trilinear order as `interpolate`.
                        let (v0, v1) = (velocity[b], velocity[o1]);
                        let (v2, v3) = (velocity[o2], velocity[o12]);
                        let (v4, v5) = (velocity[o3], velocity[o13]);
                        let (v6, v7) = (velocity[o23], velocity[o123]);
                        let mut result = [0.0f32; 3];
                        for (component, value) in result.iter_mut().enumerate() {
                            let c00 = v0[component] + (v1[component] - v0[component]) * t[0];
                            let c10 = v2[component] + (v3[component] - v2[component]) * t[0];
                            let c01 = v4[component] + (v5[component] - v4[component]) * t[0];
                            let c11 = v6[component] + (v7[component] - v6[component]) * t[0];
                            let c0 = c00 + (c10 - c00) * t[1];
                            let c1 = c01 + (c11 - c01) * t[1];
                            *value = c0 + (c1 - c0) * t[2];
                        }
                        out_velocity[o] = result;
                        out_density[o] = trilerp(
                            density[b],
                            density[o1],
                            density[o2],
                            density[o12],
                            density[o3],
                            density[o13],
                            density[o23],
                            density[o123],
                            t,
                        );
                        out_temperature[o] = trilerp(
                            temperature[b],
                            temperature[o1],
                            temperature[o2],
                            temperature[o12],
                            temperature[o3],
                            temperature[o13],
                            temperature[o23],
                            temperature[o123],
                            t,
                        );
                        if fuel_active {
                            out_fuel[o] = trilerp(
                                fuel[b], fuel[o1], fuel[o2], fuel[o12], fuel[o3], fuel[o13],
                                fuel[o23], fuel[o123], t,
                            );
                        }
                    }
                }
            }
        }
    };

    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        work(0, out_velocity, out_density, out_temperature, out_fuel);
        return;
    }
    let rows = d.nz.div_ceil(threads * 4).max(1);
    let stride = rows * d.sz;
    pool.for_each_chunk4(
        out_velocity,
        out_density,
        out_temperature,
        out_fuel,
        stride,
        |index, ov, od, ot, of| work(index * rows, ov, od, ot, of),
    );
}

/// Advects the smoke age field by one substep, matching the GPU `advect_age`
/// pass: cells without smoke read zero, smoke samples the old age along the
/// velocity backtrace and gains the substep time.
#[allow(clippy::too_many_arguments)]
pub(crate) fn advect_age(
    d: &Dims,
    velocity: &[[f32; 3]],
    density: &[f32],
    age: &[f32],
    out_age: &mut [f32],
    k: f32,
    dt: f32,
    rk4: bool,
    pool: &Pool,
) {
    let rk4_k = if rk4 { k.min(0.5) } else { k };
    let work = |z_start: usize, out: &mut [f32]| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let o = local * d.sz + y * d.sy + x;
                    if density[i] <= 1.0e-4 {
                        out[o] = 0.0;
                        continue;
                    }
                    let v = velocity[i];
                    let p = [x as f32, y as f32, z as f32];
                    let mut back = [p[0] - v[0] * k, p[1] - v[1] * k, p[2] - v[2] * k];
                    if rk4 {
                        let stage = |q: [f32; 3]| {
                            [
                                q[0].clamp(p[0] - 1.0, p[0] + 1.0),
                                q[1].clamp(p[1] - 1.0, p[1] + 1.0),
                                q[2].clamp(p[2] - 1.0, p[2] + 1.0),
                            ]
                        };
                        let v1 = sample_vector(velocity, d, p);
                        let p2 = stage([
                            p[0] - 0.5 * rk4_k * v1[0],
                            p[1] - 0.5 * rk4_k * v1[1],
                            p[2] - 0.5 * rk4_k * v1[2],
                        ]);
                        let v2 = sample_vector(velocity, d, p2);
                        let p3 = stage([
                            p[0] - 0.5 * rk4_k * v2[0],
                            p[1] - 0.5 * rk4_k * v2[1],
                            p[2] - 0.5 * rk4_k * v2[2],
                        ]);
                        let v3 = sample_vector(velocity, d, p3);
                        let p4 = stage([
                            p[0] - rk4_k * v3[0],
                            p[1] - rk4_k * v3[1],
                            p[2] - rk4_k * v3[2],
                        ]);
                        let v4 = sample_vector(velocity, d, p4);
                        back = stage([
                            p[0] - rk4_k / 6.0 * (v1[0] + 2.0 * v2[0] + 2.0 * v3[0] + v4[0]),
                            p[1] - rk4_k / 6.0 * (v1[1] + 2.0 * v2[1] + 2.0 * v3[1] + v4[1]),
                            p[2] - rk4_k / 6.0 * (v1[2] + 2.0 * v2[2] + 2.0 * v3[2] + v4[2]),
                        ]);
                    }
                    out[o] = sample_scalar(age, d, back).max(0.0) + dt;
                }
            }
        }
    };
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        work(0, out_age);
        return;
    }
    let rows = d.nz.div_ceil(threads * 4).max(1);
    let stride = rows * d.sz;
    pool.for_each_chunk(out_age, stride, |index, slab| work(index * rows, slab));
}

#[inline(always)]
fn finite_clamp(value: f32, maximum: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, maximum)
    } else {
        0.0
    }
}

#[inline(always)]
fn cell_coordinates(p: [f32; 3], d: &Dims) -> ([usize; 3], [usize; 3], [f32; 3]) {
    let x = finite_clamp(p[0], (d.nx - 1) as f32);
    let y = finite_clamp(p[1], (d.ny - 1) as f32);
    let z = finite_clamp(p[2], (d.nz - 1) as f32);

    let ix = x as usize;
    let iy = y as usize;
    let iz = z as usize;
    (
        [ix, iy, iz],
        [
            (ix + 1).min(d.nx - 1),
            (iy + 1).min(d.ny - 1),
            (iz + 1).min(d.nz - 1),
        ],
        [x - ix as f32, y - iy as f32, z - iz as f32],
    )
}

#[inline(always)]
fn interpolate(field: &[f32], b: usize, ox: usize, oy: usize, oz: usize, t: [f32; 3]) -> f32 {
    trilerp(
        field[b],
        field[b + ox],
        field[b + oy],
        field[b + oy + ox],
        field[b + oz],
        field[b + oz + ox],
        field[b + oz + oy],
        field[b + oz + oy + ox],
        t,
    )
}

/// Blends the eight corners in the same order as the reference interpolation.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn trilerp(
    v000: f32,
    v100: f32,
    v010: f32,
    v110: f32,
    v001: f32,
    v101: f32,
    v011: f32,
    v111: f32,
    t: [f32; 3],
) -> f32 {
    let c00 = v000 + (v100 - v000) * t[0];
    let c10 = v010 + (v110 - v010) * t[0];
    let c01 = v001 + (v101 - v001) * t[0];
    let c11 = v011 + (v111 - v011) * t[0];
    let c0 = c00 + (c10 - c00) * t[1];
    let c1 = c01 + (c11 - c01) * t[1];
    c0 + (c1 - c0) * t[2]
}

#[inline(always)]
fn interpolate_vector(
    field: &[[f32; 3]],
    b: usize,
    ox: usize,
    oy: usize,
    oz: usize,
    t: [f32; 3],
) -> [f32; 3] {
    let mut result = [0.0f32; 3];
    for (component, value) in result.iter_mut().enumerate() {
        let c00 = field[b][component] + (field[b + ox][component] - field[b][component]) * t[0];
        let c10 = field[b + oy][component]
            + (field[b + oy + ox][component] - field[b + oy][component]) * t[0];
        let c01 = field[b + oz][component]
            + (field[b + oz + ox][component] - field[b + oz][component]) * t[0];
        let c11 = field[b + oz + oy][component]
            + (field[b + oz + oy + ox][component] - field[b + oz + oy][component]) * t[0];
        let c0 = c00 + (c10 - c00) * t[1];
        let c1 = c01 + (c11 - c01) * t[1];
        *value = c0 + (c1 - c0) * t[2];
    }
    result
}

#[inline(always)]
fn sample_scalar(field: &[f32], d: &Dims, p: [f32; 3]) -> f32 {
    let (base, upper, t) = cell_coordinates(p, d);
    let b = d.index(base[0], base[1], base[2]);
    let ox = upper[0] - base[0];
    let oy = (upper[1] - base[1]) * d.sy;
    let oz = (upper[2] - base[2]) * d.sz;
    interpolate(field, b, ox, oy, oz, t)
}

#[inline(always)]
fn sample_scalar_limited(field: &[f32], d: &Dims, p: [f32; 3]) -> (f32, f32, f32) {
    let (base, upper, t) = cell_coordinates(p, d);
    let b = d.index(base[0], base[1], base[2]);
    let ox = upper[0] - base[0];
    let oy = (upper[1] - base[1]) * d.sy;
    let oz = (upper[2] - base[2]) * d.sz;

    let v000 = field[b];
    let v100 = field[b + ox];
    let v010 = field[b + oy];
    let v110 = field[b + oy + ox];
    let v001 = field[b + oz];
    let v101 = field[b + oz + ox];
    let v011 = field[b + oz + oy];
    let v111 = field[b + oz + oy + ox];

    let low = v000
        .min(v100)
        .min(v010)
        .min(v110)
        .min(v001)
        .min(v101)
        .min(v011)
        .min(v111);
    let high = v000
        .max(v100)
        .max(v010)
        .max(v110)
        .max(v001)
        .max(v101)
        .max(v011)
        .max(v111);

    (interpolate(field, b, ox, oy, oz, t), low, high)
}

#[inline(always)]
fn sample_vector(field: &[[f32; 3]], d: &Dims, p: [f32; 3]) -> [f32; 3] {
    let (base, upper, t) = cell_coordinates(p, d);
    let b = d.index(base[0], base[1], base[2]);
    let ox = upper[0] - base[0];
    let oy = (upper[1] - base[1]) * d.sy;
    let oz = (upper[2] - base[2]) * d.sz;
    interpolate_vector(field, b, ox, oy, oz, t)
}

#[inline(always)]
fn sample_vector_limited(
    field: &[[f32; 3]],
    d: &Dims,
    p: [f32; 3],
) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (base, upper, t) = cell_coordinates(p, d);
    let b = d.index(base[0], base[1], base[2]);
    let ox = upper[0] - base[0];
    let oy = (upper[1] - base[1]) * d.sy;
    let oz = (upper[2] - base[2]) * d.sz;

    let mut low = [0.0f32; 3];
    let mut high = [0.0f32; 3];
    for component in 0..3 {
        low[component] = field[b][component]
            .min(field[b + ox][component])
            .min(field[b + oy][component])
            .min(field[b + oy + ox][component])
            .min(field[b + oz][component])
            .min(field[b + oz + ox][component])
            .min(field[b + oz + oy][component])
            .min(field[b + oz + oy + ox][component]);
        high[component] = field[b][component]
            .max(field[b + ox][component])
            .max(field[b + oy][component])
            .max(field[b + oy + ox][component])
            .max(field[b + oz][component])
            .max(field[b + oz + ox][component])
            .max(field[b + oz + oy][component])
            .max(field[b + oz + oy + ox][component]);
    }
    (interpolate_vector(field, b, ox, oy, oz, t), low, high)
}
