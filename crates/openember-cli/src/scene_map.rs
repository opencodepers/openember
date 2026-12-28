//! Turns the scene nodes wired into the Render node into the renderer's look.

use openember_graph::{
    AmbientParams, CameraLookAtParams, CameraNodeParams, Direction, DirectionalLightParams, Graph,
    GroundParams, NodeKind, PinKind, PointLightParams, ShadeParams, SkyboxParams, SpotLightParams,
    ToneCurveParams, TonePreset, VolumeLightParams,
};
use openember_render::{LookLight, LookSettings};

/// The scene nodes that are wired into the render.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// Point lights, in wiring order. At most [`MAX_LIGHTS`] are used.
    pub points: Vec<PointLightParams>,
    /// The key light, if a directional light is wired.
    pub key: Option<DirectionalLightParams>,
    /// The ambient light, if one is wired.
    pub ambient: Option<AmbientParams>,
    /// The spot light, if one is wired.
    pub spot: Option<SpotLightParams>,
    /// The camera lens, if a camera is wired.
    pub camera: Option<CameraNodeParams>,
    /// The point the camera looks at, if a look-at node is wired.
    pub camera_look: Option<CameraLookAtParams>,
    /// The tone curve, if one is wired.
    pub tone: Option<ToneCurveParams>,
    /// The sky behind the volume, if one is wired.
    pub sky: Option<SkyboxParams>,
    /// The floor under the volume, if one is wired.
    pub ground: Option<GroundParams>,
    /// The shading of the smoke, if one is wired.
    pub shade: Option<ShadeParams>,
    /// Volumetric lights that shine through the smoke, in wiring order.
    pub volume_lights: Vec<VolumeLightParams>,
}

impl Scene {
    /// True when nothing is wired, so the look keeps its own values.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
            && self.key.is_none()
            && self.ambient.is_none()
            && self.spot.is_none()
            && self.camera.is_none()
            && self.camera_look.is_none()
            && self.tone.is_none()
            && self.sky.is_none()
            && self.ground.is_none()
            && self.shade.is_none()
            && self.volume_lights.is_empty()
    }
}

/// Every scene node wired into the render, in the order they were wired.
pub fn scene_of(graph: &Graph) -> Scene {
    let Some(render) = graph.nodes().iter().find_map(|node| match &node.kind {
        NodeKind::Render(_) => Some(node.id),
        _ => None,
    }) else {
        return Scene::default();
    };
    let mut scene = Scene::default();
    for link in graph.links() {
        if link.to.node != render
            || link.to.pin.kind != PinKind::Scene
            || link.to.pin.direction != Direction::Input
        {
            continue;
        }
        let Some(node) = graph.node(link.from.node) else {
            continue;
        };
        match &node.kind {
            NodeKind::PointLight(params) => scene.points.push(params.clone()),
            NodeKind::DirectionalLight(params) => scene.key = Some(params.clone()),
            NodeKind::Ambient(params) => scene.ambient = Some(params.clone()),
            NodeKind::SpotLight(params) => scene.spot = Some(params.clone()),
            NodeKind::Camera(params) => scene.camera = Some(params.clone()),
            NodeKind::CameraLookAt(params) => scene.camera_look = Some(params.clone()),
            NodeKind::ToneCurve(params) => scene.tone = Some(params.clone()),
            NodeKind::Skybox(params) => scene.sky = Some(params.clone()),
            NodeKind::Ground(params) => scene.ground = Some(params.clone()),
            NodeKind::VolumeShade(params) => scene.shade = Some(params.clone()),
            NodeKind::VolumeLight(params) => scene.volume_lights.push(params.clone()),
            _ => {}
        }
    }
    scene
}

/// The lens wired into the render, if there is one.
pub fn lens(graph: &Graph) -> Option<CameraNodeParams> {
    if let Some(camera) = scene_of(graph).camera.filter(|camera| camera.enabled) {
        return Some(camera);
    }
    imported_camera(graph)
}

