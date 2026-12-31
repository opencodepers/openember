//! The Render Settings panel of 0.37.0: one place for the render quality
//! controls. It edits the Render node and the first Volumetric Light node in
//! the document, so every change is a normal document edit and goes through
//! the same undo and redo history as the node graph.

use egui::{RichText, Ui};
use openember_graph::params::{GroundMaterial, RenderParams};
use openember_graph::{Document, NodeKind, Pin, PinKind, PinRef, VolumeLightParams};
use openember_render::{LookSettings, load_sky_hdr_cached};
use openember_ui::theme;

/// Draws the panel. True when the document or the look changed.
pub fn window(
    ctx: &egui::Context,
    open: &mut bool,
    scroll_offset: Option<f32>,
    document: &mut Document,
    look: &mut LookSettings,
    project_root: &std::path::Path,
) -> bool {
    if !*open {
        return false;
    }
    let mut changed = false;
    let mut still_open = *open;
    egui::Window::new("Render Settings")
        .open(&mut still_open)
        .fade_in(false)
        .collapsible(false)
        .resizable(false)
        .order(egui::Order::Foreground)
        .default_pos([600.0, 8.0])
        .default_size([540.0, 800.0])
        .min_width(520.0)
        .show(ctx, |ui| {
            let mut ui_changed = false;
            header(ui);
            let Some(render_id) = crate::render_sync::render_node(document) else {
                ui.label(
                    RichText::new("This project has no Render node. Add one from the node graph.")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                return;
            };
            let Some(mut render) = render_node_params(document, render_id) else {
                return;
            };
            let volume_id = document
                .graph
                .nodes()
                .iter()
                .find(|node| matches!(node.kind, NodeKind::VolumeLight(_)))
                .map(|node| node.id);
            let mut volume = volume_id.and_then(|id| match &graph_node(document, id)?.kind {
                NodeKind::VolumeLight(params) => Some(params.clone()),
                _ => None,
            });

            let mut scroll = egui::ScrollArea::vertical()
                .max_height(790.0)
                .auto_shrink([false, true]);
            if let Some(offset) = scroll_offset {
                scroll = scroll.vertical_scroll_offset(offset);
            }
            scroll.show(ui, |ui| {
                ui_changed |= render_section(ui, &mut render);
                ui_changed |= volumetric_light_section(ui, document, render_id, &mut volume);
                ui_changed |= shadow_section(ui, &mut render);
                ui_changed |= self_shadow_section(ui, &mut render);
                ui_changed |= scattering_section(ui, &mut render);
                ui_changed |= fire_section(ui, &mut render);
                ui_changed |= scene_section(ui, &mut render, project_root);
                ui_changed |= ramps_section(ui, &mut render);
                ui_changed |= motion_blur_section(ui, &mut render);
                ui_changed |= tone_section(ui, &mut render);
            });

            if ui_changed {
                if let Some(node) = document.graph.node_mut(render_id)
                    && let NodeKind::Render(params) = &mut node.kind
                {
                    *params = render.clone();
                }
                if let (Some(id), Some(params)) = (volume_id, volume.as_ref())
                    && let Some(node) = document.graph.node_mut(id)
                {
                    node.kind = NodeKind::VolumeLight(params.clone());
                }
                crate::render_sync::sync_emission_ramp_to_shade(document, &render);
                *look = crate::look_map::look_from(&render);
                crate::scene_map::apply(&document.graph, look);
                crate::look_map::apply_render_settings(look, &render);
                let _ = crate::look_map::apply_sky_hdr(&render, Some(project_root), look);
                changed = true;
            }
        });
    *open = still_open;
    changed
}

/// The document's Render node parameters, cloned for editing.
fn render_node_params(document: &Document, id: openember_graph::NodeId) -> Option<RenderParams> {
    match &graph_node(document, id)?.kind {
        NodeKind::Render(params) => Some(params.clone()),
        _ => None,
    }
}

fn graph_node(document: &Document, id: openember_graph::NodeId) -> Option<&openember_graph::Node> {
    document.graph.node(id)
}

fn header(ui: &mut Ui) {
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, "gear", 16.0, theme::accent());
        ui.label(
            RichText::new("Render Settings")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
    });
    ui.label(
        RichText::new(
            "Volumetric light, shadows, scattering, emission and density ramps, motion blur, tone mapping and bloom. One shared setting drives the viewport and the exporter.",
        )
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.add_space(6.0);
}

