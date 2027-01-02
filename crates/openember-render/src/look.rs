//! The graded look: ramp, tone curve, bloom, depth of field, lights and
//! background, packed for the shaders.
//!
//! The same values drive the GPU path and the small CPU mirrors here, so a
//! test can check the maths without a device.

/// How many point lights the look uses.
pub const MAX_LIGHTS: usize = 8;

/// The key light the look ships with: from the upper left, in front.
pub const DEFAULT_KEY: [f32; 3] = [-0.386_087, 0.858_123, 0.300_289];

/// How many ramp control points fit in the uniform block.
pub const RAMP_POINTS: usize = 4;

/// How many floats the packed uniform block holds.
pub const LOOK_FLOATS: usize = 488;
/// Size of the v0.46.0 uniform block: the frozen 488 floats plus the
/// variable emission ramps and the self-shadow reach.
pub const LOOK_FLOATS_V046: usize = 620;
/// Size of the v0.52.0 uniform block: the 620 floats plus six vec4s for the
/// physical fire model and the scene.
pub const LOOK_FLOATS_V052: usize = 644;
/// Most stops one variable emission ramp can hold.
pub const EMISSION_RAMP_MAX: usize = 8;

/// How many volumetric lights the look carries.
pub const MAX_VOLUME_LIGHTS: usize = 4;

/// One volumetric light that shines through the smoke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookVolumeLight {
    /// Off keeps the light dark.
    pub enabled: bool,
    /// True for a directional light, false for a point light.
    pub directional: bool,
    /// Centre of a point light in metres from the box centre.
    pub position: [f32; 3],
    /// Travel direction of a directional light, normalised by the packer.
    pub direction: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Reach of a point light in metres.
    pub falloff: f32,
    /// Cone half angle in degrees, zero for no cone.
    pub angle: f32,
    /// How strongly smoke shadows this light.
    pub shadow_density: f32,
}

impl LookVolumeLight {
    /// A light that is off.
    pub const OFF: Self = Self {
        enabled: false,
        directional: false,
        position: [0.0; 3],
        direction: [0.0, -1.0, 0.0],
        intensity: 0.0,
        color: [1.0; 3],
        falloff: 1.0,
        angle: 0.0,
        shadow_density: 0.0,
    };
}

/// The added state of the four EmberGen-style split Volume Processing nodes.
///
/// The block sits after the 372-float frame of 0.22.0 to 0.31.0, so those
/// floats and their golden hash stay exactly as they were. Every field is
/// neutral in `Default`, so a scene without one of the new nodes renders the
/// same pixels as before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeLook {
    /// 0 none, 1 motion blur, 2 sharpen, 3 dilate.
    pub blur_mode: u32,
    /// Reach of the motion blur along the velocity.
    pub motion_blur: f32,
    /// Blur style per channel: smoke, temperature, fuel, flames (0 none, 1 box, 2 gaussian).
    pub styles: [u32; 4],
    /// Sharpen amount for smoke, temperature, flames, fuel and colors.
    pub sharpen: [f32; 5],
    /// Dilate amount for smoke, temperature, flames, fuel and colored smoke.
    pub dilate: [f32; 5],
    /// How much the dilation is damped.
    pub dilate_softness: f32,
    /// True when the Post Modulation runs.
    pub mod_active: u32,
    /// Source code, see `ModSource::code`.
    pub mod_source: u32,
    /// Target code, see `ModTarget::code`.
    pub mod_target: u32,
    /// Operator code, see `ModOperator::code`.
    pub mod_operator: u32,
    /// Interpolation code, see `CurveInterp::code`.
    pub mod_interp: u32,
    /// Input range of the source.
    pub mod_source_range: [f32; 2],
    /// Output range of the remapping curve.
    pub mod_target_range: [f32; 2],
    /// Remapping curve points at 0, 1/3, 2/3 and 1.
    pub mod_curve: [f32; 4],
    /// Masking source code; 0 means no mask.
    pub mod_masking: u32,
    /// Input range of the masking source.
    pub mod_masking_range: [f32; 2],
    /// Noise seed.
    pub noise_seed: u32,
    /// Size of the noise pattern.
    pub noise_scale: f32,
    /// Centre of the noise pattern, in metres.
    pub noise_position: [f32; 3],
    /// Animation speed of the noise.
    pub noise_speed: f32,
    /// Number of summed noise octaves.
    pub noise_octaves: u32,
    /// Frequency multiplier between noise octaves.
    pub noise_lacunarity: f32,
    /// Amplitude multiplier between noise octaves.
    pub noise_gain: f32,
    /// Constant source amplitude.
    pub constant: f32,
    /// True when the Slicing Mask crops the volume.
    pub slice_on: u32,
    /// Crop start from the chosen wall, 0 to 1.
    pub slice_offset: f32,
    /// Width of the slice transition, 0 to 1.
    pub slice_width: f32,
    /// Gamma of the slice transition.
    pub slice_ramp: f32,
    /// Wall axis: 0 X, 1 Y, 2 Z.
    pub slice_axis: u32,
}

impl Default for VolumeLook {
    fn default() -> Self {
        Self {
            blur_mode: 0,
            motion_blur: 0.0,
            styles: [0; 4],
            sharpen: [0.0; 5],
            dilate: [0.0; 5],
            dilate_softness: 0.0,
            mod_active: 0,
            mod_source: 1,
            mod_target: 1,
            mod_operator: 4,
            mod_interp: 0,
            mod_source_range: [0.0, 1.0],
            mod_target_range: [0.0, 1.0],
            mod_curve: [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
            mod_masking: 0,
            mod_masking_range: [0.0, 1.0],
            noise_seed: 1,
            noise_scale: 1.0,
            noise_position: [0.0; 3],
            noise_speed: 0.0,
            noise_octaves: 3,
            noise_lacunarity: 2.0,
            noise_gain: 0.5,
            constant: 1.0,
            slice_on: 0,
            slice_offset: 0.0,
            slice_width: 0.1,
            slice_ramp: 1.0,
            slice_axis: 0,
        }
    }
}

impl VolumeLook {
    /// True when anything in the split nodes changes the volume.
    pub fn is_active(&self) -> bool {
        (self.blur_mode != 0
            && (self.motion_blur > 0.0
                || self.sharpen.iter().any(|v| v.abs() > 1.0e-6)
                || self.dilate.iter().any(|v| v.abs() > 1.0e-6)))
            || self.mod_active > 0
            || self.slice_on > 0
    }
}

/// One point light in the volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookLight {
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
    /// Radius of the glow in metres; zero turns the light off.
    pub radius: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub strength: f32,
}

impl LookLight {
    /// A light that adds nothing.
    pub const OFF: Self = Self {
        position: [0.0; 3],
        radius: 0.0,
        color: [0.0; 3],
        strength: 0.0,
    };
}

