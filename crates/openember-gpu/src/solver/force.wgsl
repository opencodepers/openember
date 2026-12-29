//! One force, applied to the live fields.
//!
//! The velocity channels take an acceleration times the substep. The density
//! and temperature channels carry the scalar along the force: the scalar is
//! blended towards a copy of itself from the field texture, read one step old.
//!
//! `noise.wgsl` is pasted in front of this file at runtime, so `noise_direction`
//! and its helpers are already declared here.

struct GridInfo {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
};

struct ForceInfo {
    kind: u32,
    mask: u32,
    octaves: u32,
    pull: f32,
    strength: f32,
    scale: f32,
    speed: f32,
    radius: f32,
    centre: vec4<f32>,
    axis: vec4<f32>,
    seed: u32,
    time: f32,
    dt: f32,
    cell: f32,
    size: vec4<f32>,
    falloff_mode: u32,
    region_kind: u32,
    vorticles: u32,
    spin: f32,
    length: f32,
    swirl: f32,
    vorticle_size: f32,
    falloff_shape: u32,
    region_centre: vec4<f32>,
    region_size: vec4<f32>,
    region_axis: vec4<f32>,
};

struct Uniforms {
    grid: GridInfo,
    force: ForceInfo,
    slab_start: u32,
    slab_depth: u32,
    pad0: u32,
    pad1: u32,
};

const MASK_DENSITY: u32 = 1u;
const MASK_TEMPERATURE: u32 = 2u;
const MASK_VX: u32 = 4u;
const MASK_VY: u32 = 8u;
const MASK_VZ: u32 = 16u;

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(34) var density_tex: texture_3d<f32>;
@group(1) @binding(35) var temperature_tex: texture_3d<f32>;


/// Where a global cell sits in the bound slab, or in the two-cell halo at a
/// seam. A slab depth of zero means the whole grid is bound.
fn cell_address(global: u32) -> u32 {
    let plane = u.grid.nx * u.grid.ny;
    let depth = select(u.grid.nz, u.slab_depth, u.slab_depth > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= u.slab_start && z < u.slab_start + depth) {
        return (z - u.slab_start) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < u.slab_start) {
        return body + (u.slab_start - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - u.slab_start - depth) * plane + in_plane;
}

fn has_bit(mask: u32, bit: u32) -> bool {
    return (mask & bit) != 0u;
}

fn safe_normal(v: vec3<f32>) -> vec3<f32> {
    let len = length(v);
    if (len < 1.0e-6 || len != len) {
        return vec3<f32>(0.0);
    }
    return v / len;
}

/// How the force fades with distance: 1 at the centre, 0 at the radius.
fn falloff(t: f32) -> f32 {
    let left = clamp(1.0 - t, 0.0, 1.0);
    if (u.force.falloff_mode == 0u) {
        return left;
    }
    if (u.force.falloff_mode == 2u) {
        // Inverse square: strong near the centre, a long thin tail.
        let near = left * left;
        let far = t * t * 0.25;
        return near / (near + far + 1.0e-6);
    }
    return left * left;
}

/// Weight of the region the force is cut to: 1 inside, 0 outside.
fn region_weight(point: vec3<f32>) -> f32 {
    let f = u.force;
    if (f.region_kind == 0u) {
        return 1.0;
    }
    let soft = max(f.region_size.w, 1.0e-4);
    let d = point - f.region_centre.xyz;
    if (f.region_kind == 3u) {
        // Cylinder: radius in size.x, height in size.y, along the axis.
        let axis = safe_normal(f.region_axis.xyz) + vec3<f32>(0.0, 1.0e-6, 0.0);
        let along = dot(d, axis);
        let radial = length(d - axis * along);
        let radius = max(f.region_size.x * 0.5, 1.0e-4);
        let half = max(f.region_size.y * 0.5, 1.0e-4);
        if (abs(along) > half || radial > radius) {
            return 0.0;
        }
        let edge_radial = clamp((radial - (radius - soft)) / soft, 0.0, 1.0);
        let edge_cap = clamp((abs(along) - (half - soft)) / soft, 0.0, 1.0);
        let e = max(edge_radial, edge_cap);
        return 1.0 - e * e;
    }
    if (f.region_kind == 2u) {
        let radius = max(f.region_size.x * 0.5, 1.0e-4);
        let t = clamp((length(d) - (radius - soft)) / soft, 0.0, 1.0);
        return 1.0 - t * t;
    }
    let half = max(f.region_size.xyz * 0.5, vec3<f32>(1.0e-4));
    let t = abs(d) / half;
    if (t.x > 1.0 || t.y > 1.0 || t.z > 1.0) {
        return 0.0;
    }
    let edge = max((abs(d) - (half - vec3<f32>(soft))) / soft, vec3<f32>(0.0));
    let e = clamp(max(edge.x, max(edge.y, edge.z)), 0.0, 1.0);
    return 1.0 - e * e;
}

/// A repeatable number in 0..1 from a seed and an index.
fn hash01(seed: u32, index: u32) -> f32 {
    var h = seed * 747796405u + index * 2891336453u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h) / 4294967295.0;
}

