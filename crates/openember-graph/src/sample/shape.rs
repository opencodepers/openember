//! Point tests for the source shapes.

use crate::params::{ShapeKind, ShapeNoise, ShapeParams};

/// Strength of a shape at `point`, in metres from the centre of the box.
///
/// Returns 0 outside the shape, 1 well inside it, and a value between the two
/// near the edge when the shape has a radial falloff. A hole turns the result
/// into 0. A blend folds a second shape in, and surface noise moves the edge in
/// and out.
pub fn weight(shape: &ShapeParams, point: [f32; 3]) -> f32 {
    let own = base_weight(shape, point);
    let Some(other) = &shape.blend.other else {
        return own;
    };
    let other = base_weight(other, point) * shape.blend.weight.clamp(0.0, 1.0);
    match shape.blend.mode {
        crate::params::BlendMode::Union => own.max(other),
        crate::params::BlendMode::Intersect => own.min(other),
        crate::params::BlendMode::Subtract => own * (1.0 - other),
    }
}

/// The shape alone, without the blend.
fn base_weight(shape: &ShapeParams, point: [f32; 3]) -> f32 {
    let local = to_local(shape, point);
    // Noise both adds and removes material, so the surface is tested with the
    // noise amplitude as a margin and the noise then decides.
    let margin = if shape.noise.active() {
        shape.noise.amplitude.abs()
    } else {
        0.0
    };
    let Some(mut depth) = inside_depth(shape, local, shape.inflate + margin) else {
        return 0.0;
    };
    if shape.noise.active() {
        depth += surface_noise(shape.noise, local) - margin;
        if depth < 0.0 {
            return 0.0;
        }
    }
    let mut strength = 1.0;
    if shape.falloff.is_active() {
        let t = (depth / shape.falloff.distance).clamp(0.0, 1.0);
        let smooth = t * t * (3.0 - 2.0 * t);
        let power = shape.falloff_power.max(0.05);
        strength = smooth.powf(power);
    }
    if shape.holes.iter().any(|hole| hole.contains(local)) {
        return 0.0;
    }
    if let Some(clip) = &shape.clip
        && weight(clip, point) > 0.0
    {
        return 0.0;
    }
    strength
}

/// A smooth three-lane value noise in metres, centred on zero.
///
/// It has to be the same at the same point for every frame and every thread, so
/// it is a hash of the lattice corner and not a random number.
fn surface_noise(noise: ShapeNoise, local: [f32; 3]) -> f32 {
    let f = noise.frequency.max(0.0);
    let p = [local[0] * f, local[1] * f, local[2] * f];
    let base = [
        p[0].floor() as i64,
        p[1].floor() as i64,
        p[2].floor() as i64,
    ];
    let t = [
        smooth(p[0] - base[0] as f32),
        smooth(p[1] - base[1] as f32),
        smooth(p[2] - base[2] as f32),
    ];
    let mut sum = 0.0;
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                let corner = hash3(base[0] + dx, base[1] + dy, base[2] + dz, noise.seed);
                let wx = if dx == 0 { 1.0 - t[0] } else { t[0] };
                let wy = if dy == 0 { 1.0 - t[1] } else { t[1] };
                let wz = if dz == 0 { 1.0 - t[2] } else { t[2] };
                sum += corner * wx * wy * wz;
            }
        }
    }
    noise.amplitude * sum
}

/// How the ring noise changes one cell: fuel-rate gain, injection-speed gain
/// and a lateral velocity tilt (a direction in x and z, scaled by the
/// emitter's velocity rate).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingModulation {
    /// Multiplier on the fuel rate, 0 in the gaps to 1 at the peaks.
    pub fuel: f32,
    /// Multiplier on the injection speed.
    pub speed: f32,
    /// Sideways lean of the injected gas in x and z, in units of the
    /// emitter's velocity rate.
    pub lateral: [f32; 3],
}

