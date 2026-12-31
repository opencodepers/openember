//! Turns the Render node's settings into the renderer's look.

use openember_graph::params::RenderParams;
use openember_render::{
    LookLight, LookSettings, Pass, direction_from_angles, kelvin_color, ramp_by_name,
    ramp_is_blackbody,
};

/// The azimuth of the key light when the artist has not turned it, in degrees.
pub const DEFAULT_AZIMUTH: f32 = -38.0;
/// The elevation of the key light when the artist has not turned it, in degrees.
pub const DEFAULT_ELEVATION: f32 = 46.0;

/// Re-applies the fields owned by the Render node on top of a look that a
/// scene node may have touched, so the Render Settings window always wins for
/// its own rows.
pub fn apply_render_settings(look: &mut LookSettings, params: &RenderParams) {
    look.tonemap = match params.tonemap.as_str() {
        "filmic" => 1,
        "linear" => 2,
        "reinhard" => 3,
        _ => 0,
    };
    look.exposure = params.exposure;
    look.gamma = params.gamma;
    look.bloom = params.bloom_strength;
    look.bloom_threshold = params.bloom_threshold;
    look.shadows_on = u32::from(params.shadows);
    look.shadow_strength = params.shadow_strength;
    look.self_shadow = u32::from(params.self_shadow);
    look.self_shadow_strength = params.self_shadow_strength;
    look.self_shadow_steps = params.self_shadow_steps;
    look.self_shadow_distance = params.self_shadow_distance;
    look.smoke_absorption = params.smoke_absorption;
    look.scatter_on = u32::from(params.scattering);
    look.scatter_amount = params.scatter_amount;
    look.scatter_color = params.scatter_color;
    look.shade_albedo = params.scatter_albedo;
    look.scatter_anisotropy = params.scatter_anisotropy;
    look.light_steps = params.shadow_steps;
    look.multiple_scattering = params.multiple_scattering;
    look.emission_ramp_on = u32::from(params.emission_ramp_on);
    look.emission_source = u32::from(params.emission_source == "density");
    look.emission_ramp = params.emission_ramp;
    for (slot, stop) in look
        .emission_temperature_ramp
        .iter_mut()
        .zip(params.emission_temperature_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_temperature_count = params.emission_temperature_ramp.len().min(8) as u32;
    for (slot, stop) in look
        .emission_density_ramp
        .iter_mut()
        .zip(params.emission_density_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_density_count = params.emission_density_ramp.len().min(8) as u32;
    look.density_ramp_on = u32::from(params.density_ramp_on);
    look.density_ramp = params.density_ramp;
    look.motion_blur = params.motion_blur;
    look.motion_shutter = params.motion_shutter;
    look.motion_samples = params.motion_samples;
    look.fire_model = u32::from(params.physical_fire);
    look.fuel_burn_rate = params.fuel_burn_rate;
    look.smoke_fire_split = params.smoke_fire_split;
    look.soot_density = params.soot_density;
    look.soot_emission = params.soot_emission;
    look.blue_emission = params.blue_emission;
    look.blue_temperature = params.blue_temperature;
    look.temperature_min_k = params.temperature_min_k;
    look.temperature_max_k = params.temperature_max_k;
    look.detail_warp = params.detail_warp;
    look.scene_on = u32::from(params.scene_on);
    look.scene_checker = params.scene_checker;
    look.scene_ground_size = params.scene_ground_size;
    look.scene_fog = params.scene_fog;
    look.scene_ground_a = params.scene_ground_a;
    look.scene_ground_b = params.scene_ground_b;
    look.scene_horizon = params.scene_horizon;
    look.scene_sun = params.scene_sun;
    apply_scene_material(look, params);
}

/// Applies the ground material preset, shadow catcher and rotation gizmo rows
/// from the Render node to the renderer look.
fn apply_scene_material(look: &mut LookSettings, params: &RenderParams) {
    let material = params.ground_material;
    // Studio is the default preset. Concrete and Charred set their own
    // roughness, but colours and checker contrast stay as saved: the panel
    // writes the preset defaults when the selection changes, so explicit
    // edits after that are not replaced on every look mapping.
    if material != openember_graph::params::GroundMaterial::Studio {
        look.ground_roughness = material.roughness();
    }
    look.ground_shadow_catcher = u32::from(params.shadow_catcher);
    if params.shadow_catcher {
        look.ground_on = 1;
        look.ground_shadows = 1;
    }
    look.rotation_gizmo = u32::from(params.rotation_gizmo);
}

/// Loads the Render node's sky HDR slot into the look. An empty path does
/// nothing. A missing or wrong-format file is returned as a clear error.
pub fn load_sky_hdr_for(
    params: &RenderParams,
    root: Option<&std::path::Path>,
) -> Result<Option<openember_render::SkyRadiance>, openember_render::SkyHdrError> {
    let text = params.sky_hdr.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let path = std::path::PathBuf::from(text);
    let path = if path.is_absolute() {
        path
    } else {
        root.unwrap_or_else(|| std::path::Path::new(".")).join(path)
    };
    Ok(Some(openember_render::load_sky_hdr_cached(&path)?))
}

/// Applies a loaded sky snapshot to the look.
pub fn set_sky_hdr(look: &mut LookSettings, sky: Option<openember_render::SkyRadiance>) {
    match sky {
        Some(sky) => {
            look.sky_top = sky.top;
            look.sky_horizon = sky.horizon;
            look.sky_bottom = sky.bottom;
            look.sky_strength = 1.0;
            look.sky_hdr_on = 1;
        }
        None => look.sky_hdr_on = 0,
    }
}

/// Loads the Render node's sky HDR slot into the look. An empty path does
/// nothing. A missing or wrong-format file is returned as a clear error.
pub fn apply_sky_hdr(
    params: &RenderParams,
    root: Option<&std::path::Path>,
    look: &mut LookSettings,
) -> Result<bool, openember_render::SkyHdrError> {
    if params.sky_hdr.trim().is_empty() {
        look.sky_hdr_on = 0;
        return Ok(false);
    }
    let sky = load_sky_hdr_for(params, root)?;
    set_sky_hdr(look, sky);
    Ok(true)
}

/// The look the viewport draws for one Render node.
///
/// `grade: "legacy"` turns the new look off, so the viewport draws exactly what
/// it drew before.
pub fn look_from(params: &RenderParams) -> LookSettings {
    let mut look = LookSettings::fire();
    look.enabled = !params.legacy();
    look.ramp = ramp_by_name(&params.ramp);
    look.ramp_blackbody = u32::from(ramp_is_blackbody(&params.ramp));
    look.tonemap = match params.tonemap.as_str() {
        "filmic" => 1,
        "linear" => 2,
        "reinhard" => 3,
        _ => 0,
    };
    look.exposure = params.exposure;
    look.gamma = params.gamma;
    look.bloom = params.bloom_strength;
    look.bloom_threshold = params.bloom_threshold;
    look.dof_focus = params.dof_focus;
    look.dof_strength = params.dof_strength;
    look.background = u32::from(params.background == "gradient");
    look.background_top = params.background_top;
    look.background_bottom = params.background_bottom;
    for (slot, light) in look.lights.iter_mut().zip(params.used_lights()) {
        *slot = LookLight {
            position: light.position,
            radius: light.radius,
            color: light.color,
            strength: light.strength,
        };
    }
    look.iso_threshold = params.iso_threshold;
    // Shadows, self shadow and scattering. Every default here is the value the
    // look already had, so a default Render node draws the same frame.
    look.shadows_on = u32::from(params.shadows);
    look.shadow_strength = params.shadow_strength;
    look.self_shadow = u32::from(params.self_shadow);
    look.self_shadow_strength = params.self_shadow_strength;
    look.self_shadow_distance = params.self_shadow_distance;
    look.smoke_absorption = params.smoke_absorption;
    look.scatter_on = u32::from(params.scattering);
    look.scatter_amount = params.scatter_amount;
    look.scatter_color = params.scatter_color;
    look.shade_albedo = params.scatter_albedo;
    look.scatter_anisotropy = params.scatter_anisotropy;
    look.light_steps = params.shadow_steps;
    look.multiple_scattering = params.multiple_scattering;
    look.emission_ramp_on = u32::from(params.emission_ramp_on);
    look.emission_source = u32::from(params.emission_source == "density");
    look.emission_ramp = params.emission_ramp;
    for (slot, stop) in look
        .emission_temperature_ramp
        .iter_mut()
        .zip(params.emission_temperature_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_temperature_count = params.emission_temperature_ramp.len().min(8) as u32;
    for (slot, stop) in look
        .emission_density_ramp
        .iter_mut()
        .zip(params.emission_density_ramp.iter())
    {
        *slot = *stop;
    }
    look.emission_density_count = params.emission_density_ramp.len().min(8) as u32;
    look.density_ramp_on = u32::from(params.density_ramp_on);
    look.density_ramp = params.density_ramp;
    // Warm key from above and behind one shoulder, low cool ambient, and a cool
    // rim opposite the key.
    let direction = params.key_direction;
    look.key_direction = if direction.iter().any(|value| *value != 0.0) {
        let length = (direction[0] * direction[0]
            + direction[1] * direction[1]
            + direction[2] * direction[2])
            .sqrt()
            .max(1.0e-5);
        [
            direction[0] / length,
            direction[1] / length,
            direction[2] / length,
        ]
    } else {
        direction_from_angles(params.light_azimuth, params.light_elevation)
    };
    look.key_color = if params.key_color.iter().any(|value| *value != 0.0) {
        params.key_color
    } else {
        kelvin_color(params.key_temperature)
    };
    look.ambient = params.ambient_light.max(0.0);
    look.ambient_color = if params.ambient_color.iter().any(|value| *value != 0.0) {
        params.ambient_color
    } else {
        kelvin_color(8000.0)
    };
    look.rim_on = u32::from(params.rim_on);
    look.rim_direction = direction_from_angles(params.rim_azimuth, params.rim_elevation);
    look.rim_color = kelvin_color(params.rim_temperature);
    look.rim_intensity = look.key_intensity * params.rim_ratio.max(0.0);
    look.stage_on = u32::from(params.stage_on);
    look.stage_ground_on = u32::from(params.stage_ground);
    look.stage_ground_color = params.stage_ground_color;
    look.stage_ground_roughness = params.stage_ground_roughness;
    look.stage_contact_shadow = params.stage_contact_shadow;
    look.stage_environment = params.stage_environment;
    // The saved 3/4 low showcase camera, shared with the CLI render.
    look.camera_look_on = u32::from(params.camera_on);
    look.camera_look_at = params.camera_target;
    look.camera_look_fov = params.camera_fov;
    look.camera_look_space = 1;
    look.camera_look_radius = params.camera_radius.max(0.05);
    look.camera_look_yaw = params.camera_yaw;
    look.camera_look_pitch = params.camera_pitch;
    look.quality = if params.render_quality == "draft" {
        0
    } else {
        1
    };
    // Scene grade, style and output. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.vibrance = params.vibrance;
    look.brightness = params.brightness;
    look.saturation = params.saturation;
    look.swizzle = params.swizzle;
    look.vignette_width = params.vignette_width;
    look.vignette_offset = params.vignette_offset;
    look.vignette_roundness = params.vignette_roundness;
    look.vignette_intensity = params.vignette_intensity;
    look.dithering = params.dithering;
    look.style = params.style;
    look.pixel_size = params.pixel_size;
    look.quantize_levels = params.quantize_levels;
    look.bloom_radius = params.bloom_radius;
    // Render node output rows. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.alpha_blend = params.alpha_blend;
    look.emissive_alpha = params.emissive_alpha;
    look.invert_alpha = params.invert_alpha;
    look.shapes_rendering = params.shapes_rendering;
    look.shapes_masking = params.shapes_masking;
    look.invert_shapes_alpha = params.invert_shapes_alpha;
    look.volume_occlude_particles = params.volume_occlude_particles;
    look.particles_occlude_volume = params.particles_occlude_volume;
    look.render_volume = params.render_volume;
    look.render_particles = params.render_particles;
    look.smoke_range_min = params.smoke_range_min;
    look.smoke_range_max = params.smoke_range_max;
    look.flames_range_min = params.flames_range_min;
    look.flames_range_max = params.flames_range_max;
    look.temperature_range_min = params.temperature_range_min;
    look.temperature_range_max = params.temperature_range_max;
    look.depth_min = params.depth_min;
    look.depth_max = params.depth_max;
    look.mv_outer_blur = params.mv_outer_blur;
    look.mv_inner_blur = params.mv_inner_blur;
    look.render_fuel = params.render_fuel;
    look.fuel_min_limit = params.fuel_min_limit;
    look.fuel_density_scale = params.fuel_density_scale;
    look.fuel_range_min = params.fuel_range_min;
    look.fuel_range_max = params.fuel_range_max;
    look.fuel_color = params.fuel_color;
    look.motion_blur = params.motion_blur;
    look.motion_shutter = params.motion_shutter;
    look.motion_samples = params.motion_samples;
    look.fire_model = u32::from(params.physical_fire);
    look.fuel_burn_rate = params.fuel_burn_rate;
    look.smoke_fire_split = params.smoke_fire_split;
    look.soot_density = params.soot_density;
    look.soot_emission = params.soot_emission;
    look.blue_emission = params.blue_emission;
    look.blue_temperature = params.blue_temperature;
    look.temperature_min_k = params.temperature_min_k;
    look.temperature_max_k = params.temperature_max_k;
    look.detail_warp = params.detail_warp;
    look.scene_on = u32::from(params.scene_on);
    look.scene_checker = params.scene_checker;
    look.scene_ground_size = params.scene_ground_size;
    look.scene_fog = params.scene_fog;
    look.scene_ground_a = params.scene_ground_a;
    look.scene_ground_b = params.scene_ground_b;
    look.scene_horizon = params.scene_horizon;
    look.scene_sun = params.scene_sun;
    apply_scene_material(&mut look, params);
    look.self_shadow_steps = params.self_shadow_steps;
    // Shading node, Lighting advanced. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.volumetric_shadow_intensity = params.volumetric_shadow_intensity;
    look.shapes_shadow_intensity = params.shapes_shadow_intensity;
    look.shadow_density_clamp = params.shadow_density_clamp;
    look.smoke_shadow_density = params.smoke_shadow_density;
    look.smoke_shadow_intensity = params.smoke_shadow_intensity;
    // Shading node, Scattering advanced. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.flames_contribution = params.flames_contribution;
    look.scattering_radius = params.scattering_radius;
    look.scattering_occlusion = params.scattering_occlusion;
    look.shadow_softness = params.shadow_softness;
    look.cloud_powder = params.cloud_powder;
    // Shading node, AO (adv) tab. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.ao_active = params.ao_active;
    look.ao_intensity = params.ao_intensity;
    look.ao_radius = params.ao_radius;
    look.ao_direct_scale = params.ao_direct_scale;
    look.ao_direct_max = params.ao_direct_max;
    look.ao_emissive_scale = params.ao_emissive_scale;
    look.ao_emissive_max = params.ao_emissive_max;
    look.ao_tint = params.ao_tint;
    // Shading node, Flames tab. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.render_flames = params.render_flames;
    look.flames_remap_min = params.flames_remap_min;
    look.flames_remap_max = params.flames_remap_max;
    look.flames_remap_ramp = params.flames_remap_ramp;
    look.flames_remap_clamp = params.flames_remap_clamp;
    look.shaping_flames = params.shaping_flames;
    look.shaping_density = params.shaping_density;
    look.flames_coloring = params.flames_coloring;
    look.flames_colour = params.flames_colour;
    look.flames_translucent = params.flames_translucent;
    look.flames_translucent_level = params.flames_translucent_level;
    look.flames_translucent_width = params.flames_translucent_width;
    look.flames_min_limit = params.flames_min_limit;
    look.flames_density_scale = params.flames_density_scale;
    look.flames_opacity = params.flames_opacity;
    // Shading node, Smoke tab. The defaults are the values the look already had, so a
    // default Render node draws the same frame.
    look.render_smoke = params.render_smoke;
    look.smoke_remap_temperature = params.smoke_remap_temperature;
    look.smoke_remap_min = params.smoke_remap_min;
    look.smoke_remap_max = params.smoke_remap_max;
    look.smoke_remap_ramp = params.smoke_remap_ramp;
    look.smoke_coloring = params.smoke_coloring;
    look.smoke_colour = params.smoke_colour;
    look.smoke_min_limit = params.smoke_min_limit;
    look.smoke_density_clamp = params.smoke_density_clamp;
    look.smoke_density_scale = params.smoke_density_scale;
    look.pass = Pass::from_name(params.pass_name()).unwrap_or_default().id();
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_render_node_maps_to_the_look() {
        let params = RenderParams {
            ramp: "ember".to_string(),
            tonemap: "filmic".to_string(),
            gamma: 1.8,
            exposure: 2.5,
            dof_focus: 1.4,
            dof_strength: 0.6,
            background: "gradient".to_string(),
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert!(look.enabled);
        assert_eq!(look.tonemap, 1);
        assert_eq!(look.ramp, openember_render::ember_ramp());
        assert_eq!(look.background, 1);
        assert!((look.gamma - 1.8).abs() < 1e-6);
        assert!((look.dof_strength - 0.6).abs() < 1e-6);
    }

    #[test]
    fn a_default_render_node_draws_the_look_of_before() {
        // `LookSettings::fire()` is the look without any node wired: it holds
        // the old shadow, scattering and emission values. A default Render node
        // must pack the same numbers, so a project saved before 0.12.0 draws
        // the same frame. The indices compared are the ones the new rows own:
        // dof.z/dof.w (shadows on, strength), pass_info.w (light steps),
        // shade_extra.y/z/w (self shadow on, strength, absorption),
        // xform_rot.w/xform_scale.w (scattering on, amount), and 168 to 188
        // (the emission ramp switch, source and four stops).
        let look = look_from(&RenderParams::default());
        let fire = LookSettings::fire();
        let (a, b) = (look.pack(), fire.pack());
        for index in [10, 11, 103, 145, 146, 147, 163, 167, 168, 169] {
            assert_eq!(a[index], b[index], "index {index}");
        }
        for index in 172..188 {
            assert_eq!(a[index], b[index], "index {index}");
        }
        assert_eq!(a[10], 1.0, "shadows are on");
        assert_eq!(a[145], 1.0, "self shadow is on");
        assert_eq!(a[163], 1.0, "scattering is on");
        assert_eq!(a[168], 0.0, "the emission ramp is off");
        assert_eq!(a[103], 40.0, "40 short light march steps plus 8 long");
    }

    #[test]
    fn the_new_rows_of_a_default_node_pack_the_default_look() {
        // The rows 0.13.0 added live at 188 to 286 of the look block. A default
        // Render node must pack the same numbers as `LookSettings::fire()`, so
        // a project saved before 0.13.0 draws the same frame.
        let look = look_from(&RenderParams::default());
        let fire = LookSettings::fire();
        let (a, b) = (look.pack(), fire.pack());
        for range in [
            188..=220,
            224..=228,
            232..=236,
            240..=250,
            252..=268,
            272..=286,
        ] {
            for index in range {
                assert_eq!(a[index], b[index], "index {index}");
            }
        }
        assert_eq!(a.len(), openember_render::LOOK_FLOATS);
        for index in 292..420 {
            if (312..=325).contains(&index) {
                continue;
            }
            assert_eq!(a[index], b[index], "index {index}");
        }
        assert_eq!(a[312..315], [0.0, -0.12, 0.0], "saved camera target");
        assert_eq!(a[315], 1.0, "saved camera on");
        assert_eq!(a[318], 26.0, "saved camera vertical fov");
        assert_eq!(a[319], 1.0, "saved camera orbit space");
        assert_eq!(a[323], 4.6, "saved camera radius");
        assert_eq!(a[324], 35.0, "saved camera yaw");
        assert_eq!(a[325], 10.0, "saved camera pitch");
        assert_eq!(a[340], 1.0, "the default ramp is blackbody");
    }

    #[test]
    fn every_new_row_reaches_the_look() {
        let params = RenderParams {
            vibrance: 0.5,
            brightness: 1.3,
            saturation: 0.7,
            swizzle: 2,
            vignette_width: 0.6,
            vignette_offset: 0.1,
            vignette_roundness: 0.4,
            vignette_intensity: 0.8,
            dithering: 0.3,
            style: 2,
            pixel_size: 6.0,
            quantize_levels: 5.0,
            bloom_radius: 2.0,
            alpha_blend: 1,
            emissive_alpha: 2,
            invert_alpha: 1,
            shapes_rendering: 3,
            shapes_masking: 0.4,
            invert_shapes_alpha: 1,
            volume_occlude_particles: 1,
            particles_occlude_volume: 1,
            render_volume: 0,
            render_particles: 0,
            smoke_range_min: 0.2,
            smoke_range_max: 0.9,
            flames_range_min: 0.1,
            flames_range_max: 0.8,
            temperature_range_min: 0.3,
            temperature_range_max: 0.7,
            depth_min: 4.0,
            depth_max: 30.0,
            mv_outer_blur: 0.5,
            mv_inner_blur: 0.25,
            volumetric_shadow_intensity: 0.6,
            shapes_shadow_intensity: 0.7,
            shadow_density_clamp: 1.5,
            smoke_shadow_density: 2.0,
            smoke_shadow_intensity: 0.4,
            flames_contribution: 0.3,
            scattering_radius: 1.1,
            scattering_occlusion: 0.5,
            shadow_softness: 0.9,
            cloud_powder: 0.35,
            ao_active: 1,
            ao_intensity: 0.75,
            ao_radius: 2.5,
            ao_direct_scale: 0.6,
            ao_direct_max: 0.8,
            ao_emissive_scale: 0.4,
            ao_emissive_max: 0.9,
            ao_tint: [0.2, 0.3, 0.4],
            render_flames: 0,
            flames_remap_min: 0.15,
            flames_remap_max: 0.65,
            flames_remap_ramp: 0.85,
            flames_remap_clamp: 1,
            shaping_flames: 0.7,
            shaping_density: 1.3,
            flames_coloring: 1,
            flames_colour: [0.1, 0.2, 0.8],
            flames_translucent: 1,
            flames_translucent_level: 0.7,
            flames_translucent_width: 0.25,
            flames_min_limit: 0.05,
            flames_density_scale: 1.2,
            flames_opacity: 0.65,
            render_smoke: 0,
            smoke_remap_temperature: 1,
            smoke_remap_min: 0.2,
            smoke_remap_max: 0.9,
            smoke_remap_ramp: 0.75,
            smoke_coloring: 1,
            smoke_colour: [0.3, 0.5, 0.7],
            smoke_min_limit: 0.02,
            smoke_density_clamp: 1.8,
            smoke_density_scale: 0.6,
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert!(look.vibrance == 0.5 && look.brightness == 1.3 && look.saturation == 0.7);
        assert_eq!(look.swizzle, 2);
        assert!(look.vignette_width == 0.6 && look.vignette_offset == 0.1);
        assert!(look.vignette_roundness == 0.4 && look.vignette_intensity == 0.8);
        assert!(look.dithering == 0.3 && look.pixel_size == 6.0 && look.quantize_levels == 5.0);
        assert!(look.style == 2 && look.bloom_radius == 2.0);
        assert!(look.alpha_blend == 1 && look.emissive_alpha == 2 && look.invert_alpha == 1);
        assert!(look.shapes_rendering == 3 && look.shapes_masking == 0.4);
        assert!(look.invert_shapes_alpha == 1 && look.volume_occlude_particles == 1);
        assert!(look.particles_occlude_volume == 1 && look.render_volume == 0);
        assert!(look.render_particles == 0);
        assert!(look.smoke_range_min == 0.2 && look.smoke_range_max == 0.9);
        assert!(look.flames_range_min == 0.1 && look.flames_range_max == 0.8);
        assert!(look.temperature_range_min == 0.3 && look.temperature_range_max == 0.7);
        assert!(look.depth_min == 4.0 && look.depth_max == 30.0);
        assert!(look.mv_outer_blur == 0.5 && look.mv_inner_blur == 0.25);
        assert!(look.volumetric_shadow_intensity == 0.6 && look.shapes_shadow_intensity == 0.7);
        assert!(look.shadow_density_clamp == 1.5 && look.smoke_shadow_density == 2.0);
        assert!(look.smoke_shadow_intensity == 0.4);
        assert!(look.flames_contribution == 0.3 && look.scattering_radius == 1.1);
        assert!(look.scattering_occlusion == 0.5 && look.shadow_softness == 0.9);
        assert!(look.cloud_powder == 0.35);
        assert!(look.ao_active == 1 && look.ao_intensity == 0.75 && look.ao_radius == 2.5);
        assert!(look.ao_direct_scale == 0.6 && look.ao_direct_max == 0.8);
        assert!(look.ao_emissive_scale == 0.4 && look.ao_emissive_max == 0.9);
        assert_eq!(look.ao_tint, [0.2, 0.3, 0.4]);
        assert_eq!(look.render_flames, 0);
        assert!(look.flames_remap_min == 0.15 && look.flames_remap_max == 0.65);
        assert!(look.flames_remap_ramp == 0.85 && look.flames_remap_clamp == 1);
        assert!(look.shaping_flames == 0.7 && look.shaping_density == 1.3);
        assert!(look.flames_coloring == 1 && look.flames_colour == [0.1, 0.2, 0.8]);
        assert!(look.flames_translucent == 1 && look.flames_translucent_level == 0.7);
        assert!(look.flames_translucent_width == 0.25 && look.flames_min_limit == 0.05);
        assert!(look.flames_density_scale == 1.2 && look.flames_opacity == 0.65);
        assert_eq!(look.render_smoke, 0);
        assert!(look.smoke_remap_temperature == 1 && look.smoke_remap_min == 0.2);
        assert!(look.smoke_remap_max == 0.9 && look.smoke_remap_ramp == 0.75);
        assert!(look.smoke_coloring == 1 && look.smoke_colour == [0.3, 0.5, 0.7]);
        assert!(look.smoke_min_limit == 0.02 && look.smoke_density_clamp == 1.8);
        assert!(look.smoke_density_scale == 0.6);
    }

    #[test]
    fn the_light_turns_only_when_the_row_moves() {
        let look = look_from(&RenderParams::default());
        assert_eq!(look.key_direction, LookSettings::fire().key_direction);
        let params = RenderParams {
            light_azimuth: 90.0,
            light_elevation: 10.0,
            ..RenderParams::default()
        };
        let turned = look_from(&params);
        assert_eq!(
            turned.key_direction,
            openember_render::direction_from_angles(90.0, 10.0)
        );
    }

    #[test]
    fn legacy_turns_the_new_look_off() {
        let params = RenderParams {
            grade: "legacy".to_string(),
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert!(!look.enabled);
        assert_eq!(look.pack()[0], 0.0);
    }

    #[test]
    fn the_render_camera_fov_and_orbit_reach_the_look() {
        let params = RenderParams {
            camera_fov: 55.0,
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert_eq!(look.camera_look_on, 1);
        assert!((look.camera_look_fov - 55.0).abs() < 1.0e-6);
    }

    #[test]
    fn lights_reach_the_look_and_stop_at_eight() {
        let light = openember_graph::params::LightParams {
            position: [0.0, 0.2, 0.0],
            radius: 0.7,
            color: [1.0, 0.5, 0.2],
            strength: 3.0,
        };
        let params = RenderParams {
            lights: vec![light; 10],
            ..RenderParams::default()
        };
        let look = look_from(&params);
        let packed = look.pack();
        assert_eq!(packed[23], 0.7, "radius of the first light");
        assert_eq!(packed[55], 3.0, "strength of the first light");
        assert_eq!(look.lights.len(), 8);
    }

    #[test]
    fn render_quality_fields_reach_the_look_block() {
        let params = RenderParams {
            tonemap: "linear".to_string(),
            self_shadow_steps: 14,
            motion_shutter: 90.0,
            motion_samples: 6,
            motion_blur: 1.5,
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert_eq!(look.tonemap, 2, "linear is curve 2 in the shader");
        assert_eq!(look.self_shadow_steps, 14);
        assert!((look.motion_shutter - 90.0).abs() < 1e-6);
        assert_eq!(look.motion_samples, 6);
        assert!((look.motion_blur - 1.5).abs() < 1e-6);
        let packed = look.pack();
        assert_eq!(packed.len(), openember_render::LOOK_FLOATS);
        assert_eq!(packed[420], 14.0);
        assert_eq!(packed[421], 90.0);
        assert_eq!(packed[422], 6.0);
        // Tonemap is written by the GPU layer as the curve index.
        let defaults = look_from(&RenderParams::default());
        assert_eq!(defaults.tonemap, 0);
        assert_eq!(defaults.self_shadow_steps, 8);
    }
}