fn section(ui: &mut Ui, icon: &str, title: &str, hint: &str) -> bool {
    ui.add_space(3.0);
    let heading = ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, icon, 14.0, theme::accent());
        ui.label(
            RichText::new(title)
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
    });
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    ui.separator();
    let _ = heading;
    ui.add_space(2.0);
    true
}

fn number_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(value).speed(speed).range(range))
            .changed()
    })
    .inner
}

fn int_row(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(value).speed(1.0).range(range))
            .changed()
    })
    .inner
}

fn bool_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    ui.checkbox(value, label).changed()
}

fn xyz_row(ui: &mut Ui, label: &str, value: &mut [f32; 3], speed: f32) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_4);
        let mut changed = false;
        for (axis, name) in ["X", "Y", "Z"].iter().enumerate() {
            ui.label(
                RichText::new(*name)
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
            changed |= ui
                .add(
                    egui::DragValue::new(&mut value[axis])
                        .speed(speed)
                        .range(-20.0..=20.0),
                )
                .changed();
        }
        changed
    })
    .inner
}

fn color_row(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        ui.color_edit_button_rgb(value).changed()
    })
    .inner
}

/// Two fields side by side in one row, halving the panel height.
fn pair(
    ui: &mut Ui,
    left: impl FnOnce(&mut Ui) -> bool,
    right: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    let mut changed = false;
    ui.columns(2, |cols| {
        changed |= left(&mut cols[0]);
        changed |= right(&mut cols[1]);
    });
    changed
}

fn render_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "gear",
        "Render settings",
        "resolution, samples, quality tier and key light",
    );
    let mut changed = false;
    let mut resolution = params.render_resolution;
    let mut samples = params.render_samples;
    if pair(
        ui,
        |ui| int_row(ui, "Resolution", &mut resolution, 16..=1024),
        |ui| int_row(ui, "Samples", &mut samples, 1..=1024),
    ) {
        params.render_resolution = resolution;
        params.render_samples = samples;
        changed = true;
    }
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Quality")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            let mut toggled = false;
            for key in ["draft", "balanced", "high"] {
                let active = params.render_quality.eq_ignore_ascii_case(key);
                if ui.selectable_label(active, key).clicked() && !active {
                    params.render_quality = key.to_string();
                    toggled = true;
                }
            }
            toggled
        })
        .inner;
    let mut supersample = params.supersample;
    if int_row(ui, "Supersample", &mut supersample, 1..=4) {
        params.supersample = supersample;
        changed = true;
    }
    let mut azimuth = params.light_azimuth;
    let mut elevation = params.light_elevation;
    if pair(
        ui,
        |ui| number_row(ui, "Key azimuth", &mut azimuth, 0.5, -180.0..=180.0),
        |ui| number_row(ui, "Key elevation", &mut elevation, 0.5, -90.0..=90.0),
    ) {
        params.light_azimuth = azimuth;
        params.light_elevation = elevation;
        params.key_direction = [0.0; 3];
        changed = true;
    }
    let mut temperature = params.key_temperature;
    let mut ambient = params.ambient_light;
    if pair(
        ui,
        |ui| {
            number_row(
                ui,
                "Key temperature",
                &mut temperature,
                10.0,
                1000.0..=40_000.0,
            )
        },
        |ui| number_row(ui, "Ambient light", &mut ambient, 0.005, 0.0..=4.0),
    ) {
        params.key_temperature = temperature;
        params.ambient_light = ambient;
        changed = true;
    }
    let mut key_colour = if params.key_color.iter().any(|value| *value != 0.0) {
        params.key_color
    } else {
        [1.0, 0.6949, 0.431]
    };
    let mut ambient_colour = if params.ambient_color.iter().any(|value| *value != 0.0) {
        params.ambient_color
    } else {
        [0.8675, 0.9011, 1.0]
    };
    if pair(
        ui,
        |ui| color_row(ui, "Key colour", &mut key_colour),
        |ui| color_row(ui, "Ambient colour", &mut ambient_colour),
    ) {
        params.key_color = key_colour;
        params.ambient_color = ambient_colour;
        changed = true;
    }
    changed
}