/// The seeded multi-octave noise that tears a ring emitter into tongues.
///
/// It is a sum of `ring_noise_octaves` (1 to 4) value-noise octaves of `hash3`
/// at `plane / (cell * ring_noise_scale)`, each octave twice the frequency and
/// half the amplitude of the one before it. The noise drifts up the y axis at
/// `0.9 / (cell * ring_noise_scale)` per second. Low noise gives a gap in the
/// fuel rate, high noise gives a tongue; the speed and the lean use separate
/// seeds so the tongues also differ in how hard they push and which way they
/// bend. Only `ShapeKind::Ring` shapes with `ring_noise` above zero are
/// changed; every other shape returns the neutral values.
pub fn ring_modulation(
    shape: &ShapeParams,
    point: [f32; 3],
    cell: f32,
    time: f32,
) -> RingModulation {
    let neutral = RingModulation {
        fuel: 1.0,
        speed: 1.0,
        lateral: [0.0; 3],
    };
    let strength = shape.ring_noise.clamp(0.0, 1.0);
    if shape.kind != ShapeKind::Ring || strength <= 0.0 {
        return neutral;
    }
    let local = to_local(shape, point);
    let cell = cell.max(1.0e-4);
    let f = 1.0 / (cell * shape.ring_noise_scale.max(0.5));
    let octaves = shape.ring_noise_octaves.clamp(1, 4);
    let seed = shape.ring_noise_seed as u64;
    let drift = time * 0.9;
    let p = [local[0] * f, local[1] * f * 1.3, local[2] * f];
    let n_fuel = fractal01([p[0], p[1] - drift, p[2]], seed, octaves);
    let n_speed = fractal01(
        [p[0] + 37.0, p[1] - drift * 1.3, p[2] - 19.0],
        seed + 101,
        octaves,
    );
    let n_x = fractal01(
        [p[0] + 7.0, p[1] - drift * 0.8, p[2] + 53.0],
        seed + 211,
        octaves,
    );
    let n_z = fractal01(
        [p[0] - 41.0, p[1] - drift * 0.8, p[2] + 5.0],
        seed + 307,
        octaves,
    );
    let tear = smooth((n_fuel - 0.30) / 0.48);
    let fuel = 1.0 - strength * (1.0 - tear);
    let speed = (1.0 + strength * (0.35 + 0.9 * n_speed - 0.55)).max(0.25);
    let lean = strength * 0.55;
    RingModulation {
        fuel,
        speed,
        lateral: [(n_x - 0.5) * 2.0 * lean, 0.0, (n_z - 0.5) * 2.0 * lean],
    }
}

/// One fractal value-noise sum in 0..1.
fn fractal01(p: [f32; 3], seed: u64, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for octave in 0..octaves {
        let shift = octave as f32;
        let n = value01(
            p[0] * frequency + 13.0 * shift,
            p[1] * frequency,
            p[2] * frequency - 29.0 * shift,
            seed.wrapping_add((octave as u64).wrapping_mul(0x9E37_79B9)),
        );
        sum += n * amplitude;
        norm += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / norm
}

/// Value noise in 0..1 at one point.
fn value01(x: f32, y: f32, z: f32, seed: u64) -> f32 {
    let base = [x.floor() as i64, y.floor() as i64, z.floor() as i64];
    let t = [
        smooth(x - base[0] as f32),
        smooth(y - base[1] as f32),
        smooth(z - base[2] as f32),
    ];
    let mut sum = 0.0;
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                let corner = hash3(base[0] + dx, base[1] + dy, base[2] + dz, seed) * 0.5 + 0.5;
                let wx = if dx == 0 { 1.0 - t[0] } else { t[0] };
                let wy = if dy == 0 { 1.0 - t[1] } else { t[1] };
                let wz = if dz == 0 { 1.0 - t[2] } else { t[2] };
                sum += corner * wx * wy * wz;
            }
        }
    }
    sum
}

/// Smoothstep for the noise blend, kept in 0..1.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A hash of one lattice corner in -1..1.
fn hash3(x: i64, y: i64, z: i64, seed: u64) -> f32 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(x as u64);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = h.wrapping_add((y as u64).wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h = h.wrapping_add((z as u64).wrapping_mul(0x2545_F491_4F6C_DD1D));
    h ^= h >> 31;
    let unit = (h >> 11) as f32 / (1u64 << 53) as f32;
    unit * 2.0 - 1.0
}

