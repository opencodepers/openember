//! CPU port of the GPU force pass (`openember-gpu/src/solver/force.wgsl`).
//!
//! The desktop CPU fallback does not run graph Force nodes on the volume; the
//! GPU solver does, one dispatch per force per substep. This module gives the
//! browser build the same rules on the CPU reference fields: the nine force
//! kinds, the channel mask, the box falloff, the region cut from Shape and Mask
//! inputs, the per-force strength scale from the mask chain, and the scalar
//! transport along the force. Wind, vortex, drag, line, toroidal, point,
//! turbulence, vector field and vorticles all follow the shader's formulas.
//!
//! One difference, stated in the docs: the browser applies the forces once per
//! output frame just before the solver step, with the frame `dt`, while the GPU
//! solver runs them every substep. The fields stay deterministic and real.

use crate::{CompiledForce, ForceKind};
use openember_core::Volume;

const MASK_DENSITY: u32 = 1;
const MASK_TEMPERATURE: u32 = 2;
const MASK_VX: u32 = 4;

/// Largest velocity one call may gain from a force, in metres per second,
/// the same cap as the shader.
const MAX_ADDED: f32 = 1.5;

#[derive(Clone, Copy)]
struct Vec3([f32; 3]);

impl Vec3 {
    #[inline(always)]
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z])
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self([
            self.0[0] + other.0[0],
            self.0[1] + other.0[1],
            self.0[2] + other.0[2],
        ])
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self([
            self.0[0] - other.0[0],
            self.0[1] - other.0[1],
            self.0[2] - other.0[2],
        ])
    }
    #[inline(always)]
    fn mul(self, s: f32) -> Self {
        Self([self.0[0] * s, self.0[1] * s, self.0[2] * s])
    }
    #[inline(always)]
    fn dot(self, other: Self) -> f32 {
        self.0[0] * other.0[0] + self.0[1] * other.0[1] + self.0[2] * other.0[2]
    }
    #[inline(always)]
    fn cross(self, other: Self) -> Self {
        Self([
            self.0[1] * other.0[2] - self.0[2] * other.0[1],
            self.0[2] * other.0[0] - self.0[0] * other.0[2],
            self.0[0] * other.0[1] - self.0[1] * other.0[0],
        ])
    }
    #[inline(always)]
    fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    #[inline(always)]
    fn safe_normal(self) -> Self {
        let len = self.length();
        if len < 1.0e-6 || len.is_nan() {
            return Self([0.0; 3]);
        }
        self.mul(1.0 / len)
    }
}

#[inline(always)]
fn safe_normal(v: [f32; 3]) -> Vec3 {
    Vec3(v).safe_normal()
}

#[inline(always)]
fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn falloff(t: f32, mode: u32) -> f32 {
    let left = clamp01(1.0 - t);
    if mode == 0 {
        return left;
    }
    if mode == 2 {
        let near = left * left;
        let far = t * t * 0.25;
        return near / (near + far + 1.0e-6);
    }
    left * left
}

