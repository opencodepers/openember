//! Full-screen volume raymarch with single scattering and blackbody emission.

struct Camera {
    inverse_view_projection: mat4x4<f32>,
    camera_position: vec4<f32>,
    grid_size: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
    light_direction: vec4<f32>,
    // exposure, smoke sigma, emission multiplier, fire threshold
    settings: vec4<f32>,
    // frame, ambient, key, unused
    misc: vec4<f32>,
    // primary steps, short shadow steps, ground steps, long shadow steps
    quality: vec4<f32>,
    // white point, bloom strength, bloom threshold, unused
    look: vec4<f32>,
    // horizon row (0 top, 1 bottom), frame height in pixels, unused, unused
    sky: vec4<f32>,
    // sample seed, frame width, frame height, animation time in seconds
    jitter: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var density_volume: texture_3d<f32>;
@group(0) @binding(2) var temperature_volume: texture_3d<f32>;
@group(0) @binding(3) var volume_sampler: sampler;
@group(0) @binding(4) var blue_noise: texture_2d<f32>;
@group(0) @binding(5) var shadow_map: texture_2d<f32>;
@group(0) @binding(6) var<uniform> look: Look;
@group(0) @binding(7) var velocity_volume: texture_3d<f32>;
@group(0) @binding(8) var pressure_volume: texture_3d<f32>;
@group(0) @binding(9) var age_volume: texture_3d<f32>;
@group(0) @binding(10) var fuel_volume: texture_3d<f32>;
@group(0) @binding(11) var particle_depth: texture_2d<f32>;

const NEAR_PLANE: f32 = 0.02;
const FIRE_GAIN: f32 = 6.0;
// LOOK SPEC emission gain for blackbody: 8 to 30 after the preset emission.
const BLACKBODY_GAIN: f32 = 12.0;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let corner = corners[index];
    var output: VertexOutput;
    output.position = vec4<f32>(corner, 0.0, 1.0);
    output.uv = vec2<f32>(corner.x * 0.5 + 0.5, 0.5 - corner.y * 0.5);
    return output;
}

fn intersect_aabb(
    origin: vec3<f32>,
    direction: vec3<f32>,
    bounds_min: vec3<f32>,
    bounds_max: vec3<f32>,
) -> vec2<f32> {
    let inverse = 1.0 / direction;
    let first = (bounds_min - origin) * inverse;
    let second = (bounds_max - origin) * inverse;
    let small = min(first, second);
    let large = max(first, second);
    return vec2<f32>(
        max(max(small.x, small.y), small.z),
        min(min(large.x, large.y), large.z),
    );
}

fn volume_uvw(position: vec3<f32>) -> vec3<f32> {
    return (position - camera.bounds_min.xyz)
        / (camera.bounds_max.xyz - camera.bounds_min.xyz);
}

// The raw density at a point in the volume's own space.
fn read_density(point: vec3<f32>) -> f32 {
    return textureSampleLevel(density_volume, volume_sampler, volume_uvw(point), 0.0).r;
}

// The raw temperature at a point in the volume's own space.
fn read_temperature(point: vec3<f32>) -> f32 {
    return textureSampleLevel(temperature_volume, volume_sampler, volume_uvw(point), 0.0).r;
}

// The density after the processing nodes: the transform moves the sample, the
// blur spreads it over a few cells, and the remap cuts the thin end away.
fn sample_density(position: vec3<f32>) -> f32 {
    let point = look_volume_point(position);
    var value = look_remap(density_at(point));
    value = vp_post_density(point, value);
    value = vp_modulate(point, 1.0, value);
    value = value * vp_slice(position);
    // The Scene view's Simulation switch scales the whole field, so zero hides
    // it from every pass at once.
    return value * camera.sky.z;
}

// A cheap 4D detail noise built from two scrolling 2D value slices. The
// height term mixes the slices so the wisps stay coherent in 3D while the
// time shift makes them move and tear at 2 to 4 times the base frequency.
fn detail_hash(p: vec2<i32>) -> f32 {
    var h = u32(p.x) * 374761393u ^ u32(p.y) * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 16777215u) / 16777215.0;
}

