//! The node inspector: the scene nodes and the volume processing nodes.

use egui::{Color32, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::TonePreset;
use openember_graph::{
    AmbientParams, BlendParams, BlurParams, CameraImportParams, CameraLookAtParams,
    CameraNodeParams, ChannelStyle, CurveInterp, DirectionalLightParams, Graph, GroundParams,
    MeshImportParams, ModOperator, ModSource, ModTarget, NodeId, NodeKind, PointLightParams,
    PostProcessMode, RemapParams, ShadeParams, SkyboxParams, SliceAxis, SpotLightParams,
    ToneCurveParams, TransformParams, VdbImportParams, VolumeBlend, VolumeBlendParams,
    VolumeBlurParams, VolumeLightParams, VolumeRemapParams, VolumeTransformParams,
};
use openember_ui::theme;

/// Draws the rows for a scene node. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let pinned = target_name(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let mut changed = false;
    match &mut node.kind {
        NodeKind::PointLight(params) => {
            changed |= point_light(ui, id, params, tab);
        }
        NodeKind::SpotLight(params) => {
            changed |= spot_light(ui, id, params, tab);
        }
        NodeKind::CameraLookAt(params) => {
            changed |= camera_look_at(ui, params, tab);
        }
        NodeKind::DirectionalLight(params) => {
            changed |= directional(ui, id, params, tab);
        }
        NodeKind::Ambient(params) => {
            changed |= ambient(ui, id, params, tab);
        }
        NodeKind::VolumeLight(params) => {
            changed |= volume_light(ui, params);
        }
        NodeKind::Camera(params) => {
            changed |= camera(ui, id, params, tab);
        }
        NodeKind::ToneCurve(params) => {
            changed |= tone(ui, id, params, tab);
        }
        NodeKind::Skybox(params) => {
            changed |= skybox(ui, id, params, tab);
        }
        NodeKind::Ground(params) => {
            changed |= ground(ui, id, params, tab);
        }
        NodeKind::VolumeShade(params) => {
            changed |= shade(ui, id, params, tab);
        }
        NodeKind::Blur(params) => {
            changed |= blur(ui, params, tab);
        }
        NodeKind::Remap(params) => {
            changed |= remap(ui, params, tab);
        }
        NodeKind::Transform(params) => {
            changed |= transform(ui, params, tab);
        }
        NodeKind::Blend(params) => {
            changed |= blend(ui, params, tab);
        }
        NodeKind::VolumeBlur(params) => {
            changed |= volume_blur(ui, params);
        }
        NodeKind::VolumeRemap(params) => {
            changed |= volume_remap(ui, params);
        }
        NodeKind::VolumeTransform(params) => {
            changed |= volume_transform(ui, params, tab);
        }
        NodeKind::VolumeBlend(params) => {
            changed |= volume_blend(ui, params);
        }
        NodeKind::MeshImport(params) => {
            changed |= mesh_import(ui, id, params, tab);
        }
        NodeKind::VdbImport(params) => {
            changed |= vdb_import(ui, params, tab);
        }
        NodeKind::CameraImport(params) => {
            changed |= camera_import(ui, params, tab);
        }
        NodeKind::MidiImport(params) => {
            changed |= midi_import(ui, params, tab);
        }
        _ => return false,
    }
    if let Some(name) = pinned {
        ui.label(
            RichText::new(format!("Wired into: {name}"))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    } else {
        ui.label(
            RichText::new("Wire the Scene output into the Render's Scene input.")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    changed
}

/// The volumetric light: point or directional, with colour, intensity,
/// falloff or angle, position or direction and shadow density.
fn volume_light(ui: &mut Ui, params: &mut VolumeLightParams) -> bool {
    section(ui, "Volumetric Light", "shines through the smoke");
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(RichText::new("Light type").color(theme::muted()));
            let mut toggled = false;
            for (label, kind) in [("Point", "point"), ("Directional", "directional")] {
                let active = if kind == "directional" {
                    params.directional()
                } else {
                    !params.directional()
                };
                if ui.selectable_label(active, label).clicked() && !active {
                    params.kind = kind.to_string();
                    toggled = true;
                }
            }
            toggled
        })
        .inner;
    changed |= ui.checkbox(&mut params.enabled, "On").changed();
    changed |= colour_row_named(ui, "Color", &mut params.color);
    changed |= row(ui, "Intensity", &mut params.intensity, 0.01, 0.0..=50.0);
    changed |= row(
        ui,
        "Shadow density",
        &mut params.shadow_density,
        0.01,
        0.0..=4.0,
    );
    if params.directional() {
        changed |= xyz_rows(ui, "Direction", &mut params.direction, 0.02);
        changed |= row(ui, "Angle (deg)", &mut params.angle, 0.1, 0.0..=89.0);
    } else {
        changed |= row(ui, "Falloff (m)", &mut params.falloff, 0.01, 0.05..=20.0);
        changed |= xyz_rows(ui, "Position", &mut params.position, 0.02);
        changed |= row(ui, "Angle (deg)", &mut params.angle, 0.1, 0.0..=89.0);
    }
    changed
}

fn point_light(ui: &mut Ui, _id: NodeId, params: &mut PointLightParams, _tab: usize) -> bool {
    section(ui, "Point Light", "✦ a lamp inside the volume");
    let mut changed = false;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= row(ui, "Bulb size (m)", &mut params.radius, 0.01, 0.02..=4.0);
    changed |= row(ui, "Falloff", &mut params.falloff, 0.01, 0.2..=8.0);
    changed |= xyz_rows(ui, "Position", &mut params.position, 2.0);
    changed
}

fn spot_light(ui: &mut Ui, id: NodeId, params: &mut SpotLightParams, _tab: usize) -> bool {
    section(ui, "Spot Light", "✦ a cone of light from one point");
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Active")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.checkbox(&mut params.active, "").changed()
        })
        .inner;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= xyz_rows(ui, "Position", &mut params.position, 2.0);
    changed |= xyz_rows(ui, "Target position", &mut params.target, 2.0);
    changed |= row(ui, "Cone angle", &mut params.cone_angle, 0.5, 1.0..=89.0);
    changed |= row(
        ui,
        "Penumbra angle",
        &mut params.penumbra_angle,
        0.5,
        0.0..=60.0,
    );
    changed |= row(ui, "Bulb size", &mut params.bulb_size, 0.01, 0.0..=1.0);
    let direction = params.direction();
    ui.label(
        RichText::new(format!(
            "points [{:.2}, {:.2}, {:.2}]",
            direction[0], direction[1], direction[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    let _ = id;
    changed
}

fn camera_look_at(ui: &mut Ui, params: &mut CameraLookAtParams, _tab: usize) -> bool {
    section(ui, "Camera: Look At", "the point the camera turns to");
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Active")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.checkbox(&mut params.active, "").changed()
        })
        .inner;
    changed |= xyz_rows(ui, "Focus Position", &mut params.position, 2.0);
    changed |= xyz_rows(ui, "Camera Position", &mut params.camera_position, 2.0);
    changed |= row(ui, "Field of view", &mut params.fov, 0.5, 0.0..=150.0);
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Coordinate Space")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            let mut value = params.coordinate_space;
            let changed = egui::ComboBox::from_id_salt("camera_look_space")
                .selected_text(match value {
                    0 => "Fixed Position",
                    _ => "Fixed Orientation",
                })
                .show_ui(ui, |ui| {
                    changed_combo(ui, &mut value, 0, "Fixed Position")
                        || changed_combo(ui, &mut value, 1, "Fixed Orientation")
                })
                .inner
                .unwrap_or(false);
            params.coordinate_space = value;
            changed
        })
        .inner;
    changed |= row(
        ui,
        "Camera Radius",
        &mut params.camera_radius,
        0.05,
        0.05..=20.0,
    );
    changed |= row(ui, "Yaw Angle", &mut params.yaw, 1.0, -180.0..=180.0);
    changed |= row(ui, "Pitch Angle", &mut params.pitch, 1.0, -89.0..=89.0);
    ui.label(
        RichText::new("Metres from the box centre. The eye turns without moving.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn directional(ui: &mut Ui, _id: NodeId, params: &mut DirectionalLightParams, _tab: usize) -> bool {
    section(ui, "Directional Light", "✦ a key light from one side");
    let mut changed = false;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= row(ui, "Azimuth", &mut params.azimuth, 1.0, -180.0..=180.0);
    changed |= row(ui, "Elevation", &mut params.elevation, 1.0, -90.0..=90.0);
    let direction = params.direction();
    ui.label(
        RichText::new(format!(
            "travels [{:.2}, {:.2}, {:.2}]",
            direction[0], direction[1], direction[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    changed
}

fn ambient(ui: &mut Ui, _id: NodeId, params: &mut AmbientParams, _tab: usize) -> bool {
    section(ui, "Ambient", "✦ light from every side");
    let mut changed = false;
    changed |= colour_row_named(ui, "Ambient color", &mut params.color);
    changed |= row(
        ui,
        "Ambient Intensity",
        &mut params.intensity,
        0.01,
        0.0..=4.0,
    );
    changed
}

fn camera(ui: &mut Ui, _id: NodeId, params: &mut CameraNodeParams, tab: usize) -> bool {
    section(ui, "Camera", "the lens the viewport and the export use");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "General", "camera activation");
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Activate")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui.checkbox(&mut params.enabled, "").changed();
            });
        }
        1 => {
            section(ui, "Transform", "camera placement");
            changed |= xyz_rows(ui, "Position", &mut params.position, 0.05);
            changed |= xyz_rows(ui, "Target", &mut params.target, 0.05);
            ui.label(
                RichText::new("Position is in metres from the box centre. All zeros keeps the viewport framing.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        2 => {
            section(ui, "Display", "lens and sensor");
            let mut fov = params.fov_degrees();
            if row(ui, "Field Of View", &mut fov, 0.5, 2.0..=150.0) {
                let half = (fov.clamp(2.0, 150.0) * 0.5).to_radians();
                params.focal_length = (params.sensor / (2.0 * half.tan())).clamp(8.0, 300.0);
                changed = true;
            }
            changed |= row(ui, "Sensor width (mm)", &mut params.sensor, 0.5, 4.0..=70.0);
        }
        3 => {
            section(ui, "Preview", "depth of field and exposure");
            changed |= row(ui, "Aperture (f)", &mut params.aperture, 0.1, 0.7..=32.0);
            changed |= row(
                ui,
                "Focus (m)",
                &mut params.focus_distance,
                0.05,
                0.1..=50.0,
            );
            changed |= row(ui, "Exposure", &mut params.exposure, 0.01, -8.0..=8.0);
        }
        _ => {
            section(ui, "Backplate", "background plate");
            let mut on = params.backplate;
            changed |= check_row(ui, "Backplate", &mut on);
            params.backplate = on;
            changed |= colour_row_named(ui, "Backplate top", &mut params.backplate_top);
            changed |= colour_row_named(ui, "Backplate bottom", &mut params.backplate_bottom);
            let mut gradient = params.backplate_gradient;
            changed |= check_row(ui, "Gradient", &mut gradient);
            params.backplate_gradient = gradient;
        }
    }
    ui.label(
        RichText::new(format!(
            "{:.0}° across the frame, f/{:.1}",
            params.fov_degrees(),
            params.aperture
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    changed
}

fn tone(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams, _tab: usize) -> bool {
    section(
        ui,
        "Tone Curve",
        "◐ the curve every pass and export goes through",
    );
    let mut changed = false;
    changed |= preset_row(ui, id, params);
    changed |= row(ui, "Exposure", &mut params.exposure, 0.01, -8.0..=8.0);
    changed |= row(ui, "Contrast", &mut params.contrast, 0.01, 0.2..=3.0);
    changed |= row(ui, "Gamma", &mut params.gamma, 0.01, 0.6..=4.0);
    changed |= row(ui, "Strength", &mut params.strength, 0.01, 0.0..=1.0);
    changed |= curve_widget(ui, id, params);
    changed
}

fn skybox(ui: &mut Ui, _id: NodeId, params: &mut SkyboxParams, _tab: usize) -> bool {
    section(ui, "Skybox", "☀ a gradient sky behind the volume");
    let mut changed = false;
    changed |= colour_row_named(ui, "Sky", &mut params.top);
    changed |= colour_row_named(ui, "Atmosphere color", &mut params.horizon);
    changed |= colour_row_named(ui, "Background color", &mut params.bottom);
    changed |= row(ui, "Sky intensity", &mut params.strength, 0.01, 0.0..=4.0);
    changed |= row(ui, "Grain", &mut params.noise, 0.01, 0.0..=1.0);
    changed |= row(ui, "Stars", &mut params.stars, 0.01, 0.0..=1.0);
    ui.horizontal(|ui| {
        if ui.button("Dusk").clicked() {
            *params = SkyboxParams::dusk();
            changed = true;
        }
    });
    sky_bar(ui, params);
    changed
}

fn ground(ui: &mut Ui, _id: NodeId, params: &mut GroundParams, _tab: usize) -> bool {
    section(ui, "Ground", "▬ a floor that takes the shadow");
    let mut changed = false;
    changed |= colour_row_named(ui, "Ground primary color", &mut params.color);
    changed |= row(ui, "Height (m)", &mut params.height, 0.01, -4.0..=4.0);
    changed |= row(ui, "Roughness", &mut params.roughness, 0.01, 0.0..=1.0);
    changed |= row(ui, "Soft edge (m)", &mut params.soft_edge, 0.05, 0.0..=8.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Receive shadows")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.checkbox(&mut params.receive_shadows, "").changed();
    });
    changed
}

fn shade(ui: &mut Ui, id: NodeId, params: &mut ShadeParams, tab: usize) -> bool {
    section(ui, "Volume Shade", "the material of the smoke");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Lighting", "shadow density and the light march");
            changed |= row(
                ui,
                "Volumetric shadow intensity",
                &mut params.shadow_density,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Combustion shadow intensity",
                &mut params.shapes_shadow_intensity,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Shadow density clamp",
                &mut params.shadow_density_clamp,
                0.01,
                0.0..=10.0,
            );
            changed |= row(
                ui,
                "Smoke shadow density",
                &mut params.smoke_shadow_density,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Smoke shadow intensity",
                &mut params.smoke_shadow_intensity,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Depth range min",
                &mut params.depth_min,
                0.05,
                0.0..=100.0,
            );
            changed |= row(
                ui,
                "Depth range max",
                &mut params.depth_max,
                0.05,
                0.0..=100.0,
            );
        }
        1 => {
            section(ui, "Scattering", "how much light the smoke scatters");
            changed |= row(
                ui,
                "Scattering intensity",
                &mut params.scatter,
                0.01,
                0.0..=2.0,
            );
            changed |= row(
                ui,
                "Multiple scattering",
                &mut params.multiple_scattering,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Flames contribution",
                &mut params.flames_contribution,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Scattering radius",
                &mut params.scattering_radius,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Scattering occlusion",
                &mut params.scattering_occlusion,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Shadow softness",
                &mut params.shadow_softness,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Cloud powder",
                &mut params.cloud_powder,
                0.01,
                0.0..=4.0,
            );
        }
        2 => {
            section(ui, "AO (adv)", "ambient occlusion");
            changed |= flag_row(ui, "Enabled", &mut params.ao_active);
            changed |= row(
                ui,
                "AO intensity",
                &mut params.ao_intensity,
                0.01,
                0.0..=1.0,
            );
            changed |= row(ui, "AO radius", &mut params.ao_radius, 0.05, 0.0..=8.0);
            changed |= row(
                ui,
                "AO direct scale",
                &mut params.ao_direct_scale,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "AO direct max",
                &mut params.ao_direct_max,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "AO emissive scale",
                &mut params.ao_emissive_scale,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "AO emissive max",
                &mut params.ao_emissive_max,
                0.01,
                0.0..=1.0,
            );
            changed |= colour_row_named(ui, "AO tint", &mut params.ao_tint);
        }
        3 => {
            section(ui, "Emissive Masking", "emission gain and ramp");
            changed |= row(
                ui,
                "Emissive boost",
                &mut params.emission_scale,
                0.01,
                0.0..=4.0,
            );
            let mut ramp_on = params.emission_ramp_on;
            changed |= check_row(ui, "Emission ramp", &mut ramp_on);
            params.emission_ramp_on = ramp_on;
            let mut from_density = params.emission_source == "density";
            if check_row(ui, "Read ramp from density", &mut from_density) {
                params.emission_source = if from_density {
                    "density".into()
                } else {
                    "temperature".into()
                };
                changed = true;
            }
            for (stop, values) in params.emission_ramp.iter_mut().enumerate() {
                let mut rgb = [values[0], values[1], values[2]];
                let label = format!("Emission stop {} colour", stop + 1);
                if colour_row_named(ui, &label, &mut rgb) {
                    values[0] = rgb[0];
                    values[1] = rgb[1];
                    values[2] = rgb[2];
                    changed = true;
                }
                changed |= row(
                    ui,
                    &format!("Emission stop {} position", stop + 1),
                    &mut values[3],
                    0.01,
                    0.0..=1.0,
                );
            }
        }
        4 => {
            section(ui, "Flames", "flame material and colour");
            changed |= flag_row(ui, "Render flames", &mut params.render_flames);
            changed |= row(
                ui,
                "Flames remap min",
                &mut params.flames_remap_min,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Flames remap max",
                &mut params.flames_remap_max,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Flames remap ramp",
                &mut params.flames_remap_ramp,
                0.05,
                0.05..=4.0,
            );
            changed |= flag_row(ui, "Remap clamp", &mut params.flames_remap_clamp);
            changed |= row(
                ui,
                "Shaping flames",
                &mut params.shaping_flames,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Shaping density",
                &mut params.shaping_density,
                0.01,
                0.0..=4.0,
            );
            changed |= flag_row(ui, "Coloring", &mut params.flames_coloring);
            changed |= colour_row_named(ui, "Flame color", &mut params.flames_colour);
            changed |= flag_row(ui, "Translucent", &mut params.flames_translucent);
            changed |= row(
                ui,
                "Translucent level",
                &mut params.flames_translucent_level,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Translucent width",
                &mut params.flames_translucent_width,
                0.01,
                0.0..=2.0,
            );
            changed |= row(
                ui,
                "Flames min limit",
                &mut params.flames_min_limit,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Flames density scale",
                &mut params.flames_density_scale,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Flames opacity",
                &mut params.flames_opacity,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Flames range min",
                &mut params.flames_range_min,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Flames range max",
                &mut params.flames_range_max,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Temperature range min",
                &mut params.temperature_range_min,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Temperature range max",
                &mut params.temperature_range_max,
                0.01,
                0.0..=1.0,
            );
        }
        5 => {
            section(ui, "Smoke", "smoke material and colour");
            changed |= flag_row(ui, "Render smoke", &mut params.render_smoke);
            changed |= flag_row(ui, "Remap temperature", &mut params.smoke_remap_temperature);
            changed |= row(
                ui,
                "Smoke remap min",
                &mut params.smoke_remap_min,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Smoke remap max",
                &mut params.smoke_remap_max,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Smoke remap ramp",
                &mut params.smoke_remap_ramp,
                0.05,
                0.05..=4.0,
            );
            changed |= flag_row(ui, "Coloring", &mut params.smoke_coloring);
            changed |= colour_row_named(ui, "Smoke color", &mut params.smoke_colour);
            changed |= row(
                ui,
                "Smoke min limit",
                &mut params.smoke_min_limit,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Smoke density clamp",
                &mut params.smoke_density_clamp,
                0.01,
                0.0..=10.0,
            );
            changed |= row(
                ui,
                "Smoke density scale",
                &mut params.smoke_density_scale,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Smoke range min",
                &mut params.smoke_range_min,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Smoke range max",
                &mut params.smoke_range_max,
                0.01,
                0.0..=1.0,
            );
            changed |= colour_row(ui, id, &mut params.albedo);
        }
        6 => {
            section(ui, "Fuel", "fuel material and colour");
            changed |= flag_row(ui, "Render fuel", &mut params.render_fuel);
            changed |= colour_row_named(ui, "Fuel color", &mut params.fuel_color);
            changed |= row(
                ui,
                "Fuel density min limit",
                &mut params.fuel_min_limit,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Fuel density scale",
                &mut params.fuel_density_scale,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Fuel range min",
                &mut params.fuel_range_min,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Fuel range max",
                &mut params.fuel_range_max,
                0.01,
                0.0..=1.0,
            );
        }
        _ => {
            section(ui, "Rendering", "march quality and visibility");
            let mut steps = params.steps as f32;
            if row(ui, "Steps (0 is auto)", &mut steps, 1.0, 0.0..=512.0) {
                params.steps = steps.round().max(0.0) as u32;
                changed = true;
            }
            let mut jitter = params.jitter;
            changed |= check_row(ui, "Jitter", &mut jitter);
            params.jitter = jitter;
            changed |= flag_row(ui, "Render volume", &mut params.render_volume);
            changed |= flag_row(ui, "Render particles", &mut params.render_particles);
            changed |= row(
                ui,
                "Shapes masking",
                &mut params.shapes_masking,
                0.01,
                0.0..=1.0,
            );
            changed |= row(ui, "Motion blur", &mut params.motion_blur, 0.01, 0.0..=1.0);
            changed |= row(
                ui,
                "MV outer blur",
                &mut params.mv_outer_blur,
                0.1,
                0.0..=64.0,
            );
            changed |= row(
                ui,
                "MV inner blur",
                &mut params.mv_inner_blur,
                0.1,
                0.0..=64.0,
            );
            changed |= combo_row(
                ui,
                "Alpha blending mode",
                &mut params.alpha_blend,
                &["Opaque", "Alpha", "Straight Alpha"],
                "shade_alpha_blend",
            );
            changed |= combo_row(
                ui,
                "Emissive alpha mode",
                &mut params.emissive_alpha,
                &["None", "Black to alpha", "Luminance"],
                "shade_emissive_alpha",
            );
            changed |= flag_row(ui, "Invert render alpha", &mut params.invert_alpha);
            changed |= combo_row(
                ui,
                "Shapes rendering",
                &mut params.shapes_rendering,
                &["Ignore", "Lit", "Unlit", "Black", "Holdout"],
                "shade_shapes_rendering",
            );
            changed |= flag_row(ui, "Invert shapes alpha", &mut params.invert_shapes_alpha);
            changed |= flag_row(
                ui,
                "Volume occlude particles",
                &mut params.volume_occlude_particles,
            );
            changed |= flag_row(
                ui,
                "Particles occlude volume",
                &mut params.particles_occlude_volume,
            );
        }
    }
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// A labelled checkbox for a true/false row.
fn check_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui.checkbox(value, "").changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

/// A labelled checkbox for a 0/1 row.
fn flag_row(ui: &mut Ui, label: &str, value: &mut u32) -> bool {
    let mut on = *value != 0;
    let changed = check_row(ui, label, &mut on);
    if changed {
        *value = u32::from(on);
    }
    changed
}

/// A labelled dropdown over numbered choices.
fn combo_row(ui: &mut Ui, label: &str, value: &mut u32, choices: &[&str], salt: &str) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let current = choices.get(*value as usize).copied().unwrap_or("");
        egui::ComboBox::from_id_salt(salt)
            .selected_text(current)
            .width(128.0)
            .show_ui(ui, |ui| {
                for (index, text) in choices.iter().enumerate() {
                    if ui
                        .selectable_label(*value as usize == index, *text)
                        .clicked()
                    {
                        *value = index as u32;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn blur(ui: &mut Ui, params: &mut BlurParams, _tab: usize) -> bool {
    section(
        ui,
        "Post Process",
        "◌ softens the density and the temperature",
    );
    let mut changed = false;
    changed |= row(ui, "Radius (cells)", &mut params.radius, 0.1, 0.0..=16.0);
    let mut passes = params.passes as f32;
    if row(ui, "Passes", &mut passes, 1.0, 1.0..=3.0) {
        params.passes = passes.round().clamp(1.0, 3.0) as u32;
        changed = true;
    }
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn remap(ui: &mut Ui, params: &mut RemapParams, _tab: usize) -> bool {
    section(ui, "Post Modulation", "◑ cuts the thin end of the density");
    let mut changed = false;
    changed |= row(ui, "Density low", &mut params.low, 0.005, 0.0..=4.0);
    changed |= row(ui, "Density high", &mut params.high, 0.01, 0.01..=8.0);
    changed |= row(ui, "Curve", &mut params.curve, 0.01, 0.05..=6.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Clamp")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.checkbox(&mut params.clamp, "").changed();
    });
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn blend(ui: &mut Ui, params: &mut BlendParams, _tab: usize) -> bool {
    section(ui, "Post Process", "◑ folds a second volume into this one");
    let mut changed = false;
    changed |= ui.checkbox(&mut params.on, "Blend on").changed();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for mode in VolumeBlend::ALL {
            if ui
                .selectable_label(params.mode == mode, mode.label())
                .clicked()
            {
                params.mode = mode;
                changed = true;
            }
        }
    });
    changed |= row(ui, "Factor", &mut params.factor, 0.01, 0.0..=1.0);
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// A labelled dropdown over an enum whose order matches the menu order.
fn enum_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    all: &[T],
    code: impl Fn(T) -> u32,
    name: impl Fn(T) -> &'static str,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(label)
            .selected_text(name(*value))
            .width(150.0)
            .show_ui(ui, |ui| {
                for choice in all {
                    if ui
                        .selectable_label(code(*choice) == code(*value), name(*choice))
                        .clicked()
                    {
                        *value = *choice;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// The full Post Process tab of the split Volume Processing Blur node.
fn volume_blur(ui: &mut Ui, params: &mut VolumeBlurParams) -> bool {
    section(
        ui,
        "Post Process",
        "full EmberGen Volume Processing Post Process rows",
    );
    let mut changed = check_row(ui, "Post process on", &mut params.on);
    changed |= enum_row(
        ui,
        "Volume post process",
        &mut params.post_process,
        &PostProcessMode::ALL,
        PostProcessMode::code,
        PostProcessMode::label,
    );
    changed |= row(
        ui,
        "Motion blur intensity",
        &mut params.motion_blur_intensity,
        0.01,
        0.0..=4.0,
    );
    for (label, value) in [
        ("Smoke style", &mut params.smoke_style),
        ("Temperature style", &mut params.temperature_style),
        ("Fuel style", &mut params.fuel_style),
        ("Flames style", &mut params.flames_style),
    ] {
        changed |= enum_row(
            ui,
            label,
            value,
            &ChannelStyle::ALL,
            ChannelStyle::code,
            ChannelStyle::label,
        );
    }
    for (index, label) in [
        "Sharpen smoke",
        "Sharpen temperature",
        "Sharpen flames",
        "Sharpen fuel",
        "Sharpen colors",
    ]
    .iter()
    .enumerate()
    {
        changed |= row(ui, label, &mut params.sharpen[index], 0.01, -4.0..=4.0);
    }
    for (index, label) in [
        "Smoke dilate",
        "Temperature dilate",
        "Flames dilate",
        "Fuel dilate",
        "Colored smoke dilate",
    ]
    .iter()
    .enumerate()
    {
        changed |= row(ui, label, &mut params.dilate[index], 0.01, -4.0..=4.0);
    }
    changed |= row(
        ui,
        "Dilate softness",
        &mut params.dilate_softness,
        0.01,
        0.0..=1.0,
    );
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// The full Post Modulation tab of the split Volume Processing Remap node.
fn volume_remap(ui: &mut Ui, params: &mut VolumeRemapParams) -> bool {
    section(
        ui,
        "Post Modulation",
        "full EmberGen Volume Processing Post Modulation rows",
    );
    let mut changed = check_row(ui, "Active", &mut params.active);
    changed |= enum_row(
        ui,
        "Source",
        &mut params.source,
        &ModSource::ALL,
        ModSource::code,
        ModSource::label,
    );
    let mut seed = params.noise_seed as f32;
    if row(ui, "Noise seed", &mut seed, 1.0, 0.0..=9999.0) {
        params.noise_seed = seed.max(0.0).round() as u32;
        changed = true;
    }
    changed |= row(
        ui,
        "Noise scale",
        &mut params.noise_scale,
        0.01,
        0.01..=20.0,
    );
    changed |= xyz_rows(ui, "Noise position", &mut params.noise_position, 0.02);
    changed |= row(
        ui,
        "Noise animation speed",
        &mut params.noise_speed,
        0.01,
        0.0..=4.0,
    );
    let mut octaves = params.noise_octaves as f32;
    if row(ui, "Noise octaves", &mut octaves, 1.0, 1.0..=8.0) {
        params.noise_octaves = octaves.round().clamp(1.0, 8.0) as u32;
        changed = true;
    }
    changed |= row(
        ui,
        "Noise FBM lacunarity",
        &mut params.noise_lacunarity,
        0.01,
        0.1..=8.0,
    );
    changed |= row(
        ui,
        "Noise FBM gain",
        &mut params.noise_gain,
        0.01,
        0.0..=2.0,
    );
    changed |= row(
        ui,
        "Constant amplitude",
        &mut params.constant_amplitude,
        0.01,
        0.0..=4.0,
    );
    changed |= enum_row(
        ui,
        "Target",
        &mut params.target,
        &ModTarget::ALL,
        ModTarget::code,
        ModTarget::label,
    );
    changed |= enum_row(
        ui,
        "Operator",
        &mut params.operator,
        &ModOperator::ALL,
        ModOperator::code,
        ModOperator::label,
    );
    changed |= row(
        ui,
        "Source range min",
        &mut params.source_range[0],
        0.01,
        -4.0..=8.0,
    );
    changed |= row(
        ui,
        "Source range max",
        &mut params.source_range[1],
        0.01,
        -4.0..=8.0,
    );
    changed |= row(
        ui,
        "Target range min",
        &mut params.target_range[0],
        0.01,
        -4.0..=8.0,
    );
    changed |= row(
        ui,
        "Target range max",
        &mut params.target_range[1],
        0.01,
        -4.0..=8.0,
    );
    changed |= enum_row(
        ui,
        "Interpolation mode",
        &mut params.interpolation,
        &CurveInterp::ALL,
        CurveInterp::code,
        CurveInterp::label,
    );
    for (index, label) in [
        "Remapping curve 0",
        "Remapping curve 1",
        "Remapping curve 2",
        "Remapping curve 3",
    ]
    .iter()
    .enumerate()
    {
        changed |= row(
            ui,
            label,
            &mut params.remapping_curve[index],
            0.01,
            -4.0..=4.0,
        );
    }
    changed |= enum_row(
        ui,
        "Masking source",
        &mut params.masking_source,
        &ModSource::ALL,
        ModSource::code,
        ModSource::label,
    );
    changed |= row(
        ui,
        "Masking range min",
        &mut params.masking_range[0],
        0.01,
        0.0..=4.0,
    );
    changed |= row(
        ui,
        "Masking range max",
        &mut params.masking_range[1],
        0.01,
        0.0..=4.0,
    );
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// The Transform and Slicing Mask tabs of the split Volume Processing
/// Transform node.
fn volume_transform(ui: &mut Ui, params: &mut VolumeTransformParams, tab: usize) -> bool {
    let mut changed = false;
    if tab == 0 {
        section(ui, "Transform", "move, turn and scale the whole volume");
        changed |= xyz_rows(ui, "Position", &mut params.position, 0.02);
        changed |= xyz_rows(ui, "Rotation°", &mut params.rotation, 1.0);
        changed |= xyz_rows(ui, "Scale", &mut params.scale, 0.01);
    } else {
        section(
            ui,
            "Slicing Mask",
            "full EmberGen Volume Processing Slicing Mask rows",
        );
        changed |= check_row(ui, "Slice on", &mut params.slice_on);
        changed |= row(ui, "Offset", &mut params.slice_offset, 0.005, 0.0..=1.0);
        changed |= row(ui, "Width", &mut params.slice_width, 0.005, 0.001..=1.0);
        changed |= row(ui, "Mask ramp", &mut params.slice_ramp, 0.01, 0.05..=8.0);
        changed |= enum_row(
            ui,
            "Wall axis",
            &mut params.slice_axis,
            &SliceAxis::ALL,
            SliceAxis::code,
            SliceAxis::label,
        );
    }
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// The Blend tab of the split Volume Processing Blend node.
fn volume_blend(ui: &mut Ui, params: &mut VolumeBlendParams) -> bool {
    section(ui, "Blend", "full split Volume Processing Blend rows");
    let mut changed = check_row(ui, "Blend on", &mut params.on);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for mode in VolumeBlend::ALL {
            if ui
                .selectable_label(params.mode == mode, mode.label())
                .clicked()
            {
                params.mode = mode;
                changed = true;
            }
        }
    });
    changed |= row(ui, "Factor", &mut params.factor, 0.01, 0.0..=1.0);
    changed |= check_row(ui, "Blend smoke", &mut params.blend_smoke);
    changed |= check_row(ui, "Blend temperature", &mut params.blend_temperature);
    changed |= check_row(ui, "Blend age", &mut params.blend_age);
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn file_row(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let changed = ui
        .horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.add(egui::TextEdit::singleline(value).desired_width(190.0))
                .changed()
        })
        .inner;
    openember_ui::details::chip(ui, label);
    changed
}

fn error_line(ui: &mut Ui, error: &Option<String>) -> bool {
    let Some(text) = error else {
        return false;
    };
    ui.label(
        RichText::new(text)
            .size(theme::FONT_SMALL)
            .color(theme::danger()),
    );
    false
}

fn mesh_import(ui: &mut Ui, id: NodeId, params: &mut MeshImportParams, tab: usize) -> bool {
    section(
        ui,
        "Mesh Import",
        "▽ a file used as a solid or as an emitter",
    );
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Asset", "imported mesh file and use");
            changed |= file_row(ui, "Filepath", &mut params.mesh.path);
            if params.triangles > 0 {
                ui.label(
                    RichText::new(format!(
                        "{} triangles · parsed {} bytes · {} runtime bytes",
                        params.triangles,
                        params.source_bytes,
                        params.runtime_bytes()
                    ))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
                );
            }
            ui.horizontal(|ui| {
                for mode in [
                    openember_graph::MeshMode::Collide,
                    openember_graph::MeshMode::Emit,
                ] {
                    if ui
                        .selectable_label(params.mesh.mode == mode, mode.label())
                        .clicked()
                        && params.mesh.mode != mode
                    {
                        params.mesh.mode = mode;
                        changed = true;
                    }
                }
            });
        }
        2 => {
            section(ui, "Transform", "scale, rotation and offset of the mesh");
            changed |= row(ui, "Scale", &mut params.mesh.scale, 0.01, 0.01..=20.0);
            changed |= xyz_rows(ui, "Position offset", &mut params.mesh.offset, 0.02);
            for (axis, name) in ["X", "Y", "Z"].iter().enumerate() {
                let label = format!("Rotation {name}");
                if !openember_ui::details::row_visible(ui, &label) {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&label)
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    ui.add_space(theme::SPACE_8);
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut params.mesh.rotation[axis])
                                .speed(1.0)
                                .range(-180.0..=180.0),
                        )
                        .changed();
                });
            }
        }
        4 => {
            section(ui, "Simulation", "collision sampling");
            let mut samples = params.mesh.samples as f32;
            if row(ui, "Samples", &mut samples, 50.0, 0.0..=200_000.0) {
                params.mesh.samples = samples.max(0.0) as u32;
                changed = true;
            }
        }
        _ => {
            changed |= crate::import_panel::flow_panel(ui, &mut params.flow, tab);
        }
    }
    let extent = params.extent();
    ui.label(
        RichText::new(format!(
            "{} triangles · {:.2} × {:.2} × {:.2} m",
            params.triangles, extent[0], extent[1], extent[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(if params.mesh.mode == openember_graph::MeshMode::Collide {
            "Wired as a solid: smoke parts around it"
        } else {
            "Wired as a surface: density spawns on its faces"
        })
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    let _ = id;
    error_line(ui, &params.error);
    changed
}

fn vdb_import(ui: &mut Ui, params: &mut VdbImportParams, _tab: usize) -> bool {
    use openember_graph::params::MeshPlayback;
    use openember_graph::{VdbComposite, VdbResample, VdbSource};
    ui.separator();
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, "upload", 16.0, theme::notice());
        ui.label(
            RichText::new("VDB Import")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::muted()),
        );
    });
    ui.label(
        RichText::new(
            "a volume file or numbered sequence read as a density, temperature or fuel source",
        )
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    let mut changed = false;
    changed |= file_row(ui, "Filepath", &mut params.path);

    section(ui, "Transform", "scene unit scale and up axis of the file");
    changed |= row(
        ui,
        "Unit scale",
        &mut params.unit_scale,
        0.01,
        0.001..=100.0,
    );
    ui.label(
        RichText::new("Metres per VDB unit: reading multiplies the stored voxel size by this value (0.01 for a centimetre file).")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Up axis")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for axis in ["y", "z"] {
            let active = params.up_axis.eq_ignore_ascii_case(axis);
            let label = if axis == "y" { "Y up" } else { "Z up" };
            if ui
                .selectable_label(active, label)
                .on_hover_text(if axis == "y" {
                    "file keeps its Y-up axes"
                } else {
                    "file is Z up; reading swaps Y and Z back to Y up"
                })
                .clicked()
                && !active
            {
                params.up_axis = axis.to_string();
                changed = true;
            }
        }
    });

    section(ui, "File sequence", "numbered .vdb frames and timing");
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, "clock", 14.0, theme::muted());
        changed |= ui
            .checkbox(&mut params.sequence, "Sequence")
            .on_hover_text("read numbered files such as fireball_0002.vdb as one sequence")
            .changed();
        if params.sequence {
            openember_ui::icons::icon(ui, "play", 14.0, theme::muted());
            ui.label(
                RichText::new(format!(
                    "{} frame(s) · showing frame {}",
                    params.sequence_count(),
                    params.loaded_frame
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
        }
    });
    if params.sequence {
        let mut first = params.first_frame as f32;
        if row(ui, "Start frame", &mut first, 1.0, 0.0..=100_000.0) {
            params.first_frame = first.max(0.0).round() as u32;
            if params.last_frame < params.first_frame {
                params.last_frame = params.first_frame;
            }
            changed = true;
        }
        let mut last = params.last_frame as f32;
        if row(
            ui,
            "End frame",
            &mut last,
            1.0,
            params.first_frame as f32..=100_000.0,
        ) {
            params.last_frame = last.max(params.first_frame as f32).round() as u32;
            changed = true;
        }
        let mut padding = params.frame_padding as f32;
        if row(ui, "Frame padding", &mut padding, 1.0, 1.0..=8.0) {
            params.frame_padding = padding.round().clamp(1.0, 8.0) as u32;
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Playback")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            for mode in MeshPlayback::ALL {
                let active = params.playback == mode;
                openember_ui::icons::icon(
                    ui,
                    match mode {
                        MeshPlayback::Loop => "sync",
                        MeshPlayback::Once => "arrow-right",
                        MeshPlayback::PingPong => "undo",
                    },
                    14.0,
                    if active {
                        theme::accent()
                    } else {
                        theme::muted()
                    },
                );
                if ui
                    .selectable_label(active, mode.label())
                    .on_hover_text(match mode {
                        MeshPlayback::Loop => "cycle the sequence over and over",
                        MeshPlayback::Once => "hold the last frame",
                        MeshPlayback::PingPong => "run forwards then backwards",
                    })
                    .clicked()
                    && !active
                {
                    params.playback = mode;
                    changed = true;
                }
                ui.add_space(theme::SPACE_8);
            }
        });
        ui.label(
            RichText::new(format!(
                "File numbers are scene frames: frame {} shows file {}. Put {{frame}} in the path or use a numbered file such as fireball_0002.vdb.",
                params.first_frame,
                params.frame_path(params.first_frame)
            ))
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
        );
    }

    section(
        ui,
        "Source and field mapping",
        "which imported grid drives each field",
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Source")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for source in VdbSource::ALL {
            let active = params.source == source;
            openember_ui::icons::icon(
                ui,
                match source {
                    VdbSource::Density | VdbSource::Fuel => "flame",
                    VdbSource::Temperature => "beaker",
                },
                14.0,
                if active {
                    theme::accent()
                } else {
                    theme::muted()
                },
            );
            if ui
                .selectable_label(active, source.label())
                .on_hover_text(format!(
                    "read the mapped grid and write the simulation's {} field",
                    source.name()
                ))
                .clicked()
                && !active
            {
                params.source = source;
                changed = true;
            }
            ui.add_space(theme::SPACE_8);
        }
    });
    for source in VdbSource::ALL {
        ui.horizontal(|ui| {
            openember_ui::icons::icon(
                ui,
                if params.source == source {
                    "dot-fill"
                } else {
                    "circle"
                },
                12.0,
                if params.source == source {
                    theme::accent()
                } else {
                    theme::faint()
                },
            );
            ui.label(
                RichText::new(format!("{} field", source.label()))
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            if params.available_grids.is_empty() {
                ui.label(
                    RichText::new(format!("grid: {} (load a file)", source.grid_name()))
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            } else {
                for grid in &params.available_grids {
                    let current = params.field_map.grid_for(source);
                    let active = current == grid;
                    if ui
                        .selectable_label(active, grid)
                        .on_hover_text(format!(
                            "read the file's {grid} grid for the {} field",
                            source.name()
                        ))
                        .clicked()
                        && !active
                    {
                        params.field_map.set(source, grid);
                        changed = true;
                    }
                }
            }
        });
    }

    section(
        ui,
        "Resample and composition",
        "foreign voxel size and the sim volume",
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Resample")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for choice in VdbResample::ALL {
            let active = params.resample == choice;
            openember_ui::icons::icon(
                ui,
                if choice == VdbResample::Nearest {
                    "dot-fill"
                } else {
                    "sliders"
                },
                14.0,
                if active {
                    theme::accent()
                } else {
                    theme::muted()
                },
            );
            if ui
                .selectable_label(active, choice.label())
                .on_hover_text(match choice {
                    VdbResample::Nearest => "take the nearest source cell for each scene cell",
                    VdbResample::Trilinear => "blend the eight neighbouring source cells",
                })
                .clicked()
                && !active
            {
                params.resample = choice;
                changed = true;
            }
            ui.add_space(theme::SPACE_8);
        }
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("With sim")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for choice in VdbComposite::ALL {
            let active = params.composite == choice;
            openember_ui::icons::icon(
                ui,
                match choice {
                    VdbComposite::Union => "circle",
                    VdbComposite::Add => "plus",
                    VdbComposite::Max => "chevron-up",
                },
                14.0,
                if active {
                    theme::accent()
                } else {
                    theme::muted()
                },
            );
            if ui
                .selectable_label(active, choice.label())
                .on_hover_text(match choice {
                    VdbComposite::Union => {
                        "imported cells replace the sim where the import has a value"
                    }
                    VdbComposite::Add => "imported cells add to the sim volume",
                    VdbComposite::Max => "keep the larger of the import and sim value",
                })
                .clicked()
                && !active
            {
                params.composite = choice;
                changed = true;
            }
            ui.add_space(theme::SPACE_8);
        }
    });
    changed |= row(ui, "Scale", &mut params.scale, 0.01, 0.01..=10.0);
    changed |= row(ui, "Threshold", &mut params.threshold, 0.005, 0.0..=2.0);
    changed |= xyz_rows(ui, "Position offset", &mut params.offset, 0.02);
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, "info", 14.0, theme::muted());
        ui.label(
            RichText::new(format!(
                "{} · {} {:.3} to {:.3} · voxel {:.4} m",
                params.summary(),
                params.field_map.grid_for(params.source),
                params.minimum,
                params.maximum,
                params.cell_size
            ))
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
        );
    });
    error_line(ui, &params.error);
    changed
}

