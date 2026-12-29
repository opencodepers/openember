//! The graded look, shared by the raymarch and the tone pass.
//!
//! The block is written from `LookSettings::pack`, 19 `vec4`s in this order.

struct Look {
    // enabled, tonemap (0 aces, 1 filmic), background (0 flat, 1 gradient), quality
    flags: vec4<f32>,
    // exposure, gamma, bloom strength, bloom threshold
    grade: vec4<f32>,
    // focus distance, blur amount, unused, unused
    dof: vec4<f32>,
    top: vec4<f32>,
    bottom: vec4<f32>,
    // position.xyz, radius
    light_pos: array<vec4<f32>, 8>,
    // colour.xyz, strength
    light_color: array<vec4<f32>, 8>,
    // kelvin, r, g, b
    ramp: array<vec4<f32>, 4>,
    // pass id, velocity scale, pressure scale, unused
    pass_info: vec4<f32>,
    // isosurface threshold, shaded light gain, ramp source, ramp scale
    pass_extra: vec4<f32>,
    // key light colour, strength
    key: vec4<f32>,
    // ambient light colour, strength
    ambient: vec4<f32>,
    // sky top colour, strength
    sky_top: vec4<f32>,
    // sky horizon colour, grain
    sky_horizon: vec4<f32>,
    // sky bottom colour, stars
    sky_bottom: vec4<f32>,
    // ground on, height, roughness, soft edge
    ground: vec4<f32>,
    // ground colour, receives shadows
    ground_color: vec4<f32>,
    // shade albedo, march steps
    shade_color: vec4<f32>,
    // scatter, shadow density, emission scale, shade on
    shade: vec4<f32>,
    // jitter on, unused, unused, unused
    shade_extra: vec4<f32>,
    // blur radius in cells, blur passes, blur on, unused
    blur: vec4<f32>,
    // remap low, remap high, remap curve, remap clamp
    remap: vec4<f32>,
    // volume position, transform on
    xform_pos: vec4<f32>,
    // volume rotation in radians, unused
    xform_rot: vec4<f32>,
    // volume scale, unused
    xform_scale: vec4<f32>,
    // emission ramp on, source (0 temperature, 1 density), unused, unused
    emit: vec4<f32>,
    // r, g, b, position
    emit_colour: array<vec4<f32>, 4>,
    // vibrance, brightness, saturation, swizzle
    scene_grade: vec4<f32>,
    // vignette width, offset, roundness, intensity
    vignette: vec4<f32>,
    // dither strength, style, pixel size, quantize levels
    frame_style: vec4<f32>,
    // bloom radius, alpha blend, emissive alpha, invert alpha
    output_a: vec4<f32>,
    // shapes rendering, shapes masking, invert shapes alpha, volume hides particles
    output_b: vec4<f32>,
    // particles hide volume, draw volume, draw particles, smoke range min
    output_c: vec4<f32>,
    // smoke range max, flames range min, flames range max, temperature range min
    output_d: vec4<f32>,
    // temperature range max, depth min, depth max, motion vector outer blur
    output_e: vec4<f32>,
    // motion vector inner blur, unused, unused, unused
    output_f: vec4<f32>,
    // volumetric shadow intensity, shapes shadow intensity, shadow density clamp, smoke shadow density
    shade_a: vec4<f32>,
    // smoke shadow intensity, unused, unused, unused
    shade_b: vec4<f32>,
    // flames contribution, scattering radius, scattering occlusion, shadow softness
    scatter_a: vec4<f32>,
    // cloud powder, unused, unused, unused
    scatter_b: vec4<f32>,
    // ao active, ao intensity, ao radius, ao direct scale
    ao_a: vec4<f32>,
    // ao direct max, ao emissive scale, ao emissive max, unused
    ao_b: vec4<f32>,
    // ao tint, unused
    ao_tint: vec4<f32>,
    // draw flames, remap min, remap max, remap ramp
    flames_a: vec4<f32>,
    // remap clamp, shaping by flames, shaping by density, flames coloring
    flames_b: vec4<f32>,
    // flames colour, translucent on
    flames_colour: vec4<f32>,
    // translucent level, translucent width, flames min limit, flames density scale
    flames_c: vec4<f32>,
    // flames opacity, unused, unused, unused
    flames_d: vec4<f32>,
    // draw smoke, remap by temperature, remap min, remap max
    smoke_a: vec4<f32>,
    // remap ramp, smoke coloring, smoke colour r, smoke colour g
    smoke_b: vec4<f32>,
    // smoke colour b, unused, unused, unused
    smoke_colour: vec4<f32>,
    // smoke min limit, smoke density clamp, smoke density scale, unused
    smoke_c: vec4<f32>,
    // padding that closes the 0.14.0 block at 292 floats
    smoke_pad: vec4<f32>,
    // spot on, position xyz in metres from the box centre
    spot_pos: vec4<f32>,
    // spot colour rgb, intensity
    spot_colour: vec4<f32>,
    // azimuth, elevation, cone angle, direction mode (0 target, 1 angle)
    spot_angles: vec4<f32>,
    // target xyz in metres, unused
    spot_target: vec4<f32>,
    // colour node rgb, on
    shade_tint: vec4<f32>,
    // camera look-at xyz in metres, on
    camera_look: vec4<f32>,
    // spot penumbra angle, bulb size, camera fov, camera coordinate space
    spot_extra: vec4<f32>,
    // camera position xyz, camera radius
    camera_pos: vec4<f32>,
    // camera yaw, camera pitch, unused, unused
    camera_angles: vec4<f32>,
    // render fuel, fuel min limit, fuel density scale, motion blur
    fuel_a: vec4<f32>,
    // fuel pass range min, fuel pass range max, unused, unused
    fuel_b: vec4<f32>,
    // fuel colour rgb, unused
    fuel_c: vec4<f32>,
    // blackbody ramp on, unused, unused, unused
    look_extra: vec4<f32>,
    // soot albedo rgb, soot strength
    soot: vec4<f32>,
    // multiple scattering, unused, unused, unused
    shade_ms: vec4<f32>,
    // stage on, ground on, ground roughness, contact shadow
    stage_a: vec4<f32>,
    // ground colour rgb, environment strength
    stage_ground: vec4<f32>,
    // rim direction xyz, rim on
    rim_dir: vec4<f32>,
    // rim colour rgb, rim intensity
    rim_colour: vec4<f32>,
    // detail strength, frequency scale, animation speed, interior erosion
    detail: vec4<f32>,
    // 0.32.0 split volume processing: post mode, motion blur, smoke style, temperature style
    vp_blur_a: vec4<f32>,
    // fuel style, flames style, sharpen smoke, sharpen temperature
    vp_blur_b: vec4<f32>,
    // sharpen flames, sharpen fuel, sharpen colors, dilate smoke
    vp_sharpen: vec4<f32>,
    // dilate temperature, dilate flames, dilate fuel, dilate colored smoke
    vp_dilate_a: vec4<f32>,
    // dilate softness, mod active, mod source, mod target
    vp_dilate_b: vec4<f32>,
    // mod operator, mod interpolation, mod masking source, source range min
    vp_mod_a: vec4<f32>,
    // source range max, target range min, target range max, curve point 0
    vp_mod_b: vec4<f32>,
    // curve points 1, 2, 3, masking range min
    vp_mod_curve: vec4<f32>,
    // masking range max, noise scale, noise speed, noise position x
    vp_mod_curve_b: vec4<f32>,
    // noise position y, noise position z, noise lacunarity, noise gain
    vp_noise_a: vec4<f32>,
    // constant, noise seed, noise octaves, slice on
    vp_noise_b: vec4<f32>,
    // slice offset, slice width, slice ramp, slice axis
    vp_slice: vec4<f32>,
    // 0.37.0: self shadow steps, shutter angle, motion samples, volume light count
    vol_meta: vec4<f32>,
    // four volumetric lights, four vec4s each: position+type, direction+intensity,
    // colour+falloff, angle+shadow density
    vol_light: array<vec4<f32>, 16>,
    // 0.46.0: self-shadow reach, temperature stop count, density stop count, unused
    v046: vec4<f32>,
    // variable emission ramp over temperature: 8 stops, rgb+intensity then position
    emit_temp: array<vec4<f32>, 16>,
    // variable emission ramp over density: 8 stops, rgb+intensity then position
    emit_dens: array<vec4<f32>, 16>,
    // 0.52.0 physical fire: model, fuel burn rate, soot density, soot emission
    fire_a: vec4<f32>,
    // blue emission, blue temperature, temperature min K, temperature max K
    fire_b: vec4<f32>,
    // detail warp in cells, unused, unused, unused
    fire_c: vec4<f32>,
    // scene on, checker contrast, checker size in metres, fog density
    scene_a: vec4<f32>,
    // first checker colour rgb, horizon softness
    scene_b: vec4<f32>,
    // second checker colour rgb, sun shadow strength
    scene_c: vec4<f32>,
};

