//! One box of source cells, held at the source values.
//!
//! Density, temperature and velocity are each pulled towards the target by the
//! per-cell weight, so a steady emitter holds its gas instead of piling it up.
//! The source buffer holds six values per cell, row-major from the low corner
//! of the box: density, temperature, velocity x, y, z and weight.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
    min: vec4<u32>,
    size: vec4<u32>,
    slab_start: u32,
    slab_depth: u32,
    pad0: u32,
    pad1: u32,
};

/// Values per cell in the source buffer.
const STRIDE: u32 = 6u;

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(17) var<storage, read_write> fuel: array<f32>;
@group(1) @binding(36) var<storage, read> source: array<f32>;


/// Where a global cell sits in the bound slab, or in the two-cell halo at a
/// seam. A slab depth of zero means the whole grid is bound.
fn cell_address(global: u32) -> u32 {
    let plane = u.nx * u.ny;
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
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

@compute @workgroup_size(8, 8, 2)
fn inject_fields(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.size.x || gid.y >= u.size.y || gid.z >= u.size.z) {
        return;
    }
    let cell = u.min.xyz + gid;
    let i = cell.x + u.nx * (cell.y + u.ny * cell.z);
    let s = (gid.x + u.size.x * (gid.y + u.size.y * gid.z)) * STRIDE;

    let w = clamp(source[s + 5u], 0.0, 1.0);
    let density_target = source[s];
    rho[cell_address(i)] = mix(rho[cell_address(i)], density_target, w);
    // The source's fuel sets its density target; keep the live fuel field in
    // step so fuel is advected and can be read back or exported as a grid.
    fuel[cell_address(i)] = mix(fuel[cell_address(i)], density_target, w);
    temp[cell_address(i)] = mix(temp[cell_address(i)], source[s + 1u], w);
    vx[cell_address(i)] = mix(vx[cell_address(i)], source[s + 2u], w);
    vy[cell_address(i)] = mix(vy[cell_address(i)], source[s + 3u], w);
    vz[cell_address(i)] = mix(vz[cell_address(i)], source[s + 4u], w);
}