/// Everything the viewport needs for the new look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookSettings {
    /// False draws the old look, exactly as before.
    pub enabled: bool,
    /// Control points as `[kelvin, r, g, b]`, brightness folded into the
    /// colour, sorted by temperature.
    pub ramp: [[f32; 4]; RAMP_POINTS],
    /// True selects the blackbody temperature ramp of the LOOK SPEC; false
    /// uses the packed artist `ramp` points.
    pub ramp_blackbody: u32,
    /// 0 is the ACES fit, 1 is the filmic curve, 2 is linear.
    pub tonemap: u32,
    /// Exposure in stops before the tone curve.
    pub exposure: f32,
    /// Display gamma after the tone curve.
    pub gamma: f32,
    /// How much of the glow is added back.
    pub bloom: f32,
    /// Brightness above which the glow starts.
    pub bloom_threshold: f32,
    /// Focus distance in metres.
    pub dof_focus: f32,
    /// Blur amount; zero keeps every depth sharp.
    pub dof_strength: f32,
    /// 0 is a flat colour, 1 is a vertical gradient.
    pub background: u32,
    /// Colour at the top of the frame.
    pub background_top: [f32; 3],
    /// Colour at the bottom of the frame.
    pub background_bottom: [f32; 3],
    /// Point lights, at most [`MAX_LIGHTS`].
    pub lights: [LookLight; MAX_LIGHTS],
    /// 0 is low quality, 1 is high.
    pub quality: u32,
    /// Which render pass the raymarch writes, see [`crate::Pass`].
    pub pass: u32,
    /// Speed in metres per second that maps to full colour in the velocity
    /// pass. Zero or less draws the speed through the ramp instead.
    pub velocity_scale: f32,
    /// Pressure magnitude that maps to white in the pressure pass.
    pub pressure_scale: f32,
    /// Density at which the isosurface pass finds its shell.
    pub iso_threshold: f32,
    /// Multiplier on the light term of the shaded pass.
    pub shade_gain: f32,
    /// What the ramp reads along: 0 temperature, 1 density, 2 age, 3 speed.
    pub ramp_source: u32,
    /// Multiplier from a 0 to 1 channel to the ramp's own scale. `1.0` keeps
    /// the ramp in kelvin, `1000.0` puts it on a 0 to 1 channel.
    pub ramp_scale: f32,
    /// Direction the key light travels, normalised by the renderer.
    pub key_direction: [f32; 3],
    /// Brightness of the key light.
    pub key_intensity: f32,
    /// Brightness of the light that comes from every side.
    pub ambient: f32,
    /// Tone curve control points, `[x, y]` in 0 to 1, in x order.
    pub curve: [[f32; 2]; 4],
    /// Zero turns the tone curve off.
    pub curve_on: u32,
    /// Contrast around the middle grey, applied after the tone curve.
    pub contrast: f32,
    /// Colour of the key light, 0 to 1 per channel.
    pub key_color: [f32; 3],
    /// Colour of the light from every side.
    pub ambient_color: [f32; 3],
    /// Sky colour at the top.
    pub sky_top: [f32; 3],
    /// Sky colour at the horizon.
    pub sky_horizon: [f32; 3],
    /// Sky colour below the horizon.
    pub sky_bottom: [f32; 3],
    /// Zero turns the sky node off, so the Render background is drawn.
    pub sky_strength: f32,
    /// Grain mixed into the sky.
    pub sky_noise: f32,
    /// How many stars show in the sky.
    pub sky_stars: f32,
    /// Zero turns the ground node off, so no floor is drawn.
    pub ground_on: u32,
    /// Height of the floor in metres from the box centre.
    pub ground_height: f32,
    /// Colour of the floor.
    pub ground_color: [f32; 3],
    /// 0 is a mirror, 1 is fully matte.
    pub ground_roughness: f32,
    /// How far the floor takes to fade into the sky, in metres.
    pub ground_soft: f32,
    /// True when the volume darkens the floor under it.
    pub ground_shadows: u32,
    /// The colour the smoke scatters.
    pub shade_albedo: [f32; 3],
    /// How much light the smoke scatters back.
    pub shade_scatter: f32,
    /// How dark the shadow side goes.
    pub shade_shadow: f32,
    /// A multiplier on the fire the volume gives off.
    pub shade_emission: f32,
    /// March steps on each ray, 0 keeps the quality setting.
    pub shade_steps: u32,
    /// Off gives a steady image, on trades the bands for grain.
    pub shade_jitter: u32,
    /// Set when a Volume Shade node is wired.
    pub shade_on: u32,
    /// Set when a Blur node is wired.
    pub blur_on: u32,
    /// How far one blur sample reaches, in cells.
    pub blur_radius: f32,
    /// How many widening blur passes run.
    pub blur_passes: u32,
    /// Set when a Remap node is wired.
    pub remap_on: u32,
    /// Density below this goes to zero.
    pub remap_low: f32,
    /// Density at or above this stays as it is.
    pub remap_high: f32,
    /// How hard the ramp leans towards the dense end.
    pub remap_curve: f32,
    /// Set when the remapped density stops at one.
    pub remap_clamp: u32,
    /// Set when a Transform node is wired.
    pub xform_on: u32,
    /// Where the volume sits, in metres.
    pub xform_position: [f32; 3],
    /// How far the volume turns about each axis, in radians.
    pub xform_rotation: [f32; 3],
    /// How much the volume grows about each axis.
    pub xform_scale: [f32; 3],
    /// State of the four EmberGen-style split Volume Processing nodes.
    pub volume_processing: VolumeLook,
    /// True runs the light march, so the smoke casts shadows on itself.
    pub shadows_on: u32,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_strength: f32,
    /// True lets the smoke shadow the smoke.
    pub self_shadow: u32,
    /// How dark the self shadow goes, 1 keeps the full shadow.
    pub self_shadow_strength: f32,
    /// Cheap steps of the density self-shadow march; 0 turns it off.
    pub self_shadow_steps: u32,
    /// Extra absorption per metre, on top of the density term.
    pub smoke_absorption: f32,
    /// True lets the smoke scatter the key light.
    pub scatter_on: u32,
    /// Multiplier on the scattered light.
    pub scatter_amount: f32,
    /// Colour of the light the smoke scatters; white leaves the albedo alone.
    pub scatter_color: [f32; 3],
    /// Forward/backward scattering anisotropy, -1 to 1. Zero keeps the
    /// symmetric phase the look shipped with.
    pub scatter_anisotropy: f32,
    /// Steps of the short light march, 0 picks them from the quality.
    pub light_steps: u32,
    /// True colours the emission with [`LookSettings::emission_ramp`].
    pub emission_ramp_on: u32,
    /// 0 maps the ramp from temperature, 1 from density.
    pub emission_source: u32,
    /// Emission control points as `[r, g, b, position]`, position 0 to 1.
    pub emission_ramp: [[f32; 4]; RAMP_POINTS],
    /// Variable emission intensity ramp over temperature, as
    /// `[r, g, b, position, intensity]` stops. A zero count keeps `emission_ramp`.
    pub emission_temperature_ramp: [[f32; 5]; EMISSION_RAMP_MAX],
    /// Number of temperature stops in use, 0 to [`EMISSION_RAMP_MAX`].
    pub emission_temperature_count: u32,
    /// Variable emission intensity ramp over density, as
    /// `[r, g, b, position, intensity]` stops. A zero count keeps `emission_ramp`.
    pub emission_density_ramp: [[f32; 5]; EMISSION_RAMP_MAX],
    /// Number of density stops in use, 0 to [`EMISSION_RAMP_MAX`].
    pub emission_density_count: u32,
    /// Reach of the density self-shadow march as a fraction of the box.
    pub self_shadow_distance: f32,
    /// True colours the smoke from [`LookSettings::density_ramp`].
    pub density_ramp_on: u32,
    /// Density control points as `[r, g, b, position]`, position 0 to 1.
    pub density_ramp: [[f32; 4]; RAMP_POINTS],
    // ---- Scene node: the grade of the frame ----
    /// Colour vibrance, 0 leaves the colours alone.
    pub vibrance: f32,
    /// Brightness multiplier after the tone curve, 1 leaves it alone.
    pub brightness: f32,
    /// Saturation multiplier after the tone curve, 1 leaves it alone.
    pub saturation: f32,
    /// Channel order: 0 rgb, 1 rbg, 2 grb, 3 gbr, 4 brg, 5 bgr.
    pub swizzle: u32,
    /// Width of the vignette, 0 to 1.
    pub vignette_width: f32,
    /// Where the vignette starts, 0 is the centre.
    pub vignette_offset: f32,
    /// Roundness of the vignette, 1 is a circle.
    pub vignette_roundness: f32,
    /// How dark the vignette gets, 0 is no vignette.
    pub vignette_intensity: f32,
    /// Ordered dither strength that hides banding, 0 is off.
    pub dithering: f32,
    /// 0 realistic, 1 pixelized, 2 edge detect, 3 quantized.
    pub style: u32,
    /// Width of one pixelized block, in pixels.
    pub pixel_size: f32,
    /// How many levels a quantized style keeps per channel.
    pub quantize_levels: f32,
    /// How far the glow spreads, 1 is the shipped radius.
    pub bloom_radius: f32,
    // ---- Render node: the output ----
    /// 0 premultiplied alpha, 1 straight alpha.
    pub alpha_blend: u32,
    /// 0 none, 1 black to alpha, 2 luminance.
    pub emissive_alpha: u32,
    /// Set inverts the rendered alpha.
    pub invert_alpha: u32,
    /// 0 ignore, 1 lit, 2 unlit, 3 black, 4 holdout.
    pub shapes_rendering: u32,
    /// How much of the solids shows, 1 is all of it.
    pub shapes_masking: f32,
    /// Set inverts the alpha of the shapes.
    pub invert_shapes_alpha: u32,
    /// Set lets the volume hide the particles.
    pub volume_occlude_particles: u32,
    /// Set lets the particles hide the volume.
    pub particles_occlude_volume: u32,
    /// Set draws the volume.
    pub render_volume: u32,
    /// Set draws the particles.
    pub render_particles: u32,
    // ---- Per pass controls ----
    /// Low end of the smoke pass range.
    pub smoke_range_min: f32,
    /// High end of the smoke pass range.
    pub smoke_range_max: f32,
    /// Low end of the flames pass range.
    pub flames_range_min: f32,
    /// High end of the flames pass range.
    pub flames_range_max: f32,
    /// Low end of the temperature pass range.
    pub temperature_range_min: f32,
    /// High end of the temperature pass range.
    pub temperature_range_max: f32,
    /// Near end of the depth pass range, in metres.
    pub depth_min: f32,
    /// Far end of the depth pass range, in metres.
    pub depth_max: f32,
    /// Outer blur radius of the motion vector pass, in pixels.
    pub mv_outer_blur: f32,
    /// Inner blur radius of the motion vector pass, in pixels.
    pub mv_inner_blur: f32,
    // ---- Shading node, Lighting tab, advanced rows ----
    /// Depth of the shadow the volume casts inside itself, 1 keeps it whole.
    pub volumetric_shadow_intensity: f32,
    /// Depth of the shadow the volume casts on the shapes.
    pub shapes_shadow_intensity: f32,
    /// Highest density the light march uses, 0 keeps every value.
    pub shadow_density_clamp: f32,
    /// How much density the light march counts.
    pub smoke_shadow_density: f32,
    /// How much of the shadow the smoke keeps, lower lets light through.
    pub smoke_shadow_intensity: f32,
    // ---- Shading node, Scattering tab, advanced rows ----
    /// Light the flames add to the smoke.
    pub flames_contribution: f32,
    /// How far the scattered light bleeds into the smoke, in cells.
    pub scattering_radius: f32,
    /// How much the smoke hides its own scattering, 0 leaves it alone.
    pub scattering_occlusion: f32,
    /// How soft the shadow edge is, 0 keeps it sharp.
    pub shadow_softness: f32,
    /// Powder effect on the lit side of the smoke, 0 turns it off.
    pub cloud_powder: f32,
    // ---- Shading node, AO (adv) tab ----
    /// Set turns the ambient occlusion on.
    pub ao_active: u32,
    /// How dark the occluded parts go.
    pub ao_intensity: f32,
    /// How far the occlusion reaches, in cells.
    pub ao_radius: f32,
    /// How much the occlusion darkens the direct light.
    pub ao_direct_scale: f32,
    /// Largest part of the direct light the occlusion can take, 1 is all.
    pub ao_direct_max: f32,
    /// How much the occlusion darkens the emission.
    pub ao_emissive_scale: f32,
    /// Largest part of the emission the occlusion can take, 1 is all.
    pub ao_emissive_max: f32,
    /// Colour the occluded parts take.
    pub ao_tint: [f32; 3],
    // ---- Shading node, Flames tab ----
    /// Set draws the flames.
    pub render_flames: u32,
    /// Low end of the temperature the flame colours read.
    pub flames_remap_min: f32,
    /// High end of the temperature the flame colours read.
    pub flames_remap_max: f32,
    /// How hard the flame colours lean towards the hot end.
    pub flames_remap_ramp: f32,
    /// Set clamps the remapped temperature to its range.
    pub flames_remap_clamp: u32,
    /// How much the flames shape the flames, 1 keeps it whole.
    pub shaping_flames: f32,
    /// How much the density shapes the flames, 1 keeps it whole.
    pub shaping_density: f32,
    /// 0 reads the blackbody ramp, 1 reads [`LookSettings::flames_colour`].
    pub flames_coloring: u32,
    /// The colour a colour ramp flames tab draws.
    pub flames_colour: [f32; 3],
    /// Set lets the hottest part of the flames show through.
    pub flames_translucent: u32,
    /// Temperature above which the flames turn translucent.
    pub flames_translucent_level: f32,
    /// Width of the translucent band.
    pub flames_translucent_width: f32,
    /// Densest the flames read, 0 keeps every value.
    pub flames_min_limit: f32,
    /// How dense the flames read.
    pub flames_density_scale: f32,
    /// How opaque the flames are.
    pub flames_opacity: f32,
    // ---- Shading node, Smoke tab ----
    /// Set draws the smoke.
    pub render_smoke: u32,
    /// Set reads the smoke colours from temperature instead of density.
    pub smoke_remap_temperature: u32,
    /// Low end of the range the smoke colours read.
    pub smoke_remap_min: f32,
    /// High end of the range the smoke colours read.
    pub smoke_remap_max: f32,
    /// How hard the smoke colours lean towards the dense end.
    pub smoke_remap_ramp: f32,
    /// 0 is one colour, 1 reads [`LookSettings::smoke_colour`] at both ends.
    pub smoke_coloring: u32,
    /// The colour the smoke scatters.
    pub smoke_colour: [f32; 3],
    /// Densest the smoke reads, 0 keeps every value.
    pub smoke_min_limit: f32,
    /// Densest the smoke reads before it is clamped, 0 keeps every value.
    pub smoke_density_clamp: f32,
    /// How opaque the smoke is.
    pub smoke_density_scale: f32,
    // ---- 0.15.0: spot light, colour nodes, camera look at ----
    /// Set turns the spot light on.
    pub spot_on: u32,
    /// Spot light origin in metres from the box centre.
    pub spot_position: [f32; 3],
    /// Spot light colour, 0 to 1 per channel.
    pub spot_color: [f32; 3],
    /// Spot light brightness multiplier.
    pub spot_intensity: f32,
    /// 0 aims at `spot_target`, 1 uses `spot_azimuth` and `spot_elevation`.
    pub spot_direction_mode: u32,
    /// Spot light azimuth in degrees, angle mode.
    pub spot_azimuth: f32,
    /// Spot light elevation in degrees, angle mode.
    pub spot_elevation: f32,
    /// Spot light cone half angle in degrees.
    pub spot_cone_angle: f32,
    /// Spot light target in metres from the box centre.
    pub spot_target: [f32; 3],
    /// Set overrides the smoke albedo with `shade_colour`.
    pub shade_colour_on: u32,
    /// Colour from a Color or Color Selector node.
    pub shade_colour: [f32; 3],
    /// Set makes the camera look at `camera_look_at`.
    pub camera_look_on: u32,
    /// Look-at point in metres from the box centre.
    pub camera_look_at: [f32; 3],
    // ---- 0.16.0: spot penumbra and bulb, camera look-at rows ----
    /// Soft edge of the spot cone in degrees; 0 keeps the old edge.
    pub spot_penumbra: f32,
    /// Radius of the spot bulb in metres; 0 keeps a point source.
    pub spot_bulb: f32,
    /// Camera field of view in degrees; 0 keeps the lens field of view.
    pub camera_look_fov: f32,
    /// 0 Fixed Position, 1 Fixed Orientation.
    pub camera_look_space: u32,
    /// Camera position in metres, Fixed Position mode.
    pub camera_look_position: [f32; 3],
    /// Distance from the focus point, Fixed Orientation mode.
    pub camera_look_radius: f32,
    /// Yaw around the focus point in degrees, Fixed Orientation mode.
    pub camera_look_yaw: f32,
    /// Pitch above the focus point in degrees, Fixed Orientation mode.
    pub camera_look_pitch: f32,
    // ---- 0.18.0: fuel rendering, motion blur and render parity ----
    /// Set draws the fuel field in the beauty pass.
    pub render_fuel: u32,
    /// Densest the fuel reads, 0 keeps every value.
    pub fuel_min_limit: f32,
    /// How opaque the fuel is.
    pub fuel_density_scale: f32,
    /// Low end of the fuel pass range.
    pub fuel_range_min: f32,
    /// High end of the fuel pass range.
    pub fuel_range_max: f32,
    /// The colour the fuel glows in the volume.
    pub fuel_color: [f32; 3],
    /// Blurs the volume along its velocity, 0 keeps it sharp.
    pub motion_blur: f32,
    /// Shutter angle in degrees, 180 is a half frame.
    pub motion_shutter: f32,
    /// Taps along the velocity per ray sample, 1 to 16.
    pub motion_samples: u32,
    /// Volumetric lights that shine through the smoke.
    pub volume_lights: [LookVolumeLight; MAX_VOLUME_LIGHTS],
    // ---- 0.22.0 phase 3: soot and clean smoke ----
    /// Colour of the soot the smoke carries near the flame.
    pub soot_albedo: [f32; 3],
    /// How strongly heat and density mix in the soot albedo, 0 to 1.
    pub soot_strength: f32,
    /// Light that scattered more than once, lifting the shadowed interior.
    pub multiple_scattering: f32,
    // ---- 0.22.0 phase 3c: studio stage and rim light ----
    /// Set draws the dark studio backdrop and lights the stage ground.
    pub stage_on: u32,
    /// Set draws the dark rough stage ground with its contact shadow.
    pub stage_ground_on: u32,
    /// Colour of the stage ground.
    pub stage_ground_color: [f32; 3],
    /// 0 is a mirror, 1 is fully matte.
    pub stage_ground_roughness: f32,
    /// How strongly the volume darkens the stage ground, 0 to 1.
    pub stage_contact_shadow: f32,
    /// Strength of the cool environment gradient, 0 turns it off.
    pub stage_environment: f32,
    /// Set turns the cool rim light on.
    pub rim_on: u32,
    /// Direction toward the cool rim light, normalised when packed.
    pub rim_direction: [f32; 3],
    /// Colour of the cool rim light.
    pub rim_color: [f32; 3],
    /// Brightness of the cool rim light, 25 to 40 percent of the key.
    pub rim_intensity: f32,
    /// Strength of the time-varying 4D detail erosion on smoke density.
    pub detail_strength: f32,
    /// Detail frequency in multiples of the base smoke frequency (2 to 4).
    pub detail_scale: f32,
    /// Animation speed of the detail noise in cycles per second.
    pub detail_speed: f32,
    /// How strongly the detail noise carves holes inside dense smoke.
    pub detail_interior: f32,
    // ---- 0.52.0 render quality: physical fire shading and the scene ----
    /// 0 keeps the hand-made ramp; 1 turns on the physical blackbody with
    /// fuel-reaction-weighted emission, the blue base band and soot absorption.
    pub fire_model: u32,
    /// Fuel burn rate in inverse seconds used to read the reaction front.
    pub fuel_burn_rate: f32,
    /// Emissive/absorption split of hot flame against cool smoke, 0 to 1.
    /// Zero keeps the old render; higher values boost the hot core emission
    /// and cut its absorption so smoke stays above the flame.
    pub smoke_fire_split: f32,
    /// Extinction added per unit of hot soot density, 0 to 8.
    pub soot_density: f32,
    /// How much soot absorbs its own emission, 0 to 1.
    pub soot_emission: f32,
    /// Blue chemiluminescence strength at the flame base.
    pub blue_emission: f32,
    /// Temperature in simulation units where the blue band peaks.
    pub blue_temperature: f32,
    /// Kelvin at temperature 0 of the physical blackbody.
    pub temperature_min_k: f32,
    /// Kelvin at temperature 4 of the physical blackbody.
    pub temperature_max_k: f32,
    /// Render-time curl-noise warp of density and temperature, in grid cells.
    pub detail_warp: f32,
    /// 1 draws the scene floor and sky with the key light shadow.
    pub scene_on: u32,
    /// Checker contrast of the scene floor, 0 plain to 1 full checker.
    pub scene_checker: f32,
    /// Checker cell size in metres.
    pub scene_ground_size: f32,
    /// Distance fog density of the scene, 0 none.
    pub scene_fog: f32,
    /// First checker colour of the scene floor.
    pub scene_ground_a: [f32; 3],
    /// Second checker colour of the scene floor.
    pub scene_ground_b: [f32; 3],
    /// Horizon band softness of the scene sky, in direction.y units.
    pub scene_horizon: f32,
    /// Sun shadow strength the floor receives from the volume, 0 to 1.
    pub scene_sun: f32,
    /// True draws the floor only as a shadow catcher: its shadow darkens the
    /// sky and the floor material itself is invisible.
    pub ground_shadow_catcher: u32,
    /// True lets the viewport draw and drag the rotation gizmo.
    pub rotation_gizmo: u32,
    /// True draws the sky from the loaded HDR bands instead of the gradient.
    pub sky_hdr_on: u32,
}