// True runs the light march, so the smoke casts shadows on itself.
fn look_shadows_on() -> bool {
    return look.dof.z > 0.5;
}

// How dark the shadow side goes, 0 for no shadow und 1 for the full march.
fn look_shadow_strength() -> f32 {
    return clamp(look.dof.w, 0.0, 1.0);
}

// True lets the smoke shadow the smoke inside the volume.
fn look_self_shadow_on() -> bool {
    return look.shade_extra.y > 0.5;
}

// How dark the self shadow goes.
fn look_self_shadow_strength() -> f32 {
    return clamp(look.shade_extra.z, 0.0, 1.0);
}

// Extra absorption per metre on the light march.
fn look_absorption() -> f32 {
    return max(look.shade_extra.w, 0.0);
}

// True lets the smoke scatter the key light.
fn look_scatter_on() -> bool {
    return look.xform_rot.w > 0.5;
}

// Multiplier on the scattered light of a sample.
fn look_scatter_amount() -> f32 {
    return max(look.xform_scale.w, 0.0);
}

// Moves a shading term towards one by `strength`. A strength of one keeps the
// value exactly as the march left it.
fn look_towards_one(term: f32, strength: f32) -> f32 {
    let amount = clamp(strength, 0.0, 1.0);
    if (amount < 1.0) {
        return 1.0 + (term - 1.0) * amount;
    }
    return term;
}

// The light a sample of the smoke keeps after the march: the smoke shadowing
// itself. One means no self shadow.
fn look_shade_shadow(term: f32) -> f32 {
    if (!look_self_shadow_on()) {
        return 1.0;
    }
    return look_towards_one(term, look_self_shadow_strength());
}