fn detail_value(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = detail_hash(i);
    let b = detail_hash(i + vec2<i32>(1, 0));
    let c = detail_hash(i + vec2<i32>(0, 1));
    let d = detail_hash(i + vec2<i32>(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn detail_erosion(point: vec3<f32>, time: f32) -> f32 {
    let cell = max(camera.grid_size.w, 1.0e-4);
    let scale = clamp(look.detail.y, 2.0, 4.0);
    let q = point / (cell * 4.5) * scale;
    let shift = time * look.detail.z;
    let a = detail_value(vec2<f32>(
        q.x + q.y * 0.63 + shift * 0.37,
        q.z + q.y * 0.31 + shift * 0.19,
    ));
    let b = detail_value(vec2<f32>(
        q.x - q.y * 0.41 - shift * 0.23 + 19.1,
        q.z + q.y * 0.57 + shift * 0.29 + 7.7,
    ));
    return 0.5 * (a + b);
}

fn sample_temperature(position: vec3<f32>) -> f32 {
    let point = look_volume_point(position);
    var value = blurred_temperature(point);
    value = vp_post_temperature(point, value);
    value = vp_modulate(point, 2.0, value);
    return value * vp_slice(position);
}

// 0.52.0 render-time detail: the curl of a rotating sine vector potential.
// Two octaves add fine tendrils above the grid resolution; the flow moves the
// phase so the wisps follow the velocity field.
fn curl_triad(p: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        cos(p.z) - cos(p.y),
        cos(p.x) - cos(p.z),
        cos(p.y) - cos(p.x),
    );
}

fn curl_warp(position: vec3<f32>, flow: vec3<f32>, time: f32, extent: f32) -> vec3<f32> {
    let frequency = 6.2831853 / max(extent * 0.11, 1.0e-4);
    let p = position + flow * (time * 0.08);
    let a = curl_triad(p * frequency + vec3<f32>(0.0, 0.0, time * 0.9));
    let b = curl_triad(p.yzx * (frequency * 2.3) + vec3<f32>(time * 1.3, 0.0, 0.0));
    return (a * 0.65 + b * 0.35) * extent * 0.045;
}

// The raw solver fuel at a point, before the Fuel tab rows.
fn sample_fuel_raw(position: vec3<f32>) -> f32 {
    let point = look_volume_point(position);
    let cell = aux_cell(point, textureDimensions(fuel_volume));
    return max(textureLoad(fuel_volume, cell, 0).r, 0.0);
}

// One pass of a star blur over six neighbours, widened by each pass.
fn density_at(point: vec3<f32>) -> f32 {
    if (!look_blur_on()) {
        return read_density(point);
    }
    let reach = look.blur.x * camera.grid_size.w;
    let passes = clamp(look.blur.y, 1.0, 3.0);
    var total = read_density(point);
    var weight = 1.0;
    for (var ring = 1; ring <= 3; ring = ring + 1) {
        if (f32(ring) > passes) {
            break;
        }
        let step = reach * f32(ring);
        let share = 0.5 / f32(ring);
        weight = weight + share * 6.0;
        total = total + share * (
            read_density(point + vec3<f32>(step, 0.0, 0.0))
            + read_density(point - vec3<f32>(step, 0.0, 0.0))
            + read_density(point + vec3<f32>(0.0, step, 0.0))
            + read_density(point - vec3<f32>(0.0, step, 0.0))
            + read_density(point + vec3<f32>(0.0, 0.0, step))
            + read_density(point - vec3<f32>(0.0, 0.0, step))
        );
    }
    return total / weight;
}

fn blurred_temperature(point: vec3<f32>) -> f32 {
    if (!look_blur_on()) {
        return read_temperature(point);
    }
    let reach = look.blur.x * camera.grid_size.w;
    let passes = clamp(look.blur.y, 1.0, 3.0);
    var total = read_temperature(point);
    var weight = 1.0;
    for (var ring = 1; ring <= 3; ring = ring + 1) {
        if (f32(ring) > passes) {
            break;
        }
        let step = reach * f32(ring);
        let share = 0.5 / f32(ring);
        weight = weight + share * 6.0;
        total = total + share * (
            read_temperature(point + vec3<f32>(step, 0.0, 0.0))
            + read_temperature(point - vec3<f32>(step, 0.0, 0.0))
            + read_temperature(point + vec3<f32>(0.0, step, 0.0))
            + read_temperature(point - vec3<f32>(0.0, step, 0.0))
            + read_temperature(point + vec3<f32>(0.0, 0.0, step))
            + read_temperature(point - vec3<f32>(0.0, 0.0, step))
        );
    }
    return total / weight;
}

// ---- 0.32.0: EmberGen-style split Volume Processing ----
// The block is neutral when the new nodes are absent, so the golden look and
// every older scene take the exact old path.

fn vp_hash(p: vec3<f32>, seed: u32) -> f32 {
    let i = vec3<i32>(floor(p));
    var h = u32(i.x) * 374761393u ^ u32(i.y) * 668265263u ^ u32(i.z) * 1274126177u;
    h = h ^ (seed * 2246822519u);
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 16777215u) / 16777215.0;
}

fn vp_value_noise(p: vec3<f32>, seed: u32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = vp_hash(vec3<f32>(i.x, i.y, i.z), seed);
    let b = vp_hash(vec3<f32>(i.x + 1.0, i.y, i.z + 1.0), seed);
    let c = vp_hash(vec3<f32>(i.x, i.y + 1.0, i.z), seed);
    let d = vp_hash(vec3<f32>(i.x + 1.0, i.y + 1.0, i.z + 1.0), seed);
    return mix(mix(a, b, u.x), mix(c, d, u.y), u.z);
}

fn vp_noise(point: vec3<f32>) -> f32 {
    let offset = vec3<f32>(look.vp_mod_curve_b.w, look.vp_noise_a.x, look.vp_noise_a.y);
    let seed = u32(max(look.vp_noise_b.y, 0.0));
    let octaves = i32(clamp(look.vp_noise_b.z, 1.0, 8.0));
    let lacunarity = max(look.vp_noise_a.z, 1.0e-4);
    let gain = max(look.vp_noise_a.w, 0.0);
    var q = (point - offset) / max(look.vp_mod_curve_b.y, 1.0e-4);
    q.z = q.z + camera.jitter.w * look.vp_mod_curve_b.z;
    var amplitude = 1.0;
    var frequency = 1.0;
    var sum = 0.0;
    var norm = 0.0;
    for (var i = 0; i < octaves; i = i + 1) {
        sum = sum + amplitude * vp_value_noise(q * frequency + vec3<f32>(f32(i) * 13.1), seed + u32(i));
        norm = norm + amplitude;
        amplitude = amplitude * gain;
        frequency = frequency * lacunarity;
    }
    return sum / max(norm, 1.0e-4);
}

fn vp_source(point: vec3<f32>, code: i32, own: f32) -> f32 {
    var value = own;
    if (code == 1 || code == 8 || code == 9) {
        value = read_density(point);
    } else if (code == 2 || code == 4) {
        value = read_temperature(point);
    } else if (code == 3) {
        value = textureLoad(fuel_volume, aux_cell(point, textureDimensions(fuel_volume)), 0).r;
    } else if (code == 5) {
        value = length(textureLoad(velocity_volume, aux_cell(point, textureDimensions(velocity_volume)), 0).rgb);
    } else if (code == 6) {
        value = abs(textureLoad(pressure_volume, aux_cell(point, textureDimensions(pressure_volume)), 0).r);
    } else if (code == 7) {
        let span = max(camera.bounds_max.y - camera.bounds_min.y, 1.0e-4);
        value = clamp((point.y - camera.bounds_min.y) / span, 0.0, 1.0);
    } else if (code == 10) {
        let uvw = clamp(volume_uvw(point), vec3<f32>(0.0), vec3<f32>(1.0));
        value = clamp(1.0 - length(uvw * 2.0 - vec3<f32>(1.0)), 0.0, 1.0);
    } else if (code == 11) {
        value = vp_noise(point);
    } else if (code == 12) {
        value = look.vp_noise_b.x;
    }
    return value;
}

fn vp_curve(t: f32) -> f32 {
    let c0 = look.vp_mod_b.w;
    let c1 = look.vp_mod_curve.x;
    let c2 = look.vp_mod_curve.y;
    let c3 = look.vp_mod_curve.z;
    let scale = clamp(t, 0.0, 1.0) * 3.0;
    let index = i32(floor(scale));
    let f = scale - f32(index);
    var a = c0;
    var b = c1;
    if (index == 1) {
        a = c1;
        b = c2;
    } else if (index >= 2) {
        a = c2;
        b = c3;
    }
    let mode = i32(look.vp_mod_a.y + 0.5);
    if (mode == 2) {
        return a;
    }
    var s = f;
    if (mode == 1) {
        s = f * f * (3.0 - 2.0 * f);
    }
    return a + (b - a) * s;
}

fn vp_remap_range(value: f32, low: f32, high: f32) -> f32 {
    return clamp((value - low) / max(high - low, 1.0e-4), 0.0, 1.0);
}

fn vp_modulate(point: vec3<f32>, channel: f32, value: f32) -> f32 {
    if (look.vp_dilate_b.y < 0.5) {
        return value;
    }
    let target_channel = look.vp_dilate_b.w;
    if (target_channel < 4.5 && abs(target_channel - channel) > 0.5) {
        if (!(target_channel == 4.0 && channel == 2.0)) {
            return value;
        }
    }
    let src_value = vp_source(point, i32(look.vp_dilate_b.z + 0.5), value);
    let curved = vp_curve(vp_remap_range(src_value, look.vp_mod_a.w, look.vp_mod_b.x));
    let mapped = look.vp_mod_b.y + (look.vp_mod_b.z - look.vp_mod_b.y) * curved;
    let op_code = i32(look.vp_mod_a.x + 0.5);
    var changed = value * mapped;
    if (op_code == 0) {
        changed = mapped;
    } else if (op_code == 1) {
        changed = value + mapped;
    } else if (op_code == 2) {
        changed = min(value, mapped);
    } else if (op_code == 3) {
        changed = max(value, mapped);
    }
    let masking = i32(look.vp_mod_a.z + 0.5);
    if (masking > 0) {
        let mask_source = vp_source(point, masking, value);
        let mask = vp_remap_range(mask_source, look.vp_mod_curve.w, look.vp_mod_curve_b.x);
        changed = mix(value, changed, mask);
    }
    return max(changed, 0.0);
}

fn vp_ring_density(point: vec3<f32>, reach: f32) -> f32 {
    return 0.5 * (read_density(point + vec3<f32>(reach, 0.0, 0.0)) + read_density(point - vec3<f32>(reach, 0.0, 0.0)));
}

fn vp_ring_temperature(point: vec3<f32>, reach: f32) -> f32 {
    return 0.5 * (read_temperature(point + vec3<f32>(reach, 0.0, 0.0)) + read_temperature(point - vec3<f32>(reach, 0.0, 0.0)));
}

fn vp_motion_density(point: vec3<f32>, style: i32) -> f32 {
    if (style <= 0) {
        return read_density(point);
    }
    let reach = look.vp_blur_a.y * max(camera.grid_size.w, 1.0e-4);
    let flow = textureLoad(velocity_volume, aux_cell(point, textureDimensions(velocity_volume)), 0).rgb;
    let back = read_density(point - flow * reach);
    let ahead = read_density(point + flow * reach);
    var value = 0.25 * back + 0.5 * read_density(point) + 0.25 * ahead;
    if (style == 1) {
        value = 0.5 * (back + ahead);
    }
    return value;
}

fn vp_motion_temperature(point: vec3<f32>, style: i32) -> f32 {
    if (style <= 0) {
        return read_temperature(point);
    }
    let reach = look.vp_blur_a.y * max(camera.grid_size.w, 1.0e-4);
    let flow = textureLoad(velocity_volume, aux_cell(point, textureDimensions(velocity_volume)), 0).rgb;
    let back = read_temperature(point - flow * reach);
    let ahead = read_temperature(point + flow * reach);
    var value = 0.25 * back + 0.5 * read_temperature(point) + 0.25 * ahead;
    if (style == 1) {
        value = 0.5 * (back + ahead);
    }
    return value;
}

fn vp_post_density(point: vec3<f32>, value: f32) -> f32 {
    let mode = i32(look.vp_blur_a.x + 0.5);
    if (mode == 1) {
        return vp_motion_density(point, i32(look.vp_blur_a.z + 0.5));
    }
    if (mode == 2) {
        let reach = max(camera.grid_size.w, 1.0e-4);
        return max(value + (look.vp_blur_b.z + look.vp_sharpen.z) * (value - vp_ring_density(point, reach)), 0.0);
    }
    if (mode == 3) {
        let reach = (look.vp_sharpen.w + look.vp_dilate_a.w) * max(camera.grid_size.w, 1.0e-4);
        let grown = max(value, vp_ring_density(point, max(reach, 1.0e-5)));
        return mix(value, grown, clamp(1.0 - look.vp_dilate_b.x, 0.0, 1.0));
    }
    return value;
}

fn vp_post_temperature(point: vec3<f32>, value: f32) -> f32 {
    let mode = i32(look.vp_blur_a.x + 0.5);
    if (mode == 1) {
        return vp_motion_temperature(point, i32(look.vp_blur_a.w + 0.5));
    }
    if (mode == 2) {
        let reach = max(camera.grid_size.w, 1.0e-4);
        return max(value + (look.vp_blur_b.w + look.vp_sharpen.x) * (value - vp_ring_temperature(point, reach)), 0.0);
    }
    if (mode == 3) {
        let reach = (look.vp_dilate_a.x + look.vp_dilate_a.y) * max(camera.grid_size.w, 1.0e-4);
        let grown = max(value, vp_ring_temperature(point, max(reach, 1.0e-5)));
        return mix(value, grown, clamp(1.0 - look.vp_dilate_b.x, 0.0, 1.0));
    }
    return value;
}

fn vp_post_fuel(point: vec3<f32>, value: f32) -> f32 {
    let mode = i32(look.vp_blur_a.x + 0.5);
    if (mode <= 0) {
        return value;
    }
    let dims = textureDimensions(fuel_volume);
    let reach = max(look.vp_blur_a.y * look.vp_blur_b.x * max(camera.grid_size.w, 1.0e-4), 1.0e-5);
    let left = textureLoad(fuel_volume, aux_cell(point - vec3<f32>(reach, 0.0, 0.0), dims), 0).r;
    let right = textureLoad(fuel_volume, aux_cell(point + vec3<f32>(reach, 0.0, 0.0), dims), 0).r;
    if (mode == 1) {
        if (look.vp_blur_b.x < 0.5) {
            return value;
        }
        return 0.25 * left + 0.5 * value + 0.25 * right;
    }
    if (mode == 2) {
        return max(value + look.vp_sharpen.y * (value - 0.5 * (left + right)), 0.0);
    }
    return mix(value, max(value, max(left, right)), clamp(1.0 - look.vp_dilate_b.x, 0.0, 1.0));
}

fn vp_slice(position: vec3<f32>) -> f32 {
    if (look.vp_noise_b.w < 0.5) {
        return 1.0;
    }
    let uvw = clamp(volume_uvw(position), vec3<f32>(0.0), vec3<f32>(1.0));
    let axis = i32(look.vp_slice.w + 0.5);
    var u = uvw.x;
    if (axis == 1) {
        u = uvw.y;
    } else if (axis == 2) {
        u = uvw.z;
    }
    let t = clamp((u - look.vp_slice.x) / max(look.vp_slice.y, 1.0e-4), 0.0, 1.0);
    return pow(t, max(look.vp_slice.z, 0.05));
}

// Nearest cell of an auxiliary texture, loaded without a sampler.
fn aux_cell(position: vec3<f32>, size: vec3<u32>) -> vec3<i32> {
    let dimensions = vec3<f32>(size);
    let uvw = clamp(volume_uvw(position), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec3<i32>(clamp(uvw * dimensions, vec3<f32>(0.0), dimensions - vec3<f32>(1.0)));
}

// The colour ramp reads one channel: 0 temperature, 1 density, 2 age taken
// from the height in the box, 3 speed, 4 the smoke age field. The age field is
// in seconds, and a few seconds of travel covers the whole ramp. A temperature ramp keeps its kelvin
// control points; every other channel is a 0 to 1 value scaled to the ramp.
fn look_colour_at(temperature: f32, density: f32, point: vec3<f32>) -> vec3<f32> {
    let pass_source = u32(look.pass_extra.z + 0.5);
    let blackbody = look.look_extra.x > 0.5;
    if (pass_source == 0u) {
        // The blackbody fire stays in the golden-orange band: the hottest gas
        // tops out near 1950 K instead of climbing to blue-white, so the core
        // keeps its colour instead of clipping to white.
        let kelvin = select(
            300.0 + temperature * 620.0,
            min(300.0 + temperature * 760.0, 1950.0),
            blackbody,
        );
        return look_ramp(kelvin);
    }
    var t = density;
    if (pass_source == 2u) {
        let span = max(camera.bounds_max.y - camera.bounds_min.y, 1.0e-4);
        t = (point.y - camera.bounds_min.y) / span;
    } else if (pass_source == 3u) {
        t = length(sample_velocity(point)) * 0.25;
    } else if (pass_source == 4u) {
        t = sample_age_field(point) / 4.0;
    }
    let place = clamp(t, 0.0, 1.0);
    if (blackbody) {
        return look_ramp(700.0 + place * 4300.0);
    }
    return look_ramp(place * look.pass_extra.w);
}

fn sample_velocity(position: vec3<f32>) -> vec3<f32> {
    // The Velocity Transform moves, scales and turns the sample position like
    // density, temperature and fuel; the stored velocity components stay live.
    let point = look_volume_point(position);
    let cell = aux_cell(point, textureDimensions(velocity_volume));
    return textureLoad(velocity_volume, cell, 0).rgb;
}

// Smoke age in seconds, from the solver's age field.
fn sample_age_field(position: vec3<f32>) -> f32 {
    let cell = aux_cell(position, textureDimensions(age_volume));
    return textureLoad(age_volume, cell, 0).r;
}

fn sample_pressure(position: vec3<f32>) -> f32 {
    let cell = aux_cell(position, textureDimensions(pressure_volume));
    return textureLoad(pressure_volume, cell, 0).r;
}

// The live fuel field, in the volume's own space.
fn sample_fuel_field(position: vec3<f32>) -> f32 {
    let point = look_volume_point(position);
    let cell = aux_cell(point, textureDimensions(fuel_volume));
    var value = textureLoad(fuel_volume, cell, 0).r;
    value = vp_post_fuel(point, value);
    value = vp_modulate(point, 3.0, value);
    return value * vp_slice(position) * camera.sky.z;
}

// Velocity blurred in the data pass by the MV Outer Blur and MV Inner Blur
// rows. With both at zero this is the plain sample.
fn blurred_velocity(position: vec3<f32>) -> vec3<f32> {
    let outer = max(look.output_e.w, 0.0);
    let inner = max(look.output_f.x, 0.0);
    if (outer <= 0.0 && inner <= 0.0) {
        return sample_velocity(position);
    }
    let extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
    let reach = max(outer * 0.04, inner * 0.01) * extent;
    let centre = sample_velocity(position);
    let ring = (
        sample_velocity(position + vec3<f32>(reach, 0.0, 0.0))
        + sample_velocity(position - vec3<f32>(reach, 0.0, 0.0))
        + sample_velocity(position + vec3<f32>(0.0, reach, 0.0))
        + sample_velocity(position - vec3<f32>(0.0, reach, 0.0))
        + sample_velocity(position + vec3<f32>(0.0, 0.0, reach))
        + sample_velocity(position - vec3<f32>(0.0, 0.0, reach))
    ) / 6.0;
    let blend = clamp((outer + inner) * 0.5, 0.0, 0.85);
    return mix(centre, ring, blend);
}

fn blue_noise_at(position: vec2<f32>) -> f32 {
    let dimensions = textureDimensions(blue_noise);
    let seed = u32(camera.misc.w);
    let offset = vec2<u32>(seed * 37u, seed * 17u);
    let pixel = (vec2<u32>(position) + offset) % dimensions;
    return textureLoad(blue_noise, vec2<i32>(pixel), 0).r;
}

// A low-discrepancy pair that moves the camera across each pixel with the
// sample index, paired with the blue-noise offsets below.
fn sample_offset(seed: f32) -> vec2<f32> {
    return vec2<f32>(
        fract(seed * 0.7548776662 + 0.37),
        fract(seed * 0.5698402910 + 0.11),
    ) - 0.5;
}

fn shadow_transmittance(position: vec3<f32>, jitter: f32) -> f32 {
    let light = normalize(camera.light_direction.xyz);
    let extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
    // 0.52.0: with the physical fire model the shadow march uses a shorter,
    // fixed budget so soft smoke shadows stay affordable in the viewport.
    let physical = look.fire_a.x > 0.5;
    let short_steps = i32(select(look_light_steps(camera.quality.y), 4.0, physical));
    let short_length = extent / f32(short_steps);
    var short_point = position
        + light * short_length * (0.2 + 0.6 * jitter + 0.5 * look.scatter_a.w);
    var short_optical = 0.0;
    for (var i = 0; i < short_steps; i = i + 1) {
        if (any(short_point < camera.bounds_min.xyz)
            || any(short_point > camera.bounds_max.xyz))
        {
            break;
        }
        short_optical = short_optical + look_march_density(sample_density(short_point)) * (1.0 + look_absorption());
        short_point = short_point + light * short_length;
    }

    // A second, coarser march reaches farther into the plume. It gives a
    // broad lit side and a dark side instead of one thin contact shadow.
    let long_steps = i32(select(camera.quality.w, 2.0, physical));
    let long_length = extent / f32(long_steps) * 1.8;
    var long_point = position + light * long_length * (0.5 + 0.5 * jitter);
    var long_optical = 0.0;
    for (var i = 0; i < long_steps; i = i + 1) {
        if (any(long_point < camera.bounds_min.xyz)
            || any(long_point > camera.bounds_max.xyz))
        {
            break;
        }
        long_optical = long_optical + look_march_density(sample_density(long_point)) * (1.0 + look_absorption());
        long_point = long_point + light * long_length;
    }

    let near = exp(-short_optical * short_length * camera.settings.y * 1.6);
    let far = exp(-long_optical * long_length * camera.settings.y * 1.2);
    let shadow = near * far;
    let soft = look_shadow_softness();
    if (soft > 0.0) {
        // A softer shadow keeps more light around the contact edge and fades
        // the penumbra over a wider part of the volume.
        let broad = exp(-(short_optical * short_length * 1.6
            + long_optical * long_length * 1.2) * camera.settings.y * 0.45);
        return mix(shadow, broad, soft);
    }
    return shadow;
}

// 0.37.0: a cheap, density-weighted self-shadow march toward the key light.
// Thick smoke darkens its own interior much more than thin smoke, so the lit
// side stays bright while the core goes deep and the shape reads as a volume.
fn density_self_shadow(position: vec3<f32>, jitter: f32) -> f32 {
    if (!look_self_shadow_on() || !look_shadows_on() || look_self_shadow_steps() <= 0
        || look.fire_a.x > 0.5) {
        return 1.0;
    }
    let light = normalize(camera.light_direction.xyz);
    let extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
    let steps = look_self_shadow_steps();
    let step = extent * look_self_shadow_distance() / f32(steps);
    var point = position + light * step * (0.15 + 0.5 * jitter);
    var optical = 0.0;
    for (var i = 0; i < steps; i = i + 1) {
        if (any(point < camera.bounds_min.xyz) || any(point > camera.bounds_max.xyz)) {
            break;
        }
        let d = look_march_density(sample_density(point));
        optical = optical + d * (1.0 + 0.8 * d) * (1.0 + 0.5 * look_absorption());
        point = point + light * step;
    }
    let term = exp(-optical * step * camera.settings.y * 1.60);
    return look_towards_one(term, look_self_shadow_strength());
}

// 0.37.0: the light a volumetric light puts into a smoke sample. The light
// node shines through the smoke: a point light falls off with distance, a
// directional light crosses the whole box, an optional cone shapes the beam,
// and the smoke between the light and the sample shadows it by shadow_density.
fn volume_light_at(
    point: vec3<f32>,
    center: vec3<f32>,
    extent: f32,
    view: vec3<f32>,
    jitter: f32,
) -> vec3<f32> {
    let count = look_volume_light_count();
    if (count <= 0) {
        return vec3<f32>(0.0);
    }
    var sum = vec3<f32>(0.0);
    let steps = max(look_self_shadow_steps(), 2);
    for (var i = 0; i < count; i = i + 1) {
        let place = look_volume_light_position(i);
        let travel = look_volume_light_direction(i);
        let tint = look_volume_light_colour(i);
        let shape = look_volume_light_shape(i);
        let directional = place.w > 0.5;
        let dir = normalize(travel.xyz + vec3<f32>(0.0, -1.0e-6, 0.0));
        var to_light = vec3<f32>(0.0, 1.0, 0.0);
        var reach = 1.0;
        var march = extent / f32(steps);
        if (directional) {
            to_light = -dir;
        } else {
            let origin = center + place.xyz;
            let delta = origin - point;
            let distance = length(delta);
            if (distance < 1.0e-4) {
                continue;
            }
            to_light = delta / distance;
            let scaled = distance / max(tint.w, 1.0e-3);
            reach = 1.0 / (1.0 + scaled * scaled);
            march = min(distance, extent) / f32(steps);
        }
        var cone = 1.0;
        if (shape.x > 0.01) {
            let angle = radians(clamp(shape.x, 0.0, 89.0));
            if (directional) {
                // A directional light with an angle is a soft beam around the
                // box centre: its apex sits behind the volume and the cone
                // widens along the travel direction.
                let apex = center - to_light * extent * 0.65;
                let off = point - apex;
                let along = max(dot(off, to_light), 0.0);
                let perp = length(off - to_light * dot(off, to_light));
                let radius = along * tan(angle) + extent * 0.035;
                cone = (1.0 - smoothstep(radius * 0.55, radius, perp))
                    * smoothstep(0.0, extent * 0.08, along);
            } else {
                let cos_cone = cos(angle);
                let facing = dot(to_light, -dir);
                cone = smoothstep(cos_cone, cos_cone + (1.0 - cos_cone) * 0.35, facing);
            }
            if (cone <= 0.0) {
                continue;
            }
        }
        var shadow = 1.0;
        let density_scale = clamp(shape.y, 0.0, 4.0);
        if (density_scale > 0.0 && look_self_shadow_steps() > 0) {
            var p = point + to_light * march * (0.25 + 0.5 * jitter);
            var optical = 0.0;
            for (var s = 0; s < steps; s = s + 1) {
                if (any(p < camera.bounds_min.xyz) || any(p > camera.bounds_max.xyz)) {
                    break;
                }
                optical = optical
                    + look_march_density(sample_density(p)) * (1.0 + look_absorption() * 0.35);
                p = p + to_light * march;
            }
            shadow = exp(-optical * march * camera.settings.y * density_scale * 1.35);
        }
        let phase = 0.55 + 0.45 * max(dot(view, to_light), 0.0);
        sum = sum + tint.rgb * (travel.w * reach * cone * shadow * phase);
    }
    return sum;
}

// A short march from a sample toward the cool rim light, so the edge of the
// smoke that faces the rim lights up while the rest stays in shadow.
fn rim_transmittance(position: vec3<f32>, jitter: f32) -> f32 {
    if (!look_rim_on()) {
        return 0.0;
    }
    let rim = look_rim_direction();
    let extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
    let steps = 10;
    let step_length = extent / f32(steps) * 0.45;
    var point = position + rim * step_length * (0.35 + 0.55 * jitter);
    var optical = 0.0;
    for (var i = 0; i < steps; i = i + 1) {
        if (any(point < camera.bounds_min.xyz) || any(point > camera.bounds_max.xyz)) {
            break;
        }
        optical = optical
            + look_march_density(sample_density(point)) * (1.0 + look_absorption() * 0.25);
        point = point + rim * step_length;
    }
    return exp(-optical * step_length * camera.settings.y * 0.95);
}

// The cool rim lives on the thin smoke skin, not in the dense body: a little
// density is enough to carry the rim line, dense smoke and hot gas keep it
// out, so the blue stays a crisp edge instead of a haze over the whole plume.
fn rim_skin_weight(density: f32, temperature: f32) -> f32 {
    if (!look_rim_on()) {
        return 0.0;
    }
    let skin = smoothstep(0.00005, 0.003, density) * (1.0 - 0.72 * smoothstep(0.20, 0.95, density));
    let smoke = 1.0 - 0.85 * smoothstep(0.60, 2.40, temperature);
    return skin * smoke;
}

fn cylinder_hit(
    origin: vec3<f32>,
    direction: vec3<f32>,
    center: vec2<f32>,
    radius: f32,
    y0: f32,
    y1: f32,
) -> f32 {
    let ox = origin.x - center.x;
    let oz = origin.z - center.y;
    let a = direction.x * direction.x + direction.z * direction.z;
    let b = 2.0 * (ox * direction.x + oz * direction.z);
    let c = ox * ox + oz * oz - radius * radius;
    let disc = b * b - 4.0 * a * c;
    var best = 1.0e9;
    if (a > 1.0e-8 && disc >= 0.0) {
        let root = sqrt(disc);
        for (var sign = -1.0; sign <= 1.0; sign = sign + 2.0) {
            let t = (-b + sign * root) / (2.0 * a);
            let y = origin.y + direction.y * t;
            if (t > 0.001 && y >= y0 && y <= y1) {
                best = min(best, t);
            }
        }
    }
    if (abs(direction.y) > 1.0e-6) {
        for (var cap = 0; cap < 2; cap = cap + 1) {
            let y = select(y0, y1, cap == 1);
            let t = (y - origin.y) / direction.y;
            let x = origin.x + direction.x * t - center.x;
            let z = origin.z + direction.z * t - center.y;
            if (t > 0.001 && x * x + z * z <= radius * radius) {
                best = min(best, t);
            }
        }
    }
    return best;
}

fn box_hit(origin: vec3<f32>, direction: vec3<f32>, low: vec3<f32>, high: vec3<f32>) -> f32 {
    let inverse = 1.0 / direction;
    let first = (low - origin) * inverse;
    let second = (high - origin) * inverse;
    let small = min(first, second);
    let large = max(first, second);
    let near = max(max(small.x, small.y), small.z);
    let far = min(min(large.x, large.y), large.z);
    if (near > far || far < 0.001) {
        return 1.0e9;
    }
    return max(near, 0.001);
}

fn solid_hit(origin: vec3<f32>, direction: vec3<f32>) -> f32 {
    let kind = u32(camera.look.w + 0.5);
    let floor = camera.bounds_min.y;
    let center = vec2<f32>(
        (camera.bounds_min.x + camera.bounds_max.x) * 0.5,
        (camera.bounds_min.z + camera.bounds_max.z) * 0.5,
    );
    if (kind == 1u) {
        let wax = cylinder_hit(origin, direction, center, 0.10, floor, floor + 0.38);
        let wick = cylinder_hit(origin, direction, center, 0.012, floor + 0.38, floor + 0.43);
        return min(wax, wick);
    }
    if (kind == 2u) {
        let low = vec3<f32>(camera.bounds_min.x, floor, center.y - 0.45);
        let high = vec3<f32>(camera.bounds_min.x + 0.35, floor + 0.55, center.y + 0.45);
        let t = box_hit(origin, direction, low, high);
        if (t > 1.0e8) {
            return t;
        }
        let point = origin + direction * t;
        let hole_y = point.y - (floor + 0.35);
        let hole_z = point.z - center.y;
        if (hole_y * hole_y + hole_z * hole_z < 0.12 * 0.12) {
            return 1.0e9;
        }
        return t;
    }
    return 1.0e9;
}

fn solid_normal(point: vec3<f32>) -> vec3<f32> {
    let kind = u32(camera.look.w + 0.5);
    let floor = camera.bounds_min.y;
    let center = vec2<f32>(
        (camera.bounds_min.x + camera.bounds_max.x) * 0.5,
        (camera.bounds_min.z + camera.bounds_max.z) * 0.5,
    );
    if (kind == 1u) {
        if (point.y > floor + 0.379) {
            return vec3<f32>(0.0, 1.0, 0.0);
        }
        let radial = normalize(vec3<f32>(point.x - center.x, 0.0, point.z - center.y));
        return radial;
    }
    let low = vec3<f32>(camera.bounds_min.x, floor, center.y - 0.45);
    let high = vec3<f32>(camera.bounds_min.x + 0.35, floor + 0.55, center.y + 0.45);
    let distances = abs(point - clamp(point, low, high));
    if (distances.x >= distances.y && distances.x >= distances.z) {
        return vec3<f32>(select(-1.0, 1.0, point.x > camera.bounds_min.x + 0.17), 0.0, 0.0);
    }
    if (distances.y >= distances.z) {
        return vec3<f32>(0.0, select(-1.0, 1.0, point.y > floor + 0.275), 0.0);
    }
    return vec3<f32>(0.0, 0.0, select(-1.0, 1.0, point.z > center.y));
}

fn solid_color(point: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let kind = u32(camera.look.w + 0.5);
    let floor = camera.bounds_min.y;
    let center = vec2<f32>(
        (camera.bounds_min.x + camera.bounds_max.x) * 0.5,
        (camera.bounds_min.z + camera.bounds_max.z) * 0.5,
    );
    let light = normalize(camera.light_direction.xyz);
    let key = max(dot(normal, light), 0.0);
    if (kind == 1u) {
        let wick = point.y > floor + 0.379;
        let base = select(vec3<f32>(0.92, 0.82, 0.62), vec3<f32>(0.015, 0.012, 0.010), wick);
        let flame = vec3<f32>(center.x, floor + 0.43, center.y);
        let to_flame = flame - point;
        let distance = length(to_flame);
        let warm = vec3<f32>(1.0, 0.42, 0.12) * 2.4 / (1.0 + 7.0 * distance * distance);
        let facing = max(dot(normal, normalize(to_flame)), 0.0);
        return base * (0.10 + 0.55 * key) + base * warm * facing;
    }
    let stone = vec3<f32>(0.16, 0.15, 0.14);
    let hole = vec3<f32>(center.x, floor + 0.18, center.y);
    let to_hole = hole - point;
    let warm = vec3<f32>(1.0, 0.35, 0.10) * 0.35 / (1.0 + 5.0 * dot(to_hole, to_hole));
    return stone * (0.12 + 0.50 * key) + stone * warm;
}

fn solid_shadow(point: vec3<f32>) -> f32 {
    let kind = u32(camera.look.w + 0.5);
    if (kind == 0u) {
        return 1.0;
    }
    let floor = camera.bounds_min.y;
    let center = vec2<f32>(
        (camera.bounds_min.x + camera.bounds_max.x) * 0.5,
        (camera.bounds_min.z + camera.bounds_max.z) * 0.5,
    );
    let light = normalize(camera.light_direction.xyz);
    if (kind == 1u) {
        let shift = -light.xz / max(light.y, 0.2) * 0.22;
        let distance = length((point.xz - center - shift) / vec2<f32>(0.22, 0.22));
        return mix(0.45, 1.0, smoothstep(0.55, 1.35, distance));
    }
    let shift = -light.xz / max(light.y, 0.2) * 0.35;
    let local = point.xz - vec2<f32>(camera.bounds_min.x + 0.17, center.y) - shift;
    let distance = max(abs(local.x) / 0.30, abs(local.y) / 0.55);
    return mix(0.40, 1.0, smoothstep(0.65, 1.30, distance));
}

fn flame_color(temperature: f32, density: f32) -> vec3<f32> {
    let threshold = camera.settings.w;
    let heat = clamp((temperature - threshold) / 4.0, 0.0, 1.0);
    let thick = clamp(density / 1.8, 0.0, 1.0);
    // Thin hot gas keeps a lower core value, so it stays orange instead of white.
    let core = heat * (0.30 + 0.70 * thick);
    let dark = vec3<f32>(0.14, 0.008, 0.001);
    let orange = vec3<f32>(0.90, 0.16, 0.010);
    let yellow = vec3<f32>(1.00, 0.55, 0.080);
    let white = vec3<f32>(1.00, 0.92, 0.750);
    var color = mix(dark, orange, smoothstep(0.0, 0.34, core));
    color = mix(color, yellow, smoothstep(0.34, 0.64, core));
    color = mix(color, white, smoothstep(0.64, 0.94, core));
    return color;
}

// Warm key and cool fill directions for the isosurface pass. The key follows
// the scene light so the shell agrees with the volume shadows; the fill comes
// from the other side, lower and bluer.
fn iso_key_direction() -> vec3<f32> {
    return normalize(camera.light_direction.xyz);
}

fn iso_fill_direction() -> vec3<f32> {
    let key = iso_key_direction();
    return normalize(vec3<f32>(-key.x * 0.9 + 0.15, max(key.y * 0.4, 0.25), -key.z * 0.9 - 0.2));
}

// Short shadow march from the surface toward the key light. Inside a fold or
// under an overhang the density stays high, so the key term fades there. This
// is what gives the shape.
fn iso_self_shadow(point: vec3<f32>, normal: vec3<f32>) -> f32 {
    let key = iso_key_direction();
    let extent = camera.bounds_max.xyz - camera.bounds_min.xyz;
    let steps = 10;
    let step_length = length(extent) * 0.30 / f32(steps);
    var travel = step_length * 0.75;
    var occlusion = 0.0;
    for (var i = 0; i < steps; i = i + 1) {
        let at = point + normal * 0.015 + key * travel;
        occlusion = max(occlusion, sample_density(at));
        travel = travel + step_length;
    }
    let threshold = pass_iso_threshold();
    return 1.0 - 0.92 * smoothstep(threshold * 0.75, threshold * 1.8, occlusion);
}

const ISO_BISECT: i32 = 5;

// Outward normal of the density surface, from central differences.
fn iso_normal(point: vec3<f32>) -> vec3<f32> {
    let extent = camera.bounds_max.xyz - camera.bounds_min.xyz;
    let eps = max(max(extent.x, extent.y) * 0.008, 0.003);
    let dx = sample_density(point + vec3<f32>(eps, 0.0, 0.0))
        - sample_density(point - vec3<f32>(eps, 0.0, 0.0));
    let dy = sample_density(point + vec3<f32>(0.0, eps, 0.0))
        - sample_density(point - vec3<f32>(0.0, eps, 0.0));
    let dz = sample_density(point + vec3<f32>(0.0, 0.0, eps))
        - sample_density(point - vec3<f32>(0.0, 0.0, eps));
    let gradient = vec3<f32>(dx, dy, dz);
    if (length(gradient) < 1.0e-7) {
        return normalize(-camera.light_direction.xyz);
    }
    return -normalize(gradient);
}

// Distance to the first density crossing, bisected to sub-cell accuracy.
fn iso_surface(origin: vec3<f32>, direction: vec3<f32>, start: f32, end: f32) -> f32 {
    let threshold = pass_iso_threshold();
    let steps = max(i32(camera.quality.x), 8);
    let step_length = (end - start) / f32(steps);
    if (sample_density(origin + direction * start) >= threshold) {
        return start;
    }
    var previous = start;
    for (var i = 0; i < steps; i = i + 1) {
        let next = start + f32(i + 1) * step_length;
        if (sample_density(origin + direction * next) >= threshold) {
            var low = previous;
            var high = next;
            for (var k = 0; k < ISO_BISECT; k = k + 1) {
                let mid = (low + high) * 0.5;
                if (sample_density(origin + direction * mid) < threshold) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            return (low + high) * 0.5;
        }
        previous = next;
    }
    return -1.0;
}

// 0.52.0 scene floor: a checker material lit by the key light and the flame,
// with the volume's shadow on it and distance fog into the sky.
fn scene_floor_colour(
    point: vec3<f32>,
    direction: vec3<f32>,
    plane_t: f32,
    sky: vec3<f32>,
    view_uv: vec2<f32>,
    bounds_min: vec3<f32>,
    bounds_max: vec3<f32>,
) -> vec3<f32> {
    let extent = length(bounds_max - bounds_min);
    let center = (bounds_min + bounds_max) * 0.5;
    let cell = max(look.scene_a.z, 0.01);
    let tile = vec2<i32>(floor(point.xz / cell));
    let checker = f32((tile.x + tile.y) & 1);
    let mix_amount = mix(0.5, checker, clamp(look.scene_a.y, 0.0, 1.0));
    let albedo = mix(look.scene_b.rgb, look.scene_c.rgb, mix_amount);
    let sampled = textureSampleLevel(shadow_map, volume_sampler, view_uv, 0.0).r;
    let solid = solid_shadow(point);
    let sun = clamp(1.0 - look.scene_c.w * (1.0 - sampled) * 0.85, 0.0, 1.0) * (0.7 + 0.3 * solid);
    let key_lambert = max(normalize(camera.light_direction.xyz).y, 0.0);
    let light = look_ambient()
        + look_environment(vec3<f32>(0.0, 1.0, 0.0)) * 0.6
        + look_key() * (key_lambert * sun)
        + look_light_at(point, center, extent) * (0.35 + 0.65 * sun * sampled);
    let grain = 0.94 + 0.06 * sky_hash(vec3<f32>(point.xz * 7.0, 0.0));
    let colour = albedo * grain * light;
    let fog = 1.0 - exp(-plane_t * look.scene_a.w * 0.35);
    let grazing = 1.0 - smoothstep(0.0, 0.22, abs(direction.y));
    let far = smoothstep(extent * 1.4, extent * 4.0, plane_t);
    return mix(mix(colour, sky, clamp(fog, 0.0, 1.0)), sky, max(grazing, far));
}

// The dark, rough studio floor: key light, cool rim, environment gradient and
// the soft contact shadow of the volume. It fades into the backdrop before the
// horizon, so neither the plane edge nor the shadow edge is visible.
fn stage_floor_colour(
    point: vec3<f32>,
    direction: vec3<f32>,
    plane_t: f32,
    sky: vec3<f32>,
    view_uv: vec2<f32>,
    bounds_min: vec3<f32>,
    bounds_max: vec3<f32>,
) -> vec3<f32> {
    let extent = length(bounds_max - bounds_min);
    let center = (bounds_min + bounds_max) * 0.5;
    let half_xz = max((bounds_max.xz - bounds_min.xz) * 0.5, vec2<f32>(1.0e-4));
    let footprint = length((point.xz - center.xz) / half_xz);
    let inside = 1.0 - smoothstep(0.55, 1.45, footprint);
    let sampled = textureSampleLevel(shadow_map, volume_sampler, view_uv, 0.0).r;
    let solid = solid_shadow(point);
    let contact = 1.0 - look_stage_contact() * (1.0 - sampled) * inside;
    let visibility = clamp(contact * (0.72 + 0.28 * solid), 0.0, 1.0);
    let rough = look_stage_roughness();
    let diffuse = 1.0 - 0.55 * rough;
    let key_lambert = max(normalize(camera.light_direction.xyz).y, 0.0);
    let rim_lambert = max(look_rim_direction().y, 0.0);
    let key_term = look_key() * (key_lambert * diffuse * visibility);
    let rim_term = look_rim() * (rim_lambert * diffuse * (0.45 + 0.55 * visibility));
    let ambient = look_ambient() + look_environment(vec3<f32>(0.0, 1.0, 0.0));
    let fire = look_light_at(point, center, extent) * (0.5 + 0.5 * visibility);
    let grain = 0.86 + 0.14 * sky_hash(vec3<f32>(point.xz * 11.0, 0.0));
    let colour = look_stage_ground_colour() * grain * (ambient + key_term + rim_term + fire);
    let grazing = 1.0 - smoothstep(0.0, 0.28, abs(direction.y));
    let far = smoothstep(extent * 1.2, extent * 3.2, plane_t);
    return mix(sky, colour, 1.0 - max(grazing, far));
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let seed = camera.jitter.x;
    let pixel = 2.0 / max(camera.jitter.yz, vec2<f32>(1.0));
    let subpixel = (vec2<f32>(
        blue_noise_at(input.position.xy),
        blue_noise_at(input.position.xy + vec2<f32>(13.0, 7.0)),
    ) - 0.5) + sample_offset(seed) * 0.35;
    var ndc = vec2<f32>(input.uv.x * 2.0 - 1.0, 1.0 - input.uv.y * 2.0) + subpixel * pixel;
    let world = camera.inverse_view_projection * vec4<f32>(ndc, 1.0, 1.0);
    let origin = camera.camera_position.xyz;
    let direction = normalize(world.xyz / world.w - origin);
    let bounds_min = camera.bounds_min.xyz;
    let bounds_max = camera.bounds_max.xyz;
    let light = normalize(camera.light_direction.xyz);
    var jitter = fract(blue_noise_at(input.position.xy) + sample_offset(seed + 1.0).x + 0.5);
    if (!look_jitter()) {
        // A steady march: every ray starts at the same point, so the bands of
        // the step pattern stand still instead of moving as noise.
        jitter = 0.5;
    }
    let mode = pass_id();
    let particle_mask = textureSampleLevel(particle_depth, volume_sampler, input.uv, 0.0);

    // Matte and depth are cut-outs, so they get no sky and no ground.
    var sky = vec3<f32>(0.0);
    if ((mode < 5u || mode == 8u) && look.sky_top.w > 0.0) {
        // A Skybox node is wired in, so it replaces the Render background.
        sky = look_sky(direction, input.position.y / max(camera.sky.y, 1.0), camera.sky.x);
    } else if (mode < 5u || mode == 8u) {
        sky = mix(
            vec3<f32>(0.025, 0.035, 0.055),
            vec3<f32>(0.09, 0.12, 0.17),
            clamp(direction.y * 0.5 + 0.5, 0.0, 1.0),
        );
        let center = (bounds_min + bounds_max) * 0.5;
        let flat_direction = normalize(vec3<f32>(direction.x, 0.0, direction.z));
        let to_plume = normalize(vec3<f32>(center.x - origin.x, 0.0, center.z - origin.z));
        let facing = pow(max(dot(flat_direction, to_plume), 0.0), 6.0);
        let horizon = exp(-abs(direction.y - 0.02) * 20.0) * facing;
        sky = sky + vec3<f32>(0.45, 0.18, 0.07) * horizon * 0.16;
                        if (look_on()) {
            sky = look_background(direction);
        }
    }
    // 0.52.0 scene: a sky gradient with a warm horizon band behind the fire.
    if ((mode < 5u || mode == 8u) && look_scene_on()) {
        let up = clamp(direction.y * 0.5 + 0.5, 0.0, 1.0);
        var scene_sky = mix(look.bottom.xyz, look.top.xyz, up);
        // 0.58.0: the horizon band uses the horizon softness (scene_b.w),
        // not the checker contrast (scene_a.y). With checker 0.85 the whole
        // sky was horizon-coloured and the configured top/bottom colours
        // never showed; the smoke column needs that brighter sky behind it.
        let band = exp(-abs(direction.y) / max(look.scene_b.w, 0.001));
        let horizon_colour = mix(look.scene_c.rgb, vec3<f32>(0.62, 0.34, 0.18), 0.62);
        scene_sky = mix(scene_sky, horizon_colour, band * 0.70);
        sky = scene_sky;
        if (look_sky_hdr_on()) {
            sky = look_sky(direction, input.position.y / max(camera.sky.y, 1.0), camera.sky.x);
        }
    }

    var ground_color = sky;
    if ((mode < 5u || mode == 8u) && look.ground.x > 0.5 && abs(direction.y) > 1.0e-4) {
        // A Ground node: a plane at its own height, coloured by the lights and
        // darkened where the volume stands between it and them.
        let plane_t = (look.ground.y - origin.y) / direction.y;
        if (plane_t > NEAR_PLANE) {
            let plane_point = origin + direction * plane_t;
            let shadow = textureSampleLevel(shadow_map, volume_sampler, input.uv, 0.0).r;
            let takes = look.ground_color.w > 0.5;
            let contact = look_ground_shadow(select(1.0, 0.30 + 0.70 * shadow, takes));
            let lambert = max(dot(vec3<f32>(0.0, 1.0, 0.0), light), 0.0);
            let rough = clamp(look.ground.z, 0.0, 1.0);
            let direct = lambert * (1.0 - 0.55 * rough) * contact;
            let lit = look_ambient() + look_key() * direct;
            var floor_color = look.ground_color.rgb * lit;
            let extent = length(bounds_max - bounds_min);
            let soft = look.ground.w;
            if (soft > 0.0) {
                // The fade is measured from the horizon: the floor reaches the
                // sky over a band whose width comes from the soft edge.
                let band = max(soft / max(extent, 1.0e-3), 1.0e-3);
                let edge = smoothstep(0.0, band, abs(direction.y));
                floor_color = mix(sky, floor_color, edge);
            }
            // The floor runs to the horizon with no end in sight: the far part
            // of the plane melts into the sky, so the eye never finds an edge.
            let reach = clamp(plane_t / max(extent * 6.0, 1.0e-3), 0.0, 1.0);
            floor_color = mix(floor_color, sky, smoothstep(0.45, 1.0, reach));
            if (look_ground_shadow_catcher()) {
                // Shadow catcher: the floor material is invisible; only the
                // volume's shadow darkens the sky behind the plane.
                floor_color = sky * contact;
            }
            ground_color = floor_color;
        }
    } else if ((mode < 5u || mode == 8u)
        && look_on()
        && look_stage_ground_on()
        && abs(direction.y) > 1.0e-4) {
        let plane_t = (bounds_min.y - origin.y) / direction.y;
        if (plane_t > NEAR_PLANE) {
            let plane_point = origin + direction * plane_t;
            ground_color = stage_floor_colour(
                plane_point,
                direction,
                plane_t,
                sky,
                input.uv,
                bounds_min,
                bounds_max,
            );
        }
    } else if ((mode < 5u || mode == 8u)
        && !look_on()
        && look.sky_top.w <= 0.0
        && abs(direction.y) > 1.0e-4) {
        let plane_t = (bounds_min.y - origin.y) / direction.y;
        if (plane_t > NEAR_PLANE) {
            let plane_point = origin + direction * plane_t;
            if (plane_point.x >= bounds_min.x - 8.0
                && plane_point.x <= bounds_max.x + 8.0
                && plane_point.z >= bounds_min.z - 8.0
                && plane_point.z <= bounds_max.z + 8.0)
            {
                let shadow = textureSampleLevel(shadow_map, volume_sampler, input.uv, 0.0).r;
                let diffuse = max(dot(vec3<f32>(0.0, 1.0, 0.0), light), 0.0);
                let extent = length(bounds_max - bounds_min);
                let far = clamp(plane_t / (extent * 2.2), 0.0, 1.0);
                let base = mix(
                    vec3<f32>(0.235, 0.140, 0.085),
                    vec3<f32>(0.050, 0.055, 0.065),
                    smoothstep(0.0, 1.0, far),
                );
                let ambient = vec3<f32>(0.10, 0.11, 0.13);
                let contact = look_ground_shadow((0.65 + 0.35 * shadow) * solid_shadow(plane_point));
                ground_color = base * (ambient + vec3<f32>(1.0) * diffuse * contact);
                ground_color = ground_color + base * vec3<f32>(0.18, 0.10, 0.05) * (1.0 - far);
            }
        }
    }

    // 0.52.0 scene: a checker floor with the volume's real shadow and fog.
    if ((mode < 5u || mode == 8u) && look_scene_on() && abs(direction.y) > 1.0e-4) {
        let plane_t = (bounds_min.y - origin.y) / direction.y;
        if (plane_t > NEAR_PLANE) {
            let plane_point = origin + direction * plane_t;
            ground_color = scene_floor_colour(
                plane_point,
                direction,
                plane_t,
                sky,
                input.uv,
                bounds_min,
                bounds_max,
            );
            if (look.ground.x > 0.5 && look_ground_shadow_catcher()) {
                let shadow = textureSampleLevel(shadow_map, volume_sampler, input.uv, 0.0).r;
                let contact = look_ground_shadow(0.22 + 0.78 * shadow);
                ground_color = sky * contact;
            }
        }
    }

    let hit = intersect_aabb(origin, direction, bounds_min, bounds_max);
    let start = max(hit.x, NEAR_PLANE);
    let end = hit.y;

    // The isosurface pass finds the shell on the same ray and shades it from
    // the density gradient. Off the shell the frame is transparent.
    if (mode == 7u) {
        let surface = iso_surface(origin, direction, start, end);
        if (surface < 0.0) {
            return vec4<f32>(look_background(direction) * camera.settings.x, 1.0);
        }
        let point = origin + direction * surface;
        let normal = iso_normal(point);
        let key = iso_key_direction();
        let fill = iso_fill_direction();
        let key_lambert = max(dot(normal, key), 0.0);
        let fill_lambert = max(dot(normal, fill), 0.0);
        let shadow = iso_self_shadow(point, normal);
        // Neutral smoke grey, never white: the key light warms the lit side and
        // the fill cools the shadow side.
        let smoke = vec3<f32>(0.46, 0.46, 0.48);
        let ambient = 0.03 + camera.misc.y * 0.3;
        var color = smoke * ambient;
        color = color + smoke * vec3<f32>(1.00, 0.82, 0.60) * (key_lambert * 0.30 * shadow);
        color = color + smoke * vec3<f32>(0.45, 0.60, 0.90) * (fill_lambert * 0.10);
        // A thin cool rim, so the silhouette separates from the sky instead of
        // looking like a cut-out.
        let rim = pow(1.0 - max(dot(normal, -direction), 0.0), 5.0);
        color = color + vec3<f32>(0.38, 0.48, 0.62) * (rim * 0.13 * (0.4 + 0.6 * shadow));
        if (look_on()) {
            color = color + smoke * look_light_at(point, (camera.bounds_min.xyz + camera.bounds_max.xyz) * 0.5, length(camera.bounds_max.xyz - camera.bounds_min.xyz)) * (0.20 + 0.5 * key_lambert);
        }
        // Soft edge: the gas just in front of the shell veils the silhouette.
        let veil_span = length(bounds_max - bounds_min) * 0.02;
        let veil = clamp(
            sample_density(point - direction * veil_span) / max(pass_iso_threshold(), 0.01),
            0.0,
            1.0,
        );
        color = mix(color, smoke * (0.12 + 0.30 * key_lambert * shadow), veil * 0.35);
        // Fire on the hot part of the shell: the smoke term fades so the
        // emissive ramp keeps its orange and yellow instead of turning salmon.
        let inside = point - normal * 0.05;
        let temperature = max(sample_temperature(point), sample_temperature(inside));
        let density_here = sample_density(point);
        // The heat curve is steep, so only the hottest tips reach full glow and
        // the warm body stays a shaded orange instead of one flat sheet.
        let heat = pow(
            clamp((temperature - camera.settings.w) / 2.2, 0.0, 1.0),
            1.4,
        );
        // Warm gas that is not really hot stays smoke, so only the flame body
        // and the tips turn to fire.
        let flame_present = smoothstep(0.16, 0.55, heat);
        color = color * (1.0 - 0.82 * flame_present);
        if (flame_present > 0.0 && look_on()) {
            // Folds inside the flame go dark: a short step along the normal
            // finds the gas that sits over the surface, and the key-side self
            // shadow does the same from the lit side.
            let span = length(bounds_max - bounds_min) * 0.035;
            let fold_gas = smoothstep(
                pass_iso_threshold() * 0.70,
                pass_iso_threshold() * 2.40,
                sample_density(point + normal * span),
            );
            let fold = (1.0 - 0.45 * fold_gas) * (0.45 + 0.55 * shadow);
            // The colour of the flame comes from the same ramp the beauty pass
            // uses, so the core is orange and only the hottest tips go yellow.
            let body = flame_color(temperature * 0.82, density_here) * fold;
            color = mix(color, body, 0.92 * flame_present);
            // Emissive only where it is very hot, so a fold in the middle of
            // the flame keeps its shading.
            color = color + body * camera.settings.z * (0.85 * pow(heat, 1.6));
        }
        return vec4<f32>(color * camera.settings.x, 1.0);
    }
    let solid_t = solid_hit(origin, direction);
    let march_end = min(end, solid_t);
    var transmittance = 1.0;
    var scattered = vec3<f32>(0.0);
    // Distance to the first dense sample, for the depth of field look.
    var hit_depth = 1.0;
    // Data passes read the same march: coverage, then one value per pass.
    var optical = 0.0;
    var first_depth = 1.0e9;
    var data_density = 0.0;
    var data_temperature = 0.0;
    var data_velocity = vec3<f32>(0.0);
    var data_speed = 0.0;
    var data_pressure = 0.0;
    var data_fuel = 0.0;
    var data_emission = vec3<f32>(0.0);
    var data_normal = vec3<f32>(0.0);
    var data_shadow = 0.0;
    var data_scatter = vec3<f32>(0.0);

    let extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
    if (mode == 10u && march_end > start && look_render_volume()) {
        let primary_steps = i32(camera.quality.x);
        let step_length = (march_end - start) / f32(primary_steps);
        var t = start + jitter * step_length;
        for (var i = 0; i < primary_steps; i = i + 1) {
            if (t > march_end) {
                break;
            }
            if (look.output_c.x > 0.5 && particle_mask.a > 0.05 && particle_mask.r < t) {
                break;
            }
            let point = origin + direction * t;
            let fuel = max(sample_fuel_field(point), 0.0);
            if (fuel > 0.0) {
                let segment = exp(-fuel * camera.settings.y * step_length);
                let alpha = 1.0 - segment;
                let weight = transmittance * alpha;
                optical = optical + weight;
                data_fuel = data_fuel + weight * fuel;
                if (first_depth > 1.0e8) {
                    first_depth = t;
                }
                transmittance = transmittance * segment;
                if (transmittance < 0.008) {
                    break;
                }
            }
            t = t + step_length;
        }
    }
    if (mode != 10u && march_end > start && look_render_volume()) {
        let primary_steps = i32(camera.quality.x);
        let step_length = (march_end - start) / f32(primary_steps);
        var t = start + jitter * step_length;
        // 0.54.0: the adaptive step may take up to three times the base
        // sample count (ADAPTIVE_BUDGET = 3) so every ray has a ceiling.
        for (var i = 0; i < primary_steps * 3; i = i + 1) {
            if (t > march_end) {
                break;
            }
            if (look.output_c.x > 0.5 && particle_mask.a > 0.05 && particle_mask.r < t) {
                break;
            }
            var point = origin + direction * t;
            if (look.fire_c.x > 0.0 && mode != 0u) {
                point = point + curl_warp(
                    point,
                    sample_velocity(point),
                    camera.jitter.w,
                    length(camera.bounds_max.xyz - camera.bounds_min.xyz),
                ) * look.fire_c.x;
            }
            let blur = look_motion_blur();
            var density = 0.0;
            var raw_density = 0.0;
            if (blur > 0.0) {
                // 0.37.0: shutter angle scales the smear and the sample count
                // sets how many fixed, evenly spaced taps cover it. No random
                // term is used, so a second run gives the same bytes.
                let flow = sample_velocity(point);
                let spread = flow * blur * 0.02 * look_motion_shutter();
                let taps = look_motion_samples();
                var gathered = 0.0;
                for (var tap = 0; tap < taps; tap = tap + 1) {
                    let place = (f32(tap) + 0.5) / f32(taps) - 0.5;
                    gathered = gathered + sample_density(point + spread * 2.0 * place);
                }
                raw_density = gathered / f32(taps);
                density = look_smoke_density(raw_density);
                point = point + spread * 0.25;
            } else {
                raw_density = sample_density(point);
                density = look_smoke_density(raw_density);
            }
            // 0.54.0 adaptive primary step: the step follows the density
            // gradient along the ray. Empty space takes steps up to four times
            // the base step (ADAPTIVE_MAX_STEP = 4), a rising or falling sheet
            // takes steps down to 0.30 times the base step, and smooth dense
            // gas relaxes to at most 1.5 times. One extra density read is the
            // probe. Off when the physical fire model is off.
            var step = step_length;
            if (look.fire_a.x > 0.5 && mode != 0u) {
                var probe = origin + direction * (t + step_length);
                if (look.fire_c.x > 0.0) {
                    probe = probe + curl_warp(
                        probe,
                        sample_velocity(probe),
                        camera.jitter.w,
                        length(camera.bounds_max.xyz - camera.bounds_min.xyz),
                    ) * look.fire_c.x;
                }
                let ahead = sample_density(probe);
                if (raw_density + ahead < 0.0015) {
                    step = step_length * 4.0;
                } else {
                    let slope = abs(ahead - raw_density);
                    step = step_length * clamp(1.0 / (0.35 + slope * 3.0), 0.30, 1.5);
                }
            }
            if (look_on() && look.detail.x > 0.0 && density > 0.0) {
                let detail = detail_erosion(point, camera.jitter.w);
                let strength = look.detail.x;
                let thin = 1.0 - smoothstep(0.05, 0.55, density);
                let erode = strength * (0.50 + 0.50 * thin);
                let cut = smoothstep(0.34, 0.74, detail);
                density = max(
                    0.0,
                    density * (1.0 + 1.25 * erode * (detail - 0.5))
                        - cut * erode * (0.40 + 0.60 * clamp(look.detail.w, 0.0, 1.0)),
                );
            }
            if (mode == 0u && look_render_fuel()) {
                let fuel = look_fuel_density(sample_fuel_field(point));
                if (fuel > 0.0) {
                    let weight = transmittance * (1.0 - exp(-fuel * camera.settings.y * step));
                    let glow = vec3<f32>(look.fuel_c.r, look.fuel_c.g, look.fuel_c.b)
                        * (0.55 + 0.9 * clamp(fuel, 0.0, 1.0));
                    scattered = scattered + weight * glow;
                    hit_depth = min(hit_depth, t);
                }
            }
            if (density > 0.002) {
                let temperature = sample_temperature(point);
                let fuel_here = select(0.0, sample_fuel_raw(point), look.fire_a.x > 0.5);
                // 0.52.0: soot is the hot dense part of the plume. It adds
                // extinction, darkens the smoke and absorbs emission, so a
                // dark sooty core and smoke occlude the flame behind them.
                // 0.54.0: soot forms where burned gas cools. It is strongest in
                // the dense smoke column above the flame (temperature 0.18 to
                // 0.75) and drops off again inside the hot core, so the smoke
                // occludes the sky while the core stays bright.
                // 0.55.3: soot forms only in fuel-rich cool gas. Production
                // ramps in over T 0.22..0.9 and the cooling cut-off removes it
                // over T 1.8..2.4, so hot flame cells hold no soot (was
                // 1 - 0.80*smoothstep(2.4, 5.0, T), which reached soot 1.0 in
                // every hot cell at soot_density 6.0).
                let cooling = 1.0 - smoothstep(1.8, 2.4, temperature);
                let soot = select(
                    0.0,
                    clamp(
                        look.fire_a.z * 0.45 * smoothstep(0.22, 0.9, temperature)
                            * cooling
                            * clamp(density * 1.2, 0.0, 1.0),
                        0.0,
                        1.0,
                    ),
                    look.fire_a.x > 0.5,
                );
                // 0.60.0 smoke/fire split: hot flame cells shed their
                // absorption and gain emission, so the smoke above carries
                // the dark rolling body without shrouding the core.
                let split = clamp(look.smoke_c.w, 0.0, 1.0);
                let hot_core = smoothstep(1.35, 2.35, temperature);
                let absorb_density = density * (1.0 - 0.85 * split * hot_core);
                let segment = exp(-absorb_density * (1.0 + soot) * camera.settings.y * step);
                let alpha = 1.0 - segment;
                // Unlit mode draws without the shadow taps, which is the
                // expensive part of the march.
                var shadow = 1.0;
                if (camera.sky.w < 0.5) {
                    shadow = shadow_transmittance(point, jitter) * look_shadow_density();
                    // Sprite shadows: a shadow-casting puff in front of this
                    // sample blocks part of the light that reaches it.
                    let particle_shadow = clamp(1.0 - particle_mask.g, 0.0, 1.0);
                    if (particle_mask.b < 9000.0 && particle_shadow > 0.01 && particle_mask.b < t) {
                        shadow = shadow * (1.0 - 0.75 * particle_shadow);
                    }
                    shadow = look_ms_lift(look_volume_shadow(look_shade_shadow(clamp(shadow, 0.0, 1.0))));
                }
                let phase = look_scatter_phase(dot(direction, light));
                if (mode >= 11u) {
                    // 0.46.0 AOV passes share the same march and camera.
                    let weight = transmittance * alpha;
                    optical = optical + weight;
                    if (first_depth > 1.0e8) {
                        first_depth = t;
                    }
                    if (mode == 11u) {
                        var eramp = look_colour_at(temperature, density, point);
                        if (look_emission_ramp_on()) {
                            eramp = look_emission_variable(temperature, density);
                        }
                        let gain = select(FIRE_GAIN, BLACKBODY_GAIN, look.look_extra.x > 0.5);
                        data_emission = data_emission + weight
                            * look_flame_colour(temperature, density, eramp)
                            * (gain * camera.settings.z * look_emission_scale());
                    } else if (mode == 12u) {
                        data_velocity = data_velocity + weight * blurred_velocity(point);
                    } else if (mode == 13u) {
                        let h = max(extent * 0.015, 1.0e-4);
                        let gx = sample_density(point + vec3<f32>(h, 0.0, 0.0))
                            - sample_density(point - vec3<f32>(h, 0.0, 0.0));
                        let gy = sample_density(point + vec3<f32>(0.0, h, 0.0))
                            - sample_density(point - vec3<f32>(0.0, h, 0.0));
                        let gz = sample_density(point + vec3<f32>(0.0, 0.0, h))
                            - sample_density(point - vec3<f32>(0.0, 0.0, h));
                        let gradient = vec3<f32>(gx, gy, gz);
                        let normal = select(
                            normalize(-camera.light_direction.xyz),
                            -normalize(gradient),
                            length(gradient) > 1.0e-7,
                        );
                        data_normal = data_normal + weight * normal;
                    } else if (mode == 14u) {
                        data_shadow = data_shadow + weight * clamp(shadow, 0.0, 1.0);
                    } else if (mode == 15u) {
                        let lit = select(
                            look_ambient() + look_key() * 0.9 * shadow,
                            vec3<f32>(1.0),
                            camera.sky.w > 0.5,
                        );
                        let smoke = look_smoke_albedo(temperature, density) * lit * phase
                            * look_scatter() * look_scatter_gain() * look_scatter_tint()
                            * density_self_shadow(point, jitter);
                        data_scatter = data_scatter + weight * smoke;
                    }
                }
                if (mode != 0u) {
                    let weight = transmittance * alpha;
                    optical = optical + weight;
                    if (first_depth > 1.0e8) {
                        first_depth = t;
                    }
                    if (mode == 1u) {
                        data_density = data_density + weight * density;
                    } else if (mode == 2u) {
                        data_temperature = data_temperature + weight * temperature;
                    } else if (mode == 3u) {
                        let flow = blurred_velocity(point);
                        data_velocity = data_velocity + weight * flow;
                        data_speed = data_speed + weight * length(flow);
                    } else if (mode == 4u) {
                        data_pressure = data_pressure + weight * sample_pressure(point);
                    }
                }
                if (mode == 9u) {
                    // Six Point: six directional samples around the sample,
                    // mapped to three opposite pairs in red, green and blue.
                    let reach = extent * 0.06;
                    let top = exp(-sample_density(point + vec3<f32>(0.0, reach, 0.0)) * 8.0);
                    let bottom = exp(-sample_density(point - vec3<f32>(0.0, reach, 0.0)) * 8.0);
                    let left = exp(-sample_density(point - vec3<f32>(reach, 0.0, 0.0)) * 8.0);
                    let right = exp(-sample_density(point + vec3<f32>(reach, 0.0, 0.0)) * 8.0);
                    let back = exp(-sample_density(point - vec3<f32>(0.0, 0.0, reach)) * 8.0);
                    let front = exp(-sample_density(point + vec3<f32>(0.0, 0.0, reach)) * 8.0);
                    let six = vec3<f32>(top - 0.5 * bottom, left - 0.5 * right, back - 0.5 * front);
                    let lit = max(six, vec3<f32>(0.0)) * 2.0;
                    let smoke = look_albedo() * lit * phase * look_scatter_tint();
                    scattered = scattered + transmittance * alpha * smoke;
                    hit_depth = min(hit_depth, t);
                } else if (mode == 8u) {
                    // Shaded: the look with a stronger diffuse term.
                    let gain = pass_shade_gain();
                    var lit = look_ambient() + look_key() * 0.9 * shadow;
                    lit = select(lit, vec3<f32>(1.0), camera.sky.w > 0.5);
                    if (look_on()) {
                        lit = lit + look_light_at(point, (camera.bounds_min.xyz + camera.bounds_max.xyz) * 0.5, length(camera.bounds_max.xyz - camera.bounds_min.xyz));
                        lit = lit + look_environment(direction);
                        let rim_dir = look_rim_direction();
                        let rim_phase = 0.25 + 0.75 * pow(max(dot(direction, rim_dir), 0.0), 2.0);
                        let rim_vis = rim_transmittance(point, jitter);
                        let rim_skin = rim_skin_weight(density, temperature);
                        let cool = look_rim() * vec3<f32>(0.40, 0.66, 1.32);
                        lit = lit + cool * (29.0 * rim_vis * rim_vis * rim_vis * rim_phase * rim_skin);
                    }
                    let smoke = look_smoke_albedo(temperature, density) * lit * phase * gain * look_scatter() * look_scatter_gain()
                        * look_scatter_tint() * density_self_shadow(point, jitter);
                    var emission = vec3<f32>(0.0);
                    if (look_on()) {
                        emission = look_colour_at(temperature, density, point)
                            * (select(FIRE_GAIN, BLACKBODY_GAIN, look.look_extra.x > 0.5) * camera.settings.z * 0.35);
                        // Soft knee per channel before the tone map: the hottest
                        // centre stays coloured instead of clipping to white.
                        emission = emission / (vec3<f32>(1.0) + emission * 1.20);
                    }
                    scattered = scattered + transmittance * alpha * (smoke + emission);
                    hit_depth = min(hit_depth, t);
                } else if (look_on()) {
                    // The ramp colours the gas and the point lights add their
                    // falloff at this sample, so a light inside a cloud lights
                    // the cloud around it and not the front face.
                    let ramp = look_colour_at(temperature, density, point);
                    let box_center = (camera.bounds_min.xyz + camera.bounds_max.xyz) * 0.5;
                    let box_extent = length(camera.bounds_max.xyz - camera.bounds_min.xyz);
                    var lit = look_ambient()
                        + look_light_at(point, box_center, box_extent)
                        + volume_light_at(point, box_center, box_extent, direction, jitter)
                        + look_key() * 0.9 * shadow
                        + look_environment(direction);
                    let rim_dir = look_rim_direction();
                    let rim_phase = 0.25 + 0.75 * pow(max(dot(direction, rim_dir), 0.0), 2.0);
                    let rim_vis = rim_transmittance(point, jitter);
                    let rim_skin = rim_skin_weight(density, temperature);
                    let cool = look_rim() * vec3<f32>(0.40, 0.66, 1.32);
                    lit = lit + cool * (29.0 * rim_vis * rim_vis * rim_vis * rim_phase * rim_skin);
                    // Unlit mode keeps the albedo and drops every light term.
                    lit = select(lit, vec3<f32>(1.0), camera.sky.w > 0.5);
                    var albedo = look_smoke_albedo(temperature, density);
                    if (look.smoke_b.y > 0.5) {
                        // Smoke colour overrides the grey albedo.
                        albedo = vec3<f32>(look.smoke_b.z, look.smoke_b.w, look.smoke_colour.x);
                    }
                    if (look.fire_a.x > 0.5 && soot > 0.0) {
                        // Soot is almost black, so the hot plume reads dark
                        // against the lit smoke around it.
                        albedo = albedo * (1.0 - 0.88 * clamp(soot, 0.0, 1.0));
                    }
                    var smoke = albedo
                        * lit
                        * phase
                        * look_scatter()
                        * look_scatter_gain()
                        * look_scatter_tint()
                        * look_scatter_power(1.0, density, point, extent)
                        * look_powder(density, shadow)
                        * select(0.0, 1.0, look_render_smoke())
                        * density_self_shadow(point, jitter);
                    // The AO rows: strength, then the tint it leaves behind.
                    if (look.ao_a.x > 0.5) {
                        let occ = look_occlusion(point, density, extent);
                        var mask = clamp((1.0 - occ) * look.ao_a.w * look.ao_a.y, 0.0, 1.0);
                        if (look.ao_b.x > 0.0) {
                            mask = min(mask, look.ao_b.x);
                        }
                        let tint = mix(vec3<f32>(1.0), look.ao_tint.rgb, mask);
                        smoke = smoke * occ * tint;
                    }
                    // The smoke remap: brightness from the temperature band.
                    if (look.smoke_a.y > 0.5) {
                        var place = (temperature - look.smoke_a.z)
                            / max(look.smoke_a.w - look.smoke_a.z, 1.0e-4);
                        place = clamp(place, 0.0, 1.0);
                        smoke = smoke * pow(max(place, 0.0), max(look.smoke_b.x, 0.05));
                    }
                    let heat = select(FIRE_GAIN, BLACKBODY_GAIN, look.look_extra.x > 0.5);
                    var emission = ramp;
                    if (look.fire_a.x > 0.5) {
                        // 0.52.0 physical fire: a real blackbody colour from the
                        // temperature, weighted by the fuel reaction front, with
                        // a blue chemiluminescence band at the base and soot
                        // cutting the light it emits.
                        // 0.54.0: the blackbody range covers temperature 0 to
                        // 4.0 (fresh fuel enters near 1.2, burning gas reaches
                        // 3.5 and above). The Planck brightness is normalised
                        // to 1 at temperature_max_k, so the core is bright
                        // without clipping and the cooling body keeps its
                        // orange.
                        let tnorm = clamp(temperature / 4.0, 0.0, 1.0);
                        let kelvin = mix(look.fire_b.z, look.fire_b.w, tnorm);
                        let peak = pow(clamp(look.fire_b.w / 1200.0, 1.0, 6.0), 3.2);
                        let black = look_planck(kelvin) / peak;
                        let reaction = clamp(fuel_here * look.fire_a.y, 0.0, 1.0);
                        // Hot gas glows: dim and dark below about 1200 K,
                        // orange in the cooling body, yellow-white in the core.
                        let glow = smoothstep(0.12, 0.50, tnorm);
                        let burn = glow * (1.0 - 0.45 * clamp(soot, 0.0, 1.0));
                        let soot_absorb = exp(-soot * look.fire_a.w * 0.9);
                        // 0.55.3: two-term mapping. The body keeps the blackbody
                        // ramp (preset emission_strength) and fades out over the
                        // hot gate; a separate white term gated on high
                        // temperature (T 2.0..2.6, gain 2.5) adds the thin
                        // white edge only in the hottest cells.
                        // 0.58.0: the hot gate adds a yellow-white core
                        // tint (R > G > B) instead of pure white, so the core
                        // moves from cream to yellow-white without clipping.
                        let gate = smoothstep(2.0, 2.6, temperature);
                        emission = black * burn * mix(1.0, soot_absorb, look.fire_a.w)
                            * (3.0 * (1.0 - gate));
                        emission = emission + vec3<f32>(2.5, 1.95, 0.95) * gate;
                        // A blue chemiluminescence band where fresh fuel burns
                        // at the base, before the gas reaches full heat.
                        let band = exp(-pow((temperature - look.fire_b.y) / 0.6, 2.0));
                        let blue = vec3<f32>(0.10, 0.36, 1.0) * (look.fire_b.x * band * reaction * 0.9);
                        emission = emission + blue;
                        // Keep the emitted light a thin hot cell gave before
                        // the absorption drop: optical depth is smaller, so
                        // the same emission would reach the eye dimmer.
                        let split_compensation = 1.0 / max(0.15, 1.0 - 0.85 * split * hot_core);
                        emission = emission * (1.0 + 2.2 * split * hot_core) * split_compensation;
                        // A luminance-preserving shoulder: the hot core rolls off
                        // in brightness while it keeps its colour instead of
                        // pushing every channel to white.
                        let emission_peak = max(emission.r, max(emission.g, emission.b));
                        if (emission_peak > 1.0) {
                            let rolled = 1.0 + (emission_peak - 1.0) / (1.0 + (emission_peak - 1.0) * 0.45);
                            emission = emission * (rolled / emission_peak);
                        }
                        emission = emission * (camera.settings.z * look_emission_scale());
                    } else {
                        if (look_emission_ramp_on()) {
                            emission = look_emission_variable(temperature, density);
                        }
                        emission = look_flame_colour(temperature, density, emission)
                            * (heat * camera.settings.z * look_emission_scale());
                        if (look.ao_a.x > 0.5) {
                            let occ = look_occlusion(point, density, extent);
                            let cap = look.ao_b.z;
                            let scaled = 1.0 - clamp((1.0 - occ) * look.ao_b.y, 0.0, 1.0);
                            var factor = scaled;
                            if (cap > 0.0) {
                                factor = max(scaled, 1.0 - cap);
                            }
                            emission = emission * factor;
                        }
                        emission = look_flame_emission(temperature, density, emission);
                        // A luminance-preserving shoulder: the hot core rolls off
                        // in brightness while it keeps its golden hue, instead of
                        // pushing every channel to white.
                        let emission_peak = max(emission.r, max(emission.g, emission.b));
                        if (emission_peak > 1.2) {
                            let rolled = 1.2 + (emission_peak - 1.2) / (1.0 + (emission_peak - 1.2) * 0.25);
                            emission = emission * (rolled / emission_peak);
                        }
                    }
                    // Flames contribution: the fire also feeds the smoke term.
                    if (look.scatter_a.x > 0.0) {
                        smoke = smoke + emission * look.scatter_a.x;
                    }
                    scattered = scattered + transmittance * alpha * (smoke + emission);
                    hit_depth = min(hit_depth, t);
                } else {
                    let lit = select(
                        camera.misc.y + camera.misc.z * 0.9 * shadow,
                        1.0,
                        camera.sky.w > 0.5,
                    );
                    let smoke = look_albedo() * lit * phase * look_scatter() * look_scatter_gain() * look_scatter_tint();
                    scattered = scattered + transmittance * alpha * smoke;

                    let fire = smoothstep(camera.settings.w, camera.settings.w + 2.0, temperature);
                    if (temperature > camera.settings.w * 0.55) {
                        var ramp = flame_color(temperature, density);
                        // The emission ramp of the render settings replaces the
                        // blackbody colours when it is switched on.
                        if (look_emission_ramp_on()) {
                            ramp = look_emission_variable(temperature, density);
                        }
                        scattered = scattered
                            + transmittance
                                * alpha
                                * ramp
                                * (FIRE_GAIN * camera.settings.z * (0.18 + 0.82 * fire));
                    }
                }

                transmittance = transmittance * segment;
                if (transmittance < 0.008) {
                    break;
                }
            }
            t = t + step;
        }
    }

    var holdout_hit = false;
    let shapes_mode = i32(look.output_b.x + 0.5);
    if ((mode == 0u || mode == 8u) && solid_t > start && solid_t < end) {
        let point = origin + direction * solid_t;
        var mask = look.output_b.y;
        if (look.output_b.z > 0.5) {
            mask = 1.0 - mask;
        }
        if (shapes_mode == 1) {
            // Lit: the shapes keep their shade, scaled by the masking row.
            var shape_colour = solid_color(point, solid_normal(point));
            if (look.shade_a.y != 1.0) {
                shape_colour = shape_colour * look_shapes_shadow(solid_shadow(point));
            }
            scattered = scattered + transmittance * shape_colour * mask;
            transmittance = 0.0;
        } else if (shapes_mode == 2) {
            // Unlit: one flat colour.
            scattered = scattered + transmittance * vec3<f32>(0.5) * mask;
            transmittance = 0.0;
        } else if (shapes_mode == 3) {
            // Black: the shapes block the view.
            transmittance = 0.0;
        } else if (shapes_mode == 4) {
            // Holdout: the shapes leave a transparent hole.
            transmittance = 0.0;
            holdout_hit = true;
        }
    }

    let coverage = clamp(optical, 0.0, 1.0);
    var color = ground_color * transmittance + scattered;
    color = color * camera.settings.x;
    if (mode == 1u) {
        // Smoke density as plain grey, no ramp and no lighting.
        var value = clamp(data_density, 0.0, 1.0);
        let lo = look.output_c.w;
        let hi = look.output_d.x;
        if (lo != 0.0 || hi != 1.0) {
            value = clamp((value - lo) / max(hi - lo, 1.0e-4), 0.0, 1.0);
        }
        color = vec3<f32>(value);
    } else if (mode == 2u) {
        // Temperature straight through the fire ramp, no lighting.
        var heat = clamp(data_temperature / 4.0, 0.0, 1.0);
        let lo = look.output_d.w;
        let hi = look.output_e.x;
        if (lo != 0.0 || hi != 1.0) {
            heat = clamp((heat - lo) / max(hi - lo, 1.0e-4), 0.0, 1.0);
        }
        let span = select(620.0, 1200.0, look.look_extra.x > 0.5);
        color = look_ramp(300.0 + heat * span);
    } else if (mode == 3u) {
        let weight = max(optical, 1.0e-4);
        let speed = data_speed / weight;
        let scale = pass_velocity_scale();
        if (scale > 0.0) {
            // Direction as colour, brightness from the speed.
            let flow = data_velocity / weight;
            let strength = clamp(speed / scale, 0.0, 1.0);
            color = (vec3<f32>(0.5) + 0.5 * normalize(flow + vec3<f32>(1.0e-6))) * strength;
        } else {
            // Speed through the ramp, |scale| is the reference speed.
            let reference = max(-scale, 0.5);
            let place = clamp(speed / reference, 0.0, 1.0);
            color = select(
                look_ramp(300.0 + place * 620.0),
                look_ramp(700.0 + place * 4300.0),
                look.look_extra.x > 0.5,
            );
        }
    } else if (mode == 4u) {
        let weight = max(optical, 1.0e-4);
        let pressure = data_pressure / weight;
        let value = clamp(abs(pressure) / pass_pressure_scale(), 0.0, 1.0);
        let tint = 1.0 - smoothstep(0.0, 0.35, value);
        let warm = vec3<f32>(0.95, 0.32, 0.18);
        let cool = vec3<f32>(0.22, 0.45, 0.95);
        let side = select(cool, warm, pressure >= 0.0);
        color = mix(vec3<f32>(value), side, 0.55 * tint);
    } else if (mode == 5u) {
        color = vec3<f32>(1.0);
    } else if (mode == 6u) {
        let span = max(march_end - start, 1.0e-4);
        var depth = clamp((first_depth - start) / span, 0.0, 1.0);
        let lo = look.output_e.y;
        let hi = look.output_e.z;
        if (lo != 0.0 || hi != 100.0) {
            depth = clamp((depth - lo) / max(hi - lo, 1.0e-4), 0.0, 1.0);
        }
        color = vec3<f32>(1.0 - depth) * select(0.0, 1.0, first_depth < 1.0e8);
    } else if (mode == 10u) {
        // Fuel: the field through the Fuel tab range and colour.
        let weight = max(optical, 1.0e-4);
        var value = data_fuel / weight;
        let lo = look.fuel_b.x;
        let hi = look.fuel_b.y;
        if (lo != 0.0 || hi != 1.0) {
            value = clamp((value - lo) / max(hi - lo, 1.0e-4), 0.0, 1.0);
        }
        value = clamp(value, 0.0, 1.0);
        let tint = mix(vec3<f32>(1.0), vec3<f32>(look.fuel_c.r, look.fuel_c.g, look.fuel_c.b), 0.75);
        color = mix(look_background(direction), vec3<f32>(value) * tint, clamp(optical, 0.0, 1.0));
    } else if (mode == 11u) {
        let weight = max(optical, 1.0e-4);
        color = mix(look_background(direction), data_emission / weight, coverage);
    } else if (mode == 12u) {
        let weight = max(optical, 1.0e-4);
        let flow = data_velocity / weight;
        // Motion vector: X and Y of the flow, biased to 0.5, Z keeps the
        // depth component and A is coverage.
        color = mix(look_background(direction), vec3<f32>(0.5 + 0.5 * flow.x, 0.5 + 0.5 * flow.y, flow.z), coverage);
    } else if (mode == 13u) {
        let weight = max(optical, 1.0e-4);
        color = mix(look_background(direction), 0.5 + 0.5 * (data_normal / weight), coverage);
    } else if (mode == 14u) {
        let weight = max(optical, 1.0e-4);
        color = mix(look_background(direction), vec3<f32>(data_shadow / weight), coverage);
    } else if (mode == 15u) {
        let weight = max(optical, 1.0e-4);
        color = mix(look_background(direction), data_scatter / weight, coverage);
    }
    if (mode >= 1u && mode <= 4u) {
        // Data passes sit on the look background and stay opaque; only matte
        // and depth keep a transparent background.
        color = mix(look_background(direction), color, coverage);
    }
    var alpha = coverage;
    if (mode == 0u || mode == 8u) {
        alpha = hit_depth;
    } else if (mode <= 4u || mode == 9u || mode == 10u || mode >= 11u) {
        alpha = 1.0;
    }
    if (holdout_hit) {
        alpha = 0.0;
        color = vec3<f32>(0.0);
    }
    return vec4<f32>(color, alpha);
}

// The ambient occlusion of one sample: how much dense gas sits around it.
// One means no occlusion at all.
fn look_occlusion(point: vec3<f32>, density: f32, extent: f32) -> f32 {
    if (look.ao_a.x < 0.5 || density < 0.0) {
        return 1.0;
    }
    let reach = max(look.ao_a.z, 0.01) * extent * 0.05;
    let around = density_at(point + vec3<f32>(reach, 0.0, 0.0)) * 0.25
        + density_at(point - vec3<f32>(reach, 0.0, 0.0)) * 0.25
        + density_at(point + vec3<f32>(0.0, reach, 0.0)) * 0.25
        + density_at(point - vec3<f32>(0.0, reach, 0.0)) * 0.25;
    return 1.0 - clamp(look.ao_a.y, 0.0, 1.0) * clamp(around * 0.6, 0.0, 1.0);
}

// The scattering of one sample after the Scattering tab advanced rows.
fn look_scatter_power(base: f32, density: f32, point: vec3<f32>, extent: f32) -> f32 {
    var out = base;
    if (look.scatter_a.y > 0.0) {
        let reach = look.scatter_a.y * extent * 0.02;
        let around = density_at(point + vec3<f32>(reach, 0.0, 0.0)) * 0.25
            + density_at(point - vec3<f32>(reach, 0.0, 0.0)) * 0.25
            + density_at(point + vec3<f32>(0.0, reach, 0.0)) * 0.25
            + density_at(point - vec3<f32>(0.0, reach, 0.0)) * 0.25;
        out = out + around;
    }
    if (look.scatter_a.z > 0.0) {
        out = out * (1.0 - clamp(look.scatter_a.z * density, 0.0, 1.0));
    }
    return out;
}