/// Moves a shading term towards one by `strength`. A strength of one keeps the
/// value exactly, so a default project shades to the same numbers as before.
pub fn blend_towards_one(term: f32, strength: f32) -> f32 {
    let strength = strength.clamp(0.0, 1.0);
    if strength < 1.0 {
        1.0 + (term - 1.0) * strength
    } else {
        term
    }
}

/// The emission control points the ramp ships with: embers, fire, a hot core.
pub fn emission_stops() -> [[f32; 4]; RAMP_POINTS] {
    [
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 0.28, 0.05, 0.35],
        [1.0, 0.62, 0.18, 0.70],
        [1.0, 0.95, 0.85, 1.0],
    ]
}

/// The density ramp the render settings ship with: thin smoke dark and cool,
/// dense smoke pale and neutral.
pub fn density_stops() -> [[f32; 4]; RAMP_POINTS] {
    [
        [0.06, 0.07, 0.09, 0.0],
        [0.42, 0.46, 0.52, 0.35],
        [0.82, 0.85, 0.90, 0.70],
        [1.0, 1.0, 1.0, 1.0],
    ]
}

/// The linear sRGB colour of a blackbody light at `kelvin`, normalised so the
/// brightest channel is one. Warm 2200 to 3200 K keys and cool 6500 to 8000 K
/// rims use this.
pub fn kelvin_color(kelvin: f32) -> [f32; 3] {
    let t = (kelvin.clamp(1000.0, 40000.0) / 100.0) as f64;
    let red = if t <= 66.0 {
        255.0
    } else {
        (329.698_727_446 * (t - 60.0).powf(-0.133_204_759_2)).clamp(0.0, 255.0)
    };
    let green = if t <= 66.0 {
        (99.470_802_586_1 * t.ln() - 161.119_568_166_1).clamp(0.0, 255.0)
    } else {
        (288.122_169_528_3 * (t - 60.0).powf(-0.075_514_849_2)).clamp(0.0, 255.0)
    };
    let blue = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        (138.517_731_223_1 * (t - 10.0).ln() - 305.044_792_730_7).clamp(0.0, 255.0)
    };
    let linear = |channel: f64| {
        let value = channel / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let rgb = [linear(red), linear(green), linear(blue)];
    let max = rgb[0].max(rgb[1]).max(rgb[2]).max(1.0e-4);
    [
        (rgb[0] / max) as f32,
        (rgb[1] / max) as f32,
        (rgb[2] / max) as f32,
    ]
}

/// A direction from an azimuth and an elevation in degrees, the same as
/// `DirectionalLightParams::direction`.
pub fn direction_from_angles(azimuth: f32, elevation: f32) -> [f32; 3] {
    let azimuth = azimuth.to_radians();
    let elevation = elevation.clamp(-90.0, 90.0).to_radians();
    let horizontal = elevation.cos();
    let x = azimuth.sin() * horizontal;
    let z = azimuth.cos() * horizontal;
    let y = elevation.sin();
    let length = (x * x + y * y + z * z).sqrt().max(1.0e-4);
    [x / length, y / length, z / length]
}

/// The emissive colour of the ramp at `position`, 0 at the first stop and 1 at
/// the last.
pub fn emission_at(stops: &[[f32; 4]; RAMP_POINTS], position: f32) -> [f32; 3] {
    let position = position.clamp(0.0, 1.0);
    let mut color = [stops[0][0], stops[0][1], stops[0][2]];
    for index in 1..RAMP_POINTS {
        let point = stops[index];
        let previous = stops[index - 1][3];
        let span = (point[3] - previous).max(1.0e-5);
        let t = ((position - previous) / span).clamp(0.0, 1.0);
        let target = [point[0], point[1], point[2]];
        for channel in 0..3 {
            color[channel] += (target[channel] - color[channel]) * t;
        }
    }
    color
}