// How much of the ground shadow the floor keeps. One means no shadow.
fn look_ground_shadow(term: f32) -> f32 {
    if (!look_shadows_on()) {
        return 1.0;
    }
    return look_towards_one(clamp(term, 0.0, 1.0), look_shadow_strength());
}

// The multiplier on the scattered light of one sample.
fn look_scatter_gain() -> f32 {
    if (!look_scatter_on()) {
        return 0.0;
    }
    return look_scatter_amount();
}

// Scattering colour, stored as an offset from white in spare lanes.
fn look_scatter_tint() -> vec3<f32> {
    return vec3<f32>(1.0) + look.look_extra.yzw;
}

// Phase of one scattering sample. Zero anisotropy keeps the exact symmetric
// curve the look shipped with; a non-zero value bends it forward or backward
// with a Henyey-Greenstein lobe.
fn look_scatter_phase(cosine: f32) -> f32 {
    let base = 0.55 + 0.45 * max(cosine, 0.0);
    let g = clamp(look.fuel_b.z, -0.95, 0.95);
    if (abs(g) < 1.0e-5) {
        return base;
    }
    let lobe = (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * cosine, 1.0e-4), 1.5);
    return base * lobe;
}

// True colours the smoke with the density ramp.
fn look_density_ramp_on() -> bool {
    return look.fuel_c.w > 0.5;
}

// One of the four density stops, from the spare lanes of the block.
fn look_density_stop(index: i32) -> vec4<f32> {
    if (index == 0) {
        return look.smoke_pad;
    }
    if (index == 1) {
        return vec4<f32>(look.output_f.y, look.output_f.z, look.output_f.w, look.shade_b.z);
    }
    if (index == 2) {
        return vec4<f32>(look.shade_b.w, look.scatter_b.y, look.scatter_b.z, look.scatter_b.w);
    }
    return vec4<f32>(look.ao_b.w, look.ao_tint.w, look.flames_d.y, look.flames_d.z);
}

// The density ramp at `position`, 0 at the first stop and 1 at the last.
fn look_density_ramp(position: f32) -> vec3<f32> {
    var colour = look_density_stop(0).rgb;
    for (var i = 1; i < 4; i = i + 1) {
        let point = look_density_stop(i);
        let previous = look_density_stop(i - 1).w;
        let span = max(point.w - previous, 1.0e-5);
        let t = clamp((position - previous) / span, 0.0, 1.0);
        colour = colour + (point.rgb - colour) * t;
    }
    return colour;
}

// Steps of the short light march, or `fallback` when the row is on auto.
fn look_light_steps(fallback: f32) -> f32 {
    let picked = look.pass_info.w;
    if (picked < 1.0) {
        return fallback;
    }
    return clamp(picked, 2.0, 256.0);
}

// True colours the emission with the emission ramp.
fn look_emission_ramp_on() -> bool {
    return look.emit.x > 0.5;
}

// The emission ramp at `position`, 0 at the first stop and 1 at the last.
fn look_emission_ramp(position: f32) -> vec3<f32> {
    var colour = look.emit_colour[0].rgb;
    for (var i = 1u; i < 4u; i = i + 1u) {
        let point = look.emit_colour[i];
        let previous = look.emit_colour[i - 1u].w;
        let span = max(point.w - previous, 1.0e-5);
        let t = clamp((position - previous) / span, 0.0, 1.0);
        colour = colour + (point.rgb - colour) * t;
    }
    return colour;
}

// What the emission ramp reads at a sample.
fn look_emission_position(temperature: f32, density: f32) -> f32 {
    if (look.emit.y > 0.5) {
        return clamp(density, 0.0, 1.0);
    }
    return clamp(temperature / 4.0, 0.0, 1.0);
}

// 0.46.0: the reach of the density self-shadow march.
fn look_self_shadow_distance() -> f32 {
    return clamp(look.v046.x, 0.05, 4.0);
}

// One variable emission ramp of up to eight [r,g,b,position,intensity] stops.
// The first four floats of each stop are rgb and intensity, the next is the
// position. Returns colour times intensity.
fn look_emission_stops(base: i32, count: i32, position: f32) -> vec3<f32> {
    let first = look.emit_temp[base];
    var colour = first.rgb * first.a;
    var previous = look.emit_temp[base + 1].x;
    for (var i = 1; i < count; i = i + 1) {
        let point = look.emit_temp[base + i * 2];
        let at = look.emit_temp[base + i * 2 + 1].x;
        let span = max(at - previous, 1.0e-5);
        let t = clamp((position - previous) / span, 0.0, 1.0);
        colour = colour + (point.rgb * point.a - colour) * t;
        previous = at;
    }
    return colour;
}

fn look_emission_density_stops(base: i32, count: i32, position: f32) -> vec3<f32> {
    let first = look.emit_dens[base];
    var colour = first.rgb * first.a;
    var previous = look.emit_dens[base + 1].x;
    for (var i = 1; i < count; i = i + 1) {
        let point = look.emit_dens[base + i * 2];
        let at = look.emit_dens[base + i * 2 + 1].x;
        let span = max(at - previous, 1.0e-5);
        let t = clamp((position - previous) / span, 0.0, 1.0);
        colour = colour + (point.rgb * point.a - colour) * t;
        previous = at;
    }
    return colour;
}

