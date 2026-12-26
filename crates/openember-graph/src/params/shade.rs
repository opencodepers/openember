//! The material of the smoke: the full eight-tab Volume Shade parameter set.
//!
//! Every row mirrors the matching Render node shading row, so a default Volume
//! Shade node leaves the look exactly as the Render node set it. Wiring the
//! node into the Render Scene input lets the node own the lighting, scattering,
//! AO, emission masking, flames, smoke, fuel and rendering rows.

use serde::{Deserialize, Serialize};

use super::RenderParams;

/// The colour and quality of the volume's surface, with the full shading set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadeParams {
    /// The colour the smoke scatters.
    pub albedo: [f32; 3],
    /// How much light the smoke scatters back.
    pub scatter: f32,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_density: f32,
    /// A multiplier on the fire the volume gives off.
    pub emission_scale: f32,
    /// March steps on each ray, 0 picks steps from the quality setting.
    pub steps: u32,
    /// Off gives a steady image with banding, on trades the bands for grain.
    pub jitter: bool,
    // ---- Lighting tab ----
    /// Volumetric shadow intensity, 0 to 1.
    pub volumetric_shadow_intensity: f32,
    /// Shapes shadow intensity, 0 to 1.
    pub shapes_shadow_intensity: f32,
    /// Shadow density clamp.
    pub shadow_density_clamp: f32,
    /// Smoke shadow density.
    pub smoke_shadow_density: f32,
    /// Smoke shadow intensity.
    pub smoke_shadow_intensity: f32,
    /// Near end of the depth pass range, in metres.
    pub depth_min: f32,
    /// Far end of the depth pass range, in metres.
    pub depth_max: f32,
    // ---- Scattering tab ----
    /// Multiple scattering fill.
    pub multiple_scattering: f32,
    /// Flames contribution to the scattered light.
    pub flames_contribution: f32,
    /// Scattering blur radius.
    pub scattering_radius: f32,
    /// Scattering occlusion.
    pub scattering_occlusion: f32,
    /// Shadow softness.
    pub shadow_softness: f32,
    /// Cloud powder amount.
    pub cloud_powder: f32,
    // ---- AO (adv) tab ----
    /// 1 turns ambient occlusion on.
    pub ao_active: u32,
    /// AO intensity.
    pub ao_intensity: f32,
    /// AO sample radius.
    pub ao_radius: f32,
    /// AO direct light scale.
    pub ao_direct_scale: f32,
    /// AO direct light maximum.
    pub ao_direct_max: f32,
    /// AO emissive scale.
    pub ao_emissive_scale: f32,
    /// AO emissive maximum.
    pub ao_emissive_max: f32,
    /// AO tint colour.
    pub ao_tint: [f32; 3],
    // ---- Emissive Masking tab ----
    /// True colours the emission with the ramp.
    pub emission_ramp_on: bool,
    /// `temperature` or `density`.
    pub emission_source: String,
    /// Emission control points as `[r, g, b, position]`, position 0 to 1.
    pub emission_ramp: [[f32; 4]; 4],
    // ---- Flames tab ----
    /// 1 draws the flames.
    pub render_flames: u32,
    /// Flames remap minimum.
    pub flames_remap_min: f32,
    /// Flames remap maximum.
    pub flames_remap_max: f32,
    /// Flames remap ramp.
    pub flames_remap_ramp: f32,
    /// 1 clamps the remapped flames.
    pub flames_remap_clamp: u32,
    /// Flames shaping strength.
    pub shaping_flames: f32,
    /// Flames shaping density.
    pub shaping_density: f32,
    /// 1 colours the flames by the flame colour.
    pub flames_coloring: u32,
    /// Flame colour.
    pub flames_colour: [f32; 3],
    /// 1 draws translucent flames.
    pub flames_translucent: u32,
    /// Translucent level.
    pub flames_translucent_level: f32,
    /// Translucent width.
    pub flames_translucent_width: f32,
    /// Flames minimum limit.
    pub flames_min_limit: f32,
    /// Flames density scale.
    pub flames_density_scale: f32,
    /// Flames opacity.
    pub flames_opacity: f32,
    /// Flames pass range minimum.
    pub flames_range_min: f32,
    /// Flames pass range maximum.
    pub flames_range_max: f32,
    /// Temperature pass range minimum.
    pub temperature_range_min: f32,
    /// Temperature pass range maximum.
    pub temperature_range_max: f32,
    // ---- Smoke tab ----
    /// 1 draws the smoke.
    pub render_smoke: u32,
    /// 1 remaps the smoke from temperature.
    pub smoke_remap_temperature: u32,
    /// Smoke remap minimum.
    pub smoke_remap_min: f32,
    /// Smoke remap maximum.
    pub smoke_remap_max: f32,
    /// Smoke remap ramp.
    pub smoke_remap_ramp: f32,
    /// 1 colours the smoke by the smoke colour.
    pub smoke_coloring: u32,
    /// Smoke colour.
    pub smoke_colour: [f32; 3],
    /// Smoke minimum limit.
    pub smoke_min_limit: f32,
    /// Smoke density clamp.
    pub smoke_density_clamp: f32,
    /// Smoke density scale.
    pub smoke_density_scale: f32,
    /// Smoke pass range minimum.
    pub smoke_range_min: f32,
    /// Smoke pass range maximum.
    pub smoke_range_max: f32,
    // ---- Fuel tab ----
    /// 1 draws the fuel pass.
    pub render_fuel: u32,
    /// Fuel minimum limit.
    pub fuel_min_limit: f32,
    /// Fuel density scale.
    pub fuel_density_scale: f32,
    /// Fuel pass range minimum.
    pub fuel_range_min: f32,
    /// Fuel pass range maximum.
    pub fuel_range_max: f32,
    /// Fuel colour.
    pub fuel_color: [f32; 3],
    // ---- Rendering tab ----
    /// 1 draws the volume.
    pub render_volume: u32,
    /// 1 draws the particles.
    pub render_particles: u32,
    /// 0 premultiplied alpha, 1 straight alpha.
    pub alpha_blend: u32,
    /// 0 none, 1 black to alpha, 2 luminance.
    pub emissive_alpha: u32,
    /// 1 inverts the rendered alpha.
    pub invert_alpha: u32,
    /// 0 ignore, 1 lit, 2 unlit, 3 black, 4 holdout.
    pub shapes_rendering: u32,
    /// How much of the solids shows, 1 is all of it.
    pub shapes_masking: f32,
    /// 1 inverts the alpha of the shapes.
    pub invert_shapes_alpha: u32,
    /// 1 lets the volume hide the particles.
    pub volume_occlude_particles: u32,
    /// 1 lets the particles hide the volume.
    pub particles_occlude_volume: u32,
    /// Motion blur strength.
    pub motion_blur: f32,
    /// Outer blur radius of the motion vector pass.
    pub mv_outer_blur: f32,
    /// Inner blur radius of the motion vector pass.
    pub mv_inner_blur: f32,
}