impl Default for LookSettings {
    fn default() -> Self {
        Self::legacy()
    }
}

impl LookSettings {
    /// The old look: no ramp, no lights, no depth of field.
    pub fn legacy() -> Self {
        Self {
            enabled: false,
            ramp: blackbody_ramp(),
            ramp_blackbody: 1,
            tonemap: 0,
            exposure: 0.0,
            gamma: 2.2,
            bloom: 0.25,
            bloom_threshold: 1.2,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: 0,
            background_top: [0.02, 0.03, 0.05],
            background_bottom: [0.05, 0.05, 0.06],
            lights: [LookLight::OFF; MAX_LIGHTS],
            quality: 1,
            pass: 0,
            velocity_scale: 0.0,
            pressure_scale: 1.0,
            iso_threshold: 0.35,
            shade_gain: 1.4,
            ramp_source: 0,
            ramp_scale: 1.0,
            key_direction: DEFAULT_KEY,
            key_intensity: 1.05,
            ambient: 0.14,
            curve: [
                [0.0, 0.0],
                [1.0 / 3.0, 1.0 / 3.0],
                [2.0 / 3.0, 2.0 / 3.0],
                [1.0, 1.0],
            ],
            curve_on: 0,
            contrast: 1.0,
            key_color: [1.0; 3],
            ambient_color: [1.0; 3],
            sky_top: [0.05, 0.09, 0.20],
            sky_horizon: [0.42, 0.30, 0.32],
            sky_bottom: [0.03, 0.03, 0.05],
            sky_strength: 0.0,
            sky_noise: 0.0,
            sky_stars: 0.0,
            ground_on: 0,
            ground_height: -1.0,
            ground_color: [0.16, 0.15, 0.15],
            ground_roughness: 0.85,
            ground_soft: 1.6,
            ground_shadows: 1,
            shade_albedo: [0.88, 0.92, 0.96],
            shade_scatter: 1.0,
            shade_shadow: 1.0,
            shade_emission: 1.0,
            shade_steps: 0,
            shade_jitter: 1,
            shade_on: 0,
            blur_on: 0,
            blur_radius: 2.0,
            blur_passes: 2,
            remap_on: 0,
            remap_low: 0.02,
            remap_high: 1.0,
            remap_curve: 1.0,
            remap_clamp: 1,
            xform_on: 0,
            xform_position: [0.0; 3],
            xform_rotation: [0.0; 3],
            xform_scale: [1.0; 3],
            volume_processing: VolumeLook::default(),
            shadows_on: 1,
            shadow_strength: 1.0,
            self_shadow: 1,
            self_shadow_strength: 1.0,
            self_shadow_steps: 8,
            smoke_absorption: 0.0,
            smoke_fire_split: 0.0,
            scatter_on: 1,
            scatter_amount: 1.0,
            scatter_color: [1.0, 1.0, 1.0],
            scatter_anisotropy: 0.0,
            light_steps: 0,
            emission_ramp_on: 0,
            emission_source: 0,
            emission_ramp: emission_stops(),
            emission_temperature_ramp: [[0.0; 5]; EMISSION_RAMP_MAX],
            emission_temperature_count: 0,
            emission_density_ramp: [[0.0; 5]; EMISSION_RAMP_MAX],
            emission_density_count: 0,
            self_shadow_distance: 0.65,
            density_ramp_on: 0,
            density_ramp: density_stops(),
            vibrance: 0.0,
            brightness: 1.0,
            saturation: 1.0,
            swizzle: 0,
            vignette_width: 0.4,
            vignette_offset: 0.0,
            vignette_roundness: 1.0,
            vignette_intensity: 0.0,
            dithering: 0.0,
            style: 0,
            pixel_size: 8.0,
            quantize_levels: 8.0,
            bloom_radius: 1.0,
            alpha_blend: 0,
            emissive_alpha: 0,
            invert_alpha: 0,
            shapes_rendering: 1,
            shapes_masking: 1.0,
            invert_shapes_alpha: 0,
            volume_occlude_particles: 0,
            particles_occlude_volume: 0,
            render_volume: 1,
            render_particles: 1,
            smoke_range_min: 0.0,
            smoke_range_max: 1.0,
            flames_range_min: 0.0,
            flames_range_max: 1.0,
            temperature_range_min: 0.0,
            temperature_range_max: 1.0,
            depth_min: 0.0,
            depth_max: 100.0,
            mv_outer_blur: 0.0,
            mv_inner_blur: 0.0,
            volumetric_shadow_intensity: 1.0,
            shapes_shadow_intensity: 1.0,
            shadow_density_clamp: 0.0,
            smoke_shadow_density: 1.0,
            smoke_shadow_intensity: 1.0,
            flames_contribution: 0.0,
            scattering_radius: 0.0,
            scattering_occlusion: 0.0,
            shadow_softness: 0.0,
            cloud_powder: 0.0,
            ao_active: 0,
            ao_intensity: 0.0,
            ao_radius: 1.5,
            ao_direct_scale: 1.0,
            ao_direct_max: 0.0,
            ao_emissive_scale: 1.0,
            ao_emissive_max: 0.0,
            ao_tint: [0.0; 3],
            render_flames: 1,
            flames_remap_min: 0.0,
            flames_remap_max: 1.0,
            flames_remap_ramp: 1.0,
            flames_remap_clamp: 0,
            shaping_flames: 1.0,
            shaping_density: 1.0,
            flames_coloring: 0,
            flames_colour: [1.0, 0.5, 0.1],
            flames_translucent: 0,
            flames_translucent_level: 1.0,
            flames_translucent_width: 0.5,
            flames_min_limit: 0.0,
            flames_density_scale: 1.0,
            flames_opacity: 1.0,
            render_smoke: 1,
            smoke_remap_temperature: 0,
            smoke_remap_min: 0.0,
            smoke_remap_max: 1.0,
            smoke_remap_ramp: 1.0,
            smoke_coloring: 0,
            smoke_colour: [0.66, 0.68, 0.72],
            smoke_min_limit: 0.0,
            smoke_density_clamp: 0.0,
            smoke_density_scale: 1.0,
            spot_on: 0,
            spot_position: [0.9, 0.9, 0.9],
            spot_color: [1.0, 0.82, 0.58],
            spot_intensity: 0.0,
            spot_direction_mode: 0,
            spot_azimuth: -45.0,
            spot_elevation: 45.0,
            spot_cone_angle: 28.0,
            spot_target: [0.0; 3],
            shade_colour_on: 0,
            shade_colour: [0.88, 0.92, 0.96],
            camera_look_on: 0,
            camera_look_at: [0.0; 3],
            spot_penumbra: 0.0,
            spot_bulb: 0.0,
            camera_look_fov: 0.0,
            camera_look_space: 0,
            camera_look_position: [0.0; 3],
            camera_look_radius: 3.0,
            camera_look_yaw: 0.0,
            camera_look_pitch: 0.0,
            render_fuel: 0,
            fuel_min_limit: 0.0,
            fuel_density_scale: 1.0,
            fuel_range_min: 0.0,
            fuel_range_max: 1.0,
            fuel_color: [1.0, 0.55, 0.15],
            motion_blur: 0.0,
            motion_shutter: 180.0,
            motion_samples: 4,
            volume_lights: [LookVolumeLight::OFF; MAX_VOLUME_LIGHTS],
            soot_albedo: [0.27, 0.23, 0.21],
            soot_strength: 1.0,
            multiple_scattering: 0.0,
            stage_on: 0,
            stage_ground_on: 0,
            stage_ground_color: [0.12, 0.135, 0.16],
            stage_ground_roughness: 0.84,
            stage_contact_shadow: 0.85,
            stage_environment: 0.0,
            rim_on: 0,
            rim_direction: [0.0, 1.0, 0.0],
            rim_color: [1.0; 3],
            rim_intensity: 0.0,
            detail_strength: 0.48,
            detail_scale: 2.4,
            detail_speed: 0.70,
            detail_interior: 0.70,
            fire_model: 0,
            fuel_burn_rate: 3.0,
            soot_density: 1.5,
            soot_emission: 0.6,
            blue_emission: 0.8,
            blue_temperature: 1.5,
            temperature_min_k: 900.0,
            temperature_max_k: 2600.0,
            detail_warp: 0.0,
            scene_on: 0,
            scene_checker: 0.85,
            scene_ground_size: 0.25,
            scene_fog: 0.0,
            scene_ground_a: [0.20, 0.20, 0.22],
            scene_ground_b: [0.07, 0.07, 0.08],
            scene_horizon: 0.12,
            scene_sun: 1.0,
            ground_shadow_catcher: 0,
            rotation_gizmo: 0,
            sky_hdr_on: 0,
        }
    }

