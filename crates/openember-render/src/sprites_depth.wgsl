//! Particle depth and coverage: one value per pixel for the volume raymarch.
//! Red holds the nearest particle distance, green holds the sprite shadow
//! strength, blue the nearest shadow-casting distance and alpha the coverage.
//! The blend takes the minimum distance and the maximum coverage.

struct SpriteParams {
    view_projection: mat4x4<f32>,
    eye: vec4<f32>,
    ramp: vec4<f32>,
    shape: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sprites: SpriteParams;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) depth: f32,
    // How dark this puff's cast shadow is; 0 when it casts no shadow.
    @location(2) shadow_strength: f32,
};

@vertex
fn vs_main(
    @location(0) corner: vec2<f32>,
    @location(1) at: vec4<f32>,
    @location(2) extra: vec4<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) mode: vec4<f32>,
) -> VertexOut {
    let radius = at.w;
    let to_eye = normalize(sprites.eye.xyz - at.xyz);
    var up = vec3<f32>(0.0, 1.0, 0.0);
    if (abs(dot(to_eye, up)) > 0.99) {
        up = vec3<f32>(0.0, 0.0, 1.0);
    }
    let side = normalize(cross(up, to_eye));
    let lift = cross(to_eye, side);
    let centre = at.xyz + (side * corner.x + lift * corner.y) * radius;
    var output: VertexOut;
    output.position = sprites.view_projection * vec4<f32>(centre, 1.0);
    output.local = corner;
    output.depth = length(at.xyz - sprites.eye.xyz);
    output.shadow_strength = select(0.0, clamp(mode.w, 0.0, 1.0), mode.z > 0.5);
    return output;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let radius = length(input.local);
    if (radius > 1.0) {
        discard;
    }
    // Red is the nearest particle depth for volume occlusion, green carries
    // the shadow strength (the blend keeps the minimum, so the strongest
    // shadow wins), blue is the nearest shadow-casting particle depth for the
    // light pass, and alpha is the soft coverage of the puff.
    let soft = clamp(1.0 - radius, 0.0, 1.0);
    let casting = input.shadow_strength > 0.0;
    let shadow_depth = select(10000.0, input.depth, casting);
    let shadow_amount = select(0.0, soft * input.shadow_strength, casting);
    return vec4<f32>(input.depth, 1.0 - shadow_amount, shadow_depth, soft);
}