/// The first Volumetric Light node, or a button that adds and wires one.
fn volumetric_light_section(
    ui: &mut Ui,
    document: &mut Document,
    render_id: openember_graph::NodeId,
    volume: &mut Option<VolumeLightParams>,
) -> bool {
    section(
        ui,
        "sun",
        "Volumetric light",
        "shines through the smoke; point or directional",
    );
    let Some(params) = volume.as_mut() else {
        ui.label(
            RichText::new("No Volumetric Light node in this graph yet.")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        let clicked = openember_ui::icons::icon_text_button(
            ui,
            "plus",
            14.0,
            "Add Volumetric Light",
            theme::FONT_LABEL,
            theme::text(),
            "add a Volumetric Light node wired into the Render",
        )
        .clicked();
        if clicked
            && let Ok(id) = document
                .graph
                .add_node(NodeKind::VolumeLight(VolumeLightParams::default()))
        {
            let _ = document.graph.add_link(
                PinRef::new(id, Pin::output(PinKind::Scene)),
                PinRef::new(render_id, Pin::input(PinKind::Scene)),
            );
            *volume = Some(VolumeLightParams::default());
            return true;
        }
        return false;
    };
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Light type")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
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
            ui.add_space(theme::SPACE_8);
            toggled |= ui.checkbox(&mut params.enabled, "Light on").changed();
            toggled
        })
        .inner;
    let mut color = params.color;
    let mut intensity = params.intensity;
    if pair(
        ui,
        |ui| color_row(ui, "Colour", &mut color),
        |ui| number_row(ui, "Intensity", &mut intensity, 0.01, 0.0..=50.0),
    ) {
        params.color = color;
        params.intensity = intensity;
        changed = true;
    }
    let mut shadow_density = params.shadow_density;
    let mut angle = params.angle;
    if pair(
        ui,
        |ui| number_row(ui, "Shadow density", &mut shadow_density, 0.01, 0.0..=4.0),
        |ui| number_row(ui, "Angle (deg)", &mut angle, 0.1, 0.0..=89.0),
    ) {
        params.shadow_density = shadow_density;
        params.angle = angle;
        changed = true;
    }
    if params.directional() {
        let mut direction = params.direction;
        if xyz_row(ui, "Direction", &mut direction, 0.02) {
            params.direction = direction;
            changed = true;
        }
    } else {
        let mut falloff = params.falloff;
        let mut position = params.position;
        if pair(
            ui,
            |ui| number_row(ui, "Falloff (m)", &mut falloff, 0.01, 0.05..=20.0),
            |ui| xyz_row(ui, "Position", &mut position, 0.02),
        ) {
            params.falloff = falloff;
            params.position = position;
            changed = true;
        }
    }
    changed
}

fn shadow_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "sun",
        "Shadows",
        "the key light casts a shadow through the smoke",
    );
    let mut changed = false;
    let mut on = params.shadows;
    let mut strength = params.shadow_strength;
    if pair(
        ui,
        |ui| bool_row(ui, "Shadows", &mut on),
        |ui| number_row(ui, "Shadow strength", &mut strength, 0.01, 0.0..=4.0),
    ) {
        params.shadows = on;
        params.shadow_strength = strength;
        changed = true;
    }
    let mut softness = params.shadow_softness;
    if number_row(ui, "Shadow softness", &mut softness, 0.01, 0.0..=1.0) {
        params.shadow_softness = softness;
        changed = true;
    }
    changed
}

