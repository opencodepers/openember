//! Compute passes for the GPU solver.
//!
//! Bindings in group 1 are shared between entry points. Each pipeline layout
//! includes only the bindings its entry point uses, so every pass stays within
//! the default limit of eight storage buffers per stage.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    mac: u32,
    cell_size: f32,
    dt: f32,
    k: f32,
    buoyancy: f32,
    vorticity: f32,
    cooling: f32,
    ambient: f32,
    density_dissipation: f32,
    velocity_damping: f32,
    ignition: f32,
    turbulence: f32,
    pad0: f32,
    gravity: vec3<f32>,
    pad1: f32,
    burner_holes: u32,
    burner_spacing: f32,
    emit_phase: u32,
    confinement: f32,
    seed: u32,
    origin_x: f32,
    origin_y: f32,
    origin_z: f32,
    origin_axis: f32,
    emit_radius: f32,
    slab_start_z: u32,
    slab_depth_z: u32,
    relax: f32,
    subgrid_strength: f32,
    subgrid_scale: f32,
    subgrid_octaves: u32,
    // Simulation time in seconds, used by the slow secondary shear.
    time: f32,
    wind_x: f32,
    wind_y: f32,
    wind_z: f32,
    rk4: u32,
    reaction_sheet: f32,
    sheet_thickness: f32,
    pad_rk4_c: u32,
    flame_curl: f32,
    flame_tear: f32,
    pad_rk4_d: f32,
    pad_rk4_e: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

// Advection sources and destinations.
@group(1) @binding(0) var<storage, read> vx_src: array<f32>;
@group(1) @binding(1) var<storage, read> vy_src: array<f32>;
@group(1) @binding(2) var<storage, read> vz_src: array<f32>;
@group(1) @binding(3) var<storage, read_write> vx_dst: array<f32>;
@group(1) @binding(4) var<storage, read_write> vy_dst: array<f32>;
@group(1) @binding(5) var<storage, read_write> vz_dst: array<f32>;
@group(1) @binding(6) var<storage, read> rho_src: array<f32>;
@group(1) @binding(7) var<storage, read_write> rho_dst: array<f32>;
@group(1) @binding(8) var<storage, read> temp_src: array<f32>;
@group(1) @binding(9) var<storage, read_write> temp_dst: array<f32>;
@group(1) @binding(10) var<storage, read> fuel_src: array<f32>;
@group(1) @binding(11) var<storage, read_write> fuel_dst: array<f32>;

// In-place state.
@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(17) var<storage, read_write> fuel: array<f32>;
@group(1) @binding(18) var<storage, read> temp_ro: array<f32>;

// Curl and vorticity.
@group(1) @binding(19) var<storage, read_write> curl_x: array<f32>;
@group(1) @binding(20) var<storage, read_write> curl_y: array<f32>;
@group(1) @binding(21) var<storage, read_write> curl_z: array<f32>;
@group(1) @binding(22) var<storage, read_write> curl_mag: array<f32>;

// Turbulence and pressure work buffers.
@group(1) @binding(23) var<storage, read> noise_x: array<f32>;
@group(1) @binding(24) var<storage, read> noise_y: array<f32>;
@group(1) @binding(25) var<storage, read> noise_z: array<f32>;
@group(1) @binding(29) var<storage, read_write> divergence: array<f32>;
@group(1) @binding(30) var<storage, read> pressure_src: array<f32>;
@group(1) @binding(31) var<storage, read_write> pressure_dst: array<f32>;
@group(1) @binding(32) var<storage, read> pressure_final: array<f32>;
@group(1) @binding(33) var<storage, read> vy_ro: array<f32>;
// The smoke age, in seconds. It is advected with the other scalars and reset
// where the emitter writes new smoke.
@group(1) @binding(34) var<storage, read> age_src: array<f32>;
@group(1) @binding(35) var<storage, read_write> age_dst: array<f32>;
// The same density, read only, for the age pass.
@group(1) @binding(36) var<storage, read> rho_ro: array<f32>;
// 0.61.0 thin-sheet snapshots: temperature and velocity copied before the
// curl and tear terms read neighbour gradients, so no cell sees a neighbour
// burned in the same dispatch. Fuel is read live by the swirl pass.
@group(1) @binding(37) var<storage, read> sheet_temp: array<f32>;
@group(1) @binding(38) var<storage, read> sheet_vx: array<f32>;
@group(1) @binding(39) var<storage, read> sheet_vy: array<f32>;
@group(1) @binding(40) var<storage, read> sheet_vz: array<f32>;
@group(1) @binding(41) var<storage, read> sheet_fuel: array<f32>;

struct Cell {
    base: vec3<u32>,
    upper: vec3<u32>,
    t: vec3<f32>,
};

struct Bounded {
    value: f32,
    low: f32,
    high: f32,
};

struct BoundedVec {
    value: vec3<f32>,
    low: vec3<f32>,
    high: vec3<f32>,
};

fn is_finite_value(value: f32) -> bool {
    // NaN is not equal to itself; infinity times zero is NaN.
    return value == value && (value * 0.0) == 0.0;
}

fn finite_clamp(value: f32, maximum: f32) -> f32 {
    if (!is_finite_value(value)) {
        return 0.0;
    }
    return clamp(value, 0.0, maximum);
}

// 0.58.0 reaction sheet: the burn rate multiplier above ignition. The front
// term is the 0.55.0 rule; the sheet adds a Gaussian burn band around
// ignition + 0.75 with the tunable temperature width `sheet_thickness`.
fn burn_rate(heat: f32) -> f32 {
    let over = clamp((heat - u.ignition) / 0.5, 0.0, 4.0);
    var rate = clamp(over * over, 0.25, 4.0);
    if (u.reaction_sheet > 0.0) {
        let x = (heat - (u.ignition + 0.75)) / max(u.sheet_thickness, 0.02);
        rate = rate + u.reaction_sheet * exp(-x * x);
    }
    return rate;
}

fn cell_coordinates(p: vec3<f32>) -> Cell {
    let maximum = vec3<f32>(f32(u.nx - 1u), f32(u.ny - 1u), f32(u.nz - 1u));
    let x = finite_clamp(p.x, maximum.x);
    let y = finite_clamp(p.y, maximum.y);
    let z = finite_clamp(p.z, maximum.z);
    let ix = u32(x);
    let iy = u32(y);
    let iz = u32(z);
    return Cell(
        vec3<u32>(ix, iy, iz),
        vec3<u32>(
            min(ix + 1u, u.nx - 1u),
            min(iy + 1u, u.ny - 1u),
            min(iz + 1u, u.nz - 1u),
        ),
        vec3<f32>(x - f32(ix), y - f32(iy), z - f32(iz)),
    );
}

fn base_index(c: Cell) -> u32 {
    return c.base.x + u.nx * (c.base.y + u.ny * c.base.z);
}

fn offset_x(c: Cell) -> u32 {
    return c.upper.x - c.base.x;
}

fn offset_y(c: Cell) -> u32 {
    return (c.upper.y - c.base.y) * u.nx;
}

fn offset_z(c: Cell) -> u32 {
    return (c.upper.z - c.base.z) * (u.nx * u.ny);
}