/// A repeatable point in the box, from a seed and an index.
fn hash_point(seed: u32, index: u32) -> vec3<f32> {
    let a = hash01(seed, index * 3u + 1u) - 0.5;
    let b = hash01(seed, index * 3u + 2u) - 0.5;
    let c = hash01(seed, index * 3u + 3u) - 0.5;
    return vec3<f32>(a, b, c) * u.force.size.xyz;
}

/// A repeatable unit axis, from a seed and an index.
fn hash_axis(seed: u32, index: u32) -> vec3<f32> {
    let a = hash01(seed, index * 3u + 11u) * 2.0 - 1.0;
    let b = hash01(seed, index * 3u + 12u) * 2.0 - 1.0;
    let c = hash01(seed, index * 3u + 13u) * 2.0 - 1.0;
    return safe_normal(vec3<f32>(a, b, c) + vec3<f32>(0.0, 0.001, 0.0));
}

/// Largest velocity one substep may gain from a force, in metres per second.
const MAX_ADDED: f32 = 1.5;

/// Weight of the force region at `point`, 0 outside and 1 in its core.
/// The shape is a box, a sphere (radius size.x / 2) or a cylinder along y
/// (radius size.x / 2, height size.y).
fn box_weight(point: vec3<f32>) -> f32 {
    let f = u.force;
    let half = max(f.size.xyz * 0.5, vec3<f32>(1.0e-4));
    let soft = max(f.size.w * 0.5, 1.0e-4);
    let d = point - f.centre.xyz;
    if (f.falloff_shape == 1u) {
        let t = length(d) / half.x;
        if (t > 1.0) {
            return 0.0;
        }
        let edge = clamp((t - (1.0 - soft)) / soft, 0.0, 1.0);
        return 1.0 - edge * edge;
    }
    if (f.falloff_shape == 2u) {
        let radial = length(vec2<f32>(d.x, d.z)) / half.x;
        let axial = abs(d.y) / half.y;
        if (radial > 1.0 || axial > 1.0) {
            return 0.0;
        }
        let edge_r = clamp((radial - (1.0 - soft)) / soft, 0.0, 1.0);
        let edge_a = clamp((axial - (1.0 - soft)) / soft, 0.0, 1.0);
        let edge = max(edge_r, edge_a);
        return 1.0 - edge * edge;
    }
    let t = abs(d) / half;
    // `falloff` 0 is a hard box, 1 fades from the centre out.
    var w = 1.0;
    if (t.x > 1.0 || t.y > 1.0 || t.z > 1.0) {
        return 0.0;
    }
    for (var i = 0; i < 3; i = i + 1) {
        let edge = clamp((t[i] - (1.0 - soft)) / soft, 0.0, 1.0);
        w = w * (1.0 - edge * edge);
    }
    return w;
}