// The emission colour of a sample with the variable intensity ramps. Empty
// ramps fall back to the fixed four-stop ramp and the source row.
fn look_emission_variable(temperature: f32, density: f32) -> vec3<f32> {
    let temp_count = i32(look.v046.y + 0.5);
    let dens_count = i32(look.v046.z + 0.5);
    var colour = look_emission_ramp(look_emission_position(temperature, density));
    if (temp_count > 0) {
        colour = look_emission_stops(0, temp_count, clamp(temperature / 4.0, 0.0, 1.0));
    }
    if (dens_count > 0) {
        colour = colour * look_emission_density_stops(0, dens_count, clamp(density, 0.0, 1.0));
    }
    return colour;
}

// How soft the shadow edge is, 0 keeps it sharp.
fn look_shadow_softness() -> f32 {
    return clamp(look.shade_b.w, 0.0, 1.0);
}

// ---- The Shading node tabs and the Render node rows ----

// Set draws the volume. Off leaves the shapes, the floor and the sky.
fn look_render_volume() -> bool {
    return look.output_c.y > 0.5;
}

// Set draws the live fuel field in the beauty pass.
fn look_render_fuel() -> bool {
    return look.fuel_a.x > 0.5;
}

// The fuel density after the Fuel tab rows.
fn look_fuel_density(fuel: f32) -> f32 {
    var out = max(fuel, 0.0) * look.fuel_a.z;
    if (look.fuel_a.y > 0.0 && out < look.fuel_a.y) {
        out = 0.0;
    }
    return out;
}

// The motion blur multiplier on a ray sample, zero keeps the frame sharp.
fn look_motion_blur() -> f32 {
    return max(look.fuel_a.w, 0.0);
}

// Cheap steps of the density self-shadow march.
fn look_self_shadow_steps() -> i32 {
    return clamp(i32(look.vol_meta.x), 0, 32);
}

// Shutter angle as a fraction of the 180 degree reference.
fn look_motion_shutter() -> f32 {
    return clamp(look.vol_meta.y, 0.0, 360.0) / 180.0;
}

// Taps along the velocity per ray sample.
fn look_motion_samples() -> i32 {
    return clamp(i32(look.vol_meta.z), 1, 16);
}

// How many volumetric lights are on.
fn look_volume_light_count() -> i32 {
    return clamp(i32(look.vol_meta.w), 0, 4);
}

// Constant indices only: a dynamic index into a uniform array is not
// reliable on every backend, so each accessor selects one of the four slots.
fn look_volume_light_position(index: i32) -> vec4<f32> {
    if (index == 0) { return look.vol_light[0]; }
    if (index == 1) { return look.vol_light[4]; }
    if (index == 2) { return look.vol_light[8]; }
    return look.vol_light[12];
}

fn look_volume_light_direction(index: i32) -> vec4<f32> {
    if (index == 0) { return look.vol_light[1]; }
    if (index == 1) { return look.vol_light[5]; }
    if (index == 2) { return look.vol_light[9]; }
    return look.vol_light[13];
}

fn look_volume_light_colour(index: i32) -> vec4<f32> {
    if (index == 0) { return look.vol_light[2]; }
    if (index == 1) { return look.vol_light[6]; }
    if (index == 2) { return look.vol_light[10]; }
    return look.vol_light[14];
}

fn look_volume_light_shape(index: i32) -> vec4<f32> {
    if (index == 0) { return look.vol_light[3]; }
    if (index == 1) { return look.vol_light[7]; }
    if (index == 2) { return look.vol_light[11]; }
    return look.vol_light[15];
}

// The Flames Range Min/Max rows, applied to the flame heat.
fn look_flames_range(temperature: f32) -> f32 {
    let heat = clamp(temperature / 4.0, 0.0, 1.0);
    let lo = look.output_d.y;
    let hi = look.output_d.z;
    if (lo == 0.0 && hi == 1.0) {
        return 1.0;
    }
    return clamp((heat - lo) / max(hi - lo, 1.0e-4), 0.0, 1.0);
}

// Set draws the smoke.
fn look_render_smoke() -> bool {
    return look.smoke_a.x > 0.5;
}

// Set draws the flames.
fn look_render_flames() -> bool {
    return look.flames_a.x > 0.5;
}

// The smoke density after the Smoke tab rows. A default project gets the value
// back unchanged.
fn look_smoke_density(density: f32) -> f32 {
    var out = density;
    if (look.smoke_c.z != 1.0) {
        out = out * look.smoke_c.z;
    }
    if (look.smoke_c.x > 0.0 && out < look.smoke_c.x) {
        out = 0.0;
    }
    if (look.smoke_c.y > 0.0) {
        out = min(out, look.smoke_c.y);
    }
    return out;
}

// The density the light march counts, after the Lighting advanced rows.
fn look_march_density(density: f32) -> f32 {
    var out = density * look.shade_a.w;
    if (look.shade_a.z > 0.0) {
        out = min(out, look.shade_a.z);
    }
    return out;
}

// How dark the volume shadow goes, from the Lighting advanced rows.
fn look_volume_shadow(term: f32) -> f32 {
    if (look.shade_a.x >= 1.0 && look.shade_b.x >= 1.0) {
        return term;
    }
    let strength = look.shade_a.x * look.shade_b.x;
    return 1.0 + (term - 1.0) * clamp(strength, 0.0, 1.0);
}