    /// The new look with the fire ramp, the studio stage and its light rig.
    pub fn fire() -> Self {
        Self {
            enabled: true,
            ramp: blackbody_ramp(),
            ramp_blackbody: 1,
            tonemap: 0,
            exposure: 0.0,
            gamma: 2.2,
            bloom: 0.25,
            bloom_threshold: 1.2,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: 1,
            background_top: [0.10, 0.13, 0.17],
            background_bottom: [0.03, 0.04, 0.055],
            lights: [LookLight::OFF; MAX_LIGHTS],
            quality: 1,
            pass: 0,
            velocity_scale: 0.0,
            pressure_scale: 1.0,
            iso_threshold: 0.35,
            shade_gain: 1.4,
            ramp_source: 0,
            ramp_scale: 1.0,
            key_direction: direction_from_angles(-38.0, 46.0),
            key_intensity: 1.05,
            ambient: 0.04,
            curve: [
                [0.0, 0.0],
                [1.0 / 3.0, 1.0 / 3.0],
                [2.0 / 3.0, 2.0 / 3.0],
                [1.0, 1.0],
            ],
            curve_on: 0,
            contrast: 1.0,
            key_color: kelvin_color(3000.0),
            ambient_color: kelvin_color(8000.0),
            sky_top: [0.05, 0.09, 0.20],
            sky_horizon: [0.42, 0.30, 0.32],
            sky_bottom: [0.03, 0.03, 0.05],
            sky_strength: 0.0,
            sky_noise: 0.0,
            sky_stars: 0.0,
            ground_on: 0,
            ground_height: -1.0,
            ground_color: [0.16, 0.15, 0.15],
            ground_roughness: 0.85,
            ground_soft: 1.6,
            ground_shadows: 1,
            shade_albedo: [0.88, 0.92, 0.96],
            shade_scatter: 1.0,
            shade_shadow: 1.0,
            shade_emission: 1.0,
            shade_steps: 0,
            shade_jitter: 1,
            shade_on: 0,
            blur_on: 0,
            blur_radius: 2.0,
            blur_passes: 2,
            remap_on: 0,
            remap_low: 0.02,
            remap_high: 1.0,
            remap_curve: 1.0,
            remap_clamp: 1,
            xform_on: 0,
            xform_position: [0.0; 3],
            xform_rotation: [0.0; 3],
            xform_scale: [1.0; 3],
            volume_processing: VolumeLook::default(),
            shadows_on: 1,
            shadow_strength: 1.0,
            self_shadow: 1,
            self_shadow_strength: 1.0,
            self_shadow_steps: 8,
            smoke_absorption: 2.0,
            smoke_fire_split: 0.0,
            scatter_on: 1,
            scatter_amount: 1.0,
            scatter_color: [1.0, 1.0, 1.0],
            scatter_anisotropy: 0.0,
            light_steps: 40,
            emission_ramp_on: 0,
            emission_source: 0,
            emission_ramp: emission_stops(),
            emission_temperature_ramp: [[0.0; 5]; EMISSION_RAMP_MAX],
            emission_temperature_count: 0,
            emission_density_ramp: [[0.0; 5]; EMISSION_RAMP_MAX],
            emission_density_count: 0,
            self_shadow_distance: 0.65,
            density_ramp_on: 0,
            density_ramp: density_stops(),
            vibrance: 0.0,
            brightness: 1.0,
            saturation: 1.0,
            swizzle: 0,
            vignette_width: 0.4,
            vignette_offset: 0.0,
            vignette_roundness: 1.0,
            vignette_intensity: 0.22,
            dithering: 0.4,
            style: 0,
            pixel_size: 8.0,
            quantize_levels: 8.0,
            bloom_radius: 1.0,
            alpha_blend: 0,
            emissive_alpha: 0,
            invert_alpha: 0,
            shapes_rendering: 1,
            shapes_masking: 1.0,
            invert_shapes_alpha: 0,
            volume_occlude_particles: 0,
            particles_occlude_volume: 0,
            render_volume: 1,
            render_particles: 1,
            smoke_range_min: 0.0,
            smoke_range_max: 1.0,
            flames_range_min: 0.0,
            flames_range_max: 1.0,
            temperature_range_min: 0.0,
            temperature_range_max: 1.0,
            depth_min: 0.0,
            depth_max: 100.0,
            mv_outer_blur: 0.0,
            mv_inner_blur: 0.0,
            volumetric_shadow_intensity: 1.0,
            shapes_shadow_intensity: 1.0,
            shadow_density_clamp: 0.8,
            smoke_shadow_density: 1.0,
            smoke_shadow_intensity: 1.0,
            flames_contribution: 0.0,
            scattering_radius: 0.0,
            scattering_occlusion: 0.0,
            shadow_softness: 0.0,
            cloud_powder: 0.0,
            ao_active: 0,
            ao_intensity: 0.0,
            ao_radius: 1.5,
            ao_direct_scale: 1.0,
            ao_direct_max: 0.0,
            ao_emissive_scale: 1.0,
            ao_emissive_max: 0.0,
            ao_tint: [0.0; 3],
            render_flames: 1,
            flames_remap_min: 0.0,
            flames_remap_max: 1.0,
            flames_remap_ramp: 1.0,
            flames_remap_clamp: 0,
            shaping_flames: 1.0,
            shaping_density: 1.0,
            flames_coloring: 0,
            flames_colour: [1.0, 0.5, 0.1],
            flames_translucent: 0,
            flames_translucent_level: 1.0,
            flames_translucent_width: 0.5,
            flames_min_limit: 0.0,
            flames_density_scale: 1.0,
            flames_opacity: 1.0,
            render_smoke: 1,
            smoke_remap_temperature: 0,
            smoke_remap_min: 0.0,
            smoke_remap_max: 1.0,
            smoke_remap_ramp: 1.0,
            smoke_coloring: 0,
            smoke_colour: [0.66, 0.68, 0.72],
            smoke_min_limit: 0.0,
            smoke_density_clamp: 0.0,
            smoke_density_scale: 1.0,
            spot_on: 0,
            spot_position: [0.9, 0.9, 0.9],
            spot_color: [1.0, 0.82, 0.58],
            spot_intensity: 0.0,
            spot_direction_mode: 0,
            spot_azimuth: -45.0,
            spot_elevation: 45.0,
            spot_cone_angle: 28.0,
            spot_target: [0.0; 3],
            shade_colour_on: 0,
            shade_colour: [0.88, 0.92, 0.96],
            camera_look_on: 0,
            camera_look_at: [0.0; 3],
            spot_penumbra: 0.0,
            spot_bulb: 0.0,
            camera_look_fov: 0.0,
            camera_look_space: 0,
            camera_look_position: [0.0; 3],
            camera_look_radius: 3.0,
            camera_look_yaw: 0.0,
            camera_look_pitch: 0.0,
            render_fuel: 0,
            fuel_min_limit: 0.0,
            fuel_density_scale: 1.0,
            fuel_range_min: 0.0,
            fuel_range_max: 1.0,
            fuel_color: [1.0, 0.55, 0.15],
            motion_blur: 0.0,
            motion_shutter: 180.0,
            motion_samples: 4,
            volume_lights: [LookVolumeLight::OFF; MAX_VOLUME_LIGHTS],
            soot_albedo: [0.27, 0.23, 0.21],
            soot_strength: 1.0,
            multiple_scattering: 0.45,
            stage_on: 1,
            stage_ground_on: 1,
            stage_ground_color: [0.12, 0.135, 0.16],
            stage_ground_roughness: 0.84,
            stage_contact_shadow: 0.85,
            stage_environment: 0.75,
            rim_on: 1,
            rim_direction: direction_from_angles(140.0, 28.0),
            rim_color: kelvin_color(8000.0),
            rim_intensity: 1.05 * 0.34,
            detail_strength: 0.48,
            detail_scale: 2.4,
            detail_speed: 0.70,
            detail_interior: 0.70,
            fire_model: 0,
            fuel_burn_rate: 3.0,
            soot_density: 1.5,
            soot_emission: 0.6,
            blue_emission: 0.8,
            blue_temperature: 1.5,
            temperature_min_k: 900.0,
            temperature_max_k: 2600.0,
            detail_warp: 0.0,
            scene_on: 0,
            scene_checker: 0.85,
            scene_ground_size: 0.25,
            scene_fog: 0.0,
            scene_ground_a: [0.20, 0.20, 0.22],
            scene_ground_b: [0.07, 0.07, 0.08],
            scene_horizon: 0.12,
            scene_sun: 1.0,
            ground_shadow_catcher: 0,
            rotation_gizmo: 0,
            sky_hdr_on: 0,
        }
    }

    /// The 0.52.0 block: the 620 floats plus the physical fire and scene lanes.
    pub fn pack_v052(&self) -> [f32; LOOK_FLOATS_V052] {
        let base = self.pack_v046();
        let mut out = [0.0f32; LOOK_FLOATS_V052];
        out[..LOOK_FLOATS_V046].copy_from_slice(&base);
        let at = LOOK_FLOATS_V046;
        out[at..at + 4].copy_from_slice(&[
            self.fire_model as f32,
            self.fuel_burn_rate.max(0.0),
            self.soot_density.clamp(0.0, 8.0),
            self.soot_emission.clamp(0.0, 1.0),
        ]);
        out[at + 4..at + 8].copy_from_slice(&[
            self.blue_emission.max(0.0),
            self.blue_temperature,
            self.temperature_min_k.max(300.0),
            self.temperature_max_k
                .max(self.temperature_min_k.max(300.0)),
        ]);
        out[at + 8..at + 12].copy_from_slice(&[
            self.detail_warp.clamp(0.0, 4.0),
            f32::from(u8::from(self.ground_shadow_catcher > 0)),
            0.0,
            f32::from(u8::from(self.sky_hdr_on > 0)),
        ]);
        out[at + 12..at + 16].copy_from_slice(&[
            self.scene_on as f32,
            self.scene_checker.clamp(0.0, 1.0),
            self.scene_ground_size.max(0.001),
            self.scene_fog.max(0.0),
        ]);
        out[at + 16..at + 20].copy_from_slice(&[
            self.scene_ground_a[0],
            self.scene_ground_a[1],
            self.scene_ground_a[2],
            self.scene_horizon.max(0.001),
        ]);
        out[at + 20..at + 24].copy_from_slice(&[
            self.scene_ground_b[0],
            self.scene_ground_b[1],
            self.scene_ground_b[2],
            self.scene_sun.clamp(0.0, 1.0),
        ]);
        out
    }

    /// How strongly heat and density mix soot into the smoke albedo, 0 to 1.
    pub fn soot_mix(&self, temperature: f32, density: f32) -> f32 {
        let hot = ((temperature - 0.35) / 1.45).clamp(0.0, 1.0);
        let hot = hot * hot * (3.0 - 2.0 * hot);
        let dense = (((density - 1.0) / 1.6).clamp(0.0, 1.0) * 0.22).clamp(0.0, 1.0);
        hot.max(dense) * self.soot_strength.clamp(0.0, 1.0)
    }

    /// The colour the smoke scatters at a sample: cool grey clean smoke above,
    /// dark soot near the flame.
    pub fn smoke_albedo(&self, temperature: f32, density: f32) -> [f32; 3] {
        let mix = self.soot_mix(temperature, density);
        let clean = self.shade_albedo;
        let soot = self.soot_albedo;
        [
            clean[0] + (soot[0] - clean[0]) * mix,
            clean[1] + (soot[1] - clean[1]) * mix,
            clean[2] + (soot[2] - clean[2]) * mix,
        ]
    }

    /// The shadow term after multiple scattering. The old look keeps the
    /// single-scattered shadow; the new look lifts it by up to `0.62` of the
    /// multiple scattering amount, so a fully shadowed interior stays a dark
    /// grey and the lit face is about 3.5 times brighter.
    pub fn ms_lift(&self, shadow: f32) -> f32 {
        if !self.enabled {
            return shadow;
        }
        let ms = self.multiple_scattering.clamp(0.0, 1.0);
        (shadow + ms * 0.62 * (1.0 - shadow.clamp(0.0, 1.0))).clamp(0.0, 1.0)
    }

    /// The uniform block, 18 `vec4`s in the order `look.wgsl` reads them.
    /// The light a sample of the smoke keeps after the light march, which is
    /// the smoke shadowing itself. One means no self shadow at all.
    pub fn shadow_term(&self, transmittance: f32, shadow_density: f32) -> f32 {
        if self.self_shadow == 0 {
            return 1.0;
        }
        let term = (transmittance * shadow_density).clamp(0.0, 1.0);
        blend_towards_one(term, self.self_shadow_strength)
    }

    /// How much of the ground shadow the volume and the solids keep. One means
    /// no shadow on the floor.
    pub fn ground_shadow_term(&self, shadow: f32) -> f32 {
        if self.shadows_on == 0 {
            return 1.0;
        }
        blend_towards_one(shadow.clamp(0.0, 1.0), self.shadow_strength)
    }

    /// The multiplier on the scattered light of one sample.
    pub fn scatter_term(&self, base: f32) -> f32 {
        if self.scatter_on == 0 {
            return 0.0;
        }
        base * self.scatter_amount
    }