/// Acceleration in metres per second squared at `point`, in metres.
fn acceleration(point: vec3<f32>) -> vec3<f32> {
    let f = u.force;
    let weight = box_weight(point) * region_weight(point);
    if (weight <= 0.0) {
        return vec3<f32>(0.0);
    }
    if (f.kind == 1u) {
        return safe_normal(f.axis.xyz) * (f.strength * weight);
    }
    if (f.kind == 2u) {
        let axis = safe_normal(f.axis.xyz);
        let d = point - f.centre.xyz;
        let radial = d - axis * dot(d, axis);
        let swirl = falloff(length(radial) / max(f.radius, 1.0e-4)) * weight;
        let tangential = safe_normal(cross(axis, radial)) * f.strength * swirl;
        // `pull` is signed: negative pulls toward the axis, positive pushes out,
        // so `pull` scales the outward radial direction once.
        let radial_force = safe_normal(radial) * f.strength * f.pull * swirl;
        return tangential + radial_force;
    }
    if (f.kind == 3u) {
        // Drag damps the velocity in `apply_force`; it adds no acceleration.
        return vec3<f32>(0.0);
    }
    if (f.kind == 4u) {
        // Line: a push along the axis, strongest on the line itself.
        let axis = safe_normal(f.axis.xyz);
        let d = point - f.centre.xyz;
        let along = dot(d, axis);
        if (abs(along) > max(f.length, 1.0e-4)) {
            return vec3<f32>(0.0);
        }
        let radial = d - axis * along;
        let w = falloff(clamp(length(radial) / max(f.radius, 1.0e-4), 0.0, 1.0)) * weight;
        return axis * (f.strength * w);
    }
    if (f.kind == 5u) {
        // Toroidal: a swirl around a ring, with a pull towards the ring.
        let axis = safe_normal(f.axis.xyz);
        let d = point - f.centre.xyz;
        let radial = d - axis * dot(d, axis);
        let ring = safe_normal(radial);
        let nearest = f.centre.xyz + ring * f.radius;
        let to_ring = nearest - point;
        let tube = max(f.radius * 0.5, 1.0e-4);
        let w = falloff(clamp(length(to_ring) / tube, 0.0, 1.0)) * weight;
        let tangent = safe_normal(cross(axis, ring));
        let swirl = tangent * (f.strength * f.swirl * w);
        let pull = safe_normal(to_ring) * (f.strength * f.pull * w);
        return swirl + pull;
    }
    if (f.kind == 6u) {
        // Point: a push away from one point, or towards it when `pull` is
        // negative.
        let d = point - f.centre.xyz;
        let w = falloff(clamp(length(d) / max(f.radius, 1.0e-4), 0.0, 1.0)) * weight;
        let sign = select(1.0, -1.0, f.pull < 0.0);
        return safe_normal(d) * (f.strength * w * sign);
    }
    if (f.kind == 7u) {
        // Vector field: the same directions every frame, so the smoke follows a
        // fixed pattern.
        let field = noise_direction(point, f.scale, f.octaves, 0.0, 0.0, f.seed);
        return field * (f.strength * weight);
    }
    if (f.kind == 8u) {
        // Vorticles: a seeded set of small vortices, the same every frame.
        let count = min(f.vorticles, 32u);
        if (count == 0u) {
            return vec3<f32>(0.0);
        }
        var sum = vec3<f32>(0.0);
        for (var i = 0u; i < count; i = i + 1u) {
            let at = f.centre.xyz + hash_point(f.seed, i);
            let axis = hash_axis(f.seed, i);
            let d = point - at;
            let radial = d - axis * dot(d, axis);
            let w = falloff(clamp(length(radial) / max(f.vorticle_size, 1.0e-4), 0.0, 1.0));
            sum = sum + safe_normal(cross(axis, radial)) * (w * f.spin);
        }
        return sum * (f.strength * weight / sqrt(f32(count)));
    }
    let noise = noise_direction(point, f.scale, f.octaves, f.time, f.speed, f.seed);
    return noise * (f.strength * weight);
}

fn load_cell(t: texture_3d<f32>, cell: vec3<i32>, hi: vec3<i32>) -> f32 {
    return textureLoad(t, clamp(cell, vec3<i32>(0), hi), 0).x;
}