fn scattering_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "eye",
        "Scattering",
        "colour and direction of the light the smoke scatters",
    );
    let mut changed = false;
    let mut on = params.scattering;
    let mut amount = params.scatter_amount;
    if pair(
        ui,
        |ui| bool_row(ui, "Scattering", &mut on),
        |ui| number_row(ui, "Scatter amount", &mut amount, 0.01, 0.0..=4.0),
    ) {
        params.scattering = on;
        params.scatter_amount = amount;
        changed = true;
    }
    let mut colour = params.scatter_color;
    let mut anisotropy = params.scatter_anisotropy;
    if pair(
        ui,
        |ui| color_row(ui, "Scatter tint", &mut colour),
        |ui| number_row(ui, "Anisotropy", &mut anisotropy, 0.005, -0.99..=0.99),
    ) {
        params.scatter_color = colour;
        params.scatter_anisotropy = anisotropy;
        changed = true;
    }
    let mut albedo = params.scatter_albedo;
    let mut multiple = params.multiple_scattering;
    if pair(
        ui,
        |ui| color_row(ui, "Scatter albedo", &mut albedo),
        |ui| number_row(ui, "Multiple scattering", &mut multiple, 0.01, 0.0..=1.0),
    ) {
        params.scatter_albedo = albedo;
        params.multiple_scattering = multiple;
        changed = true;
    }
    changed
}

fn ramps_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "sliders",
        "Emission and density ramps",
        "emission colour over temperature or density, smoke colour over density",
    );
    let mut changed = false;
    let mut emission_on = params.emission_ramp_on;
    if bool_row(ui, "Emission ramp", &mut emission_on) {
        params.emission_ramp_on = emission_on;
        changed = true;
    }
    ui.horizontal(|ui| {
        ui.add_enabled_ui(params.emission_ramp_on, |ui| {
            ui.label(
                RichText::new("Mapped over")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            let mut toggled = false;
            for (label, key) in [("Temperature", "temperature"), ("Density", "density")] {
                let active = params.emission_source == key;
                if ui.selectable_label(active, label).clicked() && !active {
                    params.emission_source = key.to_string();
                    toggled = true;
                }
            }
            if toggled {
                changed = true;
            }
        });
    });
    ui.add_enabled_ui(params.emission_ramp_on, |ui| {
        changed |= crate::ramp_editor::gradient(ui, "emission_ramp", &mut params.emission_ramp);
        let fallback: Vec<[f32; 5]> = params
            .emission_ramp
            .iter()
            .map(|stop| [stop[0], stop[1], stop[2], stop[3], 1.0])
            .collect();
        ui.label(
            RichText::new("Temperature intensity ramp")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        changed |= crate::ramp_editor::value_gradient(
            ui,
            "panel_emission_temperature_ramp",
            &mut params.emission_temperature_ramp,
            &fallback,
        );
        ui.label(
            RichText::new("Density intensity ramp")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        let density = [
            [1.0, 1.0, 1.0, 0.0, 0.2],
            [1.0, 1.0, 1.0, 0.35, 0.55],
            [1.0, 1.0, 1.0, 0.70, 0.85],
            [1.0, 1.0, 1.0, 1.0, 1.0],
        ];
        changed |= crate::ramp_editor::value_gradient(
            ui,
            "panel_emission_density_ramp",
            &mut params.emission_density_ramp,
            &density,
        );
    });
    ui.add_space(4.0);
    let mut density_on = params.density_ramp_on;
    if bool_row(ui, "Density ramp", &mut density_on) {
        params.density_ramp_on = density_on;
        changed = true;
    }
    ui.add_enabled_ui(params.density_ramp_on, |ui| {
        changed |= crate::ramp_editor::gradient(ui, "density_ramp", &mut params.density_ramp);
    });
    changed
}

fn self_shadow_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "eye",
        "Density self-shadow",
        "thick smoke darkens its own interior",
    );
    let mut changed = false;
    let mut on = params.self_shadow;
    let mut steps = params.self_shadow_steps;
    if pair(
        ui,
        |ui| bool_row(ui, "Self shadow", &mut on),
        |ui| int_row(ui, "Self-shadow steps", &mut steps, 0..=32),
    ) {
        params.self_shadow = on;
        params.self_shadow_steps = steps;
        changed = true;
    }
    let mut strength = params.self_shadow_strength;
    let mut light_steps = params.shadow_steps;
    if pair(
        ui,
        |ui| number_row(ui, "Self-shadow strength", &mut strength, 0.01, 0.0..=1.0),
        |ui| int_row(ui, "Light march steps", &mut light_steps, 0..=128),
    ) {
        params.self_shadow_strength = strength;
        params.shadow_steps = light_steps;
        changed = true;
    }
    let mut distance = params.self_shadow_distance;
    if number_row(ui, "Self-shadow distance", &mut distance, 0.01, 0.05..=4.0) {
        params.self_shadow_distance = distance;
        changed = true;
    }
    changed
}

