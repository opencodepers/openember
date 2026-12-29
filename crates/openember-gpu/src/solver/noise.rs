//! A seeded, divergence-free turbulence force, built on the host.
//!
//! The formulas match the CPU solver exactly. The force is uploaded once per
//! seed, so the device pass only adds a vector per cell.

/// Number of cells between two lattice points of the potential.
const LATTICE: f32 = 4.0;

#[inline(always)]
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline(always)]
fn lattice(ix: i32, iy: i32, iz: i32, seed: u32, component: u32) -> f32 {
    let key = seed
        ^ (ix as u32).wrapping_mul(0x9E37_79B1)
        ^ (iy as u32).wrapping_mul(0x85EB_CA77)
        ^ (iz as u32).wrapping_mul(0xC2B2_AE3D)
        ^ component.wrapping_mul(0x27D4_EB2F);
    let bits = hash(key);
    (bits as f32) / (u32::MAX as f32) * 2.0 - 1.0
}

#[inline(always)]
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Lattice spacing of the small octave, in cells. It makes the ragged edge
/// that the large octave cannot hold.
const SMALL_LATTICE: f32 = 1.6;

#[inline(always)]
fn potential(x: f32, y: f32, z: f32, seed: u32, component: u32) -> f32 {
    // Two octaves of the same curl potential: the large one shapes the
    // billows, the small one breaks their edges. The curl of a sum is the sum
    // of the curls, so one pass over the combined potential is enough.
    potential_octave(x, y, z, seed, component, LATTICE) * 0.72
        + potential_octave(x, y, z, seed ^ 0x9E37_79B9, component, SMALL_LATTICE) * 0.28
}

#[inline(always)]
fn tuned_potential(
    x: f32,
    y: f32,
    z: f32,
    seed: u32,
    component: u32,
    frequency: f32,
    octaves: u32,
) -> f32 {
    let mut sum = 0.0;
    let mut total = 0.0;
    let mut amplitude = 1.0;
    let mut spacing = 1.0 / frequency;
    for octave in 0..octaves {
        let octave_seed = seed ^ 0x9E37_79B9u32.wrapping_mul(octave);
        sum += potential_octave(x, y, z, octave_seed, component, spacing) * amplitude;
        total += amplitude;
        amplitude *= 0.5;
        spacing *= 0.5;
    }
    if total > 0.0 { sum / total } else { 0.0 }
}

#[inline(always)]
fn potential_octave(x: f32, y: f32, z: f32, seed: u32, component: u32, spacing: f32) -> f32 {
    let gx = x / spacing;
    let gy = y / spacing;
    let gz = z / spacing;
    let ix = gx as i32;
    let iy = gy as i32;
    let iz = gz as i32;
    let fx = smooth(gx - ix as f32);
    let fy = smooth(gy - iy as f32);
    let fz = smooth(gz - iz as f32);

    let c000 = lattice(ix, iy, iz, seed, component);
    let c100 = lattice(ix + 1, iy, iz, seed, component);
    let c010 = lattice(ix, iy + 1, iz, seed, component);
    let c110 = lattice(ix + 1, iy + 1, iz, seed, component);
    let c001 = lattice(ix, iy, iz + 1, seed, component);
    let c101 = lattice(ix + 1, iy, iz + 1, seed, component);
    let c011 = lattice(ix, iy + 1, iz + 1, seed, component);
    let c111 = lattice(ix + 1, iy + 1, iz + 1, seed, component);

    let c00 = c000 + (c100 - c000) * fx;
    let c10 = c010 + (c110 - c010) * fx;
    let c01 = c001 + (c101 - c001) * fx;
    let c11 = c011 + (c111 - c011) * fx;
    let c0 = c00 + (c10 - c00) * fy;
    let c1 = c01 + (c11 - c01) * fy;
    c0 + (c1 - c0) * fz
}

/// Fills `force` with the normalised curl of a seeded potential at the
/// default frequency (0.25 cycles per cell) and two octaves.
#[allow(dead_code)]
pub(crate) fn build(
    size: [u32; 3],
    seed: u32,
    potential_field: &mut [[f32; 3]],
    force: &mut [[f32; 3]],
) {
    build_tuned(size, seed, 0.25, 2, potential_field, force);
}

/// Fills `force` with the normalised curl of a seeded potential at a chosen
/// spatial frequency in cycles per cell and 1 to 4 octaves. The default
/// (0.25, 2) keeps the exact lattice every older scene used.
pub(crate) fn build_tuned(
    size: [u32; 3],
    seed: u32,
    frequency: f32,
    octaves: u32,
    potential_field: &mut [[f32; 3]],
    force: &mut [[f32; 3]],
) {
    let frequency = if frequency.is_finite() && frequency > 0.0 {
        frequency
    } else {
        0.25
    };
    let octaves = octaves.clamp(1, 4);
    let legacy = (frequency - 0.25).abs() < 1.0e-6 && octaves == 2;
    let nx = size[0] as usize;
    let ny = size[1] as usize;
    let nz = size[2] as usize;
    let sy = nx;
    let sz = nx * ny;

    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let i = x + sy * y + sz * z;
                let position = [x as f32, y as f32, z as f32];
                for (component, value) in potential_field[i].iter_mut().enumerate() {
                    *value = if legacy {
                        potential(
                            position[0],
                            position[1],
                            position[2],
                            seed,
                            component as u32,
                        )
                    } else {
                        tuned_potential(
                            position[0],
                            position[1],
                            position[2],
                            seed,
                            component as u32,
                            frequency,
                            octaves,
                        )
                    };
                }
            }
        }
    }

    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let i = x + sy * y + sz * z;

                let xm = if x > 0 { i - 1 } else { i };
                let xp = if x + 1 < nx { i + 1 } else { i };
                let xd = if x > 0 && x + 1 < nx { 0.5 } else { 1.0 };

                let ym = if y > 0 { i - sy } else { i };
                let yp = if y + 1 < ny { i + sy } else { i };
                let yd = if y > 0 && y + 1 < ny { 0.5 } else { 1.0 };

                let zm = if z > 0 { i - sz } else { i };
                let zp = if z + 1 < nz { i + sz } else { i };
                let zd = if z > 0 && z + 1 < nz { 0.5 } else { 1.0 };

                let dpdx = [
                    (potential_field[xp][0] - potential_field[xm][0]) * xd,
                    (potential_field[xp][1] - potential_field[xm][1]) * xd,
                    (potential_field[xp][2] - potential_field[xm][2]) * xd,
                ];
                let dpdy = [
                    (potential_field[yp][0] - potential_field[ym][0]) * yd,
                    (potential_field[yp][1] - potential_field[ym][1]) * yd,
                    (potential_field[yp][2] - potential_field[ym][2]) * yd,
                ];
                let dpdz = [
                    (potential_field[zp][0] - potential_field[zm][0]) * zd,
                    (potential_field[zp][1] - potential_field[zm][1]) * zd,
                    (potential_field[zp][2] - potential_field[zm][2]) * zd,
                ];

                force[i] = [dpdy[2] - dpdz[1], dpdz[0] - dpdx[2], dpdx[1] - dpdy[0]];
            }
        }
    }

    let mut maximum = 0.0f32;
    for value in force.iter() {
        let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
        maximum = maximum.max(length);
    }
    if maximum > 1.0e-12 && maximum.is_finite() {
        let inverse = 1.0 / maximum;
        for value in force.iter_mut() {
            value[0] *= inverse;
            value[1] *= inverse;
            value[2] *= inverse;
        }
    }
}