    /// What the emission ramp reads at a sample: the solver temperature on the
    /// scale the blackbody ramp already uses, or the density, both folded into
    /// 0 to 1.
    pub fn emission_position(&self, temperature: f32, density: f32) -> f32 {
        if self.emission_source == 1 {
            density.clamp(0.0, 1.0)
        } else {
            (temperature / 4.0).clamp(0.0, 1.0)
        }
    }

    /// The emissive colour of one sample. Zero when the ramp is off.
    pub fn emission_colour(&self, temperature: f32, density: f32) -> [f32; 3] {
        if self.emission_ramp_on == 0 {
            return [0.0; 3];
        }
        let temp_count = (self.emission_temperature_count as usize).min(EMISSION_RAMP_MAX);
        let dens_count = (self.emission_density_count as usize).min(EMISSION_RAMP_MAX);
        let mut colour = if temp_count > 0 {
            emission_at_value(
                &self.emission_temperature_ramp[..temp_count],
                (temperature / 4.0).clamp(0.0, 1.0),
            )
        } else {
            emission_at(
                &self.emission_ramp,
                self.emission_position(temperature, density),
            )
        };
        if dens_count > 0 {
            let density_colour = emission_at_value(
                &self.emission_density_ramp[..dens_count],
                density.clamp(0.0, 1.0),
            );
            for channel in 0..3 {
                colour[channel] *= density_colour[channel];
            }
        }
        colour
    }

    /// Steps of the short light march: the picked count, or the quality one.
    pub fn light_steps_or(&self, quality: f32) -> f32 {
        if self.light_steps == 0 {
            quality
        } else {
            self.light_steps.clamp(2, 256) as f32
        }
    }