fn motion_blur_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "sync",
        "Motion blur",
        "shutter angle and samples, shared by viewport and animation export",
    );
    let mut changed = false;
    let mut blur = params.motion_blur;
    let mut shutter = params.motion_shutter;
    if pair(
        ui,
        |ui| number_row(ui, "Motion blur", &mut blur, 0.01, 0.0..=4.0),
        |ui| number_row(ui, "Shutter angle (deg)", &mut shutter, 1.0, 0.0..=360.0),
    ) {
        params.motion_blur = blur;
        params.motion_shutter = shutter;
        changed = true;
    }
    let mut samples = params.motion_samples;
    if int_row(ui, "Motion samples", &mut samples, 1..=16) {
        params.motion_samples = samples;
        changed = true;
    }
    changed
}

fn tone_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "sun",
        "Tone mapping and bloom",
        "curve, exposure and the bloom glow above the threshold",
    );
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Preset")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            let mut toggled = false;
            for (label, key) in [
                ("Linear", "linear"),
                ("ACES", "aces"),
                ("Reinhard", "reinhard"),
                ("Filmic", "filmic"),
            ] {
                let active = params.tonemap.eq_ignore_ascii_case(key);
                if ui.selectable_label(active, label).clicked() && !active {
                    params.tonemap = key.to_string();
                    toggled = true;
                }
            }
            toggled
        })
        .inner;
    let mut exposure = params.exposure;
    let mut gamma = params.gamma;
    if pair(
        ui,
        |ui| number_row(ui, "Exposure (stops)", &mut exposure, 0.01, -8.0..=8.0),
        |ui| number_row(ui, "Gamma", &mut gamma, 0.01, 0.6..=4.0),
    ) {
        params.exposure = exposure;
        params.gamma = gamma;
        changed = true;
    }
    let mut strength = params.bloom_strength;
    let mut threshold = params.bloom_threshold;
    if pair(
        ui,
        |ui| number_row(ui, "Bloom strength", &mut strength, 0.005, 0.0..=2.0),
        |ui| number_row(ui, "Bloom threshold", &mut threshold, 0.01, 0.0..=4.0),
    ) {
        params.bloom_strength = strength;
        params.bloom_threshold = threshold;
        changed = true;
    }
    let mut radius = params.bloom_radius;
    if number_row(ui, "Bloom radius", &mut radius, 0.01, 0.0..=4.0) {
        params.bloom_radius = radius;
        changed = true;
    }
    changed
}

/// Writes the render quality fields directly, so tests can check the undo
/// and redo path without a window.
#[cfg(test)]
fn write_render_quality(document: &mut Document, render: RenderParams) -> bool {
    let Some(id) = crate::render_sync::render_node(document) else {
        return false;
    };
    let Some(node) = document.graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Render(params) = &mut node.kind else {
        return false;
    };
    let next = RenderParams {
        self_shadow_steps: render.self_shadow_steps,
        motion_blur: render.motion_blur,
        motion_shutter: render.motion_shutter,
        motion_samples: render.motion_samples,
        tonemap: render.tonemap,
        exposure: render.exposure,
        ..params.clone()
    };
    if *params == next {
        return false;
    }
    *params = next;
    true
}

