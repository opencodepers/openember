// Recursive multigrid building blocks. Group 0 carries this level's grid and
// the next coarser grid; group 1 carries the pressure, right-hand side and
// destination buffers. Every level uses the same three bindings.

struct Grid {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
    // The level's slab: where it starts and how many planes it holds. A level
    // that fits in one buffer keeps 0 and the whole height, which is identity.
    slab_start: u32,
    slab_depth: u32,
    pad2: u32,
    // Relaxation per sweep, as bits: one is the plain sweep.
    relax: f32,
};

@group(0) @binding(0) var<uniform> u: Grid;
@group(0) @binding(1) var<uniform> coarse: Grid;

@group(1) @binding(0) var<storage, read> a: array<f32>;
@group(1) @binding(1) var<storage, read> b: array<f32>;
@group(1) @binding(2) var<storage, read_write> c: array<f32>;

// Maps a cell of a grid to its address in the bound slab, or to its halo plane
// at a seam. Mirrors `slab_address` in `passes.wgsl`.
fn slab_address(grid: vec3<u32>, slab_start: u32, slab_depth: u32, global: u32) -> u32 {
    // A level held in one buffer maps a cell to its own flat index.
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

// The fine level of the pair: the grid this pass reads and writes.
fn level_address(global: u32) -> u32 {
    return slab_address(vec3<u32>(u.nx, u.ny, u.nz), u.slab_start, u.slab_depth, global);
}

// The coarse level of the pair, which the restriction writes and the
// prolongation reads. It has slabs of its own, so its cells map through its own
// bounds and not through the fine ones.
fn coarse_address(global: u32) -> u32 {
    return slab_address(
        vec3<u32>(coarse.nx, coarse.ny, coarse.nz),
        coarse.slab_start,
        coarse.slab_depth,
        global,
    );
}

// The coarse planes that belong to the fine slab this dispatch was handed.
// Coarse plane c holds fine planes 2c and 2c+1, so it belongs to the slab that
// holds its first fine plane. A restriction may only write these planes, so a
// coarse slab that holds a whole level is not written once for every fine slab.
fn coarse_range() -> vec2<u32> {
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    return vec2<u32>((u.slab_start + 1u) / 2u, (u.slab_start + depth + 1u) / 2u);
}

// True when a coarse plane belongs to the coarse slab this dispatch was handed.
fn in_coarse_slab(z: u32) -> bool {
    if (coarse.slab_start == 0u && coarse.slab_depth == coarse.nz) {
        return true;
    }
    let depth = select(coarse.nz, coarse.slab_depth, coarse.slab_depth > 0u);
    return z >= coarse.slab_start && z < coarse.slab_start + depth;
}

fn finite(value: f32) -> bool {
    return value == value && abs(value) < 3.402823e38;
}

// True when a plane belongs to the slab this dispatch was handed. A level in
// one slab covers every plane, so the test is always true for it.
fn in_slab(z: u32) -> bool {
    if (u.slab_start == 0u && u.slab_depth == u.nz) {
        return true;
    }
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    return z >= u.slab_start && z < u.slab_start + depth;
}

fn smooth_all(gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    // A level held in one buffer has no halo planes, so every neighbor is a
    // plain flat address; skip the slab mapping on all seven reads.
    let single = u.slab_start == 0u && u.slab_depth == u.nz;
    if (single) {
        var yp = 0.0;
        if (gid.y + 1u < u.ny) {
            yp = a[i + u.nx];
        }
        let sum = a[xm] + a[xp] + a[ym] + yp + a[zm] + a[zp];
        var value = (sum - b[i]) / 6.0;
        if (u.relax < 1.0) {
            let old = a[i];
            value = old + u.relax * (value - old);
        }
        c[i] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
        return;
    }
    var yp = 0.0;
    if (gid.y + 1u < u.ny) {
        yp = a[level_address(i + u.nx)];
    }
    let sum = a[level_address(xm)] + a[level_address(xp)] + a[level_address(ym)] + yp
        + a[level_address(zm)] + a[level_address(zp)];
    var value = (sum - b[level_address(i)]) / 6.0;
    if (u.relax < 1.0) {
        let old = a[level_address(i)];
        value = old + u.relax * (value - old);
    }
    c[level_address(i)] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
}

@compute @workgroup_size(8, 8, 2)
fn jacobi_smooth(@builtin(global_invocation_id) gid: vec3<u32>) {
    smooth_all(gid);
}

fn smooth_color(color: u32, gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let start = (color ^ ((gid.y + gid.z) & 1u)) & 1u;
    if (gid.x & 1u) != start {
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
        yp = a[level_address(i + u.nx)];
    }
    let sum = a[level_address(xm)] + a[level_address(xp)] + a[level_address(ym)] + yp
        + a[level_address(zm)] + a[level_address(zp)];
    var value = (sum - b[level_address(i)]) / 6.0;
    if (u.relax < 1.0) {
        let old = a[level_address(i)];
        value = old + u.relax * (value - old);
    }
    c[level_address(i)] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
}

@compute @workgroup_size(8, 8, 2)
fn smooth_red(@builtin(global_invocation_id) gid: vec3<u32>) {
    smooth_color(0u, gid);
}

@compute @workgroup_size(8, 8, 2)
fn smooth_black(@builtin(global_invocation_id) gid: vec3<u32>) {
    smooth_color(1u, gid);
}

@compute @workgroup_size(8, 8, 2)
fn restrict_residual(@builtin(global_invocation_id) gid: vec3<u32>) {
    let range = coarse_range();
    if (gid.x >= coarse.nx || gid.y >= coarse.ny || gid.z >= coarse.nz
        || gid.z < range.x || gid.z >= range.y || !in_coarse_slab(gid.z)) {
        return;
    }
    // Per-axis restriction factor (fine cell / coarse cell)^2. Standard 2:1
    // levels get 4 on every axis; a one-cell axis keeps factor 1 and uneven
    // axes keep their own factor (v0.64.0 item 4).
    let wx = (f32(u.nx) / f32(coarse.nx)) * (f32(u.nx) / f32(coarse.nx));
    let wy = (f32(u.ny) / f32(coarse.ny)) * (f32(u.ny) / f32(coarse.ny));
    let wz = (f32(u.nz) / f32(coarse.nz)) * (f32(u.nz) / f32(coarse.nz));
    let cubic = abs(wx - 4.0) < 1.0e-6 && abs(wy - 4.0) < 1.0e-6 && abs(wz - 4.0) < 1.0e-6;
    let ci = gid.x + coarse.nx * (gid.y + coarse.ny * gid.z);
    var sum = 0.0;
    var count = 0.0;
    for (var dz = 0u; dz < 2u; dz += 1u) {
        let z = gid.z * 2u + dz;
        if (z >= u.nz) { continue; }
        for (var dy = 0u; dy < 2u; dy += 1u) {
            let y = gid.y * 2u + dy;
            if (y >= u.ny) { continue; }
            for (var dx = 0u; dx < 2u; dx += 1u) {
                let x = gid.x * 2u + dx;
                if (x >= u.nx) { continue; }
                let i = x + u.nx * (y + u.ny * z);
                let xm = select(i, i - 1u, x > 0u);
                let xp = select(i, i + 1u, x + 1u < u.nx);
                let ym = select(i, i - u.nx, y > 0u);
                var yp = 0.0;
                if (y + 1u < u.ny) {
                    yp = a[level_address(i + u.nx)];
                }
                let zm = select(i, i - u.nx * u.ny, z > 0u);
                let zp = select(i, i + u.nx * u.ny, z + 1u < u.nz);
                let p = a[level_address(i)];
                let applied = 6.0 * p
                    - (a[level_address(xm)] + a[level_address(xp)] + a[level_address(ym)] + yp
                        + a[level_address(zm)] + a[level_address(zp)]);
                // Issue #61: smoother equation is 6p - sum = -rhs, so the
                // residual is rhs + applied; the coarse cell is twice as wide
                // on a standard level, so the averaged residual is scaled by
                // h^2 = 4. Thin levels weight each axis separately.
                if (cubic) {
                    sum += (b[level_address(i)] + applied) * 4.0;
                } else {
                    let residual = wx * (2.0 * p - a[level_address(xm)] - a[level_address(xp)])
                        + wy * (2.0 * p - a[level_address(ym)] - yp)
                        + wz * (2.0 * p - a[level_address(zm)] - a[level_address(zp)])
                        + b[level_address(i)];
                    sum += residual;
                }
                count += 1.0;
            }
        }
    }
    let value = sum / count;
    c[coarse_address(ci)] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
}

fn axis(position: u32, size: u32) -> vec3<f32> {
    let g = f32(position) * 0.5 - 0.25;
    let low = floor(g);
    let high = low + 1.0;
    let t = clamp(g - low, 0.0, 1.0);
    let last = f32(size - 1u);
    return vec3<f32>(clamp(low, 0.0, last), clamp(high, 0.0, last), t);
}

fn sample(x: u32, y: u32, z: u32) -> f32 {
    return a[coarse_address(coarse.nx * (y + coarse.ny * z) + x)];
}

@compute @workgroup_size(8, 8, 2)
fn prolong_add(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let wx = axis(gid.x, coarse.nx);
    let wy = axis(gid.y, coarse.ny);
    let wz = axis(gid.z, coarse.nz);
    let x0 = u32(wx.x);
    let x1 = u32(wx.y);
    let y0 = u32(wy.x);
    let y1 = u32(wy.y);
    let z0 = u32(wz.x);
    let z1 = u32(wz.y);
    let c00 = sample(x0, y0, z0) * (1.0 - wx.z) + sample(x1, y0, z0) * wx.z;
    let c10 = sample(x0, y1, z0) * (1.0 - wx.z) + sample(x1, y1, z0) * wx.z;
    let c01 = sample(x0, y0, z1) * (1.0 - wx.z) + sample(x1, y0, z1) * wx.z;
    let c11 = sample(x0, y1, z1) * (1.0 - wx.z) + sample(x1, y1, z1) * wx.z;
    let c0 = c00 * (1.0 - wy.z) + c10 * wy.z;
    let c1 = c01 * (1.0 - wy.z) + c11 * wy.z;
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    // Issue #61: pressure is zero above the open top. The top fine row is
    // blended toward zero: weight 0.75 when the fine height is even.
    let top = (u.ny % 2u == 0u) && (gid.y + 1u == u.ny);
    let weight = select(1.0, 0.75, top);
    c[level_address(i)] = c[level_address(i)] + (c0 * (1.0 - wz.z) + c1 * wz.z) * weight;
}
