//! Sub-grid turbulence: the eddies a grid cannot hold, as one small push.
//!
//! Each velocity component depends on the two axes it does not run along, so
//! the field adds no divergence and the projection has almost nothing to
//! remove. Strength zero skips the pass, so a project without it is unchanged.

use super::Dims;
use super::pool::Pool;

/// Adds the sub-grid push to `velocity` for one substep.
pub(crate) fn apply(
    velocity: &mut [[f32; 3]],
    d: &Dims,
    strength: f32,
    scale_cells: f32,
    dt: f32,
    pool: &Pool,
) {
    if strength == 0.0 {
        return;
    }
    let scale = scale_cells.max(1.0);
    let freq = std::f32::consts::TAU / scale;
    let gain = strength * dt;
    let work = |z_start: usize, out: &mut [[f32; 3]]| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let px = x as f32 + 0.5;
                    let py = y as f32 + 0.5;
                    let pz = z as f32 + 0.5;
                    let mut add = [
                        (pz * freq).sin() + (py * freq).cos(),
                        (px * freq).sin() + (pz * freq).cos(),
                        (py * freq).sin() + (px * freq).cos(),
                    ]
                    .map(|value| value * gain);
                    // The same cap the force pass uses, so one substep cannot blow
                    // the grid up.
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
    let rows = d.nz.div_ceil(threads.saturating_mul(4)).max(1);
    let stride = rows * d.sz;
    let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
    for (index, chunk) in velocity.chunks_mut(stride).enumerate() {
        let work = &work;
        jobs.push(Box::new(move || work(index * rows, chunk)));
    }
    pool.run(jobs);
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
        apply(&mut velocity, &d, 0.0, 4.0, 1.0 / 60.0, &pool);
        assert_eq!(velocity, before);
    }

    #[test]
    fn a_strength_adds_a_bounded_push() {
        let d = Dims::from_size([8, 8, 8]);
        let mut velocity = vec![[0.0f32; 3]; d.cells()];
        let pool = Pool::new(1);
        apply(&mut velocity, &d, 0.5, 4.0, 1.0 / 60.0, &pool);
        let mut moved = 0;
        for cell in &velocity {
            assert!(cell.iter().all(|value| value.is_finite()));
            if cell.iter().any(|value| *value != 0.0) {
                moved += 1;
            }
        }
        assert!(moved > 0, "the push reached no cell");
    }
}