/// Axis-aligned bounds of the shape in metres, wide enough for any rotation.
pub fn bounds(shape: &ShapeParams) -> ([f32; 3], [f32; 3]) {
    let radius = bounding_radius(shape).abs();
    let centre = shape.position;
    let mut min = [centre[0] - radius, centre[1] - radius, centre[2] - radius];
    let mut max = [centre[0] + radius, centre[1] + radius, centre[2] + radius];
    if let Some(other) = &shape.blend.other {
        let (other_min, other_max) = bounds(other);
        for axis in 0..3 {
            min[axis] = min[axis].min(other_min[axis]);
            max[axis] = max[axis].max(other_max[axis]);
        }
    }
    (min, max)
}

fn bounding_radius(shape: &ShapeParams) -> f32 {
    let scale = scale_of(shape);
    let grow = shape.inflate.max(0.0) + shape.noise.amplitude.max(0.0);
    scale
        * (grow
            + match shape.kind {
                ShapeKind::Box => {
                    0.5 * (shape.size[0] * shape.size[0]
                        + shape.size[1] * shape.size[1]
                        + shape.size[2] * shape.size[2])
                        .sqrt()
                }
                ShapeKind::Sphere => shape.radius,
                ShapeKind::Cylinder => {
                    (shape.radius * shape.radius + shape.height * shape.height * 0.25).sqrt()
                }
                ShapeKind::Torus => shape.major_radius + shape.minor_radius,
                ShapeKind::Cone => {
                    (shape.radius * shape.radius + shape.height * shape.height).sqrt()
                }
                ShapeKind::Plane => {
                    0.5 * (shape.size[0] * shape.size[0] + shape.size[2] * shape.size[2]).sqrt()
                        + shape.shell.max(0.01)
                }
                ShapeKind::Capsule => shape.height * 0.5 + shape.radius,
                ShapeKind::Ring => {
                    let inner = shape.ring_inner.max(0.0);
                    let outer = inner + shape.ring_width.max(0.0);
                    outer.max(shape.ring_thickness.abs() * 0.5)
                }
            })
}

/// Uniform scale of the shape, never zero or negative.
pub(crate) fn scale_of(shape: &ShapeParams) -> f32 {
    let scale = shape.scale;
    if scale.is_finite() && scale > 1.0e-4 {
        scale
    } else {
        1.0e-4
    }
}