/// 0.52.0: the physical fire model. Blackbody colour, fuel-weighted emission,
/// the blue reaction band, soot absorption and the render-time curl detail.
fn fire_section(ui: &mut Ui, params: &mut RenderParams) -> bool {
    section(
        ui,
        "flame",
        "Fire model",
        "blackbody colour, fuel-weighted emission, soot and detail warp",
    );
    let mut changed = false;
    changed |= bool_row(ui, "Physical fire", &mut params.physical_fire);
    let mut burn = params.fuel_burn_rate;
    let mut warp = params.detail_warp;
    if pair(
        ui,
        |ui| number_row(ui, "Fuel burn rate", &mut burn, 0.05, 0.1..=20.0),
        |ui| number_row(ui, "Detail warp", &mut warp, 0.02, 0.0..=4.0),
    ) {
        params.fuel_burn_rate = burn;
        params.detail_warp = warp;
        changed = true;
    }
    let mut soot = params.soot_density;
    let mut soot_emission = params.soot_emission;
    if pair(
        ui,
        |ui| number_row(ui, "Soot density", &mut soot, 0.02, 0.0..=8.0),
        |ui| number_row(ui, "Soot emission", &mut soot_emission, 0.01, 0.0..=4.0),
    ) {
        params.soot_density = soot;
        params.soot_emission = soot_emission;
        changed = true;
    }
    // 0.58.0 smoke column: soot absorption and the sky colours behind it.
    let mut smoke_absorption = params.smoke_absorption;
    if number_row(
        ui,
        "Smoke absorption",
        &mut smoke_absorption,
        0.02,
        0.0..=8.0,
    ) {
        params.smoke_absorption = smoke_absorption;
        changed = true;
    }
    let mut split = params.smoke_fire_split;
    if number_row(ui, "Smoke/fire split", &mut split, 0.02, 0.0..=1.0) {
        params.smoke_fire_split = split;
        changed = true;
    }
    let mut blue = params.blue_emission;
    let mut blue_temperature = params.blue_temperature;
    if pair(
        ui,
        |ui| number_row(ui, "Blue emission", &mut blue, 0.02, 0.0..=6.0),
        |ui| {
            number_row(
                ui,
                "Blue temperature",
                &mut blue_temperature,
                0.01,
                0.2..=8.0,
            )
        },
    ) {
        params.blue_emission = blue;
        params.blue_temperature = blue_temperature;
        changed = true;
    }
    let mut min_k = params.temperature_min_k;
    let mut max_k = params.temperature_max_k;
    if pair(
        ui,
        |ui| number_row(ui, "Temperature min (K)", &mut min_k, 10.0, 600.0..=6000.0),
        |ui| number_row(ui, "Temperature max (K)", &mut max_k, 20.0, 800.0..=12000.0),
    ) {
        params.temperature_min_k = min_k;
        params.temperature_max_k = max_k.max(min_k + 100.0);
        changed = true;
    }
    changed
}

