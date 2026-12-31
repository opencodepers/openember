//! Keeps the render settings of the Render node and the live look in step.
//!
//! The panel edits the look the viewport draws. The project file stores the
//! Render node, so every frame this module writes the settings the artist
//! touched back into that node. The write only happens when a value differs,
//! so a paused viewport does no work and the saved file holds what is on
//! screen.

use openember_graph::params::RenderParams;
use openember_graph::{Document, NodeId, NodeKind};
use openember_render::LookSettings;

use crate::look_map::{DEFAULT_AZIMUTH, DEFAULT_ELEVATION};

/// The Render node of a document, if it has one.
pub fn render_node(document: &Document) -> Option<NodeId> {
    document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id)
}

/// Writes the look's render settings into `params`. True when a value changed.
///
/// The key light is stored as an angle pair. A direction that is still the
/// default writes the default pair, so a document that never turns the light
/// keeps the same numbers as before this setting existed.
pub fn look_to_params(params: &mut RenderParams, look: &LookSettings) -> bool {
    let before = params.clone();
    params.shadows = look.shadows_on > 0;
    params.shadow_strength = look.shadow_strength;
    params.self_shadow = look.self_shadow > 0;
    params.self_shadow_strength = look.self_shadow_strength;
    params.self_shadow_distance = look.self_shadow_distance;
    params.smoke_absorption = look.smoke_absorption;
    params.smoke_fire_split = look.smoke_fire_split;
    params.scattering = look.scatter_on > 0;
    params.scatter_amount = look.scatter_amount;
    params.scatter_color = look.scatter_color;
    params.scatter_albedo = look.shade_albedo;
    params.scatter_anisotropy = look.scatter_anisotropy;
    params.shadow_steps = look.light_steps;
    params.self_shadow_steps = look.self_shadow_steps;
    params.motion_blur = look.motion_blur;
    params.motion_shutter = look.motion_shutter;
    params.motion_samples = look.motion_samples;
    params.emission_ramp_on = look.emission_ramp_on > 0;
    params.emission_source = if look.emission_source == 1 {
        "density".to_string()
    } else {
        "temperature".to_string()
    };
    params.emission_ramp = look.emission_ramp;
    params.emission_temperature_ramp = look.emission_temperature_ramp
        [..(look.emission_temperature_count as usize).min(8)]
        .to_vec();
    params.emission_density_ramp =
        look.emission_density_ramp[..(look.emission_density_count as usize).min(8)].to_vec();
    params.density_ramp_on = look.density_ramp_on > 0;
    params.density_ramp = look.density_ramp;
    params.tonemap = match look.tonemap {
        1 => "filmic",
        2 => "linear",
        3 => "reinhard",
        _ => "aces",
    }
    .to_string();
    params.gamma = look.gamma;
    params.exposure = look.exposure;
    let (azimuth, elevation) = angles_of(look.key_direction);
    params.light_azimuth = azimuth;
    params.light_elevation = elevation;
    // Scene grade, style and output.
    params.vibrance = look.vibrance;
    params.brightness = look.brightness;
    params.saturation = look.saturation;
    params.swizzle = look.swizzle;
    params.vignette_width = look.vignette_width;
    params.vignette_offset = look.vignette_offset;
    params.vignette_roundness = look.vignette_roundness;
    params.vignette_intensity = look.vignette_intensity;
    params.dithering = look.dithering;
    params.style = look.style;
    params.pixel_size = look.pixel_size;
    params.quantize_levels = look.quantize_levels;
    params.bloom_radius = look.bloom_radius;
    // Render node output rows.
    params.alpha_blend = look.alpha_blend;
    params.emissive_alpha = look.emissive_alpha;
    params.invert_alpha = look.invert_alpha;
    params.shapes_rendering = look.shapes_rendering;
    params.shapes_masking = look.shapes_masking;
    params.invert_shapes_alpha = look.invert_shapes_alpha;
    params.volume_occlude_particles = look.volume_occlude_particles;
    params.particles_occlude_volume = look.particles_occlude_volume;
    params.render_volume = look.render_volume;
    params.render_particles = look.render_particles;
    params.smoke_range_min = look.smoke_range_min;
    params.smoke_range_max = look.smoke_range_max;
    params.flames_range_min = look.flames_range_min;
    params.flames_range_max = look.flames_range_max;
    params.temperature_range_min = look.temperature_range_min;
    params.temperature_range_max = look.temperature_range_max;
    params.depth_min = look.depth_min;
    params.depth_max = look.depth_max;
    params.mv_outer_blur = look.mv_outer_blur;
    params.mv_inner_blur = look.mv_inner_blur;
    params.render_fuel = look.render_fuel;
    params.fuel_min_limit = look.fuel_min_limit;
    params.fuel_density_scale = look.fuel_density_scale;
    params.fuel_range_min = look.fuel_range_min;
    params.fuel_range_max = look.fuel_range_max;
    params.fuel_color = look.fuel_color;
    params.motion_blur = look.motion_blur;
    // Shading node, Lighting advanced.
    params.volumetric_shadow_intensity = look.volumetric_shadow_intensity;
    params.shapes_shadow_intensity = look.shapes_shadow_intensity;
    params.shadow_density_clamp = look.shadow_density_clamp;
    params.smoke_shadow_density = look.smoke_shadow_density;
    params.smoke_shadow_intensity = look.smoke_shadow_intensity;
    // Shading node, Scattering advanced.
    params.flames_contribution = look.flames_contribution;
    params.scattering_radius = look.scattering_radius;
    params.scattering_occlusion = look.scattering_occlusion;
    params.shadow_softness = look.shadow_softness;
    params.cloud_powder = look.cloud_powder;
    // Shading node, AO (adv) tab.
    params.ao_active = look.ao_active;
    params.ao_intensity = look.ao_intensity;
    params.ao_radius = look.ao_radius;
    params.ao_direct_scale = look.ao_direct_scale;
    params.ao_direct_max = look.ao_direct_max;
    params.ao_emissive_scale = look.ao_emissive_scale;
    params.ao_emissive_max = look.ao_emissive_max;
    params.ao_tint = look.ao_tint;
    // Shading node, Flames tab.
    params.render_flames = look.render_flames;
    params.flames_remap_min = look.flames_remap_min;
    params.flames_remap_max = look.flames_remap_max;
    params.flames_remap_ramp = look.flames_remap_ramp;
    params.flames_remap_clamp = look.flames_remap_clamp;
    params.shaping_flames = look.shaping_flames;
    params.shaping_density = look.shaping_density;
    params.flames_coloring = look.flames_coloring;
    params.flames_colour = look.flames_colour;
    params.flames_translucent = look.flames_translucent;
    params.flames_translucent_level = look.flames_translucent_level;
    params.flames_translucent_width = look.flames_translucent_width;
    params.flames_min_limit = look.flames_min_limit;
    params.flames_density_scale = look.flames_density_scale;
    params.flames_opacity = look.flames_opacity;
    // Shading node, Smoke tab.
    params.render_smoke = look.render_smoke;
    params.smoke_remap_temperature = look.smoke_remap_temperature;
    params.smoke_remap_min = look.smoke_remap_min;
    params.smoke_remap_max = look.smoke_remap_max;
    params.smoke_remap_ramp = look.smoke_remap_ramp;
    params.smoke_coloring = look.smoke_coloring;
    params.smoke_colour = look.smoke_colour;
    params.smoke_min_limit = look.smoke_min_limit;
    params.smoke_density_clamp = look.smoke_density_clamp;
    params.smoke_density_scale = look.smoke_density_scale;
    params != &before
}