/// Moves `point` into the shape's local space: no translation, no rotation.
fn to_local(shape: &ShapeParams, point: [f32; 3]) -> [f32; 3] {
    // A scaled shape is the same shape measured in smaller or larger units.
    let scale = scale_of(shape);
    let d = [
        (point[0] - shape.position[0]) / scale,
        (point[1] - shape.position[1]) / scale,
        (point[2] - shape.position[2]) / scale,
    ];
    let m = rotation_matrix(shape.rotation);
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

/// Rotation matrix for Euler angles in degrees, about x, then y, then z.
pub fn rotation_matrix(degrees: [f32; 3]) -> [[f32; 3]; 3] {
    let [rx, ry, rz] = degrees.map(f32::to_radians);
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    [
        [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
        [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
        [-sy, cy * sx, cy * cx],
    ]
}

/// Distance from `local` to the nearest surface, when the point is inside.
///
/// `inflate` adds to every radius and half extent, so a positive value grows
/// the shape and a negative one shrinks it.
fn inside_depth(shape: &ShapeParams, local: [f32; 3], inflate: f32) -> Option<f32> {
    match shape.kind {
        ShapeKind::Box => {
            let half = [
                (shape.size[0] * 0.5 + inflate).max(0.0),
                (shape.size[1] * 0.5 + inflate).max(0.0),
                (shape.size[2] * 0.5 + inflate).max(0.0),
            ];
            let mut depth = f32::MAX;
            for axis in 0..3 {
                let d = half[axis] - local[axis].abs();
                if d < 0.0 {
                    return None;
                }
                depth = depth.min(d);
            }
            Some(depth)
        }
        ShapeKind::Sphere => {
            let radius = local[0].hypot(local[1]).hypot(local[2]);
            let outer = shape.radius + inflate;
            if radius > outer || outer <= 0.0 {
                return None;
            }
            if shape.shell > 0.0 {
                let inner = (shape.radius - shape.shell - inflate).max(0.0);
                if radius < inner {
                    return None;
                }
                return Some((outer - radius).min(radius - inner));
            }
            Some(outer - radius)
        }
        ShapeKind::Cylinder => {
            let radial = local[0].hypot(local[2]);
            let radius = shape.radius + inflate;
            let half_height = shape.height * 0.5 + inflate;
            if shape.capped {
                if radial > radius || local[1].abs() > half_height || radius <= 0.0 {
                    return None;
                }
                return Some((radius - radial).min(half_height - local[1].abs()));
            }
            let wall = shape.shell.max(shape.radius * 0.15);
            let inner = (radius - wall).max(0.0);
            if radial > radius || radial < inner || local[1].abs() > half_height {
                return None;
            }
            Some((radius - radial).min(radial - inner))
        }
        ShapeKind::Torus => {
            let ring = local[0].hypot(local[2]) - shape.major_radius;
            let distance = ring.hypot(local[1]);
            let tube = shape.minor_radius + inflate;
            if distance > tube || tube <= 0.0 {
                return None;
            }
            Some(tube - distance)
        }
        ShapeKind::Ring => {
            let inner = (shape.ring_inner.max(0.0) - inflate).max(0.0);
            let outer = shape.ring_inner.max(0.0) + shape.ring_width.max(0.0) + inflate;
            let half = shape.ring_thickness.max(0.0) * 0.5 + inflate;
            let radial = local[0].hypot(local[2]);
            if outer <= inner || half <= 0.0 || radial > outer || radial < inner {
                return None;
            }
            if local[1].abs() > half {
                return None;
            }
            Some(
                (outer - radial)
                    .min(radial - inner)
                    .min(half - local[1].abs()),
            )
        }
        ShapeKind::Cone => {
            // Wide at the bottom, a point at the top.
            let half_height = shape.height * 0.5;
            let y = local[1];
            if y.abs() > half_height + inflate {
                return None;
            }
            let t = ((y + half_height) / shape.height.max(1.0e-5)).clamp(0.0, 1.0);
            let radius = shape.radius * (1.0 - t) + inflate;
            let radial = local[0].hypot(local[2]);
            if radial > radius {
                return None;
            }
            Some((radius - radial).min(half_height + inflate - y.abs()))
        }
        ShapeKind::Plane => {
            let half = [
                (shape.size[0] * 0.5 + inflate).max(0.0),
                (shape.shell.max(0.01) + inflate).max(0.0),
                (shape.size[2] * 0.5 + inflate).max(0.0),
            ];
            let mut depth = f32::MAX;
            for axis in 0..3 {
                let d = half[axis] - local[axis].abs();
                if d < 0.0 {
                    return None;
                }
                depth = depth.min(d);
            }
            Some(depth)
        }
        ShapeKind::Capsule => {
            let half_height = shape.height * 0.5;
            let radius = shape.radius + inflate;
            if radius <= 0.0 {
                return None;
            }
            let radial = local[0].hypot(local[2]);
            let y = local[1];
            if y.abs() <= half_height {
                if radial > radius {
                    return None;
                }
                return Some(
                    (radius - radial)
                        .min(half_height - y.abs() + radius)
                        .min(radius - radial),
                );
            }
            // The round caps: a sphere at each end of the shaft.
            let cap = (y.abs() - half_height).hypot(radial);
            if cap > radius {
                return None;
            }
            Some(radius - cap)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::ShapeParams;

    /// The ring is the thin flat band between ring_inner and ring_inner plus
    /// ring_width, and ring_thickness tall; the middle is a hole.
    #[test]
    fn a_ring_is_a_thin_flat_annulus() {
        let ring = ShapeParams::ring(0.34, 0.07, 0.045, [0.0, 0.0, 0.0]);
        assert_eq!(weight(&ring, [0.37, 0.0, 0.0]), 1.0, "inside the band");
        assert_eq!(weight(&ring, [0.0, 0.0, 0.0]), 0.0, "the middle is open");
        assert_eq!(
            weight(&ring, [0.28, 0.0, 0.0]),
            0.0,
            "inside the inner radius"
        );
        assert_eq!(
            weight(&ring, [0.45, 0.0, 0.0]),
            0.0,
            "outside the outer radius"
        );
        assert_eq!(weight(&ring, [0.37, 0.03, 0.0]), 0.0, "above the band");
        assert_eq!(
            weight(&ring, [0.37, 0.01, 0.0]),
            1.0,
            "inside the band height"
        );
    }

    /// The noise is deterministic, changes the fuel rate, speed and lateral
    /// lean around the ring, and does nothing at strength zero or off a ring.
    #[test]
    fn ring_noise_tears_fuel_and_velocity_and_is_seeded() {
        let ring = ShapeParams {
            ring_noise: 0.85,
            ring_noise_scale: 8.0,
            ring_noise_octaves: 3,
            ring_noise_seed: 17,
            ..ShapeParams::ring(0.34, 0.07, 0.045, [0.0, 0.0, 0.0])
        };
        let cell = 0.015_625;
        let mut min_fuel = f32::MAX;
        let mut max_fuel = f32::MIN;
        let mut min_speed = f32::MAX;
        let mut max_speed = f32::MIN;
        let mut max_lean = 0.0_f32;
        for step in 0..64 {
            let angle = std::f32::consts::TAU * step as f32 / 64.0;
            let point = [0.37 * angle.cos(), 0.0, 0.37 * angle.sin()];
            let a = ring_modulation(&ring, point, cell, 0.25);
            let b = ring_modulation(&ring, point, cell, 0.25);
            assert_eq!(a, b, "the same cell and time give the same noise");
            assert_eq!(a.lateral[1], 0.0, "the lean is sideways only");
            min_fuel = min_fuel.min(a.fuel);
            max_fuel = max_fuel.max(a.fuel);
            min_speed = min_speed.min(a.speed);
            max_speed = max_speed.max(a.speed);
            max_lean = max_lean.max(a.lateral[0].abs().max(a.lateral[2].abs()));
        }
        assert!(
            min_fuel < 0.55,
            "some cells are gaps in the fuel rate: {min_fuel}"
        );
        assert!(max_fuel > 0.90, "some cells are full tongues: {max_fuel}");
        assert!(
            max_speed - min_speed > 0.15,
            "speed varies: {min_speed}..{max_speed}"
        );
        assert!(max_lean > 0.05, "tongues lean sideways: {max_lean}");
        let other_seed = ShapeParams {
            ring_noise_seed: 18,
            ..ring.clone()
        };
        let p = [0.37, 0.0, 0.0];
        assert_ne!(
            ring_modulation(&ring, p, cell, 0.25),
            ring_modulation(&other_seed, p, cell, 0.25),
            "another seed gives another pattern"
        );
        let quiet = ShapeParams {
            ring_noise: 0.0,
            ..ring.clone()
        };
        let neutral = ring_modulation(&quiet, p, cell, 0.25);
        assert_eq!(
            (neutral.fuel, neutral.speed, neutral.lateral),
            (1.0, 1.0, [0.0; 3])
        );
        let sphere = ShapeParams {
            ring_noise: 0.85,
            ..ShapeParams::sphere(0.3, [0.0, 0.0, 0.0])
        };
        let neutral = ring_modulation(&sphere, p, cell, 0.25);
        assert_eq!(
            (neutral.fuel, neutral.speed, neutral.lateral),
            (1.0, 1.0, [0.0; 3])
        );
    }
}