// How dark the shadow on the shapes goes.
fn look_shapes_shadow(term: f32) -> f32 {
    if (look.shade_a.y >= 1.0) {
        return term;
    }
    return 1.0 + (term - 1.0) * clamp(look.shade_a.y, 0.0, 1.0);
}

// The flame colour after the Flames tab rows: the remap, the shapes and the
// colour ramp. A default project gets the blackbody colour back.
fn look_flame_colour(temperature: f32, density: f32, blackbody: vec3<f32>) -> vec3<f32> {
    if (!look_render_flames()) {
        return vec3<f32>(0.0);
    }
    var colour = blackbody;
    if (look.flames_a.z != 1.0 || look.flames_a.y != 0.0) {
        var place = (temperature - look.flames_a.y) / max(look.flames_a.z - look.flames_a.y, 1.0e-4);
        if (look.flames_b.x > 0.5) {
            place = clamp(place, 0.0, 1.0);
        }
        // The remap clamp holds the place to the ramp; without it the hot
        // part of the ramp gains brightness above one.
        var gain = 1.0;
        if (look.flames_b.x > 0.5) {
            place = clamp(place, 0.0, 1.0);
            gain = pow(max(place, 0.0), max(look.flames_a.w, 0.05));
        } else {
            gain = pow(max(place, 0.0), max(look.flames_a.w, 0.05));
        }
        colour = flame_at(place) * gain;
    }
    if (look.flames_b.w > 0.5) {
        colour = look.flames_colour.rgb;
    }
    let shaped = (0.5 + 0.5 * clamp(temperature, 0.0, 2.0)) * look.flames_b.y
        + clamp(density, 0.0, 1.0) * look.flames_b.z;
    if (look.flames_b.y != 1.0 || look.flames_b.z != 1.0) {
        colour = colour * clamp(shaped, 0.0, 4.0);
    }
    if (look.flames_d.x != 1.0) {
        colour = colour * look.flames_d.x;
    }
    colour = colour * look_flames_range(temperature);
    return colour;
}

// The emission of one sample after the Flames tab rows.
fn look_flame_emission(temperature: f32, density: f32, emission: vec3<f32>) -> vec3<f32> {
    if (!look_render_flames()) {
        return emission;
    }
    var out = emission;
    // The minimum density the flames need to show.
    if (look.flames_c.z > 0.0 && density * look.flames_c.w < look.flames_c.z) {
        out = vec3<f32>(0.0);
    }
    // The hottest part of the flames shows through.
    if (look.flames_colour.a > 0.5 && temperature > look.flames_c.x) {
        let band = clamp(1.0 - look.flames_c.y, 0.0, 1.0);
        out = out * (1.0 - clamp(band * 0.5, 0.0, 0.95));
    }
    // The opacity of the flames.
    if (look.flames_d.x != 1.0) {
        out = out * look.flames_d.x;
    }
    out = out * look_flames_range(temperature);
    return out;
}

// The powder term: the lit side of the smoke loses a little light.
fn look_powder(density: f32, shadow: f32) -> f32 {
    if (look.scatter_b.x <= 0.0) {
        return 1.0;
    }
    return clamp(1.0 - look.scatter_b.x * density * (1.0 - shadow), 0.0, 1.0);
}

// The flame colour of a normalised place on the blackbody ramp, for the flames
// tab's own colour ramp.
fn flame_at(place: f32) -> vec3<f32> {
    let hot = clamp(place, 0.0, 1.0);
    let dark = vec3<f32>(0.14, 0.008, 0.001);
    let orange = vec3<f32>(0.90, 0.16, 0.010);
    let yellow = vec3<f32>(1.00, 0.55, 0.080);
    let white = vec3<f32>(1.00, 0.92, 0.750);
    var colour = mix(dark, orange, smoothstep(0.0, 0.34, hot));
    colour = mix(colour, yellow, smoothstep(0.34, 0.64, hot));
    return mix(colour, white, smoothstep(0.64, 0.94, hot));
}

// True when a Blur node is wired.
fn look_blur_on() -> bool {
    return look.blur.z > 0.5 && look.blur.x > 0.0;
}

// True when a Remap node is wired.
fn look_remap_on() -> bool {
    return look.remap.w > 0.5;
}

// The density after the remap: below the low level it goes to zero, at the
// high level it stays as it is, and the curve leans towards the dense end.
fn look_remap(density: f32) -> f32 {
    if (!look_remap_on()) {
        return density;
    }
    let span = max(look.remap.y - look.remap.x, 1.0e-4);
    var value = (density - look.remap.x) / span;
    if (look.blur.w > 0.5) {
        value = clamp(value, 0.0, 1.0);
    }
    return pow(max(value, 0.0), max(look.remap.z, 0.05));
}

// The point in the volume's own space, after the transform is undone.
fn look_volume_point(position: vec3<f32>) -> vec3<f32> {
    if (look.xform_pos.w <= 0.5) {
        return position;
    }
    var point = (position - look.xform_pos.xyz) / look.xform_scale.xyz;
    let turn = look.xform_rot.xyz;
    // Undo the turn in the reverse order it was applied.
    var out = point;
    let cz = cos(-turn.z);
    let sz = sin(-turn.z);
    out = vec3<f32>(out.x * cz - out.y * sz, out.x * sz + out.y * cz, out.z);
    let cy = cos(-turn.y);
    let sy = sin(-turn.y);
    out = vec3<f32>(out.x * cy + out.z * sy, out.y, -out.x * sy + out.z * cy);
    let cx = cos(-turn.x);
    let sx = sin(-turn.x);
    out = vec3<f32>(out.x, out.y * cx - out.z * sx, out.y * sx + out.z * cx);
    return out;
}