fn midi_import(ui: &mut Ui, params: &mut openember_graph::MidiImportParams, tab: usize) -> bool {
    use openember_graph::MidiTarget;
    section(ui, "MIDI Import", "♪ note timing read from a .mid file");
    let mut changed = false;
    if tab == 0 {
        changed |= file_row(ui, "File", &mut params.path);
    }
    let tracks = if params.tracks.is_empty() {
        "no track names".to_string()
    } else {
        params.tracks.join(", ")
    };
    ui.label(
        RichText::new(format!(
            "{} bpm · {} notes · parsed {} bytes · {} runtime bytes",
            params.tempo.round(),
            params.notes.len(),
            params.source_bytes,
            params.runtime_bytes()
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(tracks)
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    ui.separator();
    ui.label(
        RichText::new("Output")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    if tab == 0 {
        return changed;
    }
    let mut remove: Option<usize> = None;
    for (index, route) in params.routes.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            let mut channel = route.channel as f32;
            if ui
                .add(
                    egui::DragValue::new(&mut channel)
                        .speed(0.1)
                        .range(0.0..=15.0),
                )
                .changed()
            {
                route.channel = channel.round().clamp(0.0, 15.0) as u8;
                changed = true;
            }
            let mut target = route.target;
            egui::ComboBox::from_id_salt(("midi_target", index))
                .selected_text(target.label())
                .width(110.0)
                .show_ui(ui, |ui| {
                    for choice in MidiTarget::ALL {
                        if ui
                            .selectable_label(choice == target, choice.label())
                            .clicked()
                        {
                            target = choice;
                        }
                    }
                });
            if target != route.target {
                route.target = target;
                changed = true;
            }
            if ui.small_button("remove").clicked() {
                remove = Some(index);
            }
        });
        ui.horizontal(|ui| {
            if row(ui, "Gain", &mut route.gain, 0.01, -100.0..=100.0) {
                changed = true;
            }
            if row(ui, "Offset", &mut route.offset, 0.01, -100.0..=100.0) {
                changed = true;
            }
        });
    }
    if let Some(index) = remove {
        params.routes.remove(index);
        changed = true;
    }
    if ui.button("Add channel").clicked() {
        params.routes.push(openember_graph::ChannelRoute {
            channel: 0,
            target: MidiTarget::Fuel,
            gain: 1.0,
            offset: 0.0,
        });
        changed = true;
    }
    error_line(ui, &params.error);
    changed
}

fn camera_import(ui: &mut Ui, params: &mut CameraImportParams, tab: usize) -> bool {
    section(ui, "Camera Import", "◉ a shot read from a small JSON file");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Asset", "camera file");
            changed |= file_row(ui, "Filename", &mut params.path);
            if ui.checkbox(&mut params.enabled, "Activate").changed() {
                changed = true;
            }
        }
        1 => {
            section(ui, "Transform", "camera position and target from the file");
            ui.label(
                RichText::new(format!(
                    "position ({:.2}, {:.2}, {:.2})",
                    params.position[0], params.position[1], params.position[2]
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
            ui.label(
                RichText::new(format!(
                    "target ({:.2}, {:.2}, {:.2})",
                    params.target[0], params.target[1], params.target[2]
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
            ui.label(
                RichText::new("The file sets the camera placement in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        _ => {
            section(ui, "Display", "field of view");
            changed |= row(
                ui,
                "Field of view",
                &mut params.field_of_view,
                0.5,
                1.0..=179.0,
            );
        }
    }
    ui.label(
        RichText::new(format!(
            "position ({:.2}, {:.2}, {:.2})",
            params.position[0], params.position[1], params.position[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(format!(
            "target ({:.2}, {:.2}, {:.2}) · {:.0}°",
            params.target[0], params.target[1], params.target[2], params.field_of_view
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    error_line(ui, &params.error);
    changed
}

fn transform(ui: &mut Ui, params: &mut TransformParams, _tab: usize) -> bool {
    section(ui, "Post Process", "moves the whole volume in the box");
    let mut changed = false;
    changed |= xyz_rows(ui, "Position", &mut params.position, 0.02);
    changed |= xyz_rows(ui, "Rotation°", &mut params.rotation, 1.0);
    changed |= xyz_rows(ui, "Scale", &mut params.scale, 0.01);
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// A small strip of the sky gradient, so the three stops read at a glance.
fn sky_bar(ui: &mut Ui, params: &SkyboxParams) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 18.0), Sense::hover());
    let painter = ui.painter_at(rect);
    for slice in 0..32 {
        let t0 = slice as f32 / 32.0;
        let t1 = (slice + 1) as f32 / 32.0;
        let colour = params.sample_row(t0);
        let left = rect.min.x + rect.width() * t0;
        let right = rect.min.x + rect.width() * t1;
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(left, rect.min.y), pos2(right, rect.max.y)),
            0.0,
            Color32::from_rgb(
                (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
            ),
        );
    }
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
}

fn preset_row(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Preset")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("tone_preset", id.to_string()))
            .selected_text(params.preset.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in TonePreset::ALL {
                    if ui
                        .selectable_label(params.preset == each, each.label())
                        .clicked()
                    {
                        params.preset = each;
                        params.points = each.points();
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// The curve plot. Each of the four points can be dragged.
fn curve_widget(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams) -> bool {
    let mut changed = false;
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 120.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let at = |point: [f32; 2]| {
        pos2(
            rect.min.x + 8.0 + point[0] * (rect.width() - 16.0),
            rect.max.y - 8.0 - point[1] * (rect.height() - 16.0),
        )
    };
    // The straight line, for comparison.
    painter.line_segment(
        [at([0.0, 0.0]), at([1.0, 1.0])],
        Stroke::new(1.0, theme::line()),
    );
    let points = params.sorted();
    let line: Vec<_> = (0..=24)
        .map(|step| {
            let x = step as f32 / 24.0;
            at([x, params.sample(x)])
        })
        .collect();
    painter.add(egui::Shape::line(line, Stroke::new(1.4, theme::accent())));
    for (index, point) in points.iter().enumerate() {
        let centre = at(*point);
        let hit = egui::Rect::from_center_size(centre, egui::vec2(14.0, 14.0));
        let response = ui.interact(
            hit,
            ui.scope_id().with(("tone_point", id.0, index)),
            Sense::drag(),
        );
        if response.dragged()
            && let Some(pointer) = ui.ctx().pointer_interact_pos()
        {
            let x = ((pointer.x - rect.min.x - 8.0) / (rect.width() - 16.0)).clamp(0.0, 1.0);
            let y = ((rect.max.y - 8.0 - pointer.y) / (rect.height() - 16.0)).clamp(0.0, 1.0);
            // The two ends only move up and down, so the curve always spans 0..1.
            let next = if index == 0 {
                [0.0, y]
            } else if index == points.len() - 1 {
                [1.0, y]
            } else {
                [x, y]
            };
            params.points[index] = next;
            // The preset no longer describes the curve once a point is moved.
            changed = true;
        }
        painter.circle(
            centre,
            4.5,
            Color32::from_rgb(10, 12, 16),
            Stroke::new(1.6, theme::text()),
        );
    }
    ui.label(
        RichText::new("Drag a point. The ends move up and down only.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn colour_row_named(ui: &mut Ui, name: &str, color: &mut [f32; 3]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(name)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.color_edit_button_rgb(color).changed();
    });
    changed
}

fn colour_row(ui: &mut Ui, id: NodeId, color: &mut [f32; 3]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Colour")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.color_edit_button_rgb(color).changed();
        let _ = id;
    });
    changed
}

fn changed_combo(ui: &mut Ui, value: &mut u32, code: u32, label: &str) -> bool {
    if ui.selectable_label(*value == code, label).clicked() {
        *value = code;
        return true;
    }
    false
}

fn xyz_rows(ui: &mut Ui, label: &str, value: &mut [f32; 3], speed: f32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    for (axis, name) in ["X", "Y", "Z"].iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{label} {name}"))
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            changed |= ui
                .add(
                    egui::DragValue::new(&mut value[axis])
                        .speed(speed)
                        .range(-4.0..=4.0),
                )
                .changed();
        });
    }
    openember_ui::details::chip(ui, label);
    changed
}

/// Name of the node this scene node feeds, if any.
fn target_name(graph: &Graph, id: NodeId) -> Option<String> {
    graph
        .links()
        .iter()
        .find(|link| link.from.node == id)
        .and_then(|link| graph.node(link.to.node))
        .map(|node| node.name.clone())
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(speed).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}
