//! Depth of field, bloom add, tone curve and ordered dither to an sRGB target.

@group(0) @binding(0) var hdr: texture_2d<f32>;
@group(0) @binding(1) var bloom_half: texture_2d<f32>;
@group(0) @binding(2) var bloom_quarter: texture_2d<f32>;
@group(0) @binding(3) var hdr_sampler: sampler;

struct Params {
    // exposure stops, white point, bloom strength, curve (0 aces, 1 filmic, 2 linear)
    value: vec4<f32>,
    // gamma, focus distance, blur amount, quality (0 low, 1 high)
    extra: vec4<f32>,
    // pass id, contrast, curve on, unused
    stage: vec4<f32>,
    // first two curve points, (x0, y0, x1, y1)
    curve_a: vec4<f32>,
    // last two curve points, (x2, y2, x3, y3)
    curve_b: vec4<f32>,
    // vibrance, brightness, saturation, swizzle
    grade: vec4<f32>,
    // vignette width, offset, roundness, intensity
    vignette: vec4<f32>,
    // dither strength, style, pixel size, quantize levels
    style: vec4<f32>,
    // alpha blend, emissive alpha, invert alpha, unused
    output: vec4<f32>,
    // the size of the frame in pixels, unused
    size: vec4<f32>,
};

@group(0) @binding(4) var<uniform> params: Params;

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

// Stephen Hill's fitted ACES RRT and ODT.
const ACES_INPUT = mat3x3<f32>(
    vec3<f32>(0.59719, 0.07600, 0.02840),
    vec3<f32>(0.35458, 0.90834, 0.13383),
    vec3<f32>(0.04823, 0.01566, 0.83777),
);
const ACES_OUTPUT = mat3x3<f32>(
    vec3<f32>(1.60475, -0.10208, -0.00327),
    vec3<f32>(-0.53108, 1.10813, -0.00605),
    vec3<f32>(-0.07367, -0.07276, 1.07602),
);

fn rrt_odt_fit(v: vec3<f32>) -> vec3<f32> {
    let a = v * (v + 0.0245786) - 0.000090537;
    let b = v * (0.983729 * v + 0.4329510) + 0.238081;
    return a / b;
}

fn aces_fitted(color: vec3<f32>) -> vec3<f32> {
    let input = ACES_INPUT * color;
    return clamp(ACES_OUTPUT * rrt_odt_fit(input), vec3<f32>(0.0), vec3<f32>(1.0));
}