// True when a Volume Shade node is wired.
fn look_shade_on() -> bool {
    return look.shade.w > 0.5;
}

// The colour the smoke scatters. The old path keeps its fixed grey; the new
// look carries the clean, cool smoke albedo in the shade colour.
fn look_albedo() -> vec3<f32> {
    if (look.shade_tint.a > 0.5) {
        return look.shade_tint.rgb;
    }
    if (look_shade_on() || look_on()) {
        return look.shade_color.rgb;
    }
    return vec3<f32>(0.66, 0.68, 0.72);
}

// Soot near the flame: hot gas and very dense gas carry dark soot, the cool
// plume above it clears to the clean grey albedo. Mirror of
// `LookSettings::soot_mix`.
fn look_soot_mix(temperature: f32, density: f32) -> f32 {
    let warm = clamp((temperature - 0.35) / 1.45, 0.0, 1.0);
    let hot = warm * warm * (3.0 - 2.0 * warm);
    let dense = clamp((density - 1.0) / 1.6, 0.0, 1.0) * 0.22;
    return clamp(max(hot, dense) * clamp(look.soot.a, 0.0, 1.0), 0.0, 1.0);
}

// The smoke material at one sample.
fn look_smoke_albedo(temperature: f32, density: f32) -> vec3<f32> {
    if (look_density_ramp_on()) {
        return look_density_ramp(clamp(density / 2.0, 0.0, 1.0));
    }
    if (look.shade_tint.a > 0.5) {
        return look.shade_tint.rgb;
    }
    return mix(look_albedo(), look.soot.rgb, look_soot_mix(temperature, density));
}

// Multiple scattering lifts a shadowed sample to a dark grey without lifting
// the lit face. The old look keeps its single-scattered shadow.
fn look_ms_lift(shadow: f32) -> f32 {
    if (!look_on()) {
        return shadow;
    }
    let ms = clamp(look.shade_ms.x, 0.0, 1.0);
    if (ms <= 0.0) {
        return shadow;
    }
    let blocked = 1.0 - clamp(shadow, 0.0, 1.0);
    return clamp(shadow + ms * 0.62 * blocked, 0.0, 1.0);
}

// How much light the smoke scatters back.
fn look_scatter() -> f32 {
    return select(1.0, look.shade.x, look_shade_on());
}

// How dark the shadow side goes.
fn look_shadow_density() -> f32 {
    return select(1.0, look.shade.y, look_shade_on());
}

// A multiplier on the fire the volume gives off.
fn look_emission_scale() -> f32 {
    return select(1.0, look.shade.z, look_shade_on());
}

// Off gives a steady march, on staggers the first step per pixel.
fn look_jitter() -> bool {
    return !look_shade_on() || look.shade_extra.x > 0.5;
}

// The light that comes from every side, colour included.
fn look_ambient() -> vec3<f32> {
    return look.ambient.rgb * max(look.ambient.a, 0.0);
}

// The key light, colour included.
fn look_key() -> vec3<f32> {
    return look.key.rgb * max(look.key.a, 0.0);
}

// A cheap direction hash, so the sky grain has no seam.
fn sky_hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q = q + vec3<f32>(dot(q, q.yzx + 33.33));
    return fract((q.x + q.y) * q.z);
}

// The sky node: a three stop vertical gradient with grain and stars.
fn look_sky(direction: vec3<f32>, row: f32, horizon: f32) -> vec3<f32> {
    // The ray only says which half of the sky it sees: the gradient runs down
    // the frame, so the top colour always sits at the top of the picture and
    // the horizon colour always sits on the line where the ground meets the
    // sky, whenever the camera points.
    // When the eye looks steeply up or down the real horizon leaves the frame.
    // It is held between a third and three quarters of the way down then, so the
    // frame still shows the top colour at the top, the horizon colour on a line
    // across it and the bottom colour below.
    let line = clamp(horizon, 0.35, 0.75);
    let up_span = max(line, 1.0e-3);
    let down_span = max(1.0 - line, 1.0e-3);
    let above = clamp((line - row) / up_span, 0.0, 1.0);
    let below = clamp((row - line) / down_span, 0.0, 1.0);
    var color = mix(look.sky_horizon.rgb, look.sky_top.rgb, pow(above, 0.8));
    color = mix(color, look.sky_bottom.rgb, pow(below, 0.8));
    let grain = look.sky_horizon.w;
    if (grain > 0.0) {
        let cell = floor(normalize(direction) * 260.0);
        let shift = (sky_hash(cell) - 0.5) * grain;
        color = max(color + vec3<f32>(shift), vec3<f32>(0.0));
    }
    let stars = look.sky_bottom.w;
    if (stars > 0.0 && above > 0.02) {
        let cell = floor(normalize(direction) * 520.0);
        let pick = sky_hash(cell);
        if (pick > 1.0 - stars * 0.02) {
            let bright = (pick - (1.0 - stars * 0.02)) / max(stars * 0.02, 1.0e-5);
            color = color + vec3<f32>(0.85, 0.88, 1.0) * bright * 2.0;
        }
    }
    return color * max(look.sky_top.w, 0.0);
}

