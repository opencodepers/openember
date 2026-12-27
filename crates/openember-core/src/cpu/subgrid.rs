//! Sub-grid turbulence: the eddies a grid cannot hold, as a small push.
//!
//! The push is a seeded curl noise. Each octave is the curl of a smooth
//! vector potential, so the field adds almost no divergence and the
//! projection has little to remove. Every further octave halves the
//! wavelength and its amplitude. Strength zero skips the pass, so a project
//! without it steps to the same numbers as before.

use super::Dims;
use super::pool::Pool;

/// Deterministic 32-bit mix for the octave phases.
fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// One phase in turns from the seed, octave and lane.
fn phase(seed: u32, octave: u32, lane: u32) -> f32 {
    let h = mix(seed
        ^ octave
            .wrapping_mul(0x9e37_79b9)
            .wrapping_add(lane.wrapping_mul(0x85eb_ca6b)));
    (h as f32 / u32::MAX as f32) * std::f32::consts::TAU
}

/// Adds the sub-grid curl-noise push to `velocity` for one substep.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    velocity: &mut [[f32; 3]],
    d: &Dims,
    strength: f32,
    scale_cells: f32,
    octaves: u32,
    seed: u32,
    dt: f32,
    pool: &Pool,
) {
    if strength == 0.0 {
        return;
    }
    let scale = scale_cells.max(1.0);
    let octaves = octaves.clamp(1, 4);
    let gain = strength * dt;
    let mut phases = [[0.0f32; 6]; 4];
    for (index, lane) in phases.iter_mut().enumerate() {
        for (slot, value) in lane.iter_mut().enumerate() {
            *value = phase(seed, index as u32 + 1, slot as u32 + 1);
        }
    }
    let work = |z_start: usize, out: &mut [[f32; 3]]| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let px = x as f32 + 0.5;
                    let py = y as f32 + 0.5;
                    let pz = z as f32 + 0.5;
                    let mut add = [0.0f32; 3];
                    let mut amplitude = gain;
                    let mut wavelength = scale;
                    for p in &phases[..octaves as usize] {
                        let freq = std::f32::consts::TAU / wavelength.max(1.0);
                        let qx = px * freq;
                        let qy = py * freq;
                        let qz = pz * freq;
                        // Curl of the vector potential
                        //   A_x = sin(qy + p0) sin(qz + p1)
                        //   A_y = sin(qz + p2) sin(qx + p3)
                        //   A_z = sin(qx + p4) sin(qy + p5)
                        let vx = (qx + p[4]).sin() * (qy + p[5]).cos()
                            - (qz + p[2]).cos() * (qx + p[3]).sin();
                        let vy = (qy + p[0]).sin() * (qz + p[1]).cos()
                            - (qx + p[4]).cos() * (qy + p[5]).sin();
                        let vz = (qx + p[3]).cos() * (qz + p[2]).sin()
                            - (qy + p[0]).sin() * (qz + p[1]).cos();
                        add[0] += amplitude * vx;
                        add[1] += amplitude * vy;
                        add[2] += amplitude * vz;
                        amplitude *= 0.5;
                        wavelength *= 0.5;
                    }
                    // The same cap the force pass uses, so one substep cannot
                    // blow the grid up.
                    let length = (add[0] * add[0] + add[1] * add[1] + add[2] * add[2]).sqrt();
                    if length > 1.5 {
                        let shrink = 1.5 / length;
                        add = add.map(|value| value * shrink);
                    }
                    let cell = &mut out[local * d.sz + y * d.sy + x];
                    for axis in 0..3 {
                        if add[axis].is_finite() {
                            cell[axis] += add[axis];
                        }
                    }
                }
            }
        }
    };
    let threads = pool.threads();
    if threads <= 1 || d.cells() < 4096 || d.nz < 2 {
        work(0, velocity);
        return;
    }
    let rows = d.nz.div_ceil(threads * 4).max(1);
    let stride = rows * d.sz;
    pool.for_each_chunk(velocity, stride, |index, chunk| work(index * rows, chunk));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_strength_leaves_the_velocity_alone() {
        let d = Dims::from_size([4, 4, 4]);
        let before = vec![[1.0f32, 2.0, 3.0]; d.cells()];
        let mut velocity = before.clone();
        let pool = Pool::new(1);
        apply(&mut velocity, &d, 0.0, 4.0, 1, 7, 1.0 / 60.0, &pool);
        assert_eq!(velocity, before);
    }

    #[test]
    fn a_strength_adds_a_bounded_push() {
        let d = Dims::from_size([8, 8, 8]);
        let mut velocity = vec![[0.0f32; 3]; d.cells()];
        let pool = Pool::new(1);
        apply(&mut velocity, &d, 0.5, 4.0, 1, 7, 1.0 / 60.0, &pool);
        let mut moved = 0;
        for cell in &velocity {
            assert!(cell.iter().all(|value| value.is_finite()));
            if cell.iter().any(|value| *value != 0.0) {
                moved += 1;
            }
        }
        assert!(moved > 0, "the push reached no cell");
    }

    #[test]
    fn the_same_seed_gives_the_same_field_and_another_seed_differs() {
        let d = Dims::from_size([8, 8, 8]);
        let pool = Pool::new(1);
        let run = |seed, octaves| {
            let mut velocity = vec![[0.0f32; 3]; d.cells()];
            apply(
                &mut velocity,
                &d,
                0.5,
                4.0,
                octaves,
                seed,
                1.0 / 60.0,
                &pool,
            );
            velocity
        };
        let first = run(7, 2);
        assert_eq!(first, run(7, 2));
        assert_ne!(first, run(8, 2));
        assert_ne!(run(7, 1), first);
    }
}