// The address of a cell inside the bound slab, or of its halo copy when the
// cell lies in the two-cell halo at a seam. A grid held in one slab, with the
// start at zero and the depth at the whole grid, gets its own flat index back.
fn slab_address(global: u32) -> u32 {
    // A grid held in one buffer maps a cell to its own flat index; skip the
    // division that finds the plane for the slab-by-slab path.
    if (u.slab_start_z == 0u && u.slab_depth_z == u.nz) {
        return global;
    }
    let plane = u.nx * u.ny;
    let depth = select(u.nz, u.slab_depth_z, u.slab_depth_z > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= u.slab_start_z && z < u.slab_start_z + depth) {
        return (z - u.slab_start_z) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < u.slab_start_z) {
        return body + (u.slab_start_z - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - u.slab_start_z - depth) * plane + in_plane;
}

// True when a plane belongs to the slab this dispatch was handed. A grid in
// one slab covers every plane, so the test is always true for it.
fn in_slab(z: u32) -> bool {
    if (u.slab_start_z == 0u && u.slab_depth_z == u.nz) {
        return true;
    }
    let depth = select(u.nz, u.slab_depth_z, u.slab_depth_z > 0u);
    return z >= u.slab_start_z && z < u.slab_start_z + depth;
}

// The velocity boundary rule, shared by the passes that write velocity so
// the step does not need a separate full-grid boundary dispatch after them.
fn clamp_velocity_edges(gid: vec3<u32>, v: vec3<f32>) -> vec3<f32> {
    var out = v;
    if (gid.x == 0u || gid.x + 1u == u.nx) {
        out.x = 0.0;
    }
    if (gid.y == 0u || (gid.y + 1u == u.ny && out.y < 0.0)) {
        out.y = 0.0;
    }
    if (gid.z == 0u || gid.z + 1u == u.nz) {
        out.z = 0.0;
    }
    return out;
}

fn min8(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, g: f32, h: f32) -> f32 {
    return min(min(min(a, b), min(c, d)), min(min(e, f), min(g, h)));
}

fn max8(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, g: f32, h: f32) -> f32 {
    return max(max(max(a, b), max(c, d)), max(max(e, f), max(g, h)));
}

// One trilinear blend of eight corner values. The corner order is the same
// for every field, so every sampler shares it.
fn trilerp(
    v000: f32, v010: f32, v001: f32, v011: f32,
    v100: f32, v110: f32, v101: f32, v111: f32,
    t: vec3<f32>,
) -> f32 {
    let c00 = v000 + (v100 - v000) * t.x;
    let c10 = v010 + (v110 - v010) * t.x;
    let c01 = v001 + (v101 - v001) * t.x;
    let c11 = v011 + (v111 - v011) * t.x;
    let c0 = c00 + (c10 - c00) * t.y;
    let c1 = c01 + (c11 - c01) * t.y;
    return c0 + (c1 - c0) * t.z;
}

fn interp_rho(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        rho_src[a000], rho_src[a010], rho_src[a001], rho_src[a011],
        rho_src[a100], rho_src[a110], rho_src[a101], rho_src[a111], t,
    );
}

fn interp_temp(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        temp_src[a000], temp_src[a010], temp_src[a001], temp_src[a011],
        temp_src[a100], temp_src[a110], temp_src[a101], temp_src[a111], t,
    );
}

fn interp_age(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        age_src[a000], age_src[a010], age_src[a001], age_src[a011],
        age_src[a100], age_src[a110], age_src[a101], age_src[a111], t,
    );
}

fn sample_age(p: vec3<f32>) -> f32 {
    let c = cell_coordinates(p);
    return interp_age(base_index(c), offset_x(c), offset_y(c), offset_z(c), c.t);
}

fn interp_fuel(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        fuel_src[a000], fuel_src[a010], fuel_src[a001], fuel_src[a011],
        fuel_src[a100], fuel_src[a110], fuel_src[a101], fuel_src[a111], t,
    );
}

fn interp_vx(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        vx_src[a000], vx_src[a010], vx_src[a001], vx_src[a011],
        vx_src[a100], vx_src[a110], vx_src[a101], vx_src[a111], t,
    );
}

fn interp_vy(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        vy_src[a000], vy_src[a010], vy_src[a001], vy_src[a011],
        vy_src[a100], vy_src[a110], vy_src[a101], vy_src[a111], t,
    );
}

fn interp_vz(b: u32, x: u32, y: u32, z: u32, t: vec3<f32>) -> f32 {
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    return trilerp(
        vz_src[a000], vz_src[a010], vz_src[a001], vz_src[a011],
        vz_src[a100], vz_src[a110], vz_src[a101], vz_src[a111], t,
    );
}

fn sample_rho(p: vec3<f32>) -> f32 {
    let c = cell_coordinates(p);
    return interp_rho(base_index(c), offset_x(c), offset_y(c), offset_z(c), c.t);
}

fn sample_temp(p: vec3<f32>) -> f32 {
    let c = cell_coordinates(p);
    return interp_temp(base_index(c), offset_x(c), offset_y(c), offset_z(c), c.t);
}

fn sample_fuel(p: vec3<f32>) -> f32 {
    let c = cell_coordinates(p);
    return interp_fuel(base_index(c), offset_x(c), offset_y(c), offset_z(c), c.t);
}

// Density and temperature share one backtrace and the same eight corner
// addresses, so one sampler reads both fields where two separate samplers
// would repeat the address work.
fn sample_rho_temp(p: vec3<f32>) -> vec2<f32> {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    let density = trilerp(
        rho_src[a000], rho_src[a010], rho_src[a001], rho_src[a011],
        rho_src[a100], rho_src[a110], rho_src[a101], rho_src[a111], c.t,
    );
    let heat = trilerp(
        temp_src[a000], temp_src[a010], temp_src[a001], temp_src[a011],
        temp_src[a100], temp_src[a110], temp_src[a101], temp_src[a111], c.t,
    );
    return vec2<f32>(density, heat);
}

// The same idea for velocity and fuel in the velocity pass.
fn sample_velocity_fuel(p: vec3<f32>) -> vec4<f32> {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    let vx = trilerp(
        vx_src[a000], vx_src[a010], vx_src[a001], vx_src[a011],
        vx_src[a100], vx_src[a110], vx_src[a101], vx_src[a111], c.t,
    );
    let vy = trilerp(
        vy_src[a000], vy_src[a010], vy_src[a001], vy_src[a011],
        vy_src[a100], vy_src[a110], vy_src[a101], vy_src[a111], c.t,
    );
    let vz = trilerp(
        vz_src[a000], vz_src[a010], vz_src[a001], vz_src[a011],
        vz_src[a100], vz_src[a110], vz_src[a101], vz_src[a111], c.t,
    );
    let fuel = trilerp(
        fuel_src[a000], fuel_src[a010], fuel_src[a001], fuel_src[a011],
        fuel_src[a100], fuel_src[a110], fuel_src[a101], fuel_src[a111], c.t,
    );
    return vec4<f32>(vx, vy, vz, fuel);
}

fn sample_velocity(p: vec3<f32>) -> vec3<f32> {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    // The three components share the same eight corners, so the corner
    // addresses are found once for all of them.
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);
    let ax = trilerp(
        vx_src[a000], vx_src[a010], vx_src[a001], vx_src[a011],
        vx_src[a100], vx_src[a110], vx_src[a101], vx_src[a111], c.t,
    );
    let ay = trilerp(
        vy_src[a000], vy_src[a010], vy_src[a001], vy_src[a011],
        vy_src[a100], vy_src[a110], vy_src[a101], vy_src[a111], c.t,
    );
    let az = trilerp(
        vz_src[a000], vz_src[a010], vz_src[a001], vz_src[a011],
        vz_src[a100], vz_src[a110], vz_src[a101], vz_src[a111], c.t,
    );
    return vec3<f32>(ax, ay, az);
}

