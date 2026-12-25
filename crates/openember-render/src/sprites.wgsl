//! Particle sprites: camera-facing quads with a soft round falloff, added on
//! top of the volume. A sprite that sits behind smoke is dimmed by a short
//! march through the density field from the camera to the sprite.

struct SpriteParams {
    // Projection times view of the frame.
    view_projection: mat4x4<f32>,
    // Eye position, then the box cell size.
    eye: vec4<f32>,
    // Ramp scale for the look block, then the size scale of the panel.
    ramp: vec4<f32>,
    // Roundness, sharpness, grid cells on the longest axis, unused.
    shape: vec4<f32>,
    // Volume bounds, so the march can clip to the box.
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sprites: SpriteParams;
@group(0) @binding(1) var density_volume: texture_3d<f32>;
@group(0) @binding(2) var volume_sampler: sampler;
@group(0) @binding(6) var<uniform> look: Look;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    // Local place in the quad, -1 to 1 on both axes.
    @location(0) local: vec2<f32>,
    // Colour from the look ramp, then the brightness and the smoke in front.
    @location(1) colour: vec4<f32>,
    // Roundness and sharpness of this sprite's emitter.
    @location(2) style: vec2<f32>,
    // Colour over life and opacity over life.
    @location(3) tint: vec4<f32>,
    // Blend mode code.
    @location(4) blend: vec4<f32>,
};

// Transmittance through the smoke between the eye and a point. Ten steps, so a
// sprite behind a thick plume fades out and one in front of it stays bright.
fn smoke_in_front(point: vec3<f32>) -> f32 {
    let low = sprites.bounds_min.xyz;
    let high = sprites.bounds_max.xyz;
    let eye = sprites.eye.xyz;
    let span = point - eye;
    let reach = max(length(span), 1.0e-4);
    let direction = span / reach;
    // Clip the segment to the box.
    let safe = abs(direction) < vec3<f32>(1.0e-6);
    let inverse = 1.0 / select(direction, vec3<f32>(1.0e-6), safe);
    let t0 = (low - eye) * inverse;
    let t1 = (high - eye) * inverse;
    let near = max(max(min(t0.x, t1.x), min(t0.y, t1.y)), min(t0.z, t1.z));
    let far = min(min(max(t0.x, t1.x), max(t0.y, t1.y)), max(t0.z, t1.z));
    let start = max(near, 0.0);
    let end = clamp(far, 0.0, reach);
    if (end <= start) {
        return 1.0;
    }
    let cells = max(sprites.shape.z, 1.0);
    let step = (end - start) / 10.0;
    var optical = 0.0;
    for (var i = 0; i < 10; i = i + 1) {
        let at = eye + direction * (start + step * (f32(i) + 0.5));
        let uvw = (at - low) / (high - low);
        let inside = all(uvw >= vec3<f32>(0.0)) && all(uvw <= vec3<f32>(1.0));
        if (inside) {
            let cell = uvw * cells;
            let clamp_cell = clamp(cell, vec3<f32>(0.0), vec3<f32>(cells - 1.0));
            optical = optical + textureLoad(density_volume, vec3<i32>(clamp_cell), 0).r * step;
        }
    }
    return exp(-optical * 24.0);
}

@vertex
fn vs_main(
    @location(0) corner: vec2<f32>,
    @location(1) at: vec4<f32>,
    @location(2) extra: vec4<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) mode: vec4<f32>,
) -> VertexOut {
    let radius = at.w;
    // Face the camera: build the quad across the view direction.
    let to_eye = normalize(sprites.eye.xyz - at.xyz);
    var up = vec3<f32>(0.0, 1.0, 0.0);
    if (abs(dot(to_eye, up)) > 0.99) {
        up = vec3<f32>(0.0, 0.0, 1.0);
    }
    let side = normalize(cross(up, to_eye));
    let lift = cross(to_eye, side);
    let centre = at.xyz + (side * corner.x + lift * corner.y) * radius;
    let life = clamp(extra.x, 0.0, 1.0);
    // The same ramp the volume reads: a temperature ramp wants kelvin, the
    // others want the value scaled to the ramp.
    var ramp_at = life * sprites.ramp.x;
    if (look.look_extra.x > 0.5) {
        // Blackbody ramp reads kelvin. A temperature sprite spans the same
        // 300 to 1500 K as the volume; other channels spread over 700 to 5000 K.
        if (u32(sprites.shape.w + 0.5) == 0u) {
            ramp_at = 300.0 + life * 1200.0;
        } else {
            ramp_at = 700.0 + clamp(life, 0.0, 1.0) * 4300.0;
        }
    } else if (u32(sprites.shape.w + 0.5) == 0u) {
        ramp_at = 300.0 + life * 620.0;
    }
    let ramp = look_ramp(ramp_at);
    let front = smoke_in_front(at.xyz);
    // The Render node rows: particles on or off, and the volume hiding them.
    var show = 1.0;
    if (look.output_c.z < 0.5) {
        show = 0.0;
    }
    if (look.output_b.w > 0.5) {
        // The particles fade out where the smoke in front is thick.
        show = show * smoothstep(0.5, 0.95, front);
    }
    // The particle colour over life multiplies the sprite brightness. The
    // ramp still gives an uncoloured sprite its hue when the tint is white.
    var tint_rgb = clamp(tint.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    if (tint_rgb.x > 0.999 && tint_rgb.y > 0.999 && tint_rgb.z > 0.999) {
        tint_rgb = ramp;
    }
    var colour = tint_rgb * max(extra.y, 0.0) * front * show;
    let alpha = clamp(tint.a, 0.0, 1.0) * front * show;
    // The Lighting switch: a lit puff catches the key, ambient and point
    // lights, so it reads as a shaded body and lights the smoke around it.
    // An unlit puff keeps its flat emissive glow.
    if (mode.y > 0.5) {
        let to_light = normalize(sprites.ramp.yzw);
        let normal = normalize(sprites.eye.xyz - at.xyz);
        let lambert = max(dot(normal, to_light), 0.0);
        let center = (sprites.bounds_min.xyz + sprites.bounds_max.xyz) * 0.5;
        let extent = length(sprites.bounds_max.xyz - sprites.bounds_min.xyz);
        let lights = look_ambient()
            + look_key() * (0.35 + 0.65 * lambert)
            + look_light_at(at.xyz, center, extent);
        colour = colour * (lights + vec3<f32>(0.05));
    }
    var output: VertexOut;
    output.position = sprites.view_projection * vec4<f32>(centre, 1.0);
    output.local = corner;
    output.colour = vec4<f32>(colour, alpha);
    // The falloff shape belongs to the emitter that made this sprite.
    output.style = vec2<f32>(clamp(extra.z, 0.0, 1.0), clamp(extra.w, 0.0, 1.0));
    output.tint = vec4<f32>(tint_rgb, alpha);
    output.blend = mode;
    return output;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    // A round puff with a soft edge. Roundness squares the mask off, sharpness
    // tightens the falloff.
    let round = input.style.x;
    let sharp = input.style.y;
    let square = max(abs(input.local.x), abs(input.local.y));
    let circle = length(input.local);
    let radius = mix(square, circle, round);
    let soft = pow(clamp(1.0 - radius, 0.0, 1.0), mix(1.0, 4.0, sharp));
    if (soft <= 0.0) {
        discard;
    }
    // Translucent blends use the alpha; additive blends add the colour.
    let mode = input.blend.x;
    if (mode < 0.5) {
        return vec4<f32>(input.colour.rgb * soft, input.colour.a * soft);
    }
    return vec4<f32>(input.colour.rgb * soft * input.colour.a, input.colour.a * soft);
}
