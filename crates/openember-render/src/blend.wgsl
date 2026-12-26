// A blend of two volumes, cell by cell, over density, temperature and age.
//
// Each cell of the first volume is blended with the same cell of the second
// one. The mode and the factor come from the Blend node; the size guards the
// edge of the grid.

struct Params {
    // 0 mix, 1 add, 2 max, 3 multiply
    mode: u32,
    factor: f32,
    // channel switches: smoke, temperature, age
    smoke: u32,
    temperature: u32,
    age: u32,
    unused_a: u32,
    unused_b: u32,
    unused_c: u32,
    // cells along x, y and z, then unused
    size: vec4<u32>,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var a_density: texture_3d<f32>;
@group(0) @binding(2) var a_temperature: texture_3d<f32>;
@group(0) @binding(3) var a_age: texture_3d<f32>;
@group(0) @binding(4) var b_density: texture_3d<f32>;
@group(0) @binding(5) var b_temperature: texture_3d<f32>;
@group(0) @binding(6) var b_age: texture_3d<f32>;
@group(0) @binding(7) var out_density: texture_storage_3d<r32float, write>;
@group(0) @binding(8) var out_temperature: texture_storage_3d<r32float, write>;
@group(0) @binding(9) var out_age: texture_storage_3d<r32float, write>;

// The blend of one cell. Add holds density and temperature at one; the age is
// held at a wide bound so a long plume keeps its age.
fn blended(a: f32, b: f32, bound: f32) -> f32 {
    let f = clamp(params.factor, 0.0, 1.0);
    if (params.mode == 1u) {
        return min(a + b * f, bound);
    }
    if (params.mode == 2u) {
        return a + (max(a, b) - a) * f;
    }
    if (params.mode == 3u) {
        return a + (a * b - a) * f;
    }
    return a + (b - a) * f;
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= params.size.x || id.y >= params.size.y || id.z >= params.size.z) {
        return;
    }
    let cell = vec3<i32>(id);
    let a_d = textureLoad(a_density, cell, 0).r;
    let b_d = textureLoad(b_density, cell, 0).r;
    let a_t = textureLoad(a_temperature, cell, 0).r;
    let b_t = textureLoad(b_temperature, cell, 0).r;
    let a_a = textureLoad(a_age, cell, 0).r;
    let b_a = textureLoad(b_age, cell, 0).r;
    textureStore(out_density, cell, vec4<f32>(select(a_d, blended(a_d, b_d, 1.0), params.smoke != 0u), 0.0, 0.0, 0.0));
    textureStore(out_temperature, cell, vec4<f32>(select(a_t, blended(a_t, b_t, 1.0), params.temperature != 0u), 0.0, 0.0, 0.0));
    textureStore(out_age, cell, vec4<f32>(select(a_a, blended(a_a, b_a, 120.0), params.age != 0u), 0.0, 0.0, 0.0));
}