impl Default for ShadeParams {
    fn default() -> Self {
        let render = RenderParams::default();
        Self {
            albedo: [0.66, 0.68, 0.72],
            scatter: 1.0,
            shadow_density: 1.0,
            emission_scale: 1.0,
            steps: 0,
            jitter: true,
            volumetric_shadow_intensity: render.volumetric_shadow_intensity,
            shapes_shadow_intensity: render.shapes_shadow_intensity,
            shadow_density_clamp: render.shadow_density_clamp,
            smoke_shadow_density: render.smoke_shadow_density,
            smoke_shadow_intensity: render.smoke_shadow_intensity,
            depth_min: render.depth_min,
            depth_max: render.depth_max,
            multiple_scattering: render.multiple_scattering,
            flames_contribution: render.flames_contribution,
            scattering_radius: render.scattering_radius,
            scattering_occlusion: render.scattering_occlusion,
            shadow_softness: render.shadow_softness,
            cloud_powder: render.cloud_powder,
            ao_active: render.ao_active,
            ao_intensity: render.ao_intensity,
            ao_radius: render.ao_radius,
            ao_direct_scale: render.ao_direct_scale,
            ao_direct_max: render.ao_direct_max,
            ao_emissive_scale: render.ao_emissive_scale,
            ao_emissive_max: render.ao_emissive_max,
            ao_tint: render.ao_tint,
            emission_ramp_on: render.emission_ramp_on,
            emission_source: render.emission_source,
            emission_ramp: render.emission_ramp,
            render_flames: render.render_flames,
            flames_remap_min: render.flames_remap_min,
            flames_remap_max: render.flames_remap_max,
            flames_remap_ramp: render.flames_remap_ramp,
            flames_remap_clamp: render.flames_remap_clamp,
            shaping_flames: render.shaping_flames,
            shaping_density: render.shaping_density,
            flames_coloring: render.flames_coloring,
            flames_colour: render.flames_colour,
            flames_translucent: render.flames_translucent,
            flames_translucent_level: render.flames_translucent_level,
            flames_translucent_width: render.flames_translucent_width,
            flames_min_limit: render.flames_min_limit,
            flames_density_scale: render.flames_density_scale,
            flames_opacity: render.flames_opacity,
            flames_range_min: render.flames_range_min,
            flames_range_max: render.flames_range_max,
            temperature_range_min: render.temperature_range_min,
            temperature_range_max: render.temperature_range_max,
            render_smoke: render.render_smoke,
            smoke_remap_temperature: render.smoke_remap_temperature,
            smoke_remap_min: render.smoke_remap_min,
            smoke_remap_max: render.smoke_remap_max,
            smoke_remap_ramp: render.smoke_remap_ramp,
            smoke_coloring: render.smoke_coloring,
            smoke_colour: render.smoke_colour,
            smoke_min_limit: render.smoke_min_limit,
            smoke_density_clamp: render.smoke_density_clamp,
            smoke_density_scale: render.smoke_density_scale,
            smoke_range_min: render.smoke_range_min,
            smoke_range_max: render.smoke_range_max,
            render_fuel: render.render_fuel,
            fuel_min_limit: render.fuel_min_limit,
            fuel_density_scale: render.fuel_density_scale,
            fuel_range_min: render.fuel_range_min,
            fuel_range_max: render.fuel_range_max,
            fuel_color: render.fuel_color,
            render_volume: render.render_volume,
            render_particles: render.render_particles,
            alpha_blend: render.alpha_blend,
            emissive_alpha: render.emissive_alpha,
            invert_alpha: render.invert_alpha,
            shapes_rendering: render.shapes_rendering,
            shapes_masking: render.shapes_masking,
            invert_shapes_alpha: render.invert_shapes_alpha,
            volume_occlude_particles: render.volume_occlude_particles,
            particles_occlude_volume: render.particles_occlude_volume,
            motion_blur: render.motion_blur,
            mv_outer_blur: render.mv_outer_blur,
            mv_inner_blur: render.mv_inner_blur,
        }
    }
}

impl ShadeParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        let steps = if self.steps == 0 {
            "auto".to_string()
        } else {
            self.steps.to_string()
        };
        let jitter = if self.jitter { "jitter" } else { "steady" };
        format!(
            "albedo {:.2} · scatter {:.2} · {steps} steps · {jitter}",
            self.albedo[0], self.scatter
        )
    }

    /// March steps this node asks for, or 0 for the quality setting.
    pub fn steps_or_zero(&self) -> u32 {
        self.steps.min(512)
    }
}
