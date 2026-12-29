//! Emitter fields taken at every substep moment of a frame.
//!
//! A frame is not one instant: the solver takes `substeps` steps inside it. A
//! shape that is keyed to move is read at each of those moments, and the
//! results are merged, so a fast shape leaves a trail instead of jumping from
//! one place to the next between frames.

use openember_core::Grid;

use crate::sample::{EmitterFields, emitter_fields_with_span};
use crate::{EmitterSource, Timeline};

/// Highest number of moments one frame is sampled at.
const MAX_STEPS: u32 = 8;

/// Samples every emitter at each substep moment of `frame` and merges them.
///
/// `frame` may be fractional: it is the frame the solver is working on. `time`
/// is seconds since the run start, used for the emitter start and duration.
pub fn emitter_fields_over(
    grid: Grid,
    emitters: &[EmitterSource],
    timeline: &Timeline,
    frame: f32,
    substeps: u32,
    time: f32,
) -> EmitterFields {
    let steps = substeps.clamp(1, MAX_STEPS);
    let span = timeline.frame_count() as f32 / timeline.fps.max(1) as f32;
    let mut merged = EmitterFields::default();
    for step in 0..steps {
        let at = frame + step as f32 / steps as f32;
        let moved: Vec<EmitterSource> = emitters
            .iter()
            .map(|emitter| at_frame(emitter, timeline, at))
            .collect();
        let fields = emitter_fields_with_span(grid, &moved, time, span);
        merge(&mut merged, &fields);
    }
    merged
}

/// One emitter with its shape read at `frame`, and its mesh points moved with
/// it. The compiled shape holds no keys, so a scene without Shape keys gives
/// back the same emitter it was given.
fn at_frame(emitter: &EmitterSource, timeline: &Timeline, frame: f32) -> EmitterSource {
    let base = emitter.shape.position;
    let mut out = emitter.clone();
    out.shape = crate::shape_keys::animated(&emitter.shape, timeline, frame);
    let shift = [
        out.shape.position[0] - base[0],
        out.shape.position[1] - base[1],
        out.shape.position[2] - base[2],
    ];
    if shift != [0.0; 3] {
        for point in &mut out.samples {
            point[0] += shift[0];
            point[1] += shift[1];
            point[2] += shift[2];
        }
    }
    out
}

/// Adds `from` into `into`, growing the box and keeping the strongest value of
/// each cell.
fn merge(into: &mut EmitterFields, from: &EmitterFields) {
    if from.size.contains(&0) || from.density.is_empty() {
        return;
    }
    if into.size.contains(&0) || into.density.is_empty() {
        *into = from.clone();
        return;
    }
    let mut min = [0u32; 3];
    let mut span = [0u32; 3];
    for axis in 0..3 {
        let low = into.min[axis].min(from.min[axis]);
        let high = (into.min[axis] + into.size[axis]).max(from.min[axis] + from.size[axis]);
        min[axis] = low;
        span[axis] = high - low;
    }
    let cells = span[0] as usize * span[1] as usize * span[2] as usize;
    let mut out = EmitterFields {
        min,
        size: span,
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
        weight: vec![0.0; cells],
    };
    copy_into(into, &mut out);
    copy_into(from, &mut out);
    *into = out;
}

/// Writes one field's cells into the union box, keeping the stronger value.
fn copy_into(from: &EmitterFields, out: &mut EmitterFields) {
    let y_span = out.size[1] as usize;
    let x_span = out.size[0] as usize;
    for z in 0..from.size[2] {
        for y in 0..from.size[1] {
            for x in 0..from.size[0] {
                let source = x as usize
                    + from.size[0] as usize * (y as usize + from.size[1] as usize * z as usize);
                let cell = [
                    from.min[0] + x - out.min[0],
                    from.min[1] + y - out.min[1],
                    from.min[2] + z - out.min[2],
                ];
                let target =
                    cell[0] as usize + x_span * (cell[1] as usize + y_span * cell[2] as usize);
                if target >= out.density.len() || source >= from.density.len() {
                    continue;
                }
                out.density[target] = out.density[target].max(from.density[source]);
                out.temperature[target] = out.temperature[target].max(from.temperature[source]);
                if from.weight[source] > out.weight[target] {
                    out.weight[target] = from.weight[source];
                    out.velocity[target] = from.velocity[source];
                }
            }
        }
    }
}
