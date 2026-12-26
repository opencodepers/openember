//! Buoyancy, gravity, vorticity confinement and turbulence forces.

use crate::SimParams;

use super::Dims;
use super::pool::Pool;

/// Small integer hash, matched by the GPU shader, in the range 0..1.
fn hash01(x: u32, y: u32, z: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343)
        ^ y.wrapping_mul(0xd816_3841)
        ^ z.wrapping_mul(0xcb1a_b31f)
        ^ seed.wrapping_mul(0x1656_67b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65535.0
}

/// Adds the temperature-driven upward force and the gravity vector.
pub(crate) fn buoyancy_and_gravity(
    velocity: &mut [[f32; 3]],
    temperature: &[f32],
    d: &Dims,
    p: &SimParams,
    dt: f32,
    pool: &Pool,
) {
    let gravity = [
        (p.gravity[0] + p.wind[0]) * dt,
        (p.gravity[1] + p.wind[1]) * dt,
        (p.gravity[2] + p.wind[2]) * dt,
    ];
    let work = |z_start: usize, out: &mut [[f32; 3]]| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let o = local * d.sz + y * d.sy + x;
                    let heat = (temperature[i] - p.ambient_temperature).max(0.0);
                    // The hash varies every few cells, so the hot band breaks up
                    // instead of rising as one smooth sheet.
                    let ragged =
                        hash01(x as u32 / 2, y as u32 / 2, z as u32 / 2, p.turbulence_seed);
                    let lift = p.buoyancy * (temperature[i] - p.ambient_temperature) * dt
                        + p.buoyancy * 0.18 * (ragged - 0.5) * heat.min(4.0) * dt;
                    out[o][0] += gravity[0];
                    out[o][1] += gravity[1] + lift;
                    out[o][2] += gravity[2];
                }
            }
        }
    };
    parallel_rows(d, velocity, pool, work);
}

/// Runs a one-output z-slab pass, inline for tiny grids and one thread.
fn parallel_rows<T: Copy + Default + Send>(
    d: &Dims,
    out: &mut [T],
    pool: &Pool,
    work: impl Fn(usize, &mut [T]) + Sync,
) {
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        work(0, out);
        return;
    }
    let rows = d.nz.div_ceil(threads.saturating_mul(4)).max(1);
    let stride = rows * d.sz;
    let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
    for (index, chunk) in out.chunks_mut(stride).enumerate() {
        let work = &work;
        jobs.push(Box::new(move || work(index * rows, chunk)));
    }
    pool.run(jobs);
}

/// Writes the curl of the velocity and its magnitude.
pub(crate) fn curl(
    velocity: &[[f32; 3]],
    curl: &mut [[f32; 3]],
    magnitude: &mut [f32],
    d: &Dims,
    cell_size: f32,
    pool: &Pool,
) {
    let scale = 1.0 / cell_size;
    let work = |z_start: usize, curl: &mut [[f32; 3]], magnitude: &mut [f32]| {
        let rows = curl.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let o = local * d.sz + y * d.sy + x;

                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx {
                        0.5 * scale
                    } else {
                        scale
                    };

                    let ym = if y > 0 { i - d.sy } else { i };
                    let yp = if y + 1 < d.ny { i + d.sy } else { i };
                    let yd = if y > 0 && y + 1 < d.ny {
                        0.5 * scale
                    } else {
                        scale
                    };

                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz {
                        0.5 * scale
                    } else {
                        scale
                    };

                    let dudy = (velocity[yp][0] - velocity[ym][0]) * yd;
                    let dudz = (velocity[zp][0] - velocity[zm][0]) * zd;
                    let dvdx = (velocity[xp][1] - velocity[xm][1]) * xd;
                    let dvdz = (velocity[zp][1] - velocity[zm][1]) * zd;
                    let dwdx = (velocity[xp][2] - velocity[xm][2]) * xd;
                    let dwdy = (velocity[yp][2] - velocity[ym][2]) * yd;

                    let omega = [dwdy - dvdz, dudz - dwdx, dvdx - dudy];
                    curl[o] = omega;
                    magnitude[o] =
                        (omega[0] * omega[0] + omega[1] * omega[1] + omega[2] * omega[2]).sqrt();
                }
            }
        }
    };
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        work(0, curl, magnitude);
        return;
    }
    let rows = d.nz.div_ceil(threads.saturating_mul(4)).max(1);
    let stride = rows * d.sz;
    let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
    let mut curl_chunks = curl.chunks_mut(stride);
    let mut magnitude_chunks = magnitude.chunks_mut(stride);
    let mut index = 0usize;
    while let (Some(c), Some(m)) = (curl_chunks.next(), magnitude_chunks.next()) {
        let work = &work;
        jobs.push(Box::new(move || work(index * rows, c, m)));
        index += 1;
    }
    pool.run(jobs);
}