// Shared RK4 backtrace used by every advected field. Velocity is sampled at
// four stages, and the same displacement carries density, temperature, fuel
// and age so scalars stay consistent with the velocity. The step is clamped to
// half a cell per stage so a large dt cannot blow it up.
fn rk4_backtrace(p: vec3<f32>) -> vec3<f32> {
    let kk = min(u.k, 0.5);
    let lo = p - vec3<f32>(1.0);
    let hi = p + vec3<f32>(1.0);
    let v1 = sample_velocity(p);
    let p2 = clamp(p - 0.5 * kk * v1, lo, hi);
    let v2 = sample_velocity(p2);
    let p3 = clamp(p - 0.5 * kk * v2, lo, hi);
    let v3 = sample_velocity(p3);
    let p4 = clamp(p - kk * v3, lo, hi);
    let v4 = sample_velocity(p4);
    return clamp(p - (kk / 6.0) * (v1 + 2.0 * v2 + 2.0 * v3 + v4), lo, hi);
}

fn sample_rho_limited(p: vec3<f32>) -> Bounded {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let v000 = rho_src[slab_address(b)];
    let v100 = rho_src[slab_address(b + x)];
    let v010 = rho_src[slab_address(b + y)];
    let v110 = rho_src[slab_address(b + y + x)];
    let v001 = rho_src[slab_address(b + z)];
    let v101 = rho_src[slab_address(b + z + x)];
    let v011 = rho_src[slab_address(b + z + y)];
    let v111 = rho_src[slab_address(b + z + y + x)];
    return Bounded(
        trilerp(v000, v010, v001, v011, v100, v110, v101, v111, c.t),
        min8(v000, v100, v010, v110, v001, v101, v011, v111),
        max8(v000, v100, v010, v110, v001, v101, v011, v111),
    );
}

fn sample_temp_limited(p: vec3<f32>) -> Bounded {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let v000 = temp_src[slab_address(b)];
    let v100 = temp_src[slab_address(b + x)];
    let v010 = temp_src[slab_address(b + y)];
    let v110 = temp_src[slab_address(b + y + x)];
    let v001 = temp_src[slab_address(b + z)];
    let v101 = temp_src[slab_address(b + z + x)];
    let v011 = temp_src[slab_address(b + z + y)];
    let v111 = temp_src[slab_address(b + z + y + x)];
    return Bounded(
        trilerp(v000, v010, v001, v011, v100, v110, v101, v111, c.t),
        min8(v000, v100, v010, v110, v001, v101, v011, v111),
        max8(v000, v100, v010, v110, v001, v101, v011, v111),
    );
}

fn sample_fuel_limited(p: vec3<f32>) -> Bounded {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let v000 = fuel_src[slab_address(b)];
    let v100 = fuel_src[slab_address(b + x)];
    let v010 = fuel_src[slab_address(b + y)];
    let v110 = fuel_src[slab_address(b + y + x)];
    let v001 = fuel_src[slab_address(b + z)];
    let v101 = fuel_src[slab_address(b + z + x)];
    let v011 = fuel_src[slab_address(b + z + y)];
    let v111 = fuel_src[slab_address(b + z + y + x)];
    return Bounded(
        trilerp(v000, v010, v001, v011, v100, v110, v101, v111, c.t),
        min8(v000, v100, v010, v110, v001, v101, v011, v111),
        max8(v000, v100, v010, v110, v001, v101, v011, v111),
    );
}

fn sample_velocity_limited(p: vec3<f32>) -> BoundedVec {
    let c = cell_coordinates(p);
    let b = base_index(c);
    let x = offset_x(c);
    let y = offset_y(c);
    let z = offset_z(c);
    let a000 = slab_address(b);
    let a010 = slab_address(b + y);
    let a001 = slab_address(b + z);
    let a011 = slab_address(b + z + y);
    let a100 = slab_address(b + x);
    let a110 = slab_address(b + y + x);
    let a101 = slab_address(b + z + x);
    let a111 = slab_address(b + z + y + x);

    let x000 = vx_src[a000];
    let x100 = vx_src[a100];
    let x010 = vx_src[a010];
    let x110 = vx_src[a110];
    let x001 = vx_src[a001];
    let x101 = vx_src[a101];
    let x011 = vx_src[a011];
    let x111 = vx_src[a111];

    let y000 = vy_src[a000];
    let y100 = vy_src[a100];
    let y010 = vy_src[a010];
    let y110 = vy_src[a110];
    let y001 = vy_src[a001];
    let y101 = vy_src[a101];
    let y011 = vy_src[a011];
    let y111 = vy_src[a111];

    let z000 = vz_src[a000];
    let z100 = vz_src[a100];
    let z010 = vz_src[a010];
    let z110 = vz_src[a110];
    let z001 = vz_src[a001];
    let z101 = vz_src[a101];
    let z011 = vz_src[a011];
    let z111 = vz_src[a111];

    return BoundedVec(
        vec3<f32>(
            trilerp(x000, x010, x001, x011, x100, x110, x101, x111, c.t),
            trilerp(y000, y010, y001, y011, y100, y110, y101, y111, c.t),
            trilerp(z000, z010, z001, z011, z100, z110, z101, z111, c.t),
        ),
        vec3<f32>(
            min8(x000, x100, x010, x110, x001, x101, x011, x111),
            min8(y000, y100, y010, y110, y001, y101, y011, y111),
            min8(z000, z100, z010, z110, z001, z101, z011, z111),
        ),
        vec3<f32>(
            max8(x000, x100, x010, x110, x001, x101, x011, x111),
            max8(y000, y100, y010, y110, y001, y101, y011, y111),
            max8(z000, z100, z010, z110, z001, z101, z011, z111),
        ),
    );
}

// Velocity and fuel read the same backtrace, so one dispatch advances both.
// The order and every expression match the two separate passes: the velocity
// result and the fuel result each use the old velocity and the same rewind.
@compute @workgroup_size(8, 8, 2)
fn advect_velocity_fuel(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let out = slab_address(i);
    let v = vec3<f32>(vx_src[out], vy_src[out], vz_src[out]);
    let p = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z));
    var back = p - v * u.k;
    var result = vec3<f32>(0.0);
    if (u.rk4 != 0u) {
        back = rk4_backtrace(p);
        let sampled = sample_velocity_fuel(back);
        result = sampled.xyz;
        fuel_dst[out] = sampled.w;
    } else if (u.mac != 0u) {
        let first = sample_velocity_limited(back);
        let rewind = back + first.value * u.k;
        let second = sample_velocity(rewind);
        result = clamp(first.value + 0.5 * (v - second), first.low, first.high);
        let fuel_first = sample_fuel_limited(back);
        let fuel_second = sample_fuel(rewind);
        fuel_dst[out] = clamp(
            fuel_first.value + 0.5 * (fuel_src[out] - fuel_second),
            fuel_first.low,
            fuel_first.high,
        );
    } else {
        let sampled = sample_velocity_fuel(back);
        result = sampled.xyz;
        fuel_dst[out] = sampled.w;
    }
    vx_dst[out] = result.x;
    vy_dst[out] = result.y;
    vz_dst[out] = result.z;
}