    pub fn pack(&self) -> [f32; LOOK_FLOATS] {
        let mut out = [0.0f32; LOOK_FLOATS];
        out[0] = f32::from(u8::from(self.enabled));
        out[1] = self.tonemap as f32;
        out[2] = self.background as f32;
        out[3] = self.quality as f32;
        out[4] = self.exposure;
        out[5] = self.gamma.max(0.1);
        out[6] = self.bloom.max(0.0);
        out[7] = self.bloom_threshold.max(0.0);
        out[8] = self.dof_focus.max(0.0);
        out[9] = self.dof_strength.max(0.0);
        out[12..15].copy_from_slice(&self.background_top);
        out[16..19].copy_from_slice(&self.background_bottom);
        for (index, light) in self.lights.iter().enumerate() {
            let base = 20 + index * 4;
            out[base..base + 3].copy_from_slice(&light.position);
            out[base + 3] = light.radius.max(0.0);
            let color = 20 + MAX_LIGHTS * 4 + index * 4;
            out[color..color + 3].copy_from_slice(&light.color);
            out[color + 3] = light.strength.max(0.0);
        }
        for (index, point) in self.ramp.iter().enumerate() {
            let base = 84 + index * 4;
            out[base..base + 4].copy_from_slice(point);
        }
        // Pass id and the two data-pass scales, the last `vec4`.
        out[100] = self.pass as f32;
        out[101] = self.velocity_scale;
        out[102] = self.pressure_scale.max(1.0e-4);
        // Isosurface threshold and shaded gain, the last `vec4`.
        out[104] = self.iso_threshold.clamp(0.001, 4.0);
        out[105] = self.shade_gain.max(0.1);
        // What the ramp reads along, and the scale it is sampled on.
        out[106] = self.ramp_source as f32;
        out[107] = self.ramp_scale.max(1.0e-4);
        // Key and ambient light, colour and strength.
        out[108..111].copy_from_slice(&self.key_color);
        out[111] = self.key_intensity;
        out[112..115].copy_from_slice(&self.ambient_color);
        out[115] = self.ambient;
        // Sky: three stops, then strength, grain and stars.
        out[116..119].copy_from_slice(&self.sky_top);
        out[119] = self.sky_strength;
        out[120..123].copy_from_slice(&self.sky_horizon);
        out[123] = self.sky_noise;
        out[124..127].copy_from_slice(&self.sky_bottom);
        out[127] = self.sky_stars;
        // Ground: on, height, roughness, soft edge, then colour and shadows.
        out[128] = f32::from(u8::from(self.ground_on > 0));
        out[129] = self.ground_height;
        out[130] = self.ground_roughness;
        out[131] = self.ground_soft;
        out[132..135].copy_from_slice(&self.ground_color);
        out[135] = f32::from(u8::from(self.ground_shadows > 0));
        // Volume shade: albedo and steps, then the strengths and the switch.
        out[136..139].copy_from_slice(&self.shade_albedo);
        out[139] = self.shade_steps.min(512) as f32;
        out[140] = self.shade_scatter.max(0.0);
        out[141] = self.shade_shadow.clamp(0.0, 1.0);
        out[142] = self.shade_emission.max(0.0);
        out[143] = f32::from(u8::from(self.shade_on > 0));
        out[144] = f32::from(u8::from(self.shade_jitter > 0));
        // Volume processing: the blur, then the remap, then the transform.
        out[148] = self.blur_radius.max(0.0);
        out[149] = self.blur_passes.min(3) as f32;
        out[150] = f32::from(u8::from(self.blur_on > 0));
        out[152] = self.remap_low;
        out[153] = self.remap_high;
        out[154] = self.remap_curve.max(0.05);
        out[155] = f32::from(u8::from(self.remap_clamp > 0));
        out[151] = f32::from(u8::from(self.remap_on > 0));
        out[156] = self.xform_position[0];
        out[157] = self.xform_position[1];
        out[158] = self.xform_position[2];
        out[159] = f32::from(u8::from(self.xform_on > 0));
        out[160] = self.xform_rotation[0];
        out[161] = self.xform_rotation[1];
        out[162] = self.xform_rotation[2];
        out[164] = self.xform_scale[0];
        out[165] = self.xform_scale[1];
        out[166] = self.xform_scale[2];
        // Shadows and scattering, then the emission ramp.
        out[10] = f32::from(u8::from(self.shadows_on > 0));
        out[11] = self.shadow_strength.clamp(0.0, 1.0);
        out[145] = f32::from(u8::from(self.self_shadow > 0));
        out[146] = self.self_shadow_strength.clamp(0.0, 1.0);
        out[147] = self.smoke_absorption.max(0.0);
        out[163] = f32::from(u8::from(self.scatter_on > 0));
        out[167] = self.scatter_amount.max(0.0);
        // Scattering colour as a tint offset from white and the anisotropy,
        // in spare lanes of the frozen block so the default hash is unchanged.
        out[341] = self.scatter_color[0] - 1.0;
        out[342] = self.scatter_color[1] - 1.0;
        out[343] = self.scatter_color[2] - 1.0;
        out[334] = self.scatter_anisotropy.clamp(-1.0, 1.0);
        out[103] = self.light_steps.min(256) as f32;
        out[168] = f32::from(u8::from(self.emission_ramp_on > 0));
        out[169] = self.emission_source as f32;
        for (index, stop) in self.emission_ramp.iter().enumerate() {
            let base = 172 + index * 4;
            out[base..base + 4].copy_from_slice(stop);
        }
        // Density ramp: off writes zeros so the default hash holds, on packs the
        // four stops into spare lanes of the frozen uniform block.
        out[339] = f32::from(u8::from(self.density_ramp_on > 0));
        let density = if self.density_ramp_on > 0 {
            self.density_ramp
        } else {
            [[0.0; 4]; RAMP_POINTS]
        };
        out[288..292].copy_from_slice(&density[0]);
        out[221] = density[1][0];
        out[222] = density[1][1];
        out[223] = density[1][2];
        out[230] = density[1][3];
        out[231] = density[2][0];
        out[237] = density[2][1];
        out[238] = density[2][2];
        out[239] = density[2][3];
        out[247] = density[3][0];
        out[251] = density[3][1];
        out[269] = density[3][2];
        out[270] = density[3][3];
        // The scene grade and the output rows follow the ramp.
        out[188] = self.vibrance;
        out[189] = self.brightness.max(0.0);
        out[190] = self.saturation.max(0.0);
        out[191] = self.swizzle as f32;
        out[192] = self.vignette_width.clamp(0.0, 1.0);
        out[193] = self.vignette_offset;
        out[194] = self.vignette_roundness.max(0.0);
        out[195] = self.vignette_intensity.clamp(0.0, 1.0);
        out[196] = self.dithering.max(0.0);
        out[197] = self.style as f32;
        out[198] = self.pixel_size.max(1.0);
        out[199] = self.quantize_levels.max(2.0);
        out[200] = self.bloom_radius.max(0.0);
        out[201] = self.alpha_blend as f32;
        out[202] = self.emissive_alpha as f32;
        out[203] = f32::from(u8::from(self.invert_alpha > 0));
        out[204] = self.shapes_rendering as f32;
        out[205] = self.shapes_masking.clamp(0.0, 1.0);
        out[206] = f32::from(u8::from(self.invert_shapes_alpha > 0));
        out[207] = f32::from(u8::from(self.volume_occlude_particles > 0));
        out[208] = f32::from(u8::from(self.particles_occlude_volume > 0));
        out[209] = f32::from(u8::from(self.render_volume > 0));
        out[210] = f32::from(u8::from(self.render_particles > 0));
        out[211] = self.smoke_range_min;
        out[212] = self.smoke_range_max.max(1.0e-4);
        out[213] = self.flames_range_min;
        out[214] = self.flames_range_max.max(1.0e-4);
        out[215] = self.temperature_range_min;
        out[216] = self.temperature_range_max.max(1.0e-4);
        out[217] = self.depth_min;
        out[218] = self.depth_max.max(1.0e-4);
        out[219] = self.mv_outer_blur.max(0.0);
        out[220] = self.mv_inner_blur.max(0.0);
        // The shading rows follow the output rows.
        out[224] = self.volumetric_shadow_intensity.clamp(0.0, 1.0);
        out[225] = self.shapes_shadow_intensity.clamp(0.0, 1.0);
        out[226] = self.shadow_density_clamp.max(0.0);
        out[227] = self.smoke_shadow_density.max(0.0);
        out[228] = self.smoke_shadow_intensity.clamp(0.0, 1.0);
        out[232] = self.flames_contribution.max(0.0);
        out[233] = self.scattering_radius.max(0.0);
        out[234] = self.scattering_occlusion.clamp(0.0, 1.0);
        out[235] = self.shadow_softness.max(0.0);
        out[236] = self.cloud_powder.max(0.0);
        out[240] = f32::from(u8::from(self.ao_active > 0));
        out[241] = self.ao_intensity.max(0.0);
        out[242] = self.ao_radius.max(0.0);
        out[243] = self.ao_direct_scale.max(0.0);
        out[244] = self.ao_direct_max.clamp(0.0, 1.0);
        out[245] = self.ao_emissive_scale.max(0.0);
        out[246] = self.ao_emissive_max.clamp(0.0, 1.0);
        out[247] = 0.0;
        out[248..251].copy_from_slice(&self.ao_tint);
        out[252] = f32::from(u8::from(self.render_flames > 0));
        out[253] = self.flames_remap_min;
        out[254] = self.flames_remap_max.max(1.0e-4);
        out[255] = self.flames_remap_ramp.max(0.05);
        out[256] = f32::from(u8::from(self.flames_remap_clamp > 0));
        out[257] = self.shaping_flames.max(0.0);
        out[258] = self.shaping_density.max(0.0);
        out[259] = self.flames_coloring as f32;
        out[260..263].copy_from_slice(&self.flames_colour);
        out[263] = f32::from(u8::from(self.flames_translucent > 0));
        out[264] = self.flames_translucent_level.max(0.0);
        out[265] = self.flames_translucent_width.max(0.0);
        out[266] = self.flames_min_limit.max(0.0);
        out[267] = self.flames_density_scale.max(0.0);
        out[268] = self.flames_opacity.clamp(0.0, 1.0);
        out[272] = f32::from(u8::from(self.render_smoke > 0));
        out[273] = f32::from(u8::from(self.smoke_remap_temperature > 0));
        out[274] = self.smoke_remap_min;
        out[275] = self.smoke_remap_max.max(1.0e-4);
        out[276] = self.smoke_remap_ramp.max(0.05);
        out[277] = self.smoke_coloring as f32;
        out[278..281].copy_from_slice(&self.smoke_colour);
        out[284] = self.smoke_min_limit.max(0.0);
        out[285] = self.smoke_density_clamp.max(0.0);
        out[286] = self.smoke_density_scale.max(0.0);
        // 0.60.0 emissive/absorption split lives in the unused smoke_c.w lane
        // (smoke_pad is density stop 0 and flames_d.y/z are density stops
        // when the density ramp is on).
        out[287] = self.smoke_fire_split.clamp(0.0, 1.0);
        // 0.15.0 block, appended so the 0.14.0 floats keep their values.
        out[292] = f32::from(u8::from(self.spot_on > 0));
        out[293..296].copy_from_slice(&self.spot_position);
        out[296..299].copy_from_slice(&self.spot_color);
        out[299] = self.spot_intensity.max(0.0);
        out[300] = self.spot_azimuth;
        out[301] = self.spot_elevation;
        out[302] = self.spot_cone_angle.clamp(1.0, 89.0);
        out[303] = self.spot_direction_mode as f32;
        out[304..307].copy_from_slice(&self.spot_target);
        out[308..311].copy_from_slice(&self.shade_colour);
        out[311] = f32::from(u8::from(self.shade_colour_on > 0));
        out[312..315].copy_from_slice(&self.camera_look_at);
        out[315] = f32::from(u8::from(self.camera_look_on > 0));
        // 0.16.0 block, appended so the 0.15.0 floats keep their values.
        out[316] = self.spot_penumbra.clamp(0.0, 89.0);
        out[317] = self.spot_bulb.max(0.0);
        out[318] = self.camera_look_fov.clamp(0.0, 150.0);
        out[319] = self.camera_look_space as f32;
        out[320..323].copy_from_slice(&self.camera_look_position);
        out[323] = self.camera_look_radius.max(0.0);
        out[324] = self.camera_look_yaw;
        out[325] = self.camera_look_pitch;
        // 0.18.0 block, appended so the old look hash keeps its value.
        out[328] = f32::from(u8::from(self.render_fuel > 0));
        out[329] = self.fuel_min_limit.max(0.0);
        out[330] = self.fuel_density_scale.max(0.0);
        out[331] = self.motion_blur.max(0.0);
        out[332] = self.fuel_range_min;
        out[333] = self.fuel_range_max.max(1.0e-4);
        out[336..339].copy_from_slice(&self.fuel_color);
        // 0.22.0: blackbody ramp switch, appended so the old look block keeps
        // its layout. 1 selects the LOOK SPEC blackbody ramp.
        out[340] = f32::from(u8::from(self.ramp_blackbody > 0));
        // 0.22.0 phase 3: soot albedo rgb and strength.
        out[344..347].copy_from_slice(&self.soot_albedo);
        out[347] = self.soot_strength.clamp(0.0, 1.0);
        // 0.22.0 phase 3b: multiple scattering, in the first lane of its vec4.
        out[348] = self.multiple_scattering.clamp(0.0, 1.0);
        // 0.22.0 phase 3c: stage controls, ground and rim.
        out[352] = f32::from(u8::from(self.stage_on > 0));
        out[353] = f32::from(u8::from(self.stage_ground_on > 0));
        out[354] = self.stage_ground_roughness.clamp(0.0, 1.0);
        out[355] = self.stage_contact_shadow.clamp(0.0, 1.0);
        out[356..359].copy_from_slice(&self.stage_ground_color);
        out[359] = self.stage_environment.max(0.0);
        let rim_length = (self.rim_direction[0] * self.rim_direction[0]
            + self.rim_direction[1] * self.rim_direction[1]
            + self.rim_direction[2] * self.rim_direction[2])
            .sqrt()
            .max(1.0e-4);
        out[360] = self.rim_direction[0] / rim_length;
        out[361] = self.rim_direction[1] / rim_length;
        out[362] = self.rim_direction[2] / rim_length;
        out[363] = f32::from(u8::from(self.rim_on > 0));
        out[364..367].copy_from_slice(&self.rim_color);
        out[367] = self.rim_intensity.max(0.0);
        // 0.22.0 phase 4c: time-varying detail erosion controls.
        out[368] = self.detail_strength.max(0.0);
        out[369] = self.detail_scale.clamp(2.0, 4.0);
        out[370] = self.detail_speed.max(0.0);
        out[371] = self.detail_interior.clamp(0.0, 1.0);
        // 0.32.0: the split Volume Processing block, 12 vec4s after the
        // frozen 372-float frame.
        let vp = &self.volume_processing;
        out[372..376].copy_from_slice(&[
            vp.blur_mode as f32,
            vp.motion_blur.max(0.0),
            vp.styles[0] as f32,
            vp.styles[1] as f32,
        ]);
        out[376..380].copy_from_slice(&[
            vp.styles[2] as f32,
            vp.styles[3] as f32,
            vp.sharpen[0],
            vp.sharpen[1],
        ]);
        out[380..384].copy_from_slice(&[vp.sharpen[2], vp.sharpen[3], vp.sharpen[4], vp.dilate[0]]);
        out[384..388].copy_from_slice(&[vp.dilate[1], vp.dilate[2], vp.dilate[3], vp.dilate[4]]);
        out[388..392].copy_from_slice(&[
            vp.dilate_softness.max(0.0),
            vp.mod_active as f32,
            vp.mod_source as f32,
            vp.mod_target as f32,
        ]);
        out[392..396].copy_from_slice(&[
            vp.mod_operator as f32,
            vp.mod_interp as f32,
            vp.mod_masking as f32,
            vp.mod_source_range[0],
        ]);
        out[396..400].copy_from_slice(&[
            vp.mod_source_range[1],
            vp.mod_target_range[0],
            vp.mod_target_range[1],
            vp.mod_curve[0],
        ]);
        out[400..404].copy_from_slice(&[
            vp.mod_curve[1],
            vp.mod_curve[2],
            vp.mod_curve[3],
            vp.mod_masking_range[0],
        ]);
        out[404..408].copy_from_slice(&[
            vp.mod_masking_range[1],
            vp.noise_scale.max(1.0e-4),
            vp.noise_speed,
            vp.noise_position[0],
        ]);
        out[408..412].copy_from_slice(&[
            vp.noise_position[1],
            vp.noise_position[2],
            vp.noise_lacunarity.max(1.0e-4),
            vp.noise_gain.max(0.0),
        ]);
        out[412..416].copy_from_slice(&[
            vp.constant,
            vp.noise_seed as f32,
            vp.noise_octaves.clamp(1, 8) as f32,
            vp.slice_on as f32,
        ]);
        out[416..420].copy_from_slice(&[
            vp.slice_offset,
            vp.slice_width.max(1.0e-4),
            vp.slice_ramp.max(0.05),
            vp.slice_axis as f32,
        ]);
        // 0.37.0: render quality block, 17 vec4s after the 420-float frame.
        out[420] = self.self_shadow_steps.min(32) as f32;
        out[421] = self.motion_shutter.clamp(0.0, 360.0);
        out[422] = self.motion_samples.clamp(1, 16) as f32;
        let active = self
            .volume_lights
            .iter()
            .filter(|light| light.enabled && light.intensity > 0.0)
            .count()
            .min(MAX_VOLUME_LIGHTS);
        out[423] = active as f32;
        for (index, light) in self.volume_lights.iter().enumerate() {
            let base = 424 + index * 16;
            let [dx, dy, dz] = light.direction;
            let length = (dx * dx + dy * dy + dz * dz).sqrt();
            let direction = if length > 1.0e-5 {
                [dx / length, dy / length, dz / length]
            } else {
                [0.0, -1.0, 0.0]
            };
            out[base..base + 4].copy_from_slice(&[
                light.position[0],
                light.position[1],
                light.position[2],
                f32::from(u8::from(light.directional)),
            ]);
            out[base + 4..base + 8].copy_from_slice(&[
                direction[0],
                direction[1],
                direction[2],
                light.intensity.max(0.0),
            ]);
            out[base + 8..base + 12].copy_from_slice(&[
                light.color[0],
                light.color[1],
                light.color[2],
                light.falloff.max(1.0e-3),
            ]);
            out[base + 12..base + 16].copy_from_slice(&[
                light.angle.clamp(0.0, 89.0),
                light.shadow_density.clamp(0.0, 4.0),
                0.0,
                0.0,
            ]);
        }
        out
    }

    /// The v0.46.0 uniform block: the frozen 488 floats of [`Self::pack`] and
    /// the appended self-shadow reach and variable emission ramps.
    pub fn pack_v046(&self) -> [f32; LOOK_FLOATS_V046] {
        let base = self.pack();
        let mut out = [0.0f32; LOOK_FLOATS_V046];
        out[..LOOK_FLOATS].copy_from_slice(&base);
        out[LOOK_FLOATS] = self.self_shadow_distance.clamp(0.05, 4.0);
        let temperature = (self.emission_temperature_count as usize).min(EMISSION_RAMP_MAX);
        let density = (self.emission_density_count as usize).min(EMISSION_RAMP_MAX);
        out[LOOK_FLOATS + 1] = temperature as f32;
        out[LOOK_FLOATS + 2] = density as f32;
        for (index, stop) in self
            .emission_temperature_ramp
            .iter()
            .take(temperature)
            .enumerate()
        {
            let at = LOOK_FLOATS + 4 + index * 8;
            out[at..at + 4].copy_from_slice(&[stop[0], stop[1], stop[2], stop[4]]);
            out[at + 4] = stop[3];
        }
        for (index, stop) in self.emission_density_ramp.iter().take(density).enumerate() {
            let at = LOOK_FLOATS + 68 + index * 8;
            out[at..at + 4].copy_from_slice(&[stop[0], stop[1], stop[2], stop[4]]);
            out[at + 4] = stop[3];
        }
        out
    }
}