/// Adds the vorticity confinement force.
#[allow(clippy::too_many_arguments)]
pub(crate) fn vorticity_confinement(
    velocity: &mut [[f32; 3]],
    curl: &[[f32; 3]],
    magnitude: &[f32],
    d: &Dims,
    cell_size: f32,
    strength: f32,
    dt: f32,
    pool: &Pool,
) {
    let scale = 1.0 / cell_size;
    let gain = strength * cell_size * dt;
    let work = |z_start: usize, out: &mut [[f32; 3]]| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let o = local * d.sz + y * d.sy + x;

                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };

                    let ym = if y > 0 { i - d.sy } else { i };
                    let yp = if y + 1 < d.ny { i + d.sy } else { i };
                    let yd = if y > 0 && y + 1 < d.ny { 0.5 } else { 1.0 };

                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };

                    let gradient = [
                        (magnitude[xp] - magnitude[xm]) * xd * scale,
                        (magnitude[yp] - magnitude[ym]) * yd * scale,
                        (magnitude[zp] - magnitude[zm]) * zd * scale,
                    ];
                    let length = (gradient[0] * gradient[0]
                        + gradient[1] * gradient[1]
                        + gradient[2] * gradient[2])
                        .sqrt();
                    if length < 1.0e-6 || !length.is_finite() {
                        continue;
                    }
                    let normal = [
                        gradient[0] / length,
                        gradient[1] / length,
                        gradient[2] / length,
                    ];
                    let omega = curl[i];
                    out[o][0] += (normal[1] * omega[2] - normal[2] * omega[1]) * gain;
                    out[o][1] += (normal[2] * omega[0] - normal[0] * omega[2]) * gain;
                    out[o][2] += (normal[0] * omega[1] - normal[1] * omega[0]) * gain;
                }
            }
        }
    };
    parallel_rows(d, velocity, pool, work);
}

/// Adds the seeded turbulence force. The field is built once per seed and
/// normalised to a maximum of one, so `strength` is an acceleration in m/s².
/// A slow height-scaled twist and cross-shear ride on top of the curl field so
/// the plume rolls and folds instead of standing as a straight column.
pub(crate) fn turbulence(
    velocity: &mut [[f32; 3]],
    noise: &[[f32; 3]],
    strength: f32,
    dt: f32,
    dims: &super::Dims,
    time: f32,
    pool: &Pool,
) {
    let gain = strength * dt;
    let ny = dims.ny.max(1) as f32;
    let work = |z_start: usize, out: &mut [[f32; 3]]| {
        let rows = out.len() / dims.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..dims.ny {
                let h = (y as f32 + 0.5) / ny;
                let cross = 0.72 * h * (time * 0.34 + y as f32 * 0.11).sin();
                for x in 0..dims.nx {
                    let i = dims.index(x, y, z);
                    let o = local * dims.sz + y * dims.sy + x;
                    let n = noise[i];
                    let angle = 1.65
                        * h
                        * (time * 0.55 + h * 4.2 + x as f32 * 0.04 + z as f32 * 0.04).sin();
                    let (s, c) = angle.sin_cos();
                    let sx = n[0] * c - n[2] * s + cross * n[1];
                    let sy = n[1] + 0.25 * h * s * n[0];
                    let sz = n[0] * s + n[2] * c - cross * n[1];
                    out[o][0] += sx * gain;
                    out[o][1] += sy * gain;
                    out[o][2] += sz * gain;
                }
            }
        }
    };
    parallel_rows(dims, velocity, pool, work);
}