/// Writes the look's render settings into the Render node of `document`. True
/// when a value changed.
pub fn store_into_document(document: &mut Document, look: &LookSettings) -> bool {
    let Some(id) = render_node(document) else {
        return false;
    };
    let Some(node) = document.graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Render(params) = &mut node.kind else {
        return false;
    };
    look_to_params(params, look)
}

/// Mirrors the Render node's emission ramp into every Volume Shade node.
///
/// The Shade node carries the same emission ramp rows, and the look applies
/// the Shade node after the Render node; keeping both in step means an edit in
/// Render Settings shows in the viewport and survives the next painted frame.
pub fn sync_emission_ramp_to_shade(document: &mut Document, render: &RenderParams) {
    let ids: Vec<_> = document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::VolumeShade(_)))
        .map(|node| node.id)
        .collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        if let NodeKind::VolumeShade(shade) = &mut node.kind {
            shade.emission_ramp_on = render.emission_ramp_on;
            shade.emission_source = render.emission_source.clone();
            shade.emission_ramp = render.emission_ramp;
        }
    }
}

/// Writes the headless render tier into the Render node. True when it changed.
pub fn store_render_resolution(document: &mut Document, resolution: u32) -> bool {
    let Some(id) = render_node(document) else {
        return false;
    };
    let Some(node) = document.graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Render(params) = &mut node.kind else {
        return false;
    };
    if params.render_resolution == resolution {
        return false;
    }
    params.render_resolution = resolution;
    true
}