/// Weight of the region the force is cut to, from its Shape and Mask inputs.
fn region_weight(force: &CompiledForce, point: Vec3) -> f32 {
    let region = &force.region;
    if region.kind == 0 {
        return 1.0;
    }
    let soft = region.softness.max(1.0e-4);
    let d = point.sub(Vec3(region.centre));
    match region.kind {
        3 => {
            // Cylinder: radius in size.x, height in size.y, along the axis.
            let axis = safe_normal(region.axis).add(Vec3::new(0.0, 1.0e-6, 0.0));
            let along = d.dot(axis);
            let radial = d.sub(axis.mul(along));
            let radius = (region.size[0] * 0.5).max(1.0e-4);
            let half = (region.size[1] * 0.5).max(1.0e-4);
            if along.abs() > half || radial.length() > radius {
                return 0.0;
            }
            let edge_radial = clamp01((radial.length() - (radius - soft)) / soft);
            let edge_cap = clamp01((along.abs() - (half - soft)) / soft);
            let e = edge_radial.max(edge_cap);
            1.0 - e * e
        }
        2 => {
            let radius = (region.size[0] * 0.5).max(1.0e-4);
            let t = clamp01((d.length() - (radius - soft)) / soft);
            1.0 - t * t
        }
        _ => {
            let half = Vec3([
                (region.size[0] * 0.5).max(1.0e-4),
                (region.size[1] * 0.5).max(1.0e-4),
                (region.size[2] * 0.5).max(1.0e-4),
            ]);
            let t = Vec3([
                d.0[0].abs() / half.0[0],
                d.0[1].abs() / half.0[1],
                d.0[2].abs() / half.0[2],
            ]);
            if t.0[0] > 1.0 || t.0[1] > 1.0 || t.0[2] > 1.0 {
                return 0.0;
            }
            let edge = Vec3([
                ((d.0[0].abs() - (half.0[0] - soft)) / soft).max(0.0),
                ((d.0[1].abs() - (half.0[1] - soft)) / soft).max(0.0),
                ((d.0[2].abs() - (half.0[2] - soft)) / soft).max(0.0),
            ]);
            let e = clamp01(edge.0[0].max(edge.0[1]).max(edge.0[2]));
            1.0 - e * e
        }
    }
}

fn hash01(seed: u32, index: u32) -> f32 {
    let mut h = seed
        .wrapping_mul(747_796_405)
        .wrapping_add(index.wrapping_mul(2_891_336_453));
    h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(3_266_489_917);
    h ^= h >> 16;
    h as f32 / 4294967295.0
}

fn hash_point(force: &CompiledForce, index: u32) -> Vec3 {
    let a = hash01(force.seed, index * 3 + 1) - 0.5;
    let b = hash01(force.seed, index * 3 + 2) - 0.5;
    let c = hash01(force.seed, index * 3 + 3) - 0.5;
    Vec3([a * force.size[0], b * force.size[1], c * force.size[2]])
}

fn hash_axis(force: &CompiledForce, index: u32) -> Vec3 {
    let a = hash01(force.seed, index * 3 + 11) * 2.0 - 1.0;
    let b = hash01(force.seed, index * 3 + 12) * 2.0 - 1.0;
    let c = hash01(force.seed, index * 3 + 13) * 2.0 - 1.0;
    safe_normal([a, b + 0.001, c])
}