/// The field of view of an imported shot, when a camera file is wired in.
fn imported_camera(graph: &Graph) -> Option<CameraNodeParams> {
    let render = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))?
        .id;
    for link in graph.links() {
        if link.to.node != render || link.to.pin.kind != PinKind::Scene {
            continue;
        }
        let Some(NodeKind::CameraImport(params)) = graph.node(link.from.node).map(|n| &n.kind)
        else {
            continue;
        };
        if !params.enabled || params.error.is_some() || params.field_of_view <= 1.0 {
            continue;
        }
        let base = CameraNodeParams::default();
        let half = params.field_of_view.to_radians() * 0.5;
        let focal = base.sensor * 0.5 / half.tan();
        return Some(CameraNodeParams {
            focal_length: focal,
            enabled: true,
            ..base
        });
    }
    None
}

/// Writes the wired scene into `look`, so the next frame draws it. True when a
/// scene node changed the look.
pub fn apply(graph: &Graph, look: &mut LookSettings) -> bool {
    // The volume processing chain runs before the scene, so every caller that
    // draws a frame gets it.
    let mut changed = crate::volume_ops::apply(graph, look);
    let scene = scene_of(graph);
    if scene.is_empty() {
        return changed;
    }
    if !scene.volume_lights.is_empty() {
        for slot in look.volume_lights.iter_mut() {
            *slot = openember_render::LookVolumeLight::OFF;
        }
        for (slot, light) in look
            .volume_lights
            .iter_mut()
            .zip(scene.volume_lights.iter().filter(|light| light.enabled))
        {
            *slot = openember_render::LookVolumeLight {
                enabled: true,
                directional: light.directional(),
                position: light.position,
                direction: light.unit_direction(),
                intensity: light.intensity.max(0.0),
                color: light.color,
                falloff: light.falloff.max(1.0e-3),
                angle: light.angle.clamp(0.0, 89.0),
                shadow_density: light.shadow_density.clamp(0.0, 4.0),
            };
        }
    }
    if !scene.points.is_empty() {
        for slot in look.lights.iter_mut() {
            *slot = LookLight::OFF;
        }
        for (slot, light) in look.lights.iter_mut().zip(scene.points.iter()) {
            let tightness = (2.0f32 / light.falloff.max(0.2)).clamp(0.25, 4.0);
            *slot = LookLight {
                position: light.position,
                radius: light.radius.max(0.0) * tightness,
                color: light.color,
                strength: light.intensity.max(0.0),
            };
        }
    }
    if let Some(key) = &scene.key {
        look.key_direction = key.direction();
        look.key_intensity = key.intensity.max(0.0);
        look.key_color = key.color;
    }
    if let Some(ambient) = &scene.ambient {
        look.ambient = ambient.intensity.max(0.0);
        look.ambient_color = ambient.color;
    }
    if let Some(spot) = &scene.spot {
        look.spot_on = u32::from(spot.active);
        look.spot_position = spot.position;
        look.spot_color = spot.color;
        look.spot_intensity = spot.intensity.max(0.0);
        look.spot_direction_mode = spot.direction_mode;
        look.spot_azimuth = spot.azimuth;
        look.spot_elevation = spot.elevation;
        look.spot_cone_angle = spot.cone_angle;
        look.spot_target = spot.target;
        look.spot_penumbra = spot.penumbra_angle;
        look.spot_bulb = spot.bulb_size;
    }
    if let Some(camera) = &scene.camera {
        look.exposure = camera.exposure;
        // Lens tab: the field of view applies even at the default position.
        if camera.enabled {
            look.camera_look_fov = camera.fov_degrees();
            // Transform tab: a position away from the box centre fixes the eye
            // at that point and aims it at the target.
            if camera.placed() {
                look.camera_look_on = 1;
                look.camera_look_space = 0;
                look.camera_look_at = camera.target;
                look.camera_look_position = camera.position;
            }
        }
        // Backplate tab: the camera owns the background while it is on.
        if camera.enabled && camera.backplate {
            look.background = u32::from(camera.backplate_gradient);
            look.background_top = camera.backplate_top;
            look.background_bottom = camera.backplate_bottom;
        }
    }
    if let Some(look_at) = &scene.camera_look {
        look.camera_look_at = look_at.position;
        look.camera_look_on = u32::from(look_at.active);
        look.camera_look_fov = look_at.fov;
        look.camera_look_space = look_at.coordinate_space;
        look.camera_look_position = look_at.camera_position;
        look.camera_look_radius = look_at.camera_radius;
        look.camera_look_yaw = look_at.yaw;
        look.camera_look_pitch = look_at.pitch;
    }
    if let Some(sky) = &scene.sky {
        look.sky_top = sky.top;
        look.sky_horizon = sky.horizon;
        look.sky_bottom = sky.bottom;
        look.sky_strength = sky.strength.max(0.0);
        look.sky_noise = sky.noise.clamp(0.0, 1.0);
        look.sky_stars = sky.stars.clamp(0.0, 1.0);
    }
    if let Some(ground) = &scene.ground {
        look.ground_on = 1;
        look.ground_height = ground.height;
        look.ground_color = ground.color;
        look.ground_roughness = ground.roughness.clamp(0.0, 1.0);
        look.ground_soft = ground.soft_edge.max(0.0);
        look.ground_shadows = u32::from(ground.receive_shadows);
    }
    if let Some(shade) = &scene.shade {
        look.shade_on = 1;
        look.shade_albedo = shade.albedo;
        look.shade_scatter = shade.scatter.max(0.0);
        look.shade_shadow = shade.shadow_density.clamp(0.0, 1.0);
        look.shade_emission = shade.emission_scale.max(0.0);
        look.shade_steps = shade.steps_or_zero();
        look.shade_jitter = u32::from(shade.jitter);
        // Lighting tab.
        look.volumetric_shadow_intensity = shade.volumetric_shadow_intensity;
        look.shapes_shadow_intensity = shade.shapes_shadow_intensity;
        look.shadow_density_clamp = shade.shadow_density_clamp;
        look.smoke_shadow_density = shade.smoke_shadow_density;
        look.smoke_shadow_intensity = shade.smoke_shadow_intensity;
        look.depth_min = shade.depth_min;
        look.depth_max = shade.depth_max;
        // Scattering tab.
        look.multiple_scattering = shade.multiple_scattering;
        look.flames_contribution = shade.flames_contribution;
        look.scattering_radius = shade.scattering_radius;
        look.scattering_occlusion = shade.scattering_occlusion;
        look.shadow_softness = shade.shadow_softness;
        look.cloud_powder = shade.cloud_powder;
        // AO (adv) tab.
        look.ao_active = shade.ao_active;
        look.ao_intensity = shade.ao_intensity;
        look.ao_radius = shade.ao_radius;
        look.ao_direct_scale = shade.ao_direct_scale;
        look.ao_direct_max = shade.ao_direct_max;
        look.ao_emissive_scale = shade.ao_emissive_scale;
        look.ao_emissive_max = shade.ao_emissive_max;
        look.ao_tint = shade.ao_tint;
        // Emissive Masking tab.
        look.emission_ramp_on = u32::from(shade.emission_ramp_on);
        look.emission_source = u32::from(shade.emission_source == "density");
        look.emission_ramp = shade.emission_ramp;
        // Flames tab.
        look.render_flames = shade.render_flames;
        look.flames_remap_min = shade.flames_remap_min;
        look.flames_remap_max = shade.flames_remap_max;
        look.flames_remap_ramp = shade.flames_remap_ramp;
        look.flames_remap_clamp = shade.flames_remap_clamp;
        look.shaping_flames = shade.shaping_flames;
        look.shaping_density = shade.shaping_density;
        look.flames_coloring = shade.flames_coloring;
        look.flames_colour = shade.flames_colour;
        look.flames_translucent = shade.flames_translucent;
        look.flames_translucent_level = shade.flames_translucent_level;
        look.flames_translucent_width = shade.flames_translucent_width;
        look.flames_min_limit = shade.flames_min_limit;
        look.flames_density_scale = shade.flames_density_scale;
        look.flames_opacity = shade.flames_opacity;
        look.flames_range_min = shade.flames_range_min;
        look.flames_range_max = shade.flames_range_max;
        look.temperature_range_min = shade.temperature_range_min;
        look.temperature_range_max = shade.temperature_range_max;
        // Smoke tab.
        look.render_smoke = shade.render_smoke;
        look.smoke_remap_temperature = shade.smoke_remap_temperature;
        look.smoke_remap_min = shade.smoke_remap_min;
        look.smoke_remap_max = shade.smoke_remap_max;
        look.smoke_remap_ramp = shade.smoke_remap_ramp;
        look.smoke_coloring = shade.smoke_coloring;
        look.smoke_colour = shade.smoke_colour;
        look.smoke_min_limit = shade.smoke_min_limit;
        look.smoke_density_clamp = shade.smoke_density_clamp;
        look.smoke_density_scale = shade.smoke_density_scale;
        look.smoke_range_min = shade.smoke_range_min;
        look.smoke_range_max = shade.smoke_range_max;
        // Fuel tab.
        look.render_fuel = shade.render_fuel;
        look.fuel_min_limit = shade.fuel_min_limit;
        look.fuel_density_scale = shade.fuel_density_scale;
        look.fuel_range_min = shade.fuel_range_min;
        look.fuel_range_max = shade.fuel_range_max;
        look.fuel_color = shade.fuel_color;
        // Rendering tab.
        look.render_volume = shade.render_volume;
        look.render_particles = shade.render_particles;
        look.alpha_blend = shade.alpha_blend;
        look.emissive_alpha = shade.emissive_alpha;
        look.invert_alpha = shade.invert_alpha;
        look.shapes_rendering = shade.shapes_rendering;
        look.shapes_masking = shade.shapes_masking;
        look.invert_shapes_alpha = shade.invert_shapes_alpha;
        look.volume_occlude_particles = shade.volume_occlude_particles;
        look.particles_occlude_volume = shade.particles_occlude_volume;
        look.motion_blur = shade.motion_blur;
        look.mv_outer_blur = shade.mv_outer_blur;
        look.mv_inner_blur = shade.mv_inner_blur;
    }
    if let Some(tone) = &scene.tone {
        look.tonemap =
            u32::from(tone.preset != TonePreset::Aces && tone.preset != TonePreset::Linear);
        look.exposure = tone.exposure;
        look.gamma = tone.gamma.max(0.1);
        look.contrast = tone.contrast.max(0.0);
        look.curve = tone.sorted();
        let straight = tone.preset == TonePreset::Linear && tone.contrast == 1.0;
        look.curve_on = u32::from(tone.strength > 0.0 && !straight);
    }
    // Any wired scene node counts as a change, as it did before.
    changed = true;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{NodeId, Pin, PinRef, ToneCurveParams};

    fn render_graph() -> (Graph, NodeId) {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a simulation");
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .expect("a render");
        (graph, render)
    }

    fn wire(graph: &mut Graph, node: NodeId, render: NodeId) {
        graph
            .add_link(
                PinRef::new(node, Pin::output(PinKind::Scene)),
                PinRef::new(render, Pin::input(PinKind::Scene)),
            )
            .expect("a scene link");
    }

    #[test]
    fn the_camera_import_output_row_switches_the_shot_off_and_on() {
        let (mut graph, render) = render_graph();
        let camera = graph
            .add_node(NodeKind::CameraImport(
                openember_graph::CameraImportParams {
                    path: "shot.json".to_string(),
                    field_of_view: 55.0,
                    enabled: false,
                    ..openember_graph::CameraImportParams::default()
                },
            ))
            .expect("a camera import");
        wire(&mut graph, camera, render);
        assert!(
            imported_camera(&graph).is_none(),
            "the Output tab switch turns the imported shot off"
        );
        if let Some(node) = graph.node_mut(camera)
            && let NodeKind::CameraImport(params) = &mut node.kind
        {
            params.enabled = true;
        }
        assert!(
            imported_camera(&graph).is_some(),
            "enabled uses the imported field of view"
        );
    }

    #[test]
    fn a_render_with_no_scene_nodes_keeps_the_look() {
        let (graph, _) = render_graph();
        let mut look = LookSettings::fire();
        let before = look;
        assert!(!apply(&graph, &mut look));
        assert_eq!(look, before);
    }

    #[test]
    fn a_point_light_lands_in_the_look() {
        let (mut graph, render) = render_graph();
        let light = graph
            .add_node(NodeKind::PointLight(PointLightParams {
                color: [0.2, 0.4, 1.0],
                intensity: 1.5,
                radius: 0.4,
                falloff: 2.0,
                position: [0.5, -0.2, 0.3],
            }))
            .expect("a light");
        wire(&mut graph, light, render);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        let slot = look.lights[0];
        assert!((slot.strength - 1.5).abs() < 1.0e-6);
        assert!((slot.radius - 0.4).abs() < 1.0e-6);
        assert_eq!(slot.color, [0.2, 0.4, 1.0]);
    }

    #[test]
    fn two_lights_fill_two_slots_and_a_move_changes_the_slot() {
        let (mut graph, render) = render_graph();
        let first = graph
            .add_node(NodeKind::PointLight(PointLightParams::default()))
            .expect("a light");
        wire(&mut graph, first, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        let before = look.lights[0].position;
        let moved = PointLightParams {
            position: [0.9, 0.1, -0.4],
            ..PointLightParams::default()
        };
        if let Some(node) = graph.node_mut(first) {
            node.kind = NodeKind::PointLight(moved);
        }
        apply(&graph, &mut look);
        assert_ne!(look.lights[0].position, before);

        let second = graph
            .add_node(NodeKind::PointLight(PointLightParams {
                intensity: 2.5,
                ..PointLightParams::default()
            }))
            .expect("a second light");
        wire(&mut graph, second, render);
        apply(&graph, &mut look);
        assert!((look.lights[1].strength - 2.5).abs() < 1.0e-6);
    }

    #[test]
    fn a_directional_light_turns_the_key() {
        let (mut graph, render) = render_graph();
        let key = graph
            .add_node(NodeKind::DirectionalLight(DirectionalLightParams {
                azimuth: 90.0,
                elevation: 0.0,
                intensity: 2.0,
                ..DirectionalLightParams::default()
            }))
            .expect("a key light");
        wire(&mut graph, key, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert!((look.key_direction[0] - 1.0).abs() < 1.0e-4);
        assert!(look.key_direction[1].abs() < 1.0e-4);
        assert!((look.key_intensity - 2.0).abs() < 1.0e-6);
    }

    #[test]
    fn ambient_sets_the_light_from_every_side() {
        let (mut graph, render) = render_graph();
        let ambient = graph
            .add_node(NodeKind::Ambient(AmbientParams {
                intensity: 0.4,
                ..AmbientParams::default()
            }))
            .expect("ambient");
        wire(&mut graph, ambient, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert!((look.ambient - 0.4).abs() < 1.0e-6);
    }

    #[test]
    fn a_tone_curve_sets_the_points_and_the_gamma() {
        let (mut graph, render) = render_graph();
        let tone = graph
            .add_node(NodeKind::ToneCurve(ToneCurveParams {
                gamma: 1.8,
                contrast: 1.2,
                exposure: 0.5,
                ..ToneCurveParams::from_preset(TonePreset::Aces)
            }))
            .expect("a tone curve");
        wire(&mut graph, tone, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert_eq!(look.curve_on, 1);
        assert!((look.gamma - 1.8).abs() < 1.0e-6);
        assert!((look.contrast - 1.2).abs() < 1.0e-6);
        assert!((look.exposure - 0.5).abs() < 1.0e-6);
        assert_eq!(look.curve, TonePreset::Aces.points());
    }

    #[test]
    fn a_skybox_and_a_ground_land_in_the_look() {
        let (mut graph, render) = render_graph();
        let sky = graph
            .add_node(NodeKind::Skybox(SkyboxParams::dusk()))
            .expect("a sky");
        wire(&mut graph, sky, render);
        let floor = graph
            .add_node(NodeKind::Ground(GroundParams {
                height: -0.9,
                receive_shadows: false,
                ..GroundParams::default()
            }))
            .expect("a floor");
        wire(&mut graph, floor, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert!((look.sky_strength - 0.85).abs() < 1.0e-6);
        assert_eq!(look.sky_stars, 0.0, "the dusk sky is a clean gradient");
        assert_eq!(look.ground_on, 1);
        assert!((look.ground_height + 0.9).abs() < 1.0e-6);
        assert_eq!(look.ground_shadows, 0);
    }

    #[test]
    fn a_shade_node_sets_the_material_and_the_steps() {
        let (mut graph, render) = render_graph();
        let shade = graph
            .add_node(NodeKind::VolumeShade(ShadeParams {
                albedo: [0.9, 0.5, 0.2],
                scatter: 0.4,
                shadow_density: 0.6,
                emission_scale: 2.0,
                steps: 48,
                jitter: false,
                ..ShadeParams::default()
            }))
            .expect("a shade node");
        wire(&mut graph, shade, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert_eq!(look.shade_on, 1);
        assert_eq!(look.shade_albedo, [0.9, 0.5, 0.2]);
        assert!((look.shade_scatter - 0.4).abs() < 1.0e-6);
        assert!((look.shade_shadow - 0.6).abs() < 1.0e-6);
        assert!((look.shade_emission - 2.0).abs() < 1.0e-6);
        assert_eq!(look.shade_steps, 48);
        assert_eq!(look.shade_jitter, 0);
    }

    #[test]
    fn no_shade_node_leaves_the_look_alone() {
        let (mut graph, render) = render_graph();
        let key = graph
            .add_node(NodeKind::DirectionalLight(DirectionalLightParams::default()))
            .expect("a key light");
        wire(&mut graph, key, render);
        let mut look = LookSettings::fire();
        let before = look.pack();
        apply(&graph, &mut look);
        assert_eq!(look.shade_on, 0);
        // Nothing about the shading moved: the smoke keeps its old material.
        assert_eq!(&look.pack()[136..145], &before[136..145]);
    }

    #[test]
    fn the_light_colours_reach_the_look() {
        let (mut graph, render) = render_graph();
        let key = graph
            .add_node(NodeKind::DirectionalLight(DirectionalLightParams {
                color: [1.0, 0.8, 0.6],
                ..DirectionalLightParams::default()
            }))
            .expect("a key light");
        wire(&mut graph, key, render);
        let ambient = graph
            .add_node(NodeKind::Ambient(AmbientParams {
                color: [0.3, 0.5, 0.9],
                ..AmbientParams::default()
            }))
            .expect("ambient");
        wire(&mut graph, ambient, render);
        let mut look = LookSettings::fire();
        apply(&graph, &mut look);
        assert_eq!(look.key_color, [1.0, 0.8, 0.6]);
        assert_eq!(look.ambient_color, [0.3, 0.5, 0.9]);
    }

    #[test]
    fn a_spot_light_and_a_look_at_land_in_the_look() {
        let (mut graph, render) = render_graph();
        let spot = graph
            .add_node(NodeKind::SpotLight(SpotLightParams {
                active: true,
                color: [0.2, 0.4, 1.0],
                intensity: 3.5,
                position: [0.7, 0.5, -0.2],
                direction_mode: 1,
                azimuth: -118.0,
                elevation: 22.0,
                target: [0.1, -0.3, 0.4],
                cone_angle: 37.5,
                ..SpotLightParams::default()
            }))
            .expect("a spot");
        wire(&mut graph, spot, render);
        let look_at = graph
            .add_node(NodeKind::CameraLookAt(CameraLookAtParams {
                active: true,
                position: [0.3, -0.1, 0.2],
                ..CameraLookAtParams::default()
            }))
            .expect("a look at");
        wire(&mut graph, look_at, render);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        assert_eq!(look.spot_on, 1);
        assert_eq!(look.spot_color, [0.2, 0.4, 1.0]);
        assert!((look.spot_intensity - 3.5).abs() < 1.0e-6);
        assert_eq!(look.spot_position, [0.7, 0.5, -0.2]);
        assert_eq!(look.spot_direction_mode, 1);
        assert!((look.spot_cone_angle - 37.5).abs() < 1.0e-6);
        assert_eq!(look.camera_look_on, 1);
        assert_eq!(look.camera_look_at, [0.3, -0.1, 0.2]);
        let packed = look.pack();
        assert_eq!(packed[292], 1.0);
        assert_eq!(packed[315], 1.0);
        // Turning the spot off is saved in the block.
        let off = SpotLightParams {
            active: false,
            ..SpotLightParams::default()
        };
        if let Some(node) = graph.node_mut(spot) {
            node.kind = NodeKind::SpotLight(off);
        }
        apply(&graph, &mut look);
        assert_eq!(look.pack()[292], 0.0);
    }

    #[test]
    fn a_camera_wires_a_lens() {
        let (mut graph, render) = render_graph();
        let camera = graph
            .add_node(NodeKind::Camera(CameraNodeParams {
                focal_length: 100.0,
                ..CameraNodeParams::default()
            }))
            .expect("a camera");
        wire(&mut graph, camera, render);
        let lens = lens(&graph).expect("a lens");
        assert!((lens.focal_length - 100.0).abs() < 1.0e-6);
        // A long lens sees a narrower angle than the default 50 mm.
        assert!(lens.fov_degrees() < CameraNodeParams::default().fov_degrees());
        assert!(lens.distance_scale() > 1.0);
    }

    #[test]
    fn a_volume_light_node_lands_in_the_look() {
        let (mut graph, render) = render_graph();
        let light = graph
            .add_node(NodeKind::VolumeLight(VolumeLightParams {
                color: [0.2, 0.4, 1.0],
                intensity: 5.5,
                kind: "directional".to_string(),
                direction: [0.0, -1.0, 0.25],
                falloff: 3.0,
                angle: 18.0,
                shadow_density: 1.6,
                ..VolumeLightParams::default()
            }))
            .expect("a volumetric light");
        wire(&mut graph, light, render);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        let packed = look.pack();
        // The block lives after the frozen 420 floats: [423] count, [424]
        // position xyz plus the directional flag, [428] direction xyz plus
        // intensity, [432] colour rgb plus falloff, [436] angle and shadow
        // density.
        assert_eq!(packed[423], 1.0);
        assert_eq!(packed[424 + 3], 1.0, "directional flag");
        assert!(
            (packed[424 + 5] + 1.0 / (1.0_f32 + 0.25 * 0.25).sqrt()).abs() < 1e-5,
            "direction y is the normalised -1"
        );
        assert!((packed[424 + 7] - 5.5).abs() < 1e-6, "intensity");
        assert_eq!(&packed[424 + 8..424 + 11], &[0.2, 0.4, 1.0]);
        assert!((packed[424 + 11] - 3.0).abs() < 1e-6, "falloff");
        assert!((packed[424 + 12] - 18.0).abs() < 1e-6, "angle");
        assert!((packed[424 + 13] - 1.6).abs() < 1e-6, "shadow density");
        // Disabling the node removes it from the look again.
        if let Some(node) = graph.node_mut(light) {
            node.kind = NodeKind::VolumeLight(VolumeLightParams {
                enabled: false,
                ..VolumeLightParams::default()
            });
        }
        apply(&graph, &mut look);
        assert_eq!(look.pack()[423], 0.0);
    }
}