/// Reads a scalar field texture at a fractional cell coordinate, clamped.
fn sample_scalar(t: texture_3d<f32>, at: vec3<f32>) -> f32 {
    let hi = vec3<i32>(vec3<u32>(u.grid.nx, u.grid.ny, u.grid.nz)) - vec3<i32>(1);
    let base = vec3<i32>(floor(at));
    let f = fract(at);
    let c000 = load_cell(t, base, hi);
    let c100 = load_cell(t, base + vec3<i32>(1, 0, 0), hi);
    let c010 = load_cell(t, base + vec3<i32>(0, 1, 0), hi);
    let c110 = load_cell(t, base + vec3<i32>(1, 1, 0), hi);
    let c001 = load_cell(t, base + vec3<i32>(0, 0, 1), hi);
    let c101 = load_cell(t, base + vec3<i32>(1, 0, 1), hi);
    let c011 = load_cell(t, base + vec3<i32>(0, 1, 1), hi);
    let c111 = load_cell(t, base + vec3<i32>(1, 1, 1), hi);
    let x00 = mix(c000, c100, f.x);
    let x10 = mix(c010, c110, f.x);
    let x01 = mix(c001, c101, f.x);
    let x11 = mix(c011, c111, f.x);
    return mix(mix(x00, x10, f.y), mix(x01, x11, f.y), f.z);
}

/// How far the force carries a scalar, in cells, and how strongly.
fn transport(v: vec3<f32>) -> vec4<f32> {
    let steps = v * (u.force.dt / max(u.force.cell, 1.0e-6));
    return vec4<f32>(steps, clamp(length(steps), 0.0, 1.0));
}

@compute @workgroup_size(8, 8, 2)
fn apply_force(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.grid.nx || gid.y >= u.grid.ny || gid.z >= u.grid.nz) {
        return;
    }
    let f = u.force;
    if (f.mask == 0u) {
        return;
    }
    let i = gid.x + u.grid.nx * (gid.y + u.grid.ny * gid.z);
    let size = vec3<f32>(f32(u.grid.nx), f32(u.grid.ny), f32(u.grid.nz));
    let point = (vec3<f32>(gid) + vec3<f32>(0.5) - size * 0.5) * f.cell;
    var v = vec3<f32>(vx[cell_address(i)], vy[cell_address(i)], vz[cell_address(i)]);

    if (f.kind == 3u) {
        // Drag: damp the velocity inside the box, never add to it.
        let weight = box_weight(point) * region_weight(point);
        let damp = 1.0 / (1.0 + max(f.strength, 0.0) * f.dt * weight);
        v = v * damp;
        if (has_bit(f.mask, MASK_VX)) {
            vx[cell_address(i)] = v.x;
        }
        if (has_bit(f.mask, MASK_VY)) {
            vy[cell_address(i)] = v.y;
        }
        if (has_bit(f.mask, MASK_VZ)) {
            vz[cell_address(i)] = v.z;
        }
        return;
    }

    var a = acceleration(point) * f.dt;
    let added = length(a);
    if (added > MAX_ADDED) {
        a = a * (MAX_ADDED / added);
    }
    if (has_bit(f.mask, MASK_VX)) {
        v.x = v.x + a.x;
        vx[cell_address(i)] = v.x;
    }
    if (has_bit(f.mask, MASK_VY)) {
        v.y = v.y + a.y;
        vy[cell_address(i)] = v.y;
    }
    if (has_bit(f.mask, MASK_VZ)) {
        v.z = v.z + a.z;
        vz[cell_address(i)] = v.z;
    }

    // The force carries the scalars even when it touches no velocity channel.
    let push = transport(v + a);
    if (push.w > 0.0) {
        let back = vec3<f32>(gid) - push.xyz;
        if (has_bit(f.mask, MASK_DENSITY)) {
            rho[cell_address(i)] = mix(rho[cell_address(i)], sample_scalar(density_tex, back), push.w);
        }
        if (has_bit(f.mask, MASK_TEMPERATURE)) {
            temp[cell_address(i)] = mix(temp[cell_address(i)], sample_scalar(temperature_tex, back), push.w);
        }
    }
}
