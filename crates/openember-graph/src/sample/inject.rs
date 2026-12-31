//! Per-cell sources for the solver's field injection.
//!
//! An emitter writes three things: density from its `fuel`, its own
//! `temperature`, and a velocity target from `velocity` times
//! `velocity_rate`. The samples cover the box that holds every active emitter,
//! so the app uploads one small block instead of the whole grid.
//!
//! Several emitters that cover the same cell mix in proportion to their
//! `EmitterSource::weight`: each contribution is scaled by the weight and the
//! sum is divided by the total weight, so weights 0.75 and 0.25 give a 75/25
//! mix and a weight of zero removes the emitter from the mix.

use openember_core::Grid;

use crate::EmitterSource;
use crate::params::ParticleParams;
use crate::sample::flight::{Puff, puffs_with_env};
use crate::sample::{mesh, shape};

/// Per-cell sources over one box of cells, row-major with x fastest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmitterFields {
    /// First cell of the box, in cells.
    pub min: [u32; 3],
    /// Size of the box, in cells.
    pub size: [u32; 3],
    /// Density target per cell.
    pub density: Vec<f32>,
    /// Temperature target per cell.
    pub temperature: Vec<f32>,
    /// Velocity target per cell, in metres per second.
    pub velocity: Vec<[f32; 3]>,
    /// How strongly the velocity target applies, 0 to 1. This is the shape
    /// coverage of the strongest emitter at the cell, not the emitter blend
    /// weight, which is already folded into density and temperature.
    pub weight: Vec<f32>,
}

/// Samples every active emitter into one box.
///
/// `time` is seconds since the run start. With no active emitter the box has a
/// zero size and every vector is empty.
pub fn emitter_fields(grid: Grid, emitters: &[EmitterSource], time: f32) -> EmitterFields {
    emitter_fields_with_span(grid, emitters, time, 1.0)
}