// The render pass the raymarch writes, see `Pass::id`.
fn pass_id() -> u32 {
    return u32(look.pass_info.x + 0.5);
}

// Full colour speed of the velocity pass; negative means "through the ramp".
fn pass_velocity_scale() -> f32 {
    return look.pass_info.y;
}

// Pressure magnitude that maps to white.
fn pass_pressure_scale() -> f32 {
    return max(look.pass_info.z, 1.0e-4);
}

// Density at which the isosurface pass finds its shell.
fn pass_iso_threshold() -> f32 {
    return max(look.pass_extra.x, 1.0e-4);
}

// Multiplier on the light term of the shaded pass.
fn pass_shade_gain() -> f32 {
    return max(look.pass_extra.y, 0.1);
}

fn look_on() -> bool {
    return look.flags.x > 0.5;
}

// The LOOK SPEC blackbody ramp in linear sRGB. Zero below 700 K (soot),
// dark red skirt, orange body, white-yellow core that clips.
fn look_blackbody(kelvin: f32) -> vec3<f32> {
    if (kelvin <= 700.0) {
        return vec3<f32>(0.0);
    }
    var colour = vec3<f32>(0.15, 0.01, 0.00) * clamp((kelvin - 700.0) / 100.0, 0.0, 1.0);
    colour = mix(colour, vec3<f32>(0.55, 0.08, 0.01), clamp((kelvin - 800.0) / 200.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(1.00, 0.30, 0.04), clamp((kelvin - 1000.0) / 300.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(1.00, 0.62, 0.18), clamp((kelvin - 1300.0) / 400.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(1.00, 0.86, 0.55), clamp((kelvin - 1700.0) / 500.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(1.00, 0.95, 0.85), clamp((kelvin - 2200.0) / 800.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(0.95, 0.97, 1.00), clamp((kelvin - 3000.0) / 2000.0, 0.0, 1.0));
    return colour;
}

// Linear between the control points, clamped at both ends.
fn look_ramp(kelvin: f32) -> vec3<f32> {
    if (look.look_extra.x > 0.5) {
        return look_blackbody(kelvin);
    }
    var color = look.ramp[0].yzw;
    var previous = look.ramp[0].x;
    for (var i = 1u; i < 4u; i = i + 1u) {
        let point = look.ramp[i];
        if (point.x > previous) {
            let t = clamp((kelvin - previous) / (point.x - previous), 0.0, 1.0);
            color = mix(color, point.yzw, t);
            previous = point.x;
        }
    }
    return color;
}

// Sum of the point lights at one sample, with a squared falloff to the radius.
fn look_spot_at(point: vec3<f32>, center: vec3<f32>, extent: f32) -> vec3<f32> {
    if (look.spot_pos.x < 0.5) {
        return vec3<f32>(0.0);
    }
    let origin = center + look.spot_pos.yzw;
    let delta = point - origin;
    let distance = max(length(delta), 1.0e-5);
    let ray = delta / distance;
    var direction = vec3<f32>(0.0, -1.0, 0.0);
    if (look.spot_angles.w > 0.5) {
        let az = radians(look.spot_angles.x);
        let el = radians(clamp(look.spot_angles.y, -89.0, 89.0));
        direction = normalize(vec3<f32>(sin(az) * cos(el), sin(el), cos(az) * cos(el)));
    } else {
        let aim = center + look.spot_target.xyz;
        let to_target = aim - origin;
        if (length(to_target) > 1.0e-5) {
            direction = normalize(to_target);
        }
    }
    let cone = clamp(look.spot_angles.z, 1.0, 89.0);
    let cos_cone = cos(radians(cone));
    let pen = clamp(look.spot_extra.x, 0.0, 89.0);
    let bulb = max(look.spot_extra.y, 0.0);
    let outer = select(cone + pen, cone + bulb * 4.0, pen <= 0.0 && bulb > 0.0);
    let cos_outer = cos(radians(clamp(outer, 1.0, 89.0)));
    let edge = select(
        cos_cone + (1.0 - cos_cone) * 0.35,
        cos_outer,
        pen > 0.0 || bulb > 0.0,
    );
    let spot = smoothstep(min(cos_cone, edge), max(cos_cone, edge), dot(ray, direction));
    if (spot <= 0.0) {
        return vec3<f32>(0.0);
    }
    let falloff = clamp(1.0 - distance / max(extent * 8.0, 1.0), 0.0, 1.0);
    return look.spot_colour.rgb * (look.spot_colour.w * spot * falloff * falloff);
}

fn look_light_at(point: vec3<f32>, center: vec3<f32>, extent: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < 8u; i = i + 1u) {
        let light = look.light_pos[i];
        if (light.w > 0.0) {
            let distance = length(light.xyz - point);
            let falloff = clamp(1.0 - distance / light.w, 0.0, 1.0);
            sum = sum + look.light_color[i].xyz * (look.light_color[i].w * falloff * falloff);
        }
    }
    return sum + look_spot_at(point, center, extent);
}

// ---- Studio stage and light rig (0.22.0 phase 3c) ----

fn look_stage_on() -> bool {
    return look_on() && look.stage_a.x > 0.5;
}

fn look_stage_ground_on() -> bool {
    return look_stage_on() && look.stage_a.y > 0.5;
}

fn look_stage_roughness() -> f32 {
    return clamp(look.stage_a.z, 0.0, 1.0);
}

fn look_stage_contact() -> f32 {
    return clamp(look.stage_a.w, 0.0, 1.0);
}

fn look_stage_ground_colour() -> vec3<f32> {
    return look.stage_ground.rgb;
}

fn look_stage_environment() -> f32 {
    return max(look.stage_ground.a, 0.0);
}

fn look_rim_on() -> bool {
    return look_on() && look.rim_dir.w > 0.5;
}

fn look_rim_direction() -> vec3<f32> {
    let length_sq = dot(look.rim_dir.xyz, look.rim_dir.xyz);
    if (length_sq < 1.0e-8) {
        return normalize(vec3<f32>(0.55, 0.45, -0.70));
    }
    return look.rim_dir.xyz / sqrt(length_sq);
}

fn look_rim() -> vec3<f32> {
    if (!look_rim_on()) {
        return vec3<f32>(0.0);
    }
    return look.rim_colour.rgb * max(look.rim_colour.a, 0.0);
}

// A low cool environment gradient over the stage. It uses the dark studio
// backdrop colours so the fill agrees with the set around the smoke.
fn look_environment(direction: vec3<f32>) -> vec3<f32> {
    if (!look_stage_on()) {
        return vec3<f32>(0.0);
    }
    let t = clamp(direction.y * 0.5 + 0.5, 0.0, 1.0);
    let gradient = mix(look.bottom.rgb, look.top.rgb, smoothstep(0.15, 1.0, t));
    let cool = look.ambient.rgb * 0.012;
    return (gradient * 0.40 + cool) * look_stage_environment();
}

// A dark studio backdrop with a soft cool halo around the centre of the set.
// No bright sky band, no horizon line and no plane edge.
fn look_stage_backdrop(direction: vec3<f32>) -> vec3<f32> {
    let t = clamp(direction.y * 0.5 + 0.5, 0.0, 1.0);
    let base = mix(look.bottom.rgb, look.top.rgb, smoothstep(0.25, 1.0, t));
    let ring = exp(-pow((t - 0.48) * 3.0, 2.0));
    let centre = exp(-pow(length(direction.xz) * 1.15, 4.0));
    return base + look.top.rgb * (ring * centre * 0.85);
}

fn look_background(direction: vec3<f32>) -> vec3<f32> {
    if (look.flags.z > 0.5) {
        if (look_stage_on()) {
            return look_stage_backdrop(direction);
        }
        return mix(look.bottom.xyz, look.top.xyz, clamp(direction.y * 0.5 + 0.5, 0.0, 1.0));
    }
    return look.bottom.xyz;
}

// The filmic curve of the tone pass, kept here so both passes agree.
fn look_planck_xy(kelvin: f32) -> vec2<f32> {
    // Krystek's fit to the Planckian locus, in CIE 1931 xy.
    let t = clamp(kelvin, 800.0, 12000.0);
    var x: f32;
    if (t < 4000.0) {
        x = -0.2661239e9 / (t * t * t) - 0.2343589e6 / (t * t) + 0.8776956e3 / t + 0.179910;
    } else {
        x = -3.0258469e9 / (t * t * t) + 2.1070379e6 / (t * t) + 0.2226347e3 / t + 0.240390;
    }
    var y: f32;
    if (t < 2222.0) {
        y = -1.1063814 * x * x * x - 1.34811020 * x * x + 2.18555832 * x - 0.20219683;
    } else if (t < 4000.0) {
        y = -0.9549476 * x * x * x - 1.37418593 * x * x + 2.09137015 * x - 0.16748867;
    } else {
        y = 3.0817580 * x * x * x - 5.87338670 * x * x + 3.75112997 * x - 0.37001483;
    }
    return vec2<f32>(x, y);
}

// 0.52.0: blackbody colour through the real Planckian locus, in linear sRGB.
// The chromaticity comes from the locus fit, the brightness from the
// Stefan-Boltzmann law, so 900 K is a dim deep red and 2600 K is bright yellow.
fn look_planck(kelvin: f32) -> vec3<f32> {
    let xy = look_planck_xy(kelvin);
    let yy = max(xy.y, 1.0e-4);
    let big_x = xy.x / yy;
    let big_y = 1.0;
    let big_z = (1.0 - xy.x - xy.y) / yy;
    let r = 3.2406 * big_x - 1.5372 * big_y - 0.4986 * big_z;
    let g = -0.9689 * big_x + 1.8758 * big_y + 0.0415 * big_z;
    let b = 0.0557 * big_x - 0.2040 * big_y + 1.0570 * big_z;
    var colour = vec3<f32>(max(r, 0.0), max(g, 0.0), max(b, 0.0));
    let colour_lum = max(dot(colour, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-4);
    colour = colour / colour_lum;
    let gain = pow(clamp(kelvin / 1200.0, 0.0, 6.0), 3.2);
    return colour * gain;
}

fn look_scene_on() -> bool {
    return look.scene_a.x > 0.5;
}

fn look_ground_shadow_catcher() -> bool {
    return look.fire_c.y > 0.5;
}

fn look_sky_hdr_on() -> bool {
    return look.fire_c.w > 0.5;
}

fn look_filmic(color: vec3<f32>) -> vec3<f32> {
    let x = max(color - vec3<f32>(0.004), vec3<f32>(0.0));
    return clamp(
        (x * (6.2 * x + 0.5)) / (x * (6.2 * x + 1.7) + 0.06),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}
