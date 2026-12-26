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