fn hash_value(p: [i32; 3], seed: u32) -> f32 {
    let mut h = (p[0] as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((p[1] as u32).wrapping_mul(668_265_263))
        .wrapping_add((p[2] as u32).wrapping_mul(2_147_483_647))
        .wrapping_add(seed.wrapping_mul(97_463_448));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn value_noise(p: Vec3, seed: u32) -> f32 {
    let base = [
        p.0[0].floor() as i32,
        p.0[1].floor() as i32,
        p.0[2].floor() as i32,
    ];
    let f = Vec3([
        p.0[0] - p.0[0].floor(),
        p.0[1] - p.0[1].floor(),
        p.0[2] - p.0[2].floor(),
    ]);
    let w = Vec3([
        f.0[0] * f.0[0] * (3.0 - 2.0 * f.0[0]),
        f.0[1] * f.0[1] * (3.0 - 2.0 * f.0[1]),
        f.0[2] * f.0[2] * (3.0 - 2.0 * f.0[2]),
    ]);
    let at =
        |dx: i32, dy: i32, dz: i32| hash_value([base[0] + dx, base[1] + dy, base[2] + dz], seed);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = mix(at(0, 0, 0), at(1, 0, 0), w.0[0]);
    let x10 = mix(at(0, 1, 0), at(1, 1, 0), w.0[0]);
    let x01 = mix(at(0, 0, 1), at(1, 0, 1), w.0[0]);
    let x11 = mix(at(0, 1, 1), at(1, 1, 1), w.0[0]);
    let y0 = mix(x00, x10, w.0[1]);
    let y1 = mix(x01, x11, w.0[1]);
    mix(y0, y1, w.0[2])
}

fn noise_direction(
    point: Vec3,
    scale: f32,
    octaves_in: u32,
    time: f32,
    speed: f32,
    seed: u32,
) -> Vec3 {
    let span = scale.max(1.0e-4);
    let octaves = octaves_in.clamp(1, 4);
    let mut sum = Vec3([0.0; 3]);
    let mut amplitude = 1.0f32;
    let mut frequency = 1.0f32;
    let mut total = 0.0f32;
    for _ in 0..octaves {
        let p = point
            .mul(frequency / span)
            .add(Vec3([time * speed, time * speed, time * speed]));
        let channel = Vec3([
            value_noise(p, seed),
            value_noise(p.add(Vec3::new(31.7, 0.0, 0.0)), seed.wrapping_add(7)),
            value_noise(p.add(Vec3::new(0.0, 57.3, 0.0)), seed.wrapping_add(13)),
        ]);
        let centred = Vec3([
            channel.0[0] * 2.0 - 1.0,
            channel.0[1] * 2.0 - 1.0,
            channel.0[2] * 2.0 - 1.0,
        ]);
        sum = sum.add(centred.mul(amplitude));
        total += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    if total <= 0.0 {
        return Vec3([0.0; 3]);
    }
    sum.mul(1.0 / total).safe_normal()
}

/// Weight of the force region at `point`, from 0 outside to 1 in its core.
/// The shape is a box, a sphere or a cylinder; `falloff` is the soft edge.
#[inline(always)]
fn box_weight(force: &CompiledForce, point: Vec3) -> f32 {
    let half = Vec3([
        (force.size[0] * 0.5).max(1.0e-4),
        (force.size[1] * 0.5).max(1.0e-4),
        (force.size[2] * 0.5).max(1.0e-4),
    ]);
    let soft = (force.falloff * 0.5).max(1.0e-4);
    let d = point.sub(Vec3(force.centre));
    match force.falloff_shape {
        crate::ForceFalloffShape::Sphere => {
            let radius = half.0[0];
            let t = d.length() / radius;
            if t > 1.0 {
                return 0.0;
            }
            let edge = clamp01((t - (1.0 - soft)) / soft);
            1.0 - edge * edge
        }
        crate::ForceFalloffShape::Cylinder => {
            let radial = (d.0[0] * d.0[0] + d.0[2] * d.0[2]).sqrt() / half.0[0];
            let axial = d.0[1].abs() / half.0[1];
            if radial > 1.0 || axial > 1.0 {
                return 0.0;
            }
            let edge_r = clamp01((radial - (1.0 - soft)) / soft);
            let edge_a = clamp01((axial - (1.0 - soft)) / soft);
            let edge = edge_r.max(edge_a);
            1.0 - edge * edge
        }
        crate::ForceFalloffShape::Box => {
            let t = [
                d.0[0].abs() / half.0[0],
                d.0[1].abs() / half.0[1],
                d.0[2].abs() / half.0[2],
            ];
            if t[0] > 1.0 || t[1] > 1.0 || t[2] > 1.0 {
                return 0.0;
            }
            let mut w = 1.0;
            for value in t {
                let edge = clamp01((value - (1.0 - soft)) / soft);
                w *= 1.0 - edge * edge;
            }
            w
        }
    }
}

#[inline(always)]
fn force_weight(force: &CompiledForce, point: Vec3) -> f32 {
    box_weight(force, point) * region_weight(force, point)
}

/// Acceleration in metres per second squared at `point`.
#[inline(always)]
fn acceleration(force: &CompiledForce, point: Vec3, strength: f32, time: f32, axis: Vec3) -> Vec3 {
    let weight = force_weight(force, point);
    if weight <= 0.0 {
        return Vec3([0.0; 3]);
    }
    let falloff_mode = force.falloff_mode.code();
    match force.kind {
        ForceKind::Wind => axis.mul(strength * weight),
        ForceKind::Vortex => {
            let d = point.sub(Vec3(force.centre));
            let radial = d.sub(axis.mul(d.dot(axis)));
            let swirl = falloff(radial.length() / force.radius.max(1.0e-4), falloff_mode) * weight;
            let tangential = safe_normal(axis.cross(radial).0).mul(strength * swirl);
            let radial_force = safe_normal(radial.0).mul(strength * force.pull * swirl);
            tangential.add(radial_force)
        }
        ForceKind::Drag => Vec3([0.0; 3]),
        ForceKind::Line => {
            let d = point.sub(Vec3(force.centre));
            let along = d.dot(axis);
            if along.abs() > force.length.max(1.0e-4) {
                return Vec3([0.0; 3]);
            }
            let radial = d.sub(axis.mul(along));
            let w = falloff(
                clamp01(radial.length() / force.radius.max(1.0e-4)),
                falloff_mode,
            ) * weight;
            axis.mul(strength * w)
        }
        ForceKind::Toroidal => {
            let d = point.sub(Vec3(force.centre));
            let radial = d.sub(axis.mul(d.dot(axis)));
            let ring = safe_normal(radial.0);
            let nearest = Vec3(force.centre).add(ring.mul(force.radius));
            let to_ring = nearest.sub(point);
            let tube = (force.radius * 0.5).max(1.0e-4);
            let w = falloff(clamp01(to_ring.length() / tube), falloff_mode) * weight;
            let tangent = safe_normal(axis.cross(ring).0);
            let swirl = tangent.mul(strength * force.swirl * w);
            let pull = safe_normal(to_ring.0).mul(strength * force.pull * w);
            swirl.add(pull)
        }
        ForceKind::Point => {
            let d = point.sub(Vec3(force.centre));
            let w = falloff(clamp01(d.length() / force.radius.max(1.0e-4)), falloff_mode) * weight;
            let sign = if force.pull < 0.0 { -1.0 } else { 1.0 };
            safe_normal(d.0).mul(strength * w * sign)
        }
        ForceKind::VectorField => {
            let field = noise_direction(point, force.scale, force.octaves, 0.0, 0.0, force.seed);
            field.mul(strength * weight)
        }
        ForceKind::Vorticles => {
            let count = force.vorticles.min(32);
            if count == 0 {
                return Vec3([0.0; 3]);
            }
            let mut sum = Vec3([0.0; 3]);
            for i in 0..count {
                let at = Vec3(force.centre).add(hash_point(force, i));
                let axis = hash_axis(force, i);
                let d = point.sub(at);
                let radial = d.sub(axis.mul(d.dot(axis)));
                let w = falloff(
                    clamp01(radial.length() / force.vorticle_size.max(1.0e-4)),
                    falloff_mode,
                );
                sum = sum.add(safe_normal(axis.cross(radial).0).mul(w * force.spin));
            }
            sum.mul(strength * weight / (count as f32).sqrt())
        }
        ForceKind::Turbulence => {
            let noise = noise_direction(
                point,
                force.scale,
                force.octaves,
                time,
                force.speed,
                force.seed,
            );
            noise.mul(strength * weight)
        }
    }
}

/// Clamped trilinear sample of a scalar cell field at a fractional cell
/// coordinate.
#[inline(always)]
fn sample_scalar(field: &[f32], at: [f32; 3], size: [usize; 3]) -> f32 {
    let (nx, ny, nz) = (size[0], size[1], size[2]);
    let axis = |v: f32, n: usize| -> (usize, usize, f32) {
        let hi = (n - 1) as i64;
        let floor = v.floor();
        let base = (floor as i64).clamp(0, hi) as usize;
        let next = ((floor as i64) + 1).clamp(0, hi) as usize;
        (base, next, v - floor)
    };
    let (x0, x1, fx) = axis(at[0], nx);
    let (y0, y1, fy) = axis(at[1], ny);
    let (z0, z1, fz) = axis(at[2], nz);
    let sy = nx;
    let sz = nx * ny;
    let i000 = x0 + sy * y0 + sz * z0;
    let i100 = x1 + sy * y0 + sz * z0;
    let i010 = x0 + sy * y1 + sz * z0;
    let i110 = x1 + sy * y1 + sz * z0;
    let i001 = x0 + sy * y0 + sz * z1;
    let i101 = x1 + sy * y0 + sz * z1;
    let i011 = x0 + sy * y1 + sz * z1;
    let i111 = x1 + sy * y1 + sz * z1;
    let c000 = field[i000];
    let c100 = field[i100];
    let c010 = field[i010];
    let c110 = field[i110];
    let c001 = field[i001];
    let c101 = field[i101];
    let c011 = field[i011];
    let c111 = field[i111];
    let x00 = c000 + (c100 - c000) * fx;
    let x10 = c010 + (c110 - c010) * fx;
    let x01 = c001 + (c101 - c001) * fx;
    let x11 = c011 + (c111 - c011) * fx;
    let y0v = x00 + (x10 - x00) * fy;
    let y1v = x01 + (x11 - x01) * fy;
    y0v + (y1v - y0v) * fz
}

/// Applies every volume-mode force to the fields once, before a solver step.
///
/// `time` is the frame time in seconds, `dt` the frame step in seconds and
/// `cell` the cell size in metres. Forces whose mode is particle-only are
/// skipped, as on the GPU solver. Returns the number of forces applied.
pub fn apply_volume_forces(
    volume: &mut Volume,
    forces: &[CompiledForce],
    force_scale: f32,
    time: f32,
    dt: f32,
    cell: f32,
    size: [usize; 3],
) -> usize {
    let [nx, ny, nz] = size;
    let cells = nx * ny * nz;
    if cells == 0
        || volume.density.len() != cells
        || volume.temperature.len() != cells
        || volume.velocity.len() != cells
    {
        return 0;
    }
    let active: Vec<&CompiledForce> = forces
        .iter()
        .filter(|force| force.mode.hits_volume() && force.mask.bits() != 0 && force_scale != 0.0)
        .collect();
    if active.is_empty() {
        return 0;
    }
    // The shader reads density and temperature from the copy one step old.
    let needs_old = active.iter().any(|force| {
        force.kind != ForceKind::Drag && force.mask.bits() & (MASK_DENSITY | MASK_TEMPERATURE) != 0
    });
    let old_density = if needs_old {
        volume.density.clone()
    } else {
        Vec::new()
    };
    let old_temperature = if needs_old {
        volume.temperature.clone()
    } else {
        Vec::new()
    };
    let size_f = [nx as f32, ny as f32, nz as f32];
    let mut applied = 0;
    for force in active {
        let mask = force.mask.bits();
        let strength = force.strength * force_scale;
        let drag = force.kind == ForceKind::Drag;
        let axis = safe_normal(force.axis);
        let has_density = mask & MASK_DENSITY != 0 && !old_density.is_empty();
        let has_temperature = mask & MASK_TEMPERATURE != 0 && !old_temperature.is_empty();
        // Only visit the cells inside the force box; the rest have weight 0.
        let axis_range = |centre: f32, half: f32, n: usize| -> (usize, usize) {
            let lo = ((centre - half) / cell + n as f32 * 0.5 - 0.5).floor() as i64;
            let hi = ((centre + half) / cell + n as f32 * 0.5 - 0.5).ceil() as i64;
            let lo = lo.clamp(0, n as i64 - 1) as usize;
            let hi = hi.clamp(0, n as i64 - 1) as usize;
            (lo, hi)
        };
        let (x0, x1) = axis_range(force.centre[0], force.size[0] * 0.5, nx);
        let (y0, y1) = axis_range(force.centre[1], force.size[1] * 0.5, ny);
        let (z0, z1) = axis_range(force.centre[2], force.size[2] * 0.5, nz);
        for z in z0..=z1 {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let point = Vec3([
                        (x as f32 + 0.5 - size_f[0] * 0.5) * cell,
                        (y as f32 + 0.5 - size_f[1] * 0.5) * cell,
                        (z as f32 + 0.5 - size_f[2] * 0.5) * cell,
                    ]);
                    let i = x + nx * (y + ny * z);
                    if drag {
                        let weight = force_weight(force, point);
                        let damp = 1.0 / (1.0 + strength.max(0.0) * dt * weight);
                        for (axis, component) in volume.velocity[i].iter_mut().enumerate() {
                            if mask & (MASK_VX << axis) != 0 {
                                *component *= damp;
                            }
                        }
                        continue;
                    }
                    let before = volume.velocity[i];
                    let mut a = acceleration(force, point, strength, time, axis).mul(dt);
                    let added = a.length();
                    if added > MAX_ADDED {
                        a = a.mul(MAX_ADDED / added);
                    }
                    let mut after = before;
                    for axis in 0..3 {
                        if mask & (MASK_VX << axis) != 0 {
                            after[axis] += a.0[axis];
                            volume.velocity[i][axis] = after[axis];
                        }
                    }
                    // The force carries the scalars along with it even when it
                    // touches no velocity channel. The GPU writes v += a on
                    // masked channels, then transports by v + a; mirror that
                    // exactly so combined scalar and velocity masks agree.
                    let moved = [after[0] + a.0[0], after[1] + a.0[1], after[2] + a.0[2]];
                    let steps = [
                        moved[0] * (dt / cell.max(1.0e-6)),
                        moved[1] * (dt / cell.max(1.0e-6)),
                        moved[2] * (dt / cell.max(1.0e-6)),
                    ];
                    let push = (steps[0] * steps[0] + steps[1] * steps[1] + steps[2] * steps[2])
                        .sqrt()
                        .clamp(0.0, 1.0);
                    if push > 0.0 {
                        let back = [
                            x as f32 - steps[0],
                            y as f32 - steps[1],
                            z as f32 - steps[2],
                        ];
                        if has_density {
                            let sample = sample_scalar(&old_density, back, size);
                            volume.density[i] += (sample - volume.density[i]) * push;
                        }
                        if has_temperature {
                            let sample = sample_scalar(&old_temperature, back, size);
                            volume.temperature[i] += (sample - volume.temperature[i]) * push;
                        }
                    }
                }
            }
        }
        applied += 1;
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, ForceMode, Graph, NodeKind, Pin, PinKind, PinRef};

    fn wind(mode: ForceMode) -> CompiledForce {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        let force = graph
            .add_node(NodeKind::Force(crate::ForceParams {
                kind: ForceKind::Wind,
                mode,
                strength: 2.0,
                direction: [1.0, 0.0, 0.0],
                size: [0.5, 0.5, 0.5],
                falloff: 0.0,
                mask: crate::params::ChannelMask::all(),
                ..Default::default()
            }))
            .expect("force");
        graph
            .add_link(
                PinRef::new(force, Pin::output(PinKind::Force)),
                PinRef::new(sim, Pin::input(PinKind::Force)),
            )
            .expect("link");
        Document::new("wind", graph)
            .compile()
            .expect("compiles")
            .forces[0]
            .clone()
    }

    fn empty(grid: [usize; 3], cell: f32) -> Volume {
        let cells = grid[0] * grid[1] * grid[2];
        let _ = cell;
        Volume {
            density: vec![0.05; cells],
            temperature: vec![1.0; cells],
            velocity: vec![[0.0; 3]; cells],
        }
    }

    #[test]
    fn a_volume_wind_force_pushes_the_centre_cell() {
        let force = wind(ForceMode::Volume);
        let mut volume = empty([8, 8, 8], 0.1);
        let applied =
            apply_volume_forces(&mut volume, &[force], 1.0, 0.0, 1.0 / 60.0, 0.1, [8, 8, 8]);
        assert_eq!(applied, 1);
        let centre = 4 + 8 * (4 + 8 * 4);
        assert!(
            (volume.velocity[centre][0] - 2.0 / 60.0).abs() < 1.0e-5,
            "vx {}",
            volume.velocity[centre][0]
        );
        // Outside the 0.5 m box the air stays still.
        assert_eq!(volume.velocity[0][0], 0.0);
    }

    #[test]
    fn a_particle_only_force_leaves_the_volume_alone() {
        let force = wind(ForceMode::Particles);
        let mut volume = empty([8, 8, 8], 0.1);
        assert_eq!(
            apply_volume_forces(&mut volume, &[force], 1.0, 0.0, 1.0 / 60.0, 0.1, [8, 8, 8]),
            0
        );
        assert!(volume.velocity.iter().all(|v| *v == [0.0; 3]));
    }

    fn compile_one(params: crate::ForceParams) -> CompiledForce {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        let force = graph.add_node(NodeKind::Force(params)).expect("force");
        graph
            .add_link(
                PinRef::new(force, Pin::output(PinKind::Force)),
                PinRef::new(sim, Pin::input(PinKind::Force)),
            )
            .expect("link");
        Document::new("kind", graph)
            .compile()
            .expect("compiles")
            .forces[0]
            .clone()
    }

    #[test]
    fn every_force_kind_changes_the_volume() {
        for kind in ForceKind::ALL {
            let params = crate::ForceParams {
                kind,
                mode: ForceMode::Volume,
                strength: 3.0,
                size: [2.16, 2.16, 2.16],
                falloff: 0.2,
                radius: 0.5,
                pull: 0.5,
                scale: 0.5,
                speed: 1.0,
                octaves: 2,
                length: 0.6,
                swirl: 0.6,
                vorticles: 8,
                vorticle_size: 0.2,
                spin: 0.7,
                mask: crate::params::ChannelMask::all(),
                ..Default::default()
            };
            let force = compile_one(params);
            let mut volume = empty([10, 10, 10], 0.216);
            for v in volume.velocity.iter_mut() {
                *v = [0.4, 0.1, -0.2];
            }
            for (i, d) in volume.density.iter_mut().enumerate() {
                *d = 0.05 + 0.01 * (i % 7) as f32;
            }
            let applied = apply_volume_forces(
                &mut volume,
                &[force],
                1.0,
                0.0,
                1.0 / 60.0,
                0.216,
                [10, 10, 10],
            );
            assert_eq!(applied, 1, "{:?} was skipped", kind);
            let moved = volume.velocity.iter().any(|v| {
                (v[0] - 0.4).abs() > 1.0e-6
                    || (v[1] - 0.1).abs() > 1.0e-6
                    || (v[2] + 0.2).abs() > 1.0e-6
            }) || volume
                .density
                .iter()
                .enumerate()
                .any(|(i, d)| (*d - (0.05 + 0.01 * (i % 7) as f32)).abs() > 1.0e-6);
            assert!(moved, "{:?} left the fields unchanged", kind);
        }
    }

    #[test]
    fn a_force_scale_of_zero_disables_the_force() {
        let force = wind(ForceMode::Both);
        let mut volume = empty([8, 8, 8], 0.1);
        assert_eq!(
            apply_volume_forces(&mut volume, &[force], 0.0, 0.0, 1.0 / 60.0, 0.1, [8, 8, 8]),
            0
        );
        assert!(volume.velocity.iter().all(|v| *v == [0.0; 3]));
    }
}