/// Samples every active emitter into one box, using `span` seconds for an
/// emitter without a duration when it evaluates an emission curve.
pub fn emitter_fields_with_span(
    grid: Grid,
    emitters: &[EmitterSource],
    time: f32,
    span: f32,
) -> EmitterFields {
    let active: Vec<&EmitterSource> = emitters
        .iter()
        .filter(|emitter| emitter.is_active(time) && emitter.weight > 0.0)
        .collect();
    let size = grid.size;
    if active.is_empty() || size.contains(&0) {
        return EmitterFields::default();
    }
    let factors: Vec<(f32, f32)> = active
        .iter()
        .map(|emitter| {
            let age =
                crate::params::normalized_age(time, emitter.start_time, emitter.duration, span);
            (
                emitter.density_curve.factor(age),
                emitter.temperature_curve.factor(age),
            )
        })
        .collect();

    let clouds: Vec<Vec<Puff>> = active
        .iter()
        .map(|emitter| match (&emitter.burst, &emitter.particles) {
            (Some(burst), _) => burst_puffs(burst, time),
            (None, Some(params)) => puffs_with_env(
                params,
                time,
                &emitter.samples,
                &emitter.forces,
                &[],
                None,
                &emitter.masks,
            ),
            _ => Vec::new(),
        })
        .collect();
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for emitter in &active {
        let (mut min, mut max) = shape::bounds(&emitter.shape);
        if !emitter.samples.is_empty() {
            let (mesh_min, mesh_max) = mesh::bounds(&emitter.samples);
            for axis in 0..3 {
                min[axis] = min[axis].min(mesh_min[axis]);
                max[axis] = max[axis].max(mesh_max[axis]);
            }
        }
        if emitter.flame_sheet > 0.0 {
            let sheet_y = emitter.shape.position[1] + emitter.sheet_height.max(0.0);
            min[1] = min[1].min(sheet_y - 0.08);
            max[1] = max[1].max(sheet_y + 0.08);
        }
        // The leaning path moves every point above the base sideways, so the
        // sampled box grows by the widest horizontal shift.
        let lean = emitter.lean_angle.to_radians().tan().abs();
        let rise = (max[1] - emitter.shape.position[1]).max(0.0);
        let shift = rise * lean;
        min[0] -= shift;
        max[0] += shift;
        min[2] -= shift;
        max[2] += shift;
        for axis in 0..3 {
            low[axis] = low[axis].min(min[axis]);
            high[axis] = high[axis].max(max[axis]);
        }
    }
    // The puffs of every particle emitter and burst, placed from their own
    // age, so the same frame always gives the same cloud.
    for cloud in &clouds {
        for puff in cloud {
            for axis in 0..3 {
                low[axis] = low[axis].min(puff.at[axis] - puff.radius);
                high[axis] = high[axis].max(puff.at[axis] + puff.radius);
            }
        }
    }
    // Sample cells are computed once, not per cell: a mesh shape can hold
    // thousands of points.
    let sample_cells: Vec<Vec<u32>> = active
        .iter()
        .map(|emitter| {
            if emitter.samples.is_empty() {
                return Vec::new();
            }
            // Lean the mesh samples before their cells are computed, so the
            // leaned point tested in the cell loop finds the same cell.
            let base_y = emitter.shape.position[1];
            let lean = emitter.lean_angle.to_radians().tan();
            let leaned: Vec<[f32; 3]> = emitter
                .samples
                .iter()
                .map(|sample| {
                    let rise = (sample[1] - base_y).max(0.0);
                    let mut position = *sample;
                    if rise > 0.0 && lean.abs() > 1.0e-6 {
                        position[0] -= rise * lean;
                    }
                    position
                })
                .collect();
            mesh::sample_cells(grid, &leaned)
        })
        .collect();
    let cell = grid.cell_size;
    let half = [
        size[0] as f32 * 0.5,
        size[1] as f32 * 0.5,
        size[2] as f32 * 0.5,
    ];
    let mut min = [0u32; 3];
    let mut span = [0u32; 3];
    for axis in 0..3 {
        let (start, end) = cell_span(cell, half[axis], size[axis], low[axis], high[axis]);
        min[axis] = start;
        span[axis] = end + 1 - start;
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

    for z in 0..span[2] {
        let pz = (min[2] + z) as f32 - half[2];
        for y in 0..span[1] {
            let py = (min[1] + y) as f32 - half[1];
            for x in 0..span[0] {
                let px = (min[0] + x) as f32 - half[0];
                let point = [px * cell, py * cell, pz * cell];
                let index =
                    x as usize + span[0] as usize * (y as usize + span[1] as usize * z as usize);
                let cell_index = [min[0] + x, min[1] + y, min[2] + z];
                if let Some((density, heat, target, weight)) = cell_source(
                    &active,
                    &factors,
                    &sample_cells,
                    point,
                    cell_index,
                    size,
                    cell,
                    time,
                ) {
                    out.density[index] = density;
                    out.temperature[index] = heat;
                    out.velocity[index] = target;
                    out.weight[index] = weight;
                }
            }
        }
    }
    // Puffs are splatted after the cell loop, so a cloud that rises above its
    // shape still lands in the block.
    for ((emitter, cloud), &(density_factor, heat_factor)) in
        active.iter().zip(&clouds).zip(factors.iter())
    {
        if cloud.is_empty() {
            continue;
        }
        if let Some(burst) = &emitter.burst {
            let params = ParticleParams {
                fuel: burst.fuel,
                heat: burst.heat,
                roundness: 1.0,
                sharpness: 0.5,
                colour_over_life: vec![crate::params::ColourStop::new(0.0, [1.0; 3])],
                ..ParticleParams::default()
            };
            let blend = emitter.weight.clamp(0.0, 1.0);
            if blend > 0.0 {
                splat(
                    &mut out,
                    grid,
                    cloud,
                    &params,
                    blend,
                    density_factor,
                    heat_factor,
                );
            }
            continue;
        }
        let Some(params) = &emitter.particles else {
            continue;
        };
        let blend = emitter.weight.clamp(0.0, 1.0);
        if blend > 0.0 {
            splat(
                &mut out,
                grid,
                cloud,
                params,
                blend,
                density_factor,
                heat_factor,
            );
        }
    }
    out
}

/// Every particle of a burst at `time`, as puffs for the splat.
fn burst_puffs(params: &crate::params::BurstParams, time: f32) -> Vec<Puff> {
    crate::params::burst_particles(params, time)
        .into_iter()
        .map(|particle| Puff {
            at: particle.at,
            radius: particle.radius,
            life: particle.life,
            age_seconds: particle.age,
            velocity: particle.velocity,
            frozen: false,
        })
        .collect()
}

/// Adds one cloud of puffs into the field block, scaled by the emitter's
/// blend weight.
fn splat(
    out: &mut EmitterFields,
    grid: Grid,
    cloud: &[Puff],
    params: &ParticleParams,
    blend: f32,
    density_factor: f32,
    heat_factor: f32,
) {
    let cell = grid.cell_size;
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    let sharpness = params.sharpness.clamp(0.0, 1.0);
    for puff in cloud {
        // A frozen puff injects nothing until it unfreezes.
        if puff.frozen {
            continue;
        }
        let colour = params.colour_at(puff.life);
        let heat =
            params.heat.max(0.0) * (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]);
        let radius = puff.radius;
        let low = [
            ((puff.at[0] - radius) / cell + half[0]).floor() as i64,
            ((puff.at[1] - radius) / cell + half[1]).floor() as i64,
            ((puff.at[2] - radius) / cell + half[2]).floor() as i64,
        ];
        let high = [
            ((puff.at[0] + radius) / cell + half[0]).ceil() as i64,
            ((puff.at[1] + radius) / cell + half[1]).ceil() as i64,
            ((puff.at[2] + radius) / cell + half[2]).ceil() as i64,
        ];
        for z in low[2].max(out.min[2] as i64)..=high[2].min((out.min[2] + out.size[2]) as i64 - 1)
        {
            for y in
                low[1].max(out.min[1] as i64)..=high[1].min((out.min[1] + out.size[1]) as i64 - 1)
            {
                for x in low[0].max(out.min[0] as i64)
                    ..=high[0].min((out.min[0] + out.size[0]) as i64 - 1)
                {
                    let point = [
                        (x as f32 + 0.5 - half[0]) * cell,
                        (y as f32 + 0.5 - half[1]) * cell,
                        (z as f32 + 0.5 - half[2]) * cell,
                    ];
                    let d = [
                        point[0] - puff.at[0],
                        point[1] - puff.at[1],
                        point[2] - puff.at[2],
                    ];
                    // Roundness blends a round puff with a square one.
                    let round = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / radius;
                    let square = d[0].abs().max(d[1].abs()).max(d[2].abs()) / radius;
                    let distance = round * params.roundness.clamp(0.0, 1.0)
                        + square * (1.0 - params.roundness.clamp(0.0, 1.0));
                    if distance >= 1.0 {
                        continue;
                    }
                    let mut w = 1.0 - distance;
                    w = w.powf(1.0 + sharpness * 3.0);
                    let index = (x - out.min[0] as i64) as usize
                        + out.size[0] as usize
                            * ((y - out.min[1] as i64) as usize
                                + out.size[1] as usize * (z - out.min[2] as i64) as usize);
                    let w = w * blend;
                    out.density[index] += params.fuel.max(0.0) * density_factor * w;
                    out.temperature[index] += heat * heat_factor * w;
                    out.weight[index] = out.weight[index].max(w);
                }
            }
        }
    }
}