// The same pass as `advect_velocity_fuel`, with the face velocity boundary
// rule applied to the written velocity so no separate boundary pass is needed.
@compute @workgroup_size(8, 8, 2)
fn advect_velocity_fuel_clamped(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let out = slab_address(i);
    let v = vec3<f32>(vx_src[out], vy_src[out], vz_src[out]);
    let p = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z));
    var back = p - v * u.k;
    var result = vec3<f32>(0.0);
    if (u.rk4 != 0u) {
        back = rk4_backtrace(p);
        let sampled = sample_velocity_fuel(back);
        result = sampled.xyz;
        fuel_dst[out] = sampled.w;
    } else if (u.mac != 0u) {
        let first = sample_velocity_limited(back);
        let rewind = back + first.value * u.k;
        let second = sample_velocity(rewind);
        result = clamp(first.value + 0.5 * (v - second), first.low, first.high);
        let fuel_first = sample_fuel_limited(back);
        let fuel_second = sample_fuel(rewind);
        fuel_dst[out] = clamp(
            fuel_first.value + 0.5 * (fuel_src[out] - fuel_second),
            fuel_first.low,
            fuel_first.high,
        );
    } else {
        let sampled = sample_velocity_fuel(back);
        result = sampled.xyz;
        fuel_dst[out] = sampled.w;
    }
    result = clamp_velocity_edges(gid, result);
    vx_dst[out] = result.x;
    vy_dst[out] = result.y;
    vz_dst[out] = result.z;
}

@compute @workgroup_size(8, 8, 2)
fn advect_scalars(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let v = vec3<f32>(vx_src[slab_address(i)], vy_src[slab_address(i)], vz_src[slab_address(i)]);
    let p = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z));
    var back = p - v * u.k;
    if (u.rk4 != 0u) {
        back = rk4_backtrace(p);
    }
    if (u.rk4 != 0u) {
        let sampled = sample_rho_temp(back);
        rho_dst[slab_address(i)] = sampled.x;
        temp_dst[slab_address(i)] = sampled.y;
    } else if (u.mac != 0u) {
        let first = sample_rho_limited(back);
        let rewind = back + sample_velocity_limited(back).value * u.k;
        let second = sample_rho(rewind);
        rho_dst[slab_address(i)] = clamp(first.value + 0.5 * (rho_src[slab_address(i)] - second), first.low, first.high);

        let heat = sample_temp_limited(back);
        let heat_second = sample_temp(rewind);
        temp_dst[slab_address(i)] =
            clamp(heat.value + 0.5 * (temp_src[slab_address(i)] - heat_second), heat.low, heat.high);
    } else {
        let sampled = sample_rho_temp(back);
        rho_dst[slab_address(i)] = sampled.x;
        temp_dst[slab_address(i)] = sampled.y;
    }
}

@compute @workgroup_size(8, 8, 2)
fn advect_fuel(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let v = vec3<f32>(vx_src[slab_address(i)], vy_src[slab_address(i)], vz_src[slab_address(i)]);
    let p = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z));
    var back = p - v * u.k;
    if (u.rk4 != 0u) {
        back = rk4_backtrace(p);
    }
    if (u.rk4 != 0u) {
        fuel_dst[slab_address(i)] = sample_fuel(back);
    } else if (u.mac != 0u) {
        let first = sample_fuel_limited(back);
        let rewind = back + sample_velocity_limited(back).value * u.k;
        let second = sample_fuel(rewind);
        fuel_dst[slab_address(i)] = clamp(first.value + 0.5 * (fuel_src[slab_address(i)] - second), first.low, first.high);
    } else {
        fuel_dst[slab_address(i)] = sample_fuel(back);
    }
}

// Age is a passive scalar that gains the step time as it travels, so every
// cell that carries smoke records how long it has been burning. A cell with no
// smoke has no age. It runs in its own pass because the scalar pass is already
// at the storage buffer limit on some devices.
@compute @workgroup_size(8, 8, 2)
fn advect_age(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    if (rho_ro[slab_address(i)] <= 1.0e-4) {
        age_dst[slab_address(i)] = 0.0;
        return;
    }
    let v = vec3<f32>(vx_src[slab_address(i)], vy_src[slab_address(i)], vz_src[slab_address(i)]);
    let p = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z));
    var back = p - v * u.k;
    if (u.rk4 != 0u) {
        back = rk4_backtrace(p);
    }
    age_dst[slab_address(i)] = max(sample_age(back), 0.0) + u.dt;
}

// Sub-grid turbulence: a small push that stands in for the eddies the grid
// cannot hold. Each velocity component is a function of the two axes it does
// not run along, so the field adds no divergence and the projection has little
// to remove. Strength zero skips the pass, so a project without it is unchanged.
fn subgrid_mix(v: u32) -> u32 {
    var h = v;
    h = h ^ (h >> 16u);
    h = h * 0x7feb352du;
    h = h ^ (h >> 15u);
    h = h * 0x846ca68bu;
    return h ^ (h >> 16u);
}

fn subgrid_phase(octave: u32, lane: u32) -> f32 {
    let h = subgrid_mix(u.seed ^ (octave * 0x9e3779b9u + lane * 0x85ebca6bu));
    return f32(h) / 4294967295.0 * 6.2831853;
}

@compute @workgroup_size(8, 8, 2)
fn subgrid(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let scale = max(u.subgrid_scale, 1.0);
    let octaves = clamp(u.subgrid_octaves, 1u, 4u);
    let p = vec3<f32>(gid) + vec3<f32>(0.5);
    var a = vec3<f32>(0.0);
    var amplitude = u.subgrid_strength * u.dt;
    var wavelength = scale;
    for (var octave = 1u; octave <= octaves; octave = octave + 1u) {
        let freq = 6.2831853 / max(wavelength, 1.0);
        let q = p * freq;
        // Curl of the vector potential for this seeded octave.
        let vx = sin(q.x + subgrid_phase(octave, 5u)) * cos(q.y + subgrid_phase(octave, 6u))
            - cos(q.z + subgrid_phase(octave, 3u)) * sin(q.x + subgrid_phase(octave, 4u));
        let vy = sin(q.y + subgrid_phase(octave, 1u)) * cos(q.z + subgrid_phase(octave, 2u))
            - cos(q.x + subgrid_phase(octave, 5u)) * sin(q.y + subgrid_phase(octave, 6u));
        let vz = cos(q.x + subgrid_phase(octave, 4u)) * sin(q.z + subgrid_phase(octave, 3u))
            - sin(q.y + subgrid_phase(octave, 1u)) * cos(q.z + subgrid_phase(octave, 2u));
        a = a + vec3<f32>(vx, vy, vz) * amplitude;
        amplitude = amplitude * 0.5;
        wavelength = wavelength * 0.5;
    }
    // The same cap the force pass uses, so one substep cannot blow the grid up.
    let added = length(a);
    if (added > 1.5) {
        a = a * (1.5 / added);
    }
    let i = slab_address(gid.x + u.nx * (gid.y + u.ny * gid.z));
    vx[i] = vx[i] + a.x;
    vy[i] = vy[i] + a.y;
    vz[i] = vz[i] + a.z;
}

