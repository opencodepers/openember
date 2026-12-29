//! Builds the fuel field that the solver burns into smoke and heat.
//!
//! The frozen GPU solver takes one host field, its fuel buffer, and burns that
//! fuel into temperature and density at fixed ratios. An emitter writes its
//! geometry into fuel, and the load is its `fuel` alone: temperature is a
//! separate channel, injected by [`crate::sample::emitter_fields`].

use openember_core::Grid;

use crate::EmitterSource;
use crate::sample::shape;

/// Highest fuel value one cell may hold after every emitter is added.
const MAX_FUEL: f32 = 4.0;

/// Fuel for every cell of `grid`, in the solver's x-major order.
///
/// `time` is seconds since the run start; emitters outside their start and
/// duration window add nothing.
pub fn emitter_field(grid: Grid, emitters: &[EmitterSource], time: f32) -> Vec<f32> {
    emitter_field_with_span(grid, emitters, time, 1.0)
}

/// Fuel for every cell of `grid`, using `span` seconds for an emitter without
/// a duration when it evaluates its density curve.
pub fn emitter_field_with_span(
    grid: Grid,
    emitters: &[EmitterSource],
    time: f32,
    span: f32,
) -> Vec<f32> {
    let cells = grid.cell_count();
    let mut field = vec![0.0f32; cells];
    if cells == 0 {
        return field;
    }
    let size = grid.size;
    let cell = grid.cell_size;
    let half = [
        size[0] as f32 * 0.5,
        size[1] as f32 * 0.5,
        size[2] as f32 * 0.5,
    ];

    for emitter in emitters {
        if !emitter.is_active(time) {
            continue;
        }
        let load = emitter.load()
            * emitter.shape.density.max(0.0)
            * emitter.weight.clamp(0.0, 1.0)
            * emitter.density_curve.factor(crate::params::normalized_age(
                time,
                emitter.start_time,
                emitter.duration,
                span,
            ));
        if !emitter.samples.is_empty() {
            // A mesh shape fires from its surface points: every cell that
            // holds a sample gets the shape's own density.
            let load = (load * emitter.sample_density).clamp(0.0, MAX_FUEL);
            if load <= 0.0 {
                continue;
            }
            let cells = crate::sample::mesh::sample_cells(grid, &emitter.samples);
            for index in cells {
                let value = field[index as usize] + load;
                field[index as usize] = value.min(MAX_FUEL);
            }
            continue;
        }
        if load <= 0.0 {
            continue;
        }
        let (min, max) = shape::bounds(&emitter.shape);
        let [x0, x1] = cell_span(cell, half[0], size[0], min[0], max[0]);
        let [y0, y1] = cell_span(cell, half[1], size[1], min[1], max[1]);
        let [z0, z1] = cell_span(cell, half[2], size[2], min[2], max[2]);
        for z in z0..=z1 {
            let pz = (z as f32 - half[2]) * cell;
            for y in y0..=y1 {
                let py = (y as f32 - half[1]) * cell;
                for x in x0..=x1 {
                    let point = [(x as f32 - half[0]) * cell, py, pz];
                    if !emitter.mask.contains(point) {
                        continue;
                    }
                    let weight = shape::weight(&emitter.shape, point);
                    if weight <= 0.0 {
                        continue;
                    }
                    let index = x + size[0] * (y + size[1] * z);
                    let value = field[index as usize] + load * weight;
                    field[index as usize] = value.min(MAX_FUEL);
                }
            }
        }
    }
    field
}

/// Inclusive cell range that covers `min..max` metres, clipped to the grid.
fn cell_span(cell: f32, half: f32, count: u32, min: f32, max: f32) -> [u32; 2] {
    let last = count.saturating_sub(1);
    if !(cell.is_finite() && cell > 0.0) || count == 0 {
        return [0, 0];
    }
    let low = (min / cell + half).floor() as i64 - 1;
    let high = (max / cell + half).ceil() as i64 + 1;
    if high < 0 || low > last as i64 {
        return [0, 0];
    }
    let low = low.clamp(0, last as i64) as u32;
    let high = high.clamp(0, last as i64) as u32;
    if high < low {
        return [0, 0];
    }
    [low, high]
}