// The filmic curve of the look, the same as `LookSettings::grade`.
fn filmic(color: vec3<f32>) -> vec3<f32> {
    let x = max(color - vec3<f32>(0.004), vec3<f32>(0.0));
    return clamp(
        (x * (6.2 * x + 0.5)) / (x * (6.2 * x + 1.7) + 0.06),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}

// The four point tone curve. It eases out of each point and into the next,
// so the reach is smooth instead of a straight line, and the ends are held.
fn tone_curve(x: f32) -> f32 {
    var points = array<vec2<f32>, 4>(
        params.curve_a.xy,
        params.curve_a.zw,
        params.curve_b.xy,
        params.curve_b.zw,
    );
    let at = clamp(x, 0.0, 1.0);
    if (at <= points[0].x) {
        return points[0].y;
    }
    for (var i = 1u; i < 4u; i = i + 1u) {
        if (at <= points[i].x) {
            let span = points[i].x - points[i - 1u].x;
            if (span <= 0.0) {
                return points[i].y;
            }
            let t = (at - points[i - 1u].x) / span;
            let eased = t * t * (3.0 - 2.0 * t);
            return mix(points[i - 1u].y, points[i].y, eased);
        }
    }
    return points[3].y;
}

// 4x4 Bayer matrix, used to hide banding in the dark gradient.
fn bayer(position: vec2<f32>) -> f32 {
    var table = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    let pixel = vec2<u32>(position) % 4u;
    return table[pixel.x + pixel.y * 4u] / 16.0;
}

// A ring of taps whose radius grows with the distance from the focus, so the
// near object stays sharp at its focus distance.
fn depth_of_field(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let radius = clamp(abs(depth - params.extra.y) * params.extra.z, 0.0, 1.0) * 0.014;
    if (radius < 0.0006) {
        return textureSampleLevel(hdr, hdr_sampler, uv, 0.0).rgb;
    }
    let taps = select(8u, 12u, params.extra.w > 0.5);
    var sum = textureSampleLevel(hdr, hdr_sampler, uv, 0.0).rgb;
    var weight = 1.0;
    for (var i = 0u; i < taps; i = i + 1u) {
        let angle = f32(i) * 6.2831853 / f32(taps);
        let offset = vec2<f32>(cos(angle), sin(angle)) * radius;
        sum = sum + textureSampleLevel(hdr, hdr_sampler, uv + offset, 0.0).rgb;
        weight = weight + 1.0;
    }
    return sum / weight;
}


// The channels in the order the swizzle row picks.
fn swizzled(color: vec3<f32>, order: u32) -> vec3<f32> {
    if (order == 1u) {
        return color.rbg;
    } else if (order == 2u) {
        return color.grb;
    } else if (order == 3u) {
        return color.gbr;
    } else if (order == 4u) {
        return color.brg;
    } else if (order == 5u) {
        return color.bgr;
    }
    return color;
}

// Saturation and vibrance: vibrance pushes the dull colours more than the
// bright ones, which keeps a fire from clipping.
fn saturated(color: vec3<f32>, saturation: f32, vibrance: f32) -> vec3<f32> {
    var out = color;
    if (saturation != 1.0) {
        let luma = dot(out, vec3<f32>(0.2126, 0.7152, 0.0722));
        out = mix(vec3<f32>(luma), out, saturation);
    }
    if (vibrance != 0.0) {
        let peak = max(out.r, max(out.g, out.b));
        let low = min(out.r, min(out.g, out.b));
        let plain = peak - low;
        let luma = dot(out, vec3<f32>(0.2126, 0.7152, 0.0722));
        out = mix(vec3<f32>(luma), out, 1.0 + vibrance * (1.0 - clamp(plain, 0.0, 1.0)));
    }
    return out;
}

// A dark border whose reach follows the width, the offset and the roundness.
fn vignette_at(uv: vec2<f32>) -> f32 {
    if (params.vignette.w <= 0.0) {
        return 1.0;
    }
    let centred = (uv - vec2<f32>(0.5)) * 2.0;
    let shaped = vec2<f32>(centred.x, centred.y * max(params.vignette.z, 0.05));
    let reach = clamp(length(shaped) - params.vignette.y, 0.0, 1.0);
    let width = max(params.vignette.x, 0.01);
    return 1.0 - params.vignette.w * smoothstep(0.0, width, reach);
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let sample = textureSampleLevel(hdr, hdr_sampler, input.uv, 0.0);
    // A data pass skips exposure, curve and bloom. Matte and depth keep a
    // transparent background; density, temperature, velocity and pressure are
    // already opaque. Isosurface (7) and shaded (8) are look passes, so they
    // take the same exposure and curve as beauty. The v0.46.0 AOV passes
    // (11 through 15) are data passes too and stay linear.
    if ((params.stage.x > 0.5 && params.stage.x < 6.5) || params.stage.x > 10.5) {
        let keep_alpha = select(1.0, clamp(sample.a, 0.0, 1.0), params.stage.x > 4.5);
        return vec4<f32>(clamp(sample.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), keep_alpha);
    }
    // Pixelized style reads the middle of a block, so the image breaks into
    // flat squares before the grade.
    var uv = input.uv;
    if (params.style.y == 1.0) {
        let size = max(params.style.z, 1.0);
        let block = (floor(input.position.xy / size) + vec2<f32>(0.5)) * size;
        uv = block / params.size.xy;
    }
    var hdr_color = sample.rgb;
    if (params.style.y == 1.0) {
        hdr_color = textureSampleLevel(hdr, hdr_sampler, uv, 0.0).rgb;
    }
    if (params.extra.z > 0.0) {
        hdr_color = depth_of_field(uv, sample.a);
    }
    // A cheap rotating 5-tap edge-aware filter on the accumulated linear
    // image: it cleans the last residual grain without touching edges.
    if (params.stage.w > 0.5 && params.style.y != 1.0) {
        let texel = 1.0 / max(params.size.xy, vec2<f32>(1.0));
        let center_luma = max(dot(hdr_color, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-4);
        var sum = hdr_color;
        var total = 1.0;
        var taps = array<vec2<f32>, 4>(
            vec2<f32>(1.0, 0.0),
            vec2<f32>(0.0, 1.0),
            vec2<f32>(-1.0, 0.0),
            vec2<f32>(0.0, -1.0),
        );
        for (var k = 0u; k < 4u; k = k + 1u) {
            let tap = textureSampleLevel(hdr, hdr_sampler, uv + taps[k] * texel * 1.15, 0.0).rgb;
            let luma = max(dot(tap, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-4);
            let edge = exp(-abs(luma - center_luma) / (0.08 * max(center_luma, 1.0)));
            let weight = 0.35 + 0.65 * edge;
            sum = sum + tap * weight;
            total = total + weight;
        }
        hdr_color = sum / total;
    }
    let half = textureSampleLevel(bloom_half, hdr_sampler, input.uv, 0.0).rgb;
    let quarter = textureSampleLevel(bloom_quarter, hdr_sampler, input.uv, 0.0).rgb;
    let bloom = half * 0.65 + quarter * 0.35;

    var color = (hdr_color + bloom * params.value.z) * exp2(params.value.x);
    color = color / params.value.y;

    var mapped = aces_fitted(color) / aces_fitted(vec3<f32>(1.0));
    if (params.value.w > 2.5) {
        // Reinhard: one simple curve that rolls every highlight towards white.
        mapped = clamp(color / (vec3<f32>(1.0) + color), vec3<f32>(0.0), vec3<f32>(1.0));
        mapped = mapped / (vec3<f32>(1.0) / vec3<f32>(2.0));
    } else if (params.value.w > 1.5) {
        mapped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (params.value.w > 0.5) {
        mapped = filmic(color);
    }
    // Contrast around the middle grey, then the four point curve.
    if (params.stage.y != 1.0) {
        mapped = clamp((mapped - vec3<f32>(0.5)) * params.stage.y + vec3<f32>(0.5), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    if (params.stage.z > 0.5) {
        mapped = vec3<f32>(tone_curve(mapped.r), tone_curve(mapped.g), tone_curve(mapped.b));
    }
    // The target is sRGB, so gamma 2.2 is the identity here.
    let exponent = max(params.extra.x, 0.1) / 2.2;
    mapped = pow(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(exponent));
    // The scene grade: saturation, vibrance, brightness, then the channels the
    // swizzle row picks.
    if (params.grade.x != 0.0 || params.grade.z != 1.0) {
        mapped = saturated(mapped, params.grade.z, params.grade.x);
    }
    if (params.grade.y != 1.0) {
        mapped = clamp(mapped * params.grade.y, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    if (params.grade.w > 0.5) {
        mapped = swizzled(mapped, u32(params.grade.w));
    }
    // A quantized style keeps a few levels per channel, and an edge style keeps
    // the outline of the image.
    if (params.style.y == 3.0) {
        let levels = max(params.style.w, 2.0);
        mapped = floor(mapped * levels + vec3<f32>(0.5)) / levels;
    } else if (params.style.y == 2.0) {
        let step = 1.0 / max(params.size.x, 1.0);
        let left = textureSampleLevel(hdr, hdr_sampler, uv - vec2<f32>(step, 0.0), 0.0).rgb;
        let right = textureSampleLevel(hdr, hdr_sampler, uv + vec2<f32>(step, 0.0), 0.0).rgb;
        let up = textureSampleLevel(hdr, hdr_sampler, uv - vec2<f32>(0.0, step), 0.0).rgb;
        let down = textureSampleLevel(hdr, hdr_sampler, uv + vec2<f32>(0.0, step), 0.0).rgb;
        let edge = length(right - left) + length(down - up);
        mapped = mapped * mix(1.0, 0.35, clamp(edge * 1.6, 0.0, 1.0));
    }
    mapped = mapped * vignette_at(uv);
    let dither = (bayer(input.position.xy) - 0.5) * (1.0 / 255.0) * (1.0 + params.style.x);
    mapped = clamp(mapped + vec3<f32>(dither), vec3<f32>(0.0), vec3<f32>(1.0));
    // 0.55.1 filmic highlight rolloff: a soft knee at 0.92 sends the hottest
    // highlight towards 0.994 (253 of 255) asymptotically, so a white core
    // stays near white and never clips.
    let knee = vec3<f32>(0.92);
    let span = vec3<f32>(0.074);
    mapped = select(mapped, knee + span * tanh((mapped - knee) / span), mapped > knee);
    // Alpha: the emissive modes put the fire into the alpha, the invert row
    // flips it, and a straight alpha target divides the colour out.
    // Alpha blending mode: 0 opaque, 1 alpha, 2 straight alpha. The emissive
    // alpha mode picks the channel (0 max channel, 1 luminance).
    var alpha = 1.0;
    var out = mapped;
    if (params.output.x > 0.5) {
        if (params.output.y > 0.5) {
            alpha = dot(mapped, vec3<f32>(0.2126, 0.7152, 0.0722));
        } else {
            alpha = max(mapped.r, max(mapped.g, mapped.b));
        }
        if (params.output.z > 0.5) {
            alpha = 1.0 - alpha;
        }
        if (params.output.x > 1.5 && alpha > 0.0001) {
            out = out / max(alpha, 0.0001);
        }
    } else if (params.output.z > 0.5) {
        alpha = 0.0;
    }
    return vec4<f32>(out, alpha);
}