@compute @workgroup_size(8, 8, 2)
fn boundaries(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    // Only the six faces change, so a cell away from every wall returns
    // before it reads a field.
    if (gid.x > 0u && gid.x + 1u < u.nx && gid.y > 0u && gid.y + 1u < u.ny
        && gid.z > 0u && gid.z + 1u < u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    var x = vx[slab_address(i)];
    var y = vy[slab_address(i)];
    var z = vz[slab_address(i)];
    if (gid.x == 0u || gid.x + 1u == u.nx) {
        x = 0.0;
    }
    if (gid.y == 0u) {
        y = 0.0;
    }
    if (gid.y + 1u == u.ny && y < 0.0) {
        y = 0.0;
    }
    if (gid.z == 0u || gid.z + 1u == u.nz) {
        z = 0.0;
    }
    vx[slab_address(i)] = x;
    vy[slab_address(i)] = y;
    vz[slab_address(i)] = z;
}

fn hash01(x: u32, y: u32, z: u32, seed: u32) -> f32 {
    var h = (x * 0x8da6b343u) ^ (y * 0xd8163841u) ^ (z * 0xcb1ab31fu) ^ (seed * 0x165667b1u);
    h = h ^ (h >> 15u);
    h = h * 0x2c1b3c6du;
    h = h ^ (h >> 12u);
    return f32(h & 0xffffu) / 65535.0;
}

// The force pass reads the temperature of the cell itself, so a slab needs no
// neighbour plane of its own; the uniform's bounds keep it inside one slab.
@compute @workgroup_size(8, 8, 2)
fn forces(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let heat = max(temp_ro[slab_address(i)] - u.ambient, 0.0);
    let ragged = hash01(gid.x / 2u, gid.y / 2u, gid.z / 2u, u.seed);
    let lift = u.buoyancy * (temp_ro[slab_address(i)] - u.ambient) * u.dt
        + u.buoyancy * 0.18 * (ragged - 0.5) * min(heat, 4.0) * u.dt;
    let gravity = (u.gravity + vec3<f32>(u.wind_x, u.wind_y, u.wind_z)) * u.dt;
    vx[slab_address(i)] = vx[slab_address(i)] + gravity.x;
    vy[slab_address(i)] = vy[slab_address(i)] + (gravity.y + lift);
    vz[slab_address(i)] = vz[slab_address(i)] + gravity.z;
}

@compute @workgroup_size(8, 8, 2)
fn curl(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let scale = 1.0 / u.cell_size;

    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(scale, 0.5 * scale, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let yd = select(scale, 0.5 * scale, gid.y > 0u && gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(scale, 0.5 * scale, gid.z > 0u && gid.z + 1u < u.nz);

    let dudy = (vx[slab_address(yp)] - vx[slab_address(ym)]) * yd;
    let dudz = (vx[slab_address(zp)] - vx[slab_address(zm)]) * zd;
    let dvdx = (vy[slab_address(xp)] - vy[slab_address(xm)]) * xd;
    let dvdz = (vy[slab_address(zp)] - vy[slab_address(zm)]) * zd;
    let dwdx = (vz[slab_address(xp)] - vz[slab_address(xm)]) * xd;
    let dwdy = (vz[slab_address(yp)] - vz[slab_address(ym)]) * yd;

    let omega = vec3<f32>(dwdy - dvdz, dudz - dwdx, dvdx - dudy);
    curl_x[slab_address(i)] = omega.x;
    curl_y[slab_address(i)] = omega.y;
    curl_z[slab_address(i)] = omega.z;
    curl_mag[slab_address(i)] = sqrt(omega.x * omega.x + omega.y * omega.y + omega.z * omega.z);
}

@compute @workgroup_size(8, 8, 2)
fn vorticity(@builtin(global_invocation_id) gid: vec3<u32>) {
    confinement_force(gid, u.vorticity);
}

@compute @workgroup_size(8, 8, 2)
fn confinement(@builtin(global_invocation_id) gid: vec3<u32>) {
    confinement_force(gid, u.confinement);
}

// The confinement pass takes the curl magnitude at its six neighbours, so it
// reads the halo planes a slab takes from the slabs beside it.
fn confinement_force(gid: vec3<u32>, strength: f32) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let scale = 1.0 / u.cell_size;
    let gain = strength * u.cell_size * u.dt;

    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let yd = select(1.0, 0.5, gid.y > 0u && gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    let gradient = vec3<f32>(
        (curl_mag[slab_address(xp)] - curl_mag[slab_address(xm)]) * xd * scale,
        (curl_mag[slab_address(yp)] - curl_mag[slab_address(ym)]) * yd * scale,
        (curl_mag[slab_address(zp)] - curl_mag[slab_address(zm)]) * zd * scale,
    );
    let length = sqrt(gradient.x * gradient.x + gradient.y * gradient.y + gradient.z * gradient.z);
    if (length < 1.0e-6 || !is_finite_value(length)) {
        return;
    }
    let normal = gradient / length;
    let omega = vec3<f32>(
        curl_x[slab_address(i)],
        curl_y[slab_address(i)],
        curl_z[slab_address(i)],
    );
    let correction = cross(normal, omega) * gain;
    vx[slab_address(i)] = vx[slab_address(i)] + correction.x;
    vy[slab_address(i)] = vy[slab_address(i)] + correction.y;
    vz[slab_address(i)] = vz[slab_address(i)] + correction.z;
}

// Vorticity and confinement add two corrections to the velocity from the same
// curl field. One pass finds the gradient and the curl once and adds the two
// corrections in the order the two separate passes did.
@compute @workgroup_size(8, 8, 2)
fn vorticity_confinement(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let out = slab_address(i);
    let scale = 1.0 / u.cell_size;

    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let yd = select(1.0, 0.5, gid.y > 0u && gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    let gradient = vec3<f32>(
        (curl_mag[slab_address(xp)] - curl_mag[slab_address(xm)]) * xd * scale,
        (curl_mag[slab_address(yp)] - curl_mag[slab_address(ym)]) * yd * scale,
        (curl_mag[slab_address(zp)] - curl_mag[slab_address(zm)]) * zd * scale,
    );
    let length = sqrt(gradient.x * gradient.x + gradient.y * gradient.y + gradient.z * gradient.z);
    if (length < 1.0e-6 || !is_finite_value(length)) {
        return;
    }
    let normal = gradient / length;
    let omega = vec3<f32>(curl_x[out], curl_y[out], curl_z[out]);
    let base = cross(normal, omega);
    var x = vx[out];
    var y = vy[out];
    var z = vz[out];
    if (u.vorticity != 0.0) {
        let gain = u.vorticity * u.cell_size * u.dt;
        let correction = base * gain;
        x = x + correction.x;
        y = y + correction.y;
        z = z + correction.z;
    }
    if (u.confinement != 0.0) {
        let gain = u.confinement * u.cell_size * u.dt;
        let correction = base * gain;
        x = x + correction.x;
        y = y + correction.y;
        z = z + correction.z;
    }
    vx[out] = x;
    vy[out] = y;
    vz[out] = z;
}

@compute @workgroup_size(8, 8, 2)
fn turbulence(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let gain = u.turbulence * u.dt;
    let x = f32(gid.x);
    let y = f32(gid.y);
    let z = f32(gid.z);
    let h = (y + 0.5) / max(f32(u.ny), 1.0);
    let twist = 1.65 * h * sin(u.time * 0.55 + h * 4.2 + x * 0.04 + z * 0.04);
    let c = cos(twist);
    let s = sin(twist);
    let cross = 0.72 * h * sin(u.time * 0.34 + y * 0.11);
    let nx0 = noise_x[slab_address(i)];
    let ny0 = noise_y[slab_address(i)];
    let nz0 = noise_z[slab_address(i)];
    let sx = nx0 * c - nz0 * s + cross * ny0;
    let sy = ny0 + 0.25 * h * s * nx0;
    let sz = nx0 * s + nz0 * c - cross * ny0;
    vx[slab_address(i)] = vx[slab_address(i)] + sx * gain;
    vy[slab_address(i)] = vy[slab_address(i)] + sy * gain;
    vz[slab_address(i)] = vz[slab_address(i)] + sz * gain;
}

// The turbulence pass with the face boundary rule applied to its writes.
@compute @workgroup_size(8, 8, 2)
fn turbulence_clamped(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let gain = u.turbulence * u.dt;
    let x = f32(gid.x);
    let y = f32(gid.y);
    let z = f32(gid.z);
    let h = (y + 0.5) / max(f32(u.ny), 1.0);
    let twist = 1.65 * h * sin(u.time * 0.55 + h * 4.2 + x * 0.04 + z * 0.04);
    let c = cos(twist);
    let s = sin(twist);
    let cross = 0.72 * h * sin(u.time * 0.34 + y * 0.11);
    let nx0 = noise_x[slab_address(i)];
    let ny0 = noise_y[slab_address(i)];
    let nz0 = noise_z[slab_address(i)];
    let sx = nx0 * c - nz0 * s + cross * ny0;
    let sy = ny0 + 0.25 * h * s * nx0;
    let sz = nx0 * s + nz0 * c - cross * ny0;
    let a = slab_address(i);
    let moved = vec3<f32>(vx[a], vy[a], vz[a]) + vec3<f32>(sx, sy, sz) * gain;
    let clamped = clamp_velocity_edges(gid, moved);
    vx[a] = clamped.x;
    vy[a] = clamped.y;
    vz[a] = clamped.z;
}

@compute @workgroup_size(8, 8, 2)
fn divergence_pass(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let yd = select(1.0, 0.5, gid.y > 0u && gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    let value = ((vx[slab_address(xp)] - vx[slab_address(xm)]) * xd
        + (vy[slab_address(yp)] - vy[slab_address(ym)]) * yd
        + (vz[slab_address(zp)] - vz[slab_address(zm)]) * zd) * u.k;
    if (!is_finite_value(value)) {
        divergence[slab_address(i)] = 0.0;
    } else {
        divergence[slab_address(i)] = clamp(value, -1.0e4, 1.0e4);
    }
}

@compute @workgroup_size(8, 8, 2)
fn jacobi(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);

    var yp = 0.0;
    if (gid.y + 1u < u.ny) {
        yp = pressure_src[slab_address(i + u.nx)];
    }

    let sum = pressure_src[slab_address(xm)] + pressure_src[slab_address(xp)]
        + pressure_src[slab_address(ym)] + yp
        + pressure_src[slab_address(zm)] + pressure_src[slab_address(zp)];
    var value = (sum - divergence[slab_address(i)]) / 6.0;
    // A relaxation below one keeps the sweep from overshooting. One takes the
    // plain expression, unchanged.
    if (u.relax < 1.0) {
        let old = pressure_src[slab_address(i)];
        value = old + u.relax * (value - old);
    }
    if (!is_finite_value(value)) {
        pressure_dst[slab_address(i)] = 0.0;
    } else {
        pressure_dst[slab_address(i)] = clamp(value, -1.0e6, 1.0e6);
    }
}

@compute @workgroup_size(8, 8, 2)
fn gradient(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    var yp = 0.0;
    var yd = 1.0;
    if (gid.y + 1u < u.ny) {
        yp = pressure_final[slab_address(i + u.nx)];
        yd = select(1.0, 0.5, gid.y > 0u);
    }

    let gradient = vec3<f32>(
        (pressure_final[slab_address(xp)] - pressure_final[slab_address(xm)]) * xd,
        (yp - pressure_final[slab_address(ym)]) * yd,
        (pressure_final[slab_address(zp)] - pressure_final[slab_address(zm)]) * zd,
    );
    // The velocity scaled by k, which the divergence pass used to keep in a
    // field of its own: both passes read the same velocity and nothing touches
    // it between them.
    let inverse = 1.0 / u.k;
    let scaled = vec3<f32>(vx[slab_address(i)], vy[slab_address(i)], vz[slab_address(i)]) * u.k;
    let corrected = (scaled - gradient) * inverse;
    if (!is_finite_value(corrected.x) || !is_finite_value(corrected.y)
        || !is_finite_value(corrected.z)) {
        vx[slab_address(i)] = 0.0;
        vy[slab_address(i)] = 0.0;
        vz[slab_address(i)] = 0.0;
    } else {
        vx[slab_address(i)] = corrected.x;
        vy[slab_address(i)] = corrected.y;
        vz[slab_address(i)] = corrected.z;
    }
}

// The gradient pass with the face boundary rule applied to the corrected
// velocity, so the step needs no boundary dispatch between gradient and the
// scalar step.
@compute @workgroup_size(8, 8, 2)
fn gradient_clamped(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    var yp = 0.0;
    var yd = 1.0;
    if (gid.y + 1u < u.ny) {
        yp = pressure_final[slab_address(i + u.nx)];
        yd = select(1.0, 0.5, gid.y > 0u);
    }

    let gradient = vec3<f32>(
        (pressure_final[slab_address(xp)] - pressure_final[slab_address(xm)]) * xd,
        (yp - pressure_final[slab_address(ym)]) * yd,
        (pressure_final[slab_address(zp)] - pressure_final[slab_address(zm)]) * zd,
    );
    let inverse = 1.0 / u.k;
    let scaled = vec3<f32>(vx[slab_address(i)], vy[slab_address(i)], vz[slab_address(i)]) * u.k;
    let corrected = (scaled - gradient) * inverse;
    let a = slab_address(i);
    if (!is_finite_value(corrected.x) || !is_finite_value(corrected.y)
        || !is_finite_value(corrected.z)) {
        vx[a] = 0.0;
        vy[a] = 0.0;
        vz[a] = 0.0;
    } else {
        let clamped = clamp_velocity_edges(gid, corrected);
        vx[a] = clamped.x;
        vy[a] = clamped.y;
        vz[a] = clamped.z;
    }
}

// The gradient pass followed by the scalar step in one cell-local dispatch.
// The gradient writes the corrected, boundary-clamped velocity; the scalar
// step reads only that cell's velocity and scalars, so doing both here gives
// the same numbers while saving one full-grid read and write of every field.
fn gradient_scalars_impl(gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let a = slab_address(i);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);

    var yp = 0.0;
    var yd = 1.0;
    if (gid.y + 1u < u.ny) {
        yp = pressure_final[slab_address(i + u.nx)];
        yd = select(1.0, 0.5, gid.y > 0u);
    }

    let gradient = vec3<f32>(
        (pressure_final[slab_address(xp)] - pressure_final[slab_address(xm)]) * xd,
        (yp - pressure_final[slab_address(ym)]) * yd,
        (pressure_final[slab_address(zp)] - pressure_final[slab_address(zm)]) * zd,
    );
    let inverse = 1.0 / u.k;
    let scaled = vec3<f32>(vx[a], vy[a], vz[a]) * u.k;
    let corrected = (scaled - gradient) * inverse;
    var velocity = vec3<f32>(0.0);
    if (is_finite_value(corrected.x) && is_finite_value(corrected.y)
        && is_finite_value(corrected.z)) {
        velocity = clamp_velocity_edges(gid, corrected);
    }

    var density = rho[a];
    var heat = temp[a];
    var smoke_fuel = fuel[a];
    // Outflow: the top plane keeps less of what it holds as the flow leaves.
    if (gid.y + 1u == u.ny) {
        let out = clamp(velocity.y * u.k, 0.0, 1.0);
        if (out > 0.0) {
            let keep = 1.0 - out;
            density = density * keep;
            heat = heat * keep;
            smoke_fuel = smoke_fuel * keep;
        }
    }
    // 0.61.0: with curl or tear on, the dedicated sheet passes do combustion,
    // swirl and relax from snapshots. This pass keeps only the velocity
    // gradient clamp and open-top outflow so the snapshots match the CPU
    // combust_sheet inputs.
    if (u.flame_curl > 0.0 || u.flame_tear > 0.0) {
        vx[a] = velocity.x;
        vy[a] = velocity.y;
        vz[a] = velocity.z;
        rho[a] = density;
        temp[a] = heat;
        fuel[a] = smoke_fuel;
        return;
    }
    // Combustion: fuel above the ignition point burns into heat and smoke.
    let burn = min(3.0 * u.dt, 1.0);
    if (smoke_fuel > 0.0 && heat >= u.ignition) {
        // 0.55.0 flame front: the burn rate rises with the square of the
        // temperature over ignition (span 0.5, floor 0.25, cap 4 times the
        // base rate), the same rule as the CPU solver, so the reaction
        // settles into a thin front instead of a wide blob.
        let front = burn_rate(heat);
        let burned = min(smoke_fuel * burn * front, smoke_fuel);
        smoke_fuel = smoke_fuel - burned;
        heat = heat + burned * 4.0;
        density = density + burned * 0.5;
    }
    // Relax: cooling, density dissipation and velocity damping.
    let cooling = clamp(1.0 - u.cooling * u.dt, 0.0, 1.0);
    let dissipation = clamp(1.0 - u.density_dissipation * u.dt, 0.0, 1.0);
    let damping = clamp(1.0 - u.velocity_damping * u.dt, 0.0, 1.0);
    if (cooling < 1.0) {
        heat = u.ambient + (heat - u.ambient) * cooling;
    }
    if (dissipation < 1.0) {
        density = density * dissipation;
    }
    if (damping < 1.0) {
        velocity = velocity * damping;
    }
    vx[a] = velocity.x;
    vy[a] = velocity.y;
    vz[a] = velocity.z;
    rho[a] = density;
    temp[a] = heat;
    fuel[a] = smoke_fuel;
}

// 0.61.0 thin-sheet flame pass A: burn, reaction band, bounded curl boost and
// bounded tear modulation with the same formulas as the CPU `combust_sheet`. Neighbour
// derivatives read the temperature and velocity snapshots, never a cell
// written in this dispatch. Scalar cooling and density dissipation follow.
@compute @workgroup_size(8, 8, 2)
fn sheet_combust(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let a = slab_address(i);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let inv = 1.0 / max(u.cell_size, 1.0e-4);

    var heat = temp[a];
    var density = rho[a];
    let smoke_fuel = fuel[a];
    if (smoke_fuel > 0.0 && heat >= u.ignition) {
        let curl_strength = clamp(u.flame_curl, 0.0, 8.0);
        let tear = clamp(u.flame_tear, 0.0, 50.0);
        let sheet_centre = u.ignition + 0.75;
        let sheet_width = max(u.sheet_thickness, 0.02);
        let gt = vec3<f32>(
            (sheet_temp[slab_address(xp)] - sheet_temp[slab_address(xm)]) * 0.5 * inv,
            (sheet_temp[slab_address(yp)] - sheet_temp[slab_address(ym)]) * 0.5 * inv,
            (sheet_temp[slab_address(zp)] - sheet_temp[slab_address(zm)]) * 0.5 * inv,
        );
        let dvx = vec3<f32>(
            (sheet_vx[slab_address(xp)] - sheet_vx[slab_address(xm)]) * 0.5 * inv,
            (sheet_vx[slab_address(yp)] - sheet_vx[slab_address(ym)]) * 0.5 * inv,
            (sheet_vx[slab_address(zp)] - sheet_vx[slab_address(zm)]) * 0.5 * inv,
        );
        let dvy = vec3<f32>(
            (sheet_vy[slab_address(xp)] - sheet_vy[slab_address(xm)]) * 0.5 * inv,
            (sheet_vy[slab_address(yp)] - sheet_vy[slab_address(ym)]) * 0.5 * inv,
            (sheet_vy[slab_address(zp)] - sheet_vy[slab_address(zm)]) * 0.5 * inv,
        );
        let dvz = vec3<f32>(
            (sheet_vz[slab_address(xp)] - sheet_vz[slab_address(xm)]) * 0.5 * inv,
            (sheet_vz[slab_address(yp)] - sheet_vz[slab_address(ym)]) * 0.5 * inv,
            (sheet_vz[slab_address(zp)] - sheet_vz[slab_address(zm)]) * 0.5 * inv,
        );
        let curl = vec3<f32>(dvz.y - dvy.z, dvx.z - dvz.x, dvy.x - dvx.y);
        let curl_mag = length(curl);
        let shear = abs(dvx.y + dvy.x) + abs(dvx.z + dvz.x)
            + abs(dvy.z + dvz.y) + abs(dvx.x) + abs(dvy.y) + abs(dvz.z);
        let xb = (heat - sheet_centre) / sheet_width;
        // The reaction band stays intact at every tear strength: tear shapes
        // and stirs the flame, it never removes the burn.
        let band = exp(-xb * xb);
        var tear_mod = 1.0;
        if (tear > 0.0) {
            let excess = max(shear - tear, 0.0);
            let sat = select(0.0, excess / (tear + excess), excess > 0.0);
            tear_mod = 1.0 + 0.15 * (sat - 0.5);
        }
        let over = clamp((heat - u.ignition) / 0.5, 0.0, 4.0);
        let base_rate = clamp(over * over, 0.25, 4.0);
        var sheet_rate = 0.0;
        if (u.reaction_sheet > 0.0) {
            sheet_rate = sheet_rate + u.reaction_sheet * band;
        }
        if (curl_strength > 0.0) {
            sheet_rate = sheet_rate + curl_strength * 0.25 * (curl_mag / (curl_mag + 4.0)) * band;
        }
        let rate = base_rate + sheet_rate * tear_mod;
        let burn = min(3.0 * u.dt, 1.0);
        let burned = min(smoke_fuel * burn * rate, smoke_fuel);
        heat = heat + burned * 4.0;
        density = density + burned * 0.5;
        fuel[a] = smoke_fuel - burned;
    }
    // Relax the scalars here; velocity damping runs in sheet_swirl.
    let cooling = clamp(1.0 - u.cooling * u.dt, 0.0, 1.0);
    let dissipation = clamp(1.0 - u.density_dissipation * u.dt, 0.0, 1.0);
    if (cooling < 1.0) {
        heat = u.ambient + (heat - u.ambient) * cooling;
    }
    if (dissipation < 1.0) {
        density = density * dissipation;
    }
    temp[a] = heat;
    rho[a] = density;
}

// 0.61.0 thin-sheet flame pass B: baroclinic swirl from the snapshot
// temperature gradient plus velocity damping and the edge rule. It runs
// before sheet_combust so fuel is still the pre-burn value the CPU uses.
@compute @workgroup_size(8, 8, 2)
fn sheet_swirl(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let a = slab_address(i);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let inv = 1.0 / max(u.cell_size, 1.0e-4);
    let heat = sheet_temp[a];
    let smoke_fuel = sheet_fuel[a];
    var velocity = vec3<f32>(sheet_vx[a], sheet_vy[a], sheet_vz[a]);
    let curl_strength = clamp(u.flame_curl, 0.0, 8.0);
    let tear = clamp(u.flame_tear, 0.0, 50.0);
    if ((curl_strength > 0.0 || tear > 0.0) && smoke_fuel > 0.0 && heat >= u.ignition) {
        let sheet_centre = u.ignition + 0.75;
        let sheet_width = max(u.sheet_thickness, 0.02);
        let gt = vec3<f32>(
            (sheet_temp[slab_address(xp)] - sheet_temp[slab_address(xm)]) * 0.5 * inv,
            (sheet_temp[slab_address(yp)] - sheet_temp[slab_address(ym)]) * 0.5 * inv,
            (sheet_temp[slab_address(zp)] - sheet_temp[slab_address(zm)]) * 0.5 * inv,
        );
        let dvx = vec3<f32>(
            (sheet_vx[slab_address(xp)] - sheet_vx[slab_address(xm)]) * 0.5 * inv,
            (sheet_vx[slab_address(yp)] - sheet_vx[slab_address(ym)]) * 0.5 * inv,
            (sheet_vx[slab_address(zp)] - sheet_vx[slab_address(zm)]) * 0.5 * inv,
        );
        let dvy = vec3<f32>(
            (sheet_vy[slab_address(xp)] - sheet_vy[slab_address(xm)]) * 0.5 * inv,
            (sheet_vy[slab_address(yp)] - sheet_vy[slab_address(ym)]) * 0.5 * inv,
            (sheet_vy[slab_address(zp)] - sheet_vy[slab_address(zm)]) * 0.5 * inv,
        );
        let dvz = vec3<f32>(
            (sheet_vz[slab_address(xp)] - sheet_vz[slab_address(xm)]) * 0.5 * inv,
            (sheet_vz[slab_address(yp)] - sheet_vz[slab_address(ym)]) * 0.5 * inv,
            (sheet_vz[slab_address(zp)] - sheet_vz[slab_address(zm)]) * 0.5 * inv,
        );
        let shear = abs(dvx.y + dvy.x) + abs(dvx.z + dvz.x)
            + abs(dvy.z + dvz.y) + abs(dvx.x) + abs(dvy.y) + abs(dvz.z);
        let xb = (heat - sheet_centre) / sheet_width;
        let band = exp(-xb * xb);
        var dx = 0.0;
        var dz = 0.0;
        if (curl_strength > 0.0) {
            let swirl = curl_strength * band * u.dt * 0.35;
            dx = clamp(-gt.z * swirl, -0.25, 0.25);
            dz = clamp(gt.x * swirl, -0.25, 0.25);
        }
        if (tear > 0.0) {
            let excess = max(shear - tear, 0.0);
            let sat = select(0.0, excess / (tear + excess), excess > 0.0);
            if (sat > 0.0) {
                let sx = dvx.y + dvy.x;
                let sz = dvx.z + dvz.x;
                let sn = sqrt(sx * sx + sz * sz);
                if (sn > 1.0e-6) {
                    let push = min(tear * sat * band * u.dt * 0.5, 0.25);
                    dx = dx + (sz / sn) * push;
                    dz = dz - (sx / sn) * push;
                }
            }
        }
        let lateral = select(0.25, 0.35, tear > 0.0);
        velocity.x = clamp(velocity.x + clamp(dx, -lateral, lateral), -30.0, 30.0);
        velocity.z = clamp(velocity.z + clamp(dz, -lateral, lateral), -30.0, 30.0);
    }
    let damping = clamp(1.0 - u.velocity_damping * u.dt, 0.0, 1.0);
    velocity = clamp_velocity_edges(gid, velocity * damping);
    vx[a] = velocity.x;
    vy[a] = velocity.y;
    vz[a] = velocity.z;
}

@compute @workgroup_size(8, 8, 2)
fn gradient_scalars(@builtin(global_invocation_id) gid: vec3<u32>) {
    gradient_scalars_impl(gid);
}

// The three in-place scalar passes, in the order the step runs them: the top
// plane loses the smoke that leaves, the fuel burns and cools the flow, then
// the cooling and damping settle it. Every cell reads and writes only itself,
// so one dispatch does all three and the result is the same.
@compute @workgroup_size(8, 8, 2)
fn scalars_step(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = slab_address(gid.x + u.nx * (gid.y + u.ny * gid.z));
    // Outflow: the top plane keeps less of what it holds as the flow leaves.
    if (gid.y + 1u == u.ny) {
        let out = clamp(vy[i] * u.k, 0.0, 1.0);
        if (out > 0.0) {
            let keep = 1.0 - out;
            rho[i] = rho[i] * keep;
            temp[i] = temp[i] * keep;
            fuel[i] = fuel[i] * keep;
        }
    }
    // Combustion: the fuel above the ignition point burns into heat and smoke.
    let burn = min(3.0 * u.dt, 1.0);
    if (fuel[i] > 0.0 && temp[i] >= u.ignition) {
        let front = burn_rate(temp[i]);
        let burned = min(fuel[i] * burn * front, fuel[i]);
        fuel[i] = fuel[i] - burned;
        temp[i] = temp[i] + burned * 4.0;
        rho[i] = rho[i] + burned * 0.5;
    }
    // Relax: cooling, density dissipation and velocity damping.
    let cooling = clamp(1.0 - u.cooling * u.dt, 0.0, 1.0);
    let dissipation = clamp(1.0 - u.density_dissipation * u.dt, 0.0, 1.0);
    let damping = clamp(1.0 - u.velocity_damping * u.dt, 0.0, 1.0);
    if (cooling < 1.0) {
        temp[i] = u.ambient + (temp[i] - u.ambient) * cooling;
    }
    if (dissipation < 1.0) {
        rho[i] = rho[i] * dissipation;
    }
    if (damping < 1.0) {
        vx[i] = vx[i] * damping;
        vy[i] = vy[i] * damping;
        vz[i] = vz[i] * damping;
    }
}

@compute @workgroup_size(8, 8, 2)
fn sanitize(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = slab_address(gid.x + u.nx * (gid.y + u.ny * gid.z));
    if (!is_finite_value(rho[i])) {
        rho[i] = 0.0;
    }
    if (!is_finite_value(temp[i])) {
        temp[i] = 0.0;
    }
    if (!is_finite_value(vx[i])) {
        vx[i] = 0.0;
    }
    if (!is_finite_value(vy[i])) {
        vy[i] = 0.0;
    }
    if (!is_finite_value(vz[i])) {
        vz[i] = 0.0;
    }
    if (!is_finite_value(fuel[i])) {
        fuel[i] = 0.0;
    }
}
