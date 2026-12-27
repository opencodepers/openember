//! Ground contact shadow prepass and a separable blur.

struct Camera {
    inverse_view_projection: mat4x4<f32>,
    camera_position: vec4<f32>,
    grid_size: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
    light_direction: vec4<f32>,
    settings: vec4<f32>,
    misc: vec4<f32>,
    // primary steps, shadow steps, ground steps, blur radius
    quality: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var density_volume: texture_3d<f32>;
@group(0) @binding(2) var volume_sampler: sampler;
// The same look block the raymarch uses, so the processing nodes apply here.
@group(0) @binding(3) var<uniform> look: Look;
@group(0) @binding(4) var particle_depth: texture_2d<f32>;

const NEAR_PLANE: f32 = 0.02;

fn volume_uvw(position: vec3<f32>) -> vec3<f32> {
    return (position - camera.bounds_min.xyz)
        / (camera.bounds_max.xyz - camera.bounds_min.xyz);
}

// The raw density at a point in the volume's own space.
fn read_density(point: vec3<f32>) -> f32 {
    return textureSampleLevel(density_volume, volume_sampler, volume_uvw(point), 0.0).r;
}

// The density after the processing nodes. Shadow rays use one tap, because the
// map is blurred after it is drawn and the extra taps buy nothing here.
fn sample_density(position: vec3<f32>) -> f32 {
    let point = look_volume_point(position);
    if (!look_blur_on()) {
        return look_remap(read_density(point));
    }
    let reach = look.blur.x * camera.grid_size.w;
    var total = read_density(point);
    var weight = 1.0;
    total = total
        + read_density(point + vec3<f32>(reach, 0.0, 0.0))
        + read_density(point - vec3<f32>(reach, 0.0, 0.0))
        + read_density(point + vec3<f32>(0.0, reach, 0.0))
        + read_density(point - vec3<f32>(0.0, reach, 0.0))
        + read_density(point + vec3<f32>(0.0, 0.0, reach))
        + read_density(point - vec3<f32>(0.0, 0.0, reach));
    weight = weight + 6.0;
    return look_remap(total / weight);
}

fn ground_shadow(position: vec3<f32>) -> f32 {
    let light = normalize(camera.light_direction.xyz);
    let steps = i32(camera.quality.z);
    let step_length = length(camera.bounds_max.xyz - camera.bounds_min.xyz) / f32(steps);
    var point = position + light * step_length * 0.5;
    var optical = 0.0;
    for (var i = 0; i < steps; i = i + 1) {
        if (any(point < camera.bounds_min.xyz) || any(point > camera.bounds_max.xyz)) {
            break;
        }
        optical = optical + sample_density(point);
        point = point + light * step_length;
    }
    return exp(-optical * step_length * camera.settings.y);
}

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

@fragment
fn fs_shadow(input: VertexOutput) -> @location(0) vec4<f32> {
    var ndc = vec2<f32>(input.uv.x * 2.0 - 1.0, 1.0 - input.uv.y * 2.0);
    let world = camera.inverse_view_projection * vec4<f32>(ndc, 1.0, 1.0);
    let origin = camera.camera_position.xyz;
    let direction = normalize(world.xyz / world.w - origin);
    let bounds_min = camera.bounds_min.xyz;
    let bounds_max = camera.bounds_max.xyz;
    var shadow = 1.0;
    if (abs(direction.y) > 1.0e-4) {
        let plane_t = (bounds_min.y - origin.y) / direction.y;
        if (plane_t > NEAR_PLANE) {
            let point = origin + direction * plane_t;
            if (point.x >= bounds_min.x - 8.0
                && point.x <= bounds_max.x + 8.0
                && point.z >= bounds_min.z - 8.0
                && point.z <= bounds_max.z + 8.0)
            {
                shadow = ground_shadow(point + vec3<f32>(0.0, 0.001, 0.0));
            }
            // Sprite shadows: a shadow-casting puff in front of the ground
            // point blocks part of the key light in this light pass.
            let particle = textureSampleLevel(particle_depth, volume_sampler, input.uv, 0.0);
            let ground_distance = length(point - origin);
            let particle_shadow = clamp(1.0 - particle.g, 0.0, 1.0);
            if (particle.b < 9000.0 && particle_shadow > 0.01 && particle.b < ground_distance - 0.02) {
                shadow = shadow * (1.0 - 0.85 * particle_shadow);
            }
        }
    }
    return vec4<f32>(shadow, 0.0, 0.0, 1.0);
}

struct Blur {
    axis: vec4<f32>,
};

@group(0) @binding(0) var<uniform> blur: Blur;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var blur_sampler: sampler;

@fragment
fn fs_blur(input: VertexOutput) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let direction = blur.axis.xy;
    var value = textureSampleLevel(source, blur_sampler, uv, 0.0).r * 0.40;
    value = value + textureSampleLevel(source, blur_sampler, uv + direction, 0.0).r * 0.24;
    value = value + textureSampleLevel(source, blur_sampler, uv - direction, 0.0).r * 0.24;
    value = value + textureSampleLevel(source, blur_sampler, uv + direction * 2.0, 0.0).r * 0.06;
    value = value + textureSampleLevel(source, blur_sampler, uv - direction * 2.0, 0.0).r * 0.06;
    return vec4<f32>(value, 0.0, 0.0, 1.0);
}