/// The azimuth and elevation of a key direction, in degrees. A direction that
/// is the default one gives back the default pair.
pub fn angles_of(direction: [f32; 3]) -> (f32, f32) {
    let [x, y, z] = direction;
    let length = (x * x + y * y + z * z).sqrt();
    if length < 1.0e-6 {
        return (DEFAULT_AZIMUTH, DEFAULT_ELEVATION);
    }
    let elevation = (y / length).clamp(-1.0, 1.0).asin().to_degrees();
    let azimuth = x.atan2(z).to_degrees();
    // The key light of the look ships at a fixed direction. A direction within
    // a millionth of it keeps the plain default pair, so a document that never
    // turns the light holds no drift and loads to the same frame.
    let default = LookSettings::legacy().key_direction;
    let close = (0..3).all(|axis| (direction[axis] - default[axis]).abs() < 1.0e-6);
    if close {
        return (DEFAULT_AZIMUTH, DEFAULT_ELEVATION);
    }
    (azimuth, elevation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Graph;
    use openember_render::direction_from_angles;

    fn document() -> Document {
        let mut graph = Graph::default();
        let _ = graph.add_node(NodeKind::Render(RenderParams::default()));
        Document::new("render test", graph)
    }

    #[test]
    fn an_old_render_node_without_the_new_rows_loads_with_the_defaults() {
        // A file from 0.11.0 holds only the fields that existed then.
        let json = r#"{"exposure": 1.2, "ramp": "fire", "gamma": 2.2}"#;
        let params: RenderParams = serde_json::from_str(json).expect("old node loads");
        assert!(params.shadows);
        assert_eq!(params.shadow_strength, 1.0);
        assert!(params.self_shadow);
        assert_eq!(params.self_shadow_strength, 1.0);
        assert_eq!(params.smoke_absorption, 2.0);
        assert!(params.scattering);
        assert_eq!(params.scatter_amount, 1.0);
        assert_eq!(params.shadow_steps, 40);
        assert!(!params.emission_ramp_on);
        assert_eq!(params.emission_source, "temperature");
        assert_eq!(params.light_azimuth, DEFAULT_AZIMUTH);
        assert_eq!(params.light_elevation, DEFAULT_ELEVATION);
        assert_eq!(params.emission_ramp, openember_render::emission_stops());
        assert_eq!(params.scatter_color, [1.0, 1.0, 1.0]);
        assert_eq!(params.scatter_anisotropy, 0.0);
        assert!(!params.density_ramp_on);
        assert_eq!(params.density_ramp, openember_render::density_stops());
    }

    #[test]
    fn the_render_settings_come_back_from_a_saved_project() {
        let mut document = document();
        let id = render_node(&document).expect("a render node");
        let NodeKind::Render(params) = &mut document.graph.node_mut(id).unwrap().kind else {
            panic!("the node is a render node");
        };
        params.shadows = false;
        params.shadow_strength = 0.25;
        params.self_shadow_strength = 0.5;
        params.smoke_absorption = 1.5;
        params.scattering = false;
        params.scatter_amount = 2.5;
        params.shadow_steps = 4;
        params.emission_ramp_on = true;
        params.emission_source = "density".to_string();
        params.emission_ramp[1] = [0.2, 0.4, 0.9, 0.4];
        params.scatter_color = [0.3, 0.6, 0.9];
        params.scatter_anisotropy = 0.45;
        params.density_ramp_on = true;
        params.density_ramp[2] = [0.5, 0.2, 0.7, 0.65];
        params.light_azimuth = 120.0;
        params.light_elevation = 20.0;

        let path = std::env::temp_dir().join(format!(
            "openember-render-sync-{}-{}.ember",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        document.save(&path).expect("saves");
        let mut loaded = Document::load(&path).expect("loads");
        let _ = std::fs::remove_file(&path);
        let id = render_node(&loaded).expect("a render node");
        let node = loaded.graph.node_mut(id).unwrap();
        let NodeKind::Render(params) = &node.kind else {
            panic!("the node is a render node");
        };
        assert!(!params.shadows);
        assert_eq!(params.shadow_strength, 0.25);
        assert_eq!(params.self_shadow_strength, 0.5);
        assert_eq!(params.smoke_absorption, 1.5);
        assert!(!params.scattering);
        assert_eq!(params.scatter_amount, 2.5);
        assert_eq!(params.shadow_steps, 4);
        assert!(params.emission_ramp_on);
        assert_eq!(params.emission_source, "density");
        assert_eq!(params.emission_ramp[1], [0.2, 0.4, 0.9, 0.4]);
        assert_eq!(params.scatter_color, [0.3, 0.6, 0.9]);
        assert_eq!(params.scatter_anisotropy, 0.45);
        assert!(params.density_ramp_on);
        assert_eq!(params.density_ramp[2], [0.5, 0.2, 0.7, 0.65]);
        assert_eq!(params.light_azimuth, 120.0);
        assert_eq!(params.light_elevation, 20.0);
    }

    #[test]
    fn the_default_look_leaves_the_default_node_alone() {
        let mut document = document();
        // A look built the way the viewport builds it from a default node.
        let look = crate::look_map::look_from(&RenderParams::default());
        assert!(
            !store_into_document(&mut document, &look),
            "a default look writes nothing"
        );
    }

    #[test]
    fn a_changed_look_reaches_the_project_and_comes_back() {
        let mut document = document();
        let mut look = crate::look_map::look_from(&RenderParams::default());
        look.shadows_on = 0;
        look.shadow_strength = 0.4;
        look.self_shadow = 0;
        look.smoke_absorption = 2.0;
        look.scatter_on = 0;
        look.scatter_amount = 0.5;
        look.light_steps = 6;
        look.emission_ramp_on = 1;
        look.emission_source = 1;
        look.emission_ramp[2] = [0.1, 0.9, 0.2, 0.8];
        look.scatter_color = [0.7, 0.8, 0.9];
        look.scatter_anisotropy = -0.25;
        look.density_ramp_on = 1;
        look.density_ramp[1] = [0.3, 0.4, 0.5, 0.3];
        look.key_direction = direction_from_angles(30.0, 10.0);
        look.gamma = 1.7;
        look.exposure = 0.5;
        look.tonemap = 1;

        assert!(store_into_document(&mut document, &look));

        let id = render_node(&document).expect("a render node");
        let NodeKind::Render(params) = &document.graph.node_mut(id).unwrap().kind else {
            panic!("the node is a render node");
        };
        let saved = params.clone();
        let reloaded = crate::look_map::look_from(&saved);
        assert_eq!(reloaded.shadows_on, 0);
        assert!((reloaded.shadow_strength - 0.4).abs() < 1.0e-6);
        assert_eq!(reloaded.self_shadow, 0);
        assert!((reloaded.smoke_absorption - 2.0).abs() < 1.0e-6);
        assert_eq!(reloaded.scatter_on, 0);
        assert!((reloaded.scatter_amount - 0.5).abs() < 1.0e-6);
        assert_eq!(reloaded.light_steps, 6);
        assert_eq!(reloaded.emission_ramp_on, 1);
        assert_eq!(reloaded.emission_source, 1);
        assert_eq!(reloaded.emission_ramp[2], [0.1, 0.9, 0.2, 0.8]);
        assert_eq!(reloaded.scatter_color, [0.7, 0.8, 0.9]);
        assert!((reloaded.scatter_anisotropy + 0.25).abs() < 1.0e-6);
        assert_eq!(reloaded.density_ramp_on, 1);
        assert_eq!(reloaded.density_ramp[1], [0.3, 0.4, 0.5, 0.3]);
        assert!((reloaded.gamma - 1.7).abs() < 1.0e-6);
        assert!((reloaded.exposure - 0.5).abs() < 1.0e-6);
        assert_eq!(reloaded.tonemap, 1);
        let wanted = direction_from_angles(30.0, 10.0);
        for (actual, expected) in reloaded.key_direction.iter().zip(wanted.iter()) {
            assert!(
                (actual - expected).abs() < 1.0e-4,
                "the saved light turns with the row"
            );
        }
    }

    #[test]
    fn an_old_file_keeps_the_defaults_for_the_new_rows() {
        let json = r#"{"exposure": 1.2, "ramp": "fire", "gamma": 2.2}"#;
        let params: RenderParams = serde_json::from_str(json).expect("the old node loads");
        assert_eq!(params.vibrance, 0.0);
        assert_eq!(params.brightness, 1.0);
        assert_eq!(params.saturation, 1.0);
        assert_eq!(params.swizzle, 0);
        assert_eq!(params.vignette_width, 0.4);
        assert_eq!(params.vignette_offset, 0.0);
        assert_eq!(params.vignette_roundness, 1.0);
        assert_eq!(params.vignette_intensity, 0.22);
        assert_eq!(params.dithering, 0.4);
        assert_eq!(params.style, 0);
        assert_eq!(params.pixel_size, 8.0);
        assert_eq!(params.quantize_levels, 8.0);
        assert_eq!(params.bloom_radius, 1.0);
        assert_eq!(params.alpha_blend, 0);
        assert_eq!(params.emissive_alpha, 0);
        assert_eq!(params.invert_alpha, 0);
        assert_eq!(params.shapes_rendering, 1);
        assert_eq!(params.shapes_masking, 1.0);
        assert_eq!(params.invert_shapes_alpha, 0);
        assert_eq!(params.volume_occlude_particles, 0);
        assert_eq!(params.particles_occlude_volume, 0);
        assert_eq!(params.render_volume, 1);
        assert_eq!(params.render_particles, 1);
        assert_eq!(params.smoke_range_min, 0.0);
        assert_eq!(params.smoke_range_max, 1.0);
        assert_eq!(params.flames_range_min, 0.0);
        assert_eq!(params.flames_range_max, 1.0);
        assert_eq!(params.temperature_range_min, 0.0);
        assert_eq!(params.temperature_range_max, 1.0);
        assert_eq!(params.depth_min, 0.0);
        assert_eq!(params.depth_max, 100.0);
        assert_eq!(params.mv_outer_blur, 0.0);
        assert_eq!(params.mv_inner_blur, 0.0);
        assert_eq!(params.volumetric_shadow_intensity, 1.0);
        assert_eq!(params.shapes_shadow_intensity, 1.0);
        assert_eq!(params.shadow_density_clamp, 0.8);
        assert_eq!(params.smoke_shadow_density, 1.0);
        assert_eq!(params.smoke_shadow_intensity, 1.0);
        assert_eq!(params.flames_contribution, 0.0);
        assert_eq!(params.scattering_radius, 0.0);
        assert_eq!(params.scattering_occlusion, 0.0);
        assert_eq!(params.shadow_softness, 0.0);
        assert_eq!(params.cloud_powder, 0.0);
        assert_eq!(params.ao_active, 0);
        assert_eq!(params.ao_intensity, 0.0);
        assert_eq!(params.ao_radius, 1.5);
        assert_eq!(params.ao_direct_scale, 1.0);
        assert_eq!(params.ao_direct_max, 0.0);
        assert_eq!(params.ao_emissive_scale, 1.0);
        assert_eq!(params.ao_emissive_max, 0.0);
        assert_eq!(params.ao_tint, [0.0; 3]);
        assert_eq!(params.render_flames, 1);
        assert_eq!(params.flames_remap_min, 0.0);
        assert_eq!(params.flames_remap_max, 1.0);
        assert_eq!(params.flames_remap_ramp, 1.0);
        assert_eq!(params.flames_remap_clamp, 0);
        assert_eq!(params.shaping_flames, 1.0);
        assert_eq!(params.shaping_density, 1.0);
        assert_eq!(params.flames_coloring, 0);
        assert_eq!(params.flames_colour, [1.0, 0.5, 0.1]);
        assert_eq!(params.flames_translucent, 0);
        assert_eq!(params.flames_translucent_level, 1.0);
        assert_eq!(params.flames_translucent_width, 0.5);
        assert_eq!(params.flames_min_limit, 0.0);
        assert_eq!(params.flames_density_scale, 1.0);
        assert_eq!(params.flames_opacity, 1.0);
        assert_eq!(params.render_smoke, 1);
        assert_eq!(params.smoke_remap_temperature, 0);
        assert_eq!(params.smoke_remap_min, 0.0);
        assert_eq!(params.smoke_remap_max, 1.0);
        assert_eq!(params.smoke_remap_ramp, 1.0);
        assert_eq!(params.smoke_coloring, 0);
        assert_eq!(params.smoke_colour, [0.66, 0.68, 0.72]);
        assert_eq!(params.smoke_min_limit, 0.0);
        assert_eq!(params.smoke_density_clamp, 0.0);
        assert_eq!(params.smoke_density_scale, 1.0);
    }

    #[test]
    fn a_changed_look_keeps_the_new_rows_through_a_saved_project() {
        let mut document = document();
        let mut look = crate::look_map::look_from(&RenderParams::default());
        look.vibrance = 0.4;
        look.brightness = 1.2;
        look.saturation = 0.6;
        look.swizzle = 2;
        look.vignette_width = 0.7;
        look.vignette_offset = 0.1;
        look.vignette_roundness = 0.3;
        look.vignette_intensity = 0.8;
        look.dithering = 0.5;
        look.style = 3;
        look.pixel_size = 6.0;
        look.quantize_levels = 5.0;
        look.bloom_radius = 2.0;
        look.alpha_blend = 1;
        look.emissive_alpha = 2;
        look.invert_alpha = 1;
        look.shapes_rendering = 4;
        look.shapes_masking = 0.3;
        look.invert_shapes_alpha = 1;
        look.volume_occlude_particles = 1;
        look.particles_occlude_volume = 1;
        look.render_volume = 0;
        look.render_particles = 0;
        look.smoke_range_min = 0.2;
        look.smoke_range_max = 0.8;
        look.flames_range_min = 0.1;
        look.flames_range_max = 0.9;
        look.temperature_range_min = 0.3;
        look.temperature_range_max = 0.6;
        look.depth_min = 5.0;
        look.depth_max = 40.0;
        look.mv_outer_blur = 0.4;
        look.mv_inner_blur = 0.2;
        look.volumetric_shadow_intensity = 0.5;
        look.shapes_shadow_intensity = 0.7;
        look.shadow_density_clamp = 1.5;
        look.smoke_shadow_density = 2.0;
        look.smoke_shadow_intensity = 0.3;
        look.flames_contribution = 0.4;
        look.scattering_radius = 1.2;
        look.scattering_occlusion = 0.6;
        look.shadow_softness = 0.8;
        look.cloud_powder = 0.3;
        look.ao_active = 1;
        look.ao_intensity = 0.7;
        look.ao_radius = 2.5;
        look.ao_direct_scale = 0.6;
        look.ao_direct_max = 0.8;
        look.ao_emissive_scale = 0.4;
        look.ao_emissive_max = 0.9;
        look.ao_tint = [0.2, 0.3, 0.4];
        look.render_flames = 0;
        look.flames_remap_min = 0.1;
        look.flames_remap_max = 0.7;
        look.flames_remap_ramp = 0.9;
        look.flames_remap_clamp = 1;
        look.shaping_flames = 0.8;
        look.shaping_density = 1.4;
        look.flames_coloring = 1;
        look.flames_colour = [0.1, 0.2, 0.9];
        look.flames_translucent = 1;
        look.flames_translucent_level = 0.8;
        look.flames_translucent_width = 0.3;
        look.flames_min_limit = 0.05;
        look.flames_density_scale = 1.1;
        look.flames_opacity = 0.6;
        look.render_smoke = 0;
        look.smoke_remap_temperature = 1;
        look.smoke_remap_min = 0.2;
        look.smoke_remap_max = 0.9;
        look.smoke_remap_ramp = 0.7;
        look.smoke_coloring = 1;
        look.smoke_colour = [0.3, 0.5, 0.7];
        look.smoke_min_limit = 0.01;
        look.smoke_density_clamp = 2.0;
        look.smoke_density_scale = 0.5;

        assert!(store_into_document(&mut document, &look));

        let path = std::env::temp_dir().join(format!(
            "openember-render-sync-new-{}-{}.ember",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        document.save(&path).expect("saves");
        let loaded = Document::load(&path).expect("loads");
        let _ = std::fs::remove_file(&path);
        let id = render_node(&loaded).expect("a render node");
        let NodeKind::Render(params) = &loaded.graph.node(id).unwrap().kind else {
            panic!("the node is a render node");
        };
        let back = crate::look_map::look_from(params);
        assert!((back.vibrance - 0.4).abs() < 1.0e-6);
        assert!((back.brightness - 1.2).abs() < 1.0e-6);
        assert!((back.saturation - 0.6).abs() < 1.0e-6);
        assert_eq!(back.swizzle, 2);
        assert!((back.vignette_width - 0.7).abs() < 1.0e-6);
        assert!((back.vignette_intensity - 0.8).abs() < 1.0e-6);
        assert!((back.dithering - 0.5).abs() < 1.0e-6);
        assert_eq!(back.style, 3);
        assert!((back.pixel_size - 6.0).abs() < 1.0e-6);
        assert!((back.quantize_levels - 5.0).abs() < 1.0e-6);
        assert!((back.bloom_radius - 2.0).abs() < 1.0e-6);
        assert_eq!(back.alpha_blend, 1);
        assert_eq!(back.emissive_alpha, 2);
        assert_eq!(back.invert_alpha, 1);
        assert_eq!(back.shapes_rendering, 4);
        assert!((back.shapes_masking - 0.3).abs() < 1.0e-6);
        assert_eq!(back.invert_shapes_alpha, 1);
        assert_eq!(back.volume_occlude_particles, 1);
        assert_eq!(back.particles_occlude_volume, 1);
        assert_eq!(back.render_volume, 0);
        assert_eq!(back.render_particles, 0);
        assert!((back.smoke_range_min - 0.2).abs() < 1.0e-6);
        assert!((back.smoke_range_max - 0.8).abs() < 1.0e-6);
        assert!((back.flames_range_min - 0.1).abs() < 1.0e-6);
        assert!((back.flames_range_max - 0.9).abs() < 1.0e-6);
        assert!((back.temperature_range_min - 0.3).abs() < 1.0e-6);
        assert!((back.temperature_range_max - 0.6).abs() < 1.0e-6);
        assert!((back.depth_min - 5.0).abs() < 1.0e-6);
        assert!((back.depth_max - 40.0).abs() < 1.0e-6);
        assert!((back.mv_outer_blur - 0.4).abs() < 1.0e-6);
        assert!((back.mv_inner_blur - 0.2).abs() < 1.0e-6);
        assert!((back.volumetric_shadow_intensity - 0.5).abs() < 1.0e-6);
        assert!((back.shapes_shadow_intensity - 0.7).abs() < 1.0e-6);
        assert!((back.shadow_density_clamp - 1.5).abs() < 1.0e-6);
        assert!((back.smoke_shadow_density - 2.0).abs() < 1.0e-6);
        assert!((back.smoke_shadow_intensity - 0.3).abs() < 1.0e-6);
        assert!((back.flames_contribution - 0.4).abs() < 1.0e-6);
        assert!((back.scattering_radius - 1.2).abs() < 1.0e-6);
        assert!((back.scattering_occlusion - 0.6).abs() < 1.0e-6);
        assert!((back.shadow_softness - 0.8).abs() < 1.0e-6);
        assert!((back.cloud_powder - 0.3).abs() < 1.0e-6);
        assert_eq!(back.ao_active, 1);
        assert!((back.ao_intensity - 0.7).abs() < 1.0e-6);
        assert!((back.ao_radius - 2.5).abs() < 1.0e-6);
        assert!((back.ao_direct_scale - 0.6).abs() < 1.0e-6);
        assert!((back.ao_direct_max - 0.8).abs() < 1.0e-6);
        assert!((back.ao_emissive_scale - 0.4).abs() < 1.0e-6);
        assert!((back.ao_emissive_max - 0.9).abs() < 1.0e-6);
        assert_eq!(back.ao_tint, [0.2, 0.3, 0.4]);
        assert_eq!(back.render_flames, 0);
        assert!((back.flames_remap_min - 0.1).abs() < 1.0e-6);
        assert!((back.flames_remap_max - 0.7).abs() < 1.0e-6);
        assert!((back.flames_remap_ramp - 0.9).abs() < 1.0e-6);
        assert_eq!(back.flames_remap_clamp, 1);
        assert!((back.shaping_flames - 0.8).abs() < 1.0e-6);
        assert!((back.shaping_density - 1.4).abs() < 1.0e-6);
        assert_eq!(back.flames_coloring, 1);
        assert_eq!(back.flames_colour, [0.1, 0.2, 0.9]);
        assert_eq!(back.flames_translucent, 1);
        assert!((back.flames_translucent_level - 0.8).abs() < 1.0e-6);
        assert!((back.flames_translucent_width - 0.3).abs() < 1.0e-6);
        assert!((back.flames_min_limit - 0.05).abs() < 1.0e-6);
        assert!((back.flames_density_scale - 1.1).abs() < 1.0e-6);
        assert!((back.flames_opacity - 0.6).abs() < 1.0e-6);
        assert_eq!(back.render_smoke, 0);
        assert_eq!(back.smoke_remap_temperature, 1);
        assert!((back.smoke_remap_min - 0.2).abs() < 1.0e-6);
        assert!((back.smoke_remap_max - 0.9).abs() < 1.0e-6);
        assert!((back.smoke_remap_ramp - 0.7).abs() < 1.0e-6);
        assert_eq!(back.smoke_coloring, 1);
        assert_eq!(back.smoke_colour, [0.3, 0.5, 0.7]);
        assert!((back.smoke_min_limit - 0.01).abs() < 1.0e-6);
        assert!((back.smoke_density_clamp - 2.0).abs() < 1.0e-6);
        assert!((back.smoke_density_scale - 0.5).abs() < 1.0e-6);
    }

    #[test]
    fn a_turned_light_keeps_its_angles() {
        let (azimuth, elevation) = angles_of(direction_from_angles(137.0, 21.0));
        assert!((azimuth - 137.0).abs() < 1.0e-3);
        assert!((elevation - 21.0).abs() < 1.0e-3);
        // The shipped key light is not exactly the default angle pair, so the
        // pair from the direction comes back as the default pair.
        let (azimuth, elevation) = angles_of(LookSettings::legacy().key_direction);
        assert_eq!(azimuth, DEFAULT_AZIMUTH);
        assert_eq!(elevation, DEFAULT_ELEVATION);
    }
}