/// Adds up every emitter that covers `point`. `None` when none does.
/// The life-curve factors and the merged cell context are both required here.
#[allow(clippy::too_many_arguments)]
fn cell_source(
    emitters: &[&EmitterSource],
    factors: &[(f32, f32)],
    sample_cells: &[Vec<u32>],
    point: [f32; 3],
    cell: [u32; 3],
    grid: [u32; 3],
    cell_size: f32,
    time: f32,
) -> Option<(f32, f32, [f32; 3], f32)> {
    let index = cell[0] + grid[0] * (cell[1] + grid[1] * cell[2]);
    let mut density = 0.0;
    let mut heat = 0.0;
    let mut target = [0.0; 3];
    let mut sum = 0.0;
    let mut weight = 0.0_f32;
    for ((emitter, cells), &(density_factor, heat_factor)) in
        emitters.iter().zip(sample_cells).zip(factors.iter())
    {
        if !emitter.mask.contains(point) {
            continue;
        }
        let blend = emitter.weight.clamp(0.0, 1.0);
        if blend <= 0.0 {
            continue;
        }
        // 0.60.0 emitter path: the base stays at the shape and gas higher up
        // shifts along the lean angle. Sampling the shifted point bends the
        // whole source path, including its masks and flame sheet.
        let base_y = emitter.shape.position[1];
        let rise = (point[1] - base_y).max(0.0);
        let lean = emitter.lean_angle.to_radians().tan();
        let point = if rise > 0.0 && lean.abs() > 1.0e-6 {
            [point[0] - rise * lean, point[1], point[2]]
        } else {
            point
        };
        let own_mask = crate::masks::combined_mask_factor(&emitter.masks, point);
        if own_mask <= 0.0 {
            continue;
        }
        let cover = if cells.is_empty() {
            shape::weight(&emitter.shape, point)
        } else if cells.binary_search(&index).is_ok() {
            1.0
        } else {
            0.0
        };
        // The flame sheet is independent of the emitter shape at `point`: it is
        // a thin horizontal reaction layer above the source, tested against the
        // flat footprint so a cell above the shape can still carry the sheet.
        let mut sheet_cover = 0.0_f32;
        let mut sheet_wobble = 1.0_f32;
        if emitter.flame_sheet > 0.0 && cells.is_empty() {
            let sheet_y = emitter.shape.position[1] + emitter.sheet_height.max(0.0);
            let thickness = (cell_size * 0.9).max(0.025);
            let vertical = (1.0 - (point[1] - sheet_y).abs() / thickness).clamp(0.0, 1.0);
            if vertical > 0.0 {
                let flat = [point[0], emitter.shape.position[1], point[2]];
                let flat_cover = shape::weight(&emitter.shape, flat);
                if flat_cover > 0.0 {
                    sheet_cover = flat_cover * vertical * emitter.flame_sheet.clamp(0.0, 1.0);
                    sheet_wobble = 0.85
                        + 0.15 * ((time * 13.0 + jitter(cell, 21) * std::f32::consts::TAU).sin());
                }
            }
        }
        if cover <= 0.0 && sheet_cover <= 0.0 {
            continue;
        }
        // One emitter share in the mix denominator, even where the base shape
        // and the sheet overlap. Contributions are scaled by the same share.
        let share = cover.max(sheet_cover);
        let w = cover * blend;
        let sw = sheet_cover * blend;
        // The shape carries its own gain, so a keyed density or temperature
        // changes the injection without recompiling the graph.
        let density_gain = emitter.shape.density.max(0.0);
        let heat_gain = emitter.shape.temperature.max(0.0);
        let speed_gain = emitter.shape.emit_velocity.max(0.0);
        let (fuel, temperature) = if cells.is_empty() {
            (
                emitter.fuel.max(0.0) * density_gain * density_factor,
                emitter.temperature.max(0.0) * heat_gain * heat_factor,
            )
        } else {
            (
                emitter.fuel.max(0.0) * emitter.sample_density * density_gain * density_factor,
                emitter.sample_temperature.max(0.0) * heat_gain * heat_factor,
            )
        };
        // The footprint is never the primitive: the shape noise moves its
        // edge, this low-frequency flicker changes it every frame, and the
        // life curve drops the top of the source to about 15 percent.
        let flicker = 0.82
            + 0.18 * ((time * 7.0 + jitter(cell, 9) * std::f32::consts::TAU).sin() * 0.5 + 0.5);
        let span = emitter
            .shape
            .radius
            .max(emitter.shape.size[1] * 0.5)
            .max(0.05);
        let height = ((point[1] - emitter.shape.position[1] + span) / (2.0 * span)).clamp(0.0, 1.0);
        let life = 1.0 - 0.85 * smoothstep(0.7, 1.0, height);
        let gain = flicker * life;
        // A Ring shape tears its fuel rate and injection velocity with seeded
        // multi-octave noise; every other shape returns the neutral gains.
        let ring = shape::ring_modulation(&emitter.shape, point, cell_size, time);
        density += fuel * w * own_mask * gain * ring.fuel;
        heat += temperature * w * own_mask * gain;
        let axis = unit(emitter.velocity);
        let lean_speed = emitter.velocity_rate * speed_gain * ring.speed;
        for (channel, slot) in target.iter_mut().enumerate() {
            let speed = lean_speed * (1.0 + jitter(cell, channel as u32));
            let lateral = if channel == 1 {
                0.0
            } else {
                ring.lateral[channel] * emitter.velocity_rate
            };
            let path_push = if channel == 0 { lean_speed * lean } else { 0.0 };
            *slot += (axis[channel] * speed + lateral + path_push)
                * w
                * emitter.shape.mesh.velocity_mask[channel];
        }
        // Emitter pressure: a radial push away from the shape centre that fades
        // to zero at the shape edge plus the falloff distance. Zero is off, so
        // a default emitter injects exactly what it did before.
        if emitter.pressure != 0.0 && w > 0.0 {
            let offset = [
                point[0] - emitter.shape.position[0],
                point[1] - emitter.shape.position[1],
                point[2] - emitter.shape.position[2],
            ];
            let distance =
                (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
            let extent = emitter
                .shape
                .radius
                .max(emitter.shape.size[0] * 0.5)
                .max(emitter.shape.size[1] * 0.5)
                .max(emitter.shape.size[2] * 0.5)
                .max(0.05);
            let outer = extent + emitter.pressure_falloff.max(0.0);
            let falloff = (1.0 - distance / outer).clamp(0.0, 1.0);
            if falloff > 0.0 {
                let direction = unit(offset);
                let push = emitter.pressure * falloff * w;
                for (channel, slot) in target.iter_mut().enumerate() {
                    *slot += direction[channel] * push;
                }
            }
        }
        // Soot: extra dark smoke mass carried with the same emitter controls.
        if emitter.soot > 0.0 && w > 0.0 {
            density += emitter.soot.clamp(0.0, 2.0) * fuel * w * own_mask * gain * 0.65;
        }
        // Flame sheet contribution: thin fast reaction layer above the source.
        if sw > 0.0 {
            let speed = emitter.sheet_speed.max(0.0);
            density += fuel * sw * own_mask * 0.55;
            heat += emitter.temperature.max(0.0) * heat_gain * sw * own_mask * 1.35;
            target[1] += speed * sw * own_mask * sheet_wobble;
            target[0] += jitter(cell, 22) * speed * 0.18 * sw;
            target[2] += jitter(cell, 23) * speed * 0.18 * sw;
        }
        sum += share * blend;
        weight = weight.max(share.min(1.0));
    }
    if sum <= 0.0 {
        return None;
    }
    for slot in &mut target {
        *slot /= sum;
    }
    Some((density / sum, heat / sum, target, weight))
}

/// Smooth 0 to 1 ramp between `edge0` and `edge1`.
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Unit vector in the direction of `v`, or zero when `v` has no length.
fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return [0.0; 3];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// About ±15 percent, the same for the same cell and channel every time.
fn jitter(cell: [u32; 3], channel: u32) -> f32 {
    let mut h = cell[0]
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(cell[1].wrapping_mul(0x85EB_CA77))
        .wrapping_add(cell[2].wrapping_mul(0xC2B2_AE3D))
        .wrapping_add(channel.wrapping_mul(0x27D4_EB2F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    let unit = (h & 0xFFFF) as f32 / 65_535.0;
    (unit * 2.0 - 1.0) * 0.15
}

/// Inclusive first and last cell that cover `min..max` metres, inside the grid.
fn cell_span(cell: f32, half: f32, count: u32, min: f32, max: f32) -> (u32, u32) {
    let last = count.saturating_sub(1);
    if !(cell.is_finite() && cell > 0.0) || count == 0 {
        return (0, 0);
    }
    let low = (min / cell + half).floor() as i64;
    let high = (max / cell + half).ceil() as i64;
    let low = low.clamp(0, last as i64) as u32;
    let high = high.clamp(0, last as i64) as u32;
    (low.min(high), high)
}