/// 0.52.0: the render scene. Checker ground, sky and horizon, fog and a
/// directional sun that shadows the smoke onto the floor.
fn scene_section(ui: &mut Ui, params: &mut RenderParams, project_root: &std::path::Path) -> bool {
    section(
        ui,
        "sun",
        "Scene",
        "checker ground, sky and horizon, fog and shadow-catching sun",
    );
    let mut changed = false;
    changed |= bool_row(ui, "Scene on", &mut params.scene_on);
    // Ground material preset: three looks, saved in the Render node.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Ground material")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        for material in GroundMaterial::ALL {
            let active = params.ground_material == material;
            if ui.selectable_label(active, material.label()).clicked() && !active {
                params.ground_material = material;
                params.scene_ground_a = material.color_a();
                params.scene_ground_b = material.color_b();
                params.scene_checker = material.checker();
                changed = true;
            }
        }
    });
    changed |= bool_row(ui, "Shadow catcher", &mut params.shadow_catcher);
    changed |= bool_row(ui, "Rotation gizmo", &mut params.rotation_gizmo);
    // Sky HDR slot: a real file path with a clear error line under it.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Sky HDR")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        let mut path = params.sky_hdr.clone();
        let response = ui.add(
            egui::TextEdit::singleline(&mut path)
                .desired_width(theme::SPACE_8 * 30.0)
                .hint_text("path/to/sky.hdr"),
        );
        if response.changed() {
            params.sky_hdr = path;
            changed = true;
        }
    });
    let hdr_text = params.sky_hdr.trim().to_owned();
    if !hdr_text.is_empty() {
        let hdr_path = std::path::Path::new(&hdr_text);
        let hdr_path = if hdr_path.is_absolute() {
            hdr_path.to_path_buf()
        } else {
            project_root.join(hdr_path)
        };
        match load_sky_hdr_cached(&hdr_path) {
            Ok(sky) => {
                ui.label(
                    RichText::new(format!(
                        "HDR loaded: {}x{} bands top [{:.2}, {:.2}, {:.2}] horizon [{:.2}, {:.2}, {:.2}]",
                        sky.width,
                        sky.height,
                        sky.top[0], sky.top[1], sky.top[2],
                        sky.horizon[0], sky.horizon[1], sky.horizon[2],
                    ))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
                );
            }
            Err(error) => {
                ui.label(
                    RichText::new(error.to_string())
                        .size(theme::FONT_SMALL)
                        .color(theme::negative()),
                );
            }
        }
    }
    let mut checker = params.scene_checker;
    let mut ground_size = params.scene_ground_size;
    if pair(
        ui,
        |ui| number_row(ui, "Checker strength", &mut checker, 0.02, 0.0..=1.0),
        |ui| number_row(ui, "Checker size (m)", &mut ground_size, 0.005, 0.02..=4.0),
    ) {
        params.scene_checker = checker;
        params.scene_ground_size = ground_size;
        changed = true;
    }
    let mut ground_a = params.scene_ground_a;
    let mut ground_b = params.scene_ground_b;
    if pair(
        ui,
        |ui| color_row(ui, "Ground A", &mut ground_a),
        |ui| color_row(ui, "Ground B", &mut ground_b),
    ) {
        params.scene_ground_a = ground_a;
        params.scene_ground_b = ground_b;
        changed = true;
    }
    // 0.58.0 smoke column: the sky gradient that the soot plume stands in
    // front of. The horizon softness (scene_b.w) now really drives the band.
    let mut sky_top = params.background_top;
    let mut sky_bottom = params.background_bottom;
    if pair(
        ui,
        |ui| color_row(ui, "Sky top", &mut sky_top),
        |ui| color_row(ui, "Sky bottom", &mut sky_bottom),
    ) {
        params.background_top = sky_top;
        params.background_bottom = sky_bottom;
        changed = true;
    }
    let mut horizon = params.scene_horizon;
    let mut fog = params.scene_fog;
    if pair(
        ui,
        |ui| number_row(ui, "Horizon", &mut horizon, 0.01, 0.02..=0.9),
        |ui| number_row(ui, "Fog", &mut fog, 0.02, 0.0..=2.0),
    ) {
        params.scene_horizon = horizon;
        params.scene_fog = fog;
        changed = true;
    }
    let mut sun = params.scene_sun;
    if number_row(ui, "Sun light", &mut sun, 0.02, 0.0..=4.0) {
        params.scene_sun = sun;
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_quality_edits_undo_and_redo() {
        let mut document = Document::default();
        let _ = document
            .graph
            .add_node(NodeKind::Simulation(Default::default()));
        let _ = document
            .graph
            .add_node(NodeKind::Render(RenderParams::default()));
        let mut canvas = crate::graph_canvas::Canvas::default();
        let render = RenderParams {
            tonemap: "linear".to_string(),
            motion_blur: 1.5,
            motion_shutter: 90.0,
            motion_samples: 8,
            self_shadow_steps: 12,
            ..RenderParams::default()
        };
        let before = document.clone();
        assert!(write_render_quality(&mut document, render));
        assert!(canvas.push_document(before, &document));
        let id = crate::render_sync::render_node(&document).expect("render node");
        let stored = |doc: &Document| match &doc.graph.node(id).expect("node").kind {
            NodeKind::Render(params) => params.clone(),
            _ => panic!("render node kind"),
        };
        let changed = stored(&document);
        assert_eq!(changed.tonemap, "linear");
        assert_eq!(changed.motion_shutter, 90.0);
        assert_eq!(changed.motion_samples, 8);
        assert_eq!(changed.self_shadow_steps, 12);
        assert!(canvas.undo(&mut document));
        let back = stored(&document);
        assert_eq!(back.tonemap, "aces");
        assert_eq!(back.motion_shutter, 180.0);
        assert_eq!(back.motion_samples, 4);
        assert_eq!(back.self_shadow_steps, 8);
        assert!(canvas.redo(&mut document));
        assert_eq!(stored(&document).tonemap, "linear");
    }

    #[test]
    fn the_volumetric_light_round_trips_through_json() {
        let params = VolumeLightParams::default();
        let value = serde_json::to_value(NodeKind::VolumeLight(params.clone())).expect("json");
        let back: NodeKind = serde_json::from_value(value).expect("back");
        assert_eq!(back, NodeKind::VolumeLight(params));
    }
}