/// The colour and intensity of a variable `[r, g, b, position, intensity]`
/// ramp at `position`.
pub fn emission_at_value(stops: &[[f32; 5]], position: f32) -> [f32; 3] {
    if stops.is_empty() {
        return [0.0; 3];
    }
    let position = position.clamp(0.0, 1.0);
    let mut colour = [stops[0][0], stops[0][1], stops[0][2]];
    let mut value = stops[0][4];
    for index in 1..stops.len() {
        let point = stops[index];
        let previous = stops[index - 1][3];
        let span = (point[3] - previous).max(1.0e-5);
        let t = ((position - previous) / span).clamp(0.0, 1.0);
        for channel in 0..3 {
            colour[channel] += (point[channel] - colour[channel]) * t;
        }
        value += (point[4] - value) * t;
    }
    [colour[0] * value, colour[1] * value, colour[2] * value]
}

/// Primary and shadow step counts for one frame, from the quality setting.
pub fn primary_steps(look: &LookSettings, detail: f32, paused: bool) -> [f32; 4] {
    let detail = detail.clamp(0.25, 4.0);
    if look.shade_on > 0 && look.shade_steps > 0 {
        // A Volume Shade node sets its own march length, so the cost follows
        // the step count the artist picked.
        return [look.shade_steps.clamp(8, 512) as f32, 10.0, 10.0, 5.0];
    }
    if paused {
        [320.0 * detail, 24.0, 24.0, 8.0]
    } else if look.enabled && look.quality == 0 {
        [96.0 * detail, 8.0, 8.0, 4.0]
    } else {
        [160.0 * detail, 10.0, 10.0, 5.0]
    }
}

/// The sky colour at a row of the frame, 0 at the top and 1 at the bottom, the
/// same as `look_sky` in `look.wgsl`.
pub fn sky_colour(
    top: [f32; 3],
    horizon_colour: [f32; 3],
    bottom: [f32; 3],
    row: f32,
    horizon_row: f32,
) -> [f32; 3] {
    let horizon_row = horizon_row.clamp(0.35, 0.75);
    let up_span = horizon_row.max(1.0e-3);
    let down_span = (1.0 - horizon_row).max(1.0e-3);
    let above = ((horizon_row - row) / up_span).clamp(0.0, 1.0).powf(0.8);
    let below = ((row - horizon_row) / down_span).clamp(0.0, 1.0).powf(0.8);
    let mut out = [0.0; 3];
    for channel in 0..3 {
        let upper = horizon_colour[channel] + (top[channel] - horizon_colour[channel]) * above;
        out[channel] = upper + (bottom[channel] - upper) * below;
    }
    out
}

/// Weight the bloom extraction gives one pixel, the same as `bloom.wgsl`.
pub fn bloom_weight(luminance: f32, threshold: f32) -> f32 {
    let knee = 0.15;
    let soft = ((luminance - threshold + knee) / (2.0 * knee)).clamp(0.0, 1.0);
    soft * (luminance - threshold).max(0.0) / luminance.max(1.0e-4)
}

/// The blackbody ramp of the LOOK SPEC, compacted to four packed points.
/// The shader reads the full eight-stop table in `look_blackbody`; these
/// points keep the old uniform layout and the CPU mirror in step.
pub fn blackbody_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [700.0, 0.00, 0.00, 0.00],
        [1300.0, 1.00, 0.30, 0.04],
        [2200.0, 1.00, 0.86, 0.55],
        [5000.0, 0.95, 0.97, 1.00],
    ]
}

/// Colour of the LOOK SPEC blackbody ramp at `kelvin`, in linear sRGB.
/// 700 K and below gives zero emission (soot).
pub fn blackbody_color(kelvin: f32) -> [f32; 3] {
    const STOPS: [(f32, [f32; 3]); 8] = [
        (700.0, [0.00, 0.00, 0.00]),
        (800.0, [0.15, 0.01, 0.00]),
        (1000.0, [0.55, 0.08, 0.01]),
        (1300.0, [1.00, 0.30, 0.04]),
        (1700.0, [1.00, 0.62, 0.18]),
        (2200.0, [1.00, 0.86, 0.55]),
        (3000.0, [1.00, 0.95, 0.85]),
        (5000.0, [0.95, 0.97, 1.00]),
    ];
    if kelvin <= STOPS[0].0 {
        return [0.0; 3];
    }
    let last = STOPS[STOPS.len() - 1];
    if kelvin >= last.0 {
        return last.1;
    }
    for pair in STOPS.windows(2) {
        let (low, high) = (pair[0], pair[1]);
        if kelvin >= low.0 && kelvin <= high.0 {
            let t = (kelvin - low.0) / (high.0 - low.0);
            return [
                low.1[0] + (high.1[0] - low.1[0]) * t,
                low.1[1] + (high.1[1] - low.1[1]) * t,
                low.1[2] + (high.1[2] - low.1[2]) * t,
            ];
        }
    }
    last.1
}

/// True when a ramp name selects the LOOK SPEC blackbody ramp.
pub fn ramp_is_blackbody(name: &str) -> bool {
    name == "blackbody" || !matches!(name, "fire" | "smoke" | "ember")
}

/// The artist `fire` ramp: dark soot, orange flame, white-yellow core.
pub fn fire_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.020, 0.020, 0.024],
        [600.0, 0.240, 0.050, 0.018],
        [1200.0, 0.950, 0.350, 0.080],
        [2200.0, 0.980, 0.950, 0.880],
    ]
}

/// The `smoke` ramp: grey at every temperature.
pub fn smoke_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.050, 0.050, 0.050],
        [900.0, 0.250, 0.250, 0.250],
        [1500.0, 0.550, 0.550, 0.550],
        [2200.0, 0.850, 0.850, 0.850],
    ]
}

/// The `ember` ramp: red-orange all the way up.
pub fn ember_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.080, 0.020, 0.010],
        [900.0, 0.500, 0.120, 0.030],
        [1500.0, 0.900, 0.250, 0.050],
        [2200.0, 1.000, 0.550, 0.150],
    ]
}

/// One of the shipped ramps, by name. `blackbody` is the default; `fire`,
/// `smoke` and `ember` stay available as artist ramps.
pub fn ramp_by_name(name: &str) -> [[f32; 4]; RAMP_POINTS] {
    match name {
        "smoke" => smoke_ramp(),
        "ember" => ember_ramp(),
        "fire" => fire_ramp(),
        _ => blackbody_ramp(),
    }
}

// Six Point terms (raymarch.wgsl mode 9). These functions are the Rust side
// of the numbers the web renderer mirrors in renderer.js (sixPointTerms and
// the uSix* uniforms); tests below pin the shared fixture.
#[allow(dead_code)]
pub fn six_point_light(look: &LookSettings) -> [f32; 3] {
    let d = look.key_direction;
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1.0e-5);
    [d[0] / l, d[1] / l, d[2] / l]
}

#[allow(dead_code)]
pub fn six_point_albedo(look: &LookSettings) -> [f32; 3] {
    if look.shade_colour_on > 0 {
        return look.shade_colour;
    }
    if look.shade_on > 0 || look.enabled {
        return look.shade_albedo;
    }
    [0.66, 0.68, 0.72]
}

#[allow(dead_code)]
pub fn six_point_tint(look: &LookSettings) -> [f32; 3] {
    look.scatter_color
}

#[allow(dead_code)]
pub fn six_point_phase(look: &LookSettings, cosine: f32) -> f32 {
    let base = 0.55 + 0.45 * cosine.max(0.0);
    let g = look.scatter_anisotropy.clamp(-0.95, 0.95);
    if g.abs() < 1.0e-5 {
        return base;
    }
    let lobe = (1.0 - g * g) / (1.0 + g * g - 2.0 * g * cosine).max(1.0e-4).powf(1.5);
    base * lobe
}

#[cfg(test)]
mod six_point_fixture_tests {
    use super::*;

    fn ray() -> [f32; 3] {
        let r = [0.2f32, 0.1, -1.0];
        let l = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        [r[0] / l, r[1] / l, r[2] / l]
    }

    fn terms(look: &LookSettings) -> ([f32; 3], f32, f32, [f32; 3], [f32; 3], [f32; 3]) {
        let light = six_point_light(look);
        let r = ray();
        let cosine = r[0] * light[0] + r[1] * light[1] + r[2] * light[2];
        let phase = six_point_phase(look, cosine);
        let albedo = six_point_albedo(look);
        let tint = six_point_tint(look);
        let lit1 = [
            albedo[0] * tint[0] * phase,
            albedo[1] * tint[1] * phase,
            albedo[2] * tint[2] * phase,
        ];
        (light, cosine, phase, albedo, tint, lit1)
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1.0e-5
    }

    #[test]
    fn six_point_terms_match_web_fixture() {
        // Default fire look: key from angles (-38, 46), clean albedo, white
        // tint, zero anisotropy. Fixture shared with check-web.mjs.
        let look = LookSettings::fire();
        let (light, cosine, phase, albedo, tint, lit1) = terms(&look);
        assert!(
            close(light[0], -0.4276744) && close(light[1], 0.7193398) && close(light[2], 0.5473983)
        );
        assert!(close(cosine, -0.5474791));
        assert!(close(phase, 0.55));
        assert_eq!(albedo, [0.88, 0.92, 0.96]);
        assert_eq!(tint, [1.0, 1.0, 1.0]);
        assert!(close(lit1[0], 0.484) && close(lit1[1], 0.506) && close(lit1[2], 0.528));

        // Anisotropy 0.45 and scatter tint [0.7, 0.8, 0.9].
        let mut aniso = LookSettings::fire();
        aniso.scatter_anisotropy = 0.45;
        aniso.scatter_color = [0.7, 0.8, 0.9];
        let (_, cosine, phase, _, tint, lit1) = terms(&aniso);
        assert!(close(cosine, -0.5474791));
        assert!(close(phase, 0.1987238), "phase {}", phase);
        assert_eq!(tint, [0.7, 0.8, 0.9]);
        assert!(
            close(lit1[0], 0.1224139) && close(lit1[1], 0.1462607) && close(lit1[2], 0.1716974)
        );

        // Colour graph shade colour on, anisotropy -0.3.
        let mut tinted = LookSettings::fire();
        tinted.shade_colour_on = 1;
        tinted.shade_colour = [0.2, 0.4, 0.6];
        tinted.scatter_anisotropy = -0.3;
        let (_, _, phase, albedo, _, lit1) = terms(&tinted);
        assert!(close(phase, 0.7531622), "phase {}", phase);
        assert_eq!(albedo, [0.2, 0.4, 0.6]);
        assert!(
            close(lit1[0], 0.1506324) && close(lit1[1], 0.3012649) && close(lit1[2], 0.4518973)
        );

        // Legacy look off with no shade node uses the old fixed grey.
        let mut legacy = LookSettings::legacy();
        legacy.shade_on = 0;
        assert_eq!(six_point_albedo(&legacy), [0.66, 0.68, 0.72]);
    }
}
