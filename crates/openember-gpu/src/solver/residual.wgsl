// Largest pressure residual of one Jacobi sweep, reduced on the device.
//
// The equation and boundaries match `smooth_all` in multigrid.wgsl and
// `residual_max` in openember-core/src/cpu/pressure.rs: clamped x and z
// neighbours, a clamped bottom and zero pressure above the open top. The
// maximum is stored as the bit pattern of the absolute f32 in an atomic u32,
// because positive float bit patterns order the same way as the values.

struct Grid {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
    slab_start: u32,
    slab_depth: u32,
    pad2: u32,
    relax: f32,
};

@group(0) @binding(0) var<uniform> u: Grid;

@group(1) @binding(0) var<storage, read> pressure: array<f32>;
@group(1) @binding(1) var<storage, read> rhs: array<f32>;
@group(1) @binding(2) var<storage, read_write> residual_max: array<atomic<u32>>;

fn slab_address(grid: vec3<u32>, slab_start: u32, slab_depth: u32, global: u32) -> u32 {
    if (slab_start == 0u && slab_depth == grid.z) {
        return global;
    }
    let plane = grid.x * grid.y;
    let depth = select(grid.z, slab_depth, slab_depth > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= slab_start && z < slab_start + depth) {
        return (z - slab_start) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < slab_start) {
        return body + (slab_start - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - slab_start - depth) * plane + in_plane;
}

fn in_slab(z: u32) -> bool {
    if (u.slab_start == 0u && u.slab_depth == u.nz) {
        return true;
    }
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    return z >= u.slab_start && z < u.slab_start + depth;
}

@compute @workgroup_size(8, 8, 2)
fn pressure_residual(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let dims = vec3<u32>(u.nx, u.ny, u.nz);
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    var yp = 0.0;
    if (gid.y + 1u < u.ny) {
        yp = pressure[slab_address(dims, u.slab_start, u.slab_depth, i + u.nx)];
    }
    let sum = pressure[slab_address(dims, u.slab_start, u.slab_depth, xm)]
        + pressure[slab_address(dims, u.slab_start, u.slab_depth, xp)]
        + pressure[slab_address(dims, u.slab_start, u.slab_depth, ym)]
        + yp
        + pressure[slab_address(dims, u.slab_start, u.slab_depth, zm)]
        + pressure[slab_address(dims, u.slab_start, u.slab_depth, zp)];
    let p = pressure[slab_address(dims, u.slab_start, u.slab_depth, i)];
    let r = -(rhs[slab_address(dims, u.slab_start, u.slab_depth, i)] + (6.0 * p - sum));
    if (r == r && abs(r) < 3.402823e38) {
        atomicMax(&residual_max[0], bitcast<u32>(abs(r)));
    } else {
        // Infinity or NaN: no finite tolerance can stop this sweep.
        atomicMax(&residual_max[0], 0x7F800000u);
    }
}
