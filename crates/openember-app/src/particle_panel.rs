//! The Particle Emitter inspector: the ten EmberGen tabs and their controls.
//!
//! The numeric rows are keyed through the same row widget as every other
//! parameter, so each has a diamond, a curve and a reset/randomize menu. The
//! size over life curve and the colour over life ramp are draggable widgets.

use egui::{Color32, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::{
    ParticleBlend, ParticleBounds, ParticleEmissionStyle, ParticleParams, ParticleRender,
    ParticleSpawnShape, ParticleSpeedType,
};
use openember_graph::{Graph, NodeId, NodeKind, Pin, PinKind, PinRef, Timeline};
use openember_ui::theme;

/// Draws the particle rows. True when something changed.
pub fn panel(
    ui: &mut Ui,
    graph: &mut Graph,
    id: NodeId,
    tab: usize,
    timeline: &mut Timeline,
    frame: u32,
) -> bool {
    // A Shape node wired into the Shape pin sets where the puffs are born. The
    // compiler reads that link; the panel shows its name and hides the unused
    // fallback rows so nothing on screen pretends to do something.
    let linked_shape = graph
        .links_into(PinRef::new(id, Pin::input(PinKind::Shape)))
        .first()
        .and_then(|link| graph.node(link.from.node))
        .map(|node| node.name.clone());
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::ParticleEmitter(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Emission", "how many puffs are born and where");
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.continuous_emission",
                "Continuous emission",
                &mut params.continuous_emission,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.burst_emission",
                "Burst emission",
                &mut params.burst_emission,
            );
            changed |= int_row(
                ui,
                timeline,
                frame,
                "particle.burst_size",
                "Burst size",
                &mut params.burst_size,
                1..=20_000,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.rate",
                "Emission Rate",
                &mut params.rate,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.spread",
                "Jitter Distance",
                &mut params.spread,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.spawn_on_surface",
                "Spawn on surface",
                &mut params.spawn_on_surface,
            );
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.emission_style",
                "Emission style",
                &mut params.emission_style,
                |p| p.emission_style,
                |p, v| p.emission_style = v,
                ParticleEmissionStyle::ALL,
                |v| v.label(),
                |v| v as u8 as f32,
            );
            changed |= int_row(
                ui,
                timeline,
                frame,
                "particle.entanglement_count",
                "Entanglement count",
                &mut params.entanglement_count,
                1..=10_000,
            );
            changed |= int_row(
                ui,
                timeline,
                frame,
                "particle.clumped_count",
                "Clumped count",
                &mut params.clumped_count,
                1..=10_000,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.clump_size",
                "Clump size",
                &mut params.clump_size,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.subframe_emission",
                "Sub-frame emission",
                &mut params.subframe_emission,
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Seed")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui
                    .add(egui::DragValue::new(&mut params.seed).speed(1.0))
                    .changed();
            });
        }
        1 => {
            section(ui, "Transform", "where the particle shape sits in the box");
            for (axis, axis_name) in ["X", "Y", "Z"].iter().enumerate() {
                changed |= key_row(
                    ui,
                    timeline,
                    frame,
                    &format!("particle.position.{axis}"),
                    &format!("Position {axis_name}"),
                    &mut params.shape.position[axis],
                );
            }
            for (axis, axis_name) in ["X", "Y", "Z"].iter().enumerate() {
                changed |= key_row(
                    ui,
                    timeline,
                    frame,
                    &format!("particle.rotation.{axis}"),
                    &format!("Rotation {axis_name}"),
                    &mut params.shape.rotation[axis],
                );
            }
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.scale",
                "Scale",
                &mut params.shape.scale,
            );
        }
        2 => {
            section(ui, "Freeze", "frozen particles");
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.emit_frozen",
                "Emit frozen particles",
                &mut params.emit_frozen,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.pause_until_unfreeze",
                "Pause until unfreeze",
                &mut params.pause_until_unfreeze,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.freeze_threshold",
                "Freeze threshold",
                &mut params.freeze_threshold,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.unfreeze_threshold",
                "Unfreeze threshold",
                &mut params.unfreeze_threshold,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.unfreeze_min_sim_force",
                "Unfreeze min simulation force",
                &mut params.unfreeze_min_sim_force,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.unfreeze_min_particles_force",
                "Unfreeze min particles force",
                &mut params.unfreeze_min_particles_force,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.unfreeze_on_collision",
                "Unfreeze on collision",
                &mut params.unfreeze_on_collision,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.unfreeze_on_mask",
                "Unfreeze on mask",
                &mut params.unfreeze_on_mask,
            );
            ui.label(
                RichText::new("Speed thresholds are in m/s: a puff under the freeze speed stops until its speed rises above the unfreeze speed. Zero disables speed freezing; a zero unfreeze speed uses the freeze speed.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
            ui.label(
                RichText::new("A zero force threshold disables that unfreeze condition.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        3 => {
            section(ui, "Life", "how long a puff lives");
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.life",
                "Lifetime max limits",
                &mut params.life,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.life_min",
                "Lifetime min limits",
                &mut params.life_min,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.timing_randomness",
                "Timing randomness",
                &mut params.timing_randomness,
            );
            ui.label(
                RichText::new("A zero minimum uses the maximum lifetime.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        4 => {
            section(ui, "Initial forces", "speed at birth");
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.speed_type",
                "Initial speed Type",
                &mut params.speed_type,
                |p| p.speed_type,
                |p, v| p.speed_type = v,
                ParticleSpeedType::ALL,
                |v| v.label(),
                |v| v as u8 as f32,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.min_speed",
                "Min speed",
                &mut params.min_speed,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.max_speed",
                "Max speed",
                &mut params.max_speed,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.cone_spreading",
                "Cone spreading",
                &mut params.cone_spreading,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.cone_filling",
                "Cone filling",
                &mut params.cone_filling,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.velocity_rate",
                "Speed scale",
                &mut params.velocity_rate,
            );
            for (axis, axis_name) in ["X", "Y", "Z"].iter().enumerate() {
                changed |= key_row(
                    ui,
                    timeline,
                    frame,
                    &format!("particle.velocity.{axis}"),
                    &format!("Velocity {axis_name}"),
                    &mut params.velocity[axis],
                );
            }
            ui.label(
                RichText::new("Zero min and max speeds use the Speed scale.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        5 => {
            section(ui, "Active forces", "drag and gravity over a life");
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.drag",
                "Velocity damping",
                &mut params.drag,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.gravity",
                "Gravity multiplier",
                &mut params.gravity,
            );
            ui.label(
                RichText::new("Wind, Vortex, Turbulence and Attractor come from Force nodes linked to the Simulation.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        6 => {
            section(ui, "Collisions", "particle hits");
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.bounce",
                "Particles bounciness",
                &mut params.bounce,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.friction",
                "Particles friction",
                &mut params.friction,
            );
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.bounds_mode",
                "Non ground bounds",
                &mut params.bounds_mode,
                |p| p.bounds_mode,
                |p, v| p.bounds_mode = v,
                ParticleBounds::ALL,
                |v| v.label(),
                |v| v as u8 as f32,
            );
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.ground_bound",
                "Ground bound",
                &mut params.ground_bound,
                |p| p.ground_bound,
                |p, v| p.ground_bound = v,
                ParticleBounds::ALL,
                |v| v.label(),
                |v| v as u8 as f32,
            );
            ui.label(
                RichText::new("Box, Sphere, Plane, Cylinder and Mesh Collider nodes bounce particles with their own bounciness and friction; a Mesh collider uses its OBJ triangles.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        7 => {
            section(ui, "Shape", "the spawn shape, size and edge of a puff");
            if let Some(name) = &linked_shape {
                ui.label(
                    RichText::new(format!("Linked Shape: {name}"))
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.label(
                    RichText::new("Puffs are born on the linked shape's primitive and placement; spawn on surface picks its surface or its volume.")
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            } else {
                changed |= choice(
                    ui,
                    timeline,
                    frame,
                    "particle.spawn_shape",
                    "Spawn shape",
                    &mut params.spawn_shape,
                    |p| p.spawn_shape,
                    |p, v| p.spawn_shape = v,
                    ParticleSpawnShape::ALL,
                    |v| v.label(),
                    |v| v as u8 as f32,
                );
                if params.spawn_shape == ParticleSpawnShape::MeshSurface {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Mesh path")
                                .size(theme::FONT_LABEL)
                                .color(theme::muted()),
                        );
                        ui.add_space(theme::SPACE_8);
                        changed |= ui
                            .text_edit_singleline(&mut params.shape.mesh.path)
                            .changed();
                    });
                }
                for (axis, axis_name) in ["X", "Y", "Z"].iter().enumerate() {
                    changed |= key_row(
                        ui,
                        timeline,
                        frame,
                        &format!("particle.shape_size.{axis}"),
                        &format!("Size {axis_name}"),
                        &mut params.shape.size[axis],
                    );
                }
                changed |= key_row(
                    ui,
                    timeline,
                    frame,
                    "particle.shape_radius",
                    "Radius",
                    &mut params.shape.radius,
                );
            }
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.size",
                "Size limits",
                &mut params.size,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.size_min",
                "Size min limit",
                &mut params.size_min,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.size_max",
                "Size max limit",
                &mut params.size_max,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.roundness",
                "Roundness",
                &mut params.roundness,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.sharpness",
                "Sharpness",
                &mut params.sharpness,
            );
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.render",
                "Particles render type",
                &mut params.render,
                |p| p.render,
                |p, v| p.render = v,
                ParticleRender::ALL,
                |v| v.label(),
                |v| if v == ParticleRender::Point { 1.0 } else { 0.0 },
            );
            ui.separator();
            ui.label(
                RichText::new("Size scale by life")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            changed |= curve(ui, &mut params.size_over_life);
        }
        8 => {
            section(ui, "Rendering", "how a puff looks");
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.render_particles",
                "Render particles",
                &mut params.render_particles,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.lit",
                "Lighting",
                &mut params.lit,
            );
            changed |= checkbox(
                ui,
                timeline,
                frame,
                "particle.shadows",
                "Sprite shadows",
                &mut params.shadows,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.shadow_strength",
                "Shadow strength",
                &mut params.shadow_strength,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.brightness",
                "Emissive boost",
                &mut params.brightness,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.size_scale",
                "Display scale multiplier",
                &mut params.size_scale,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.opacity",
                "Opacity",
                &mut params.opacity,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.alpha_attenuation",
                "Alpha attenuation over life",
                &mut params.alpha_attenuation,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.color_attenuation",
                "Color attenuation over life",
                &mut params.color_attenuation,
            );
            changed |= choice(
                ui,
                timeline,
                frame,
                "particle.blend",
                "Particles blend type",
                &mut params.blend,
                |p| p.blend,
                |p, v| p.blend = v,
                ParticleBlend::ALL,
                |v| v.label(),
                |v| v.code(),
            );
            ui.separator();
            ui.label(
                RichText::new("Color over life")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            changed |= ramp(ui, params);
            ui.horizontal(|ui| {
                if ui.button("Add colour stop").clicked() {
                    let next_at = params
                        .colour_over_life
                        .iter()
                        .map(|stop| stop.at)
                        .fold(0.0f32, f32::max)
                        .mul_add(0.5, 0.5)
                        .min(1.0);
                    let rgb = params.colour_at(1.0);
                    params
                        .colour_over_life
                        .push(openember_graph::params::ColourStop::new(next_at, rgb));
                    changed = true;
                }
                if params.colour_over_life.len() > 2 && ui.button("Remove colour stop").clicked() {
                    params.colour_over_life.pop();
                    changed = true;
                }
            });
        }
        _ => {
            section(ui, "Injection", "what each puff adds to the fields");
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.fuel",
                "Fuel",
                &mut params.fuel,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.heat",
                "Temperature",
                &mut params.heat,
            );
            changed |= key_row(
                ui,
                timeline,
                frame,
                "particle.weight",
                "Blend weight",
                &mut params.weight,
            );
        }
    }
    changed
}

fn key_row(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    value: &mut f32,
) -> bool {
    crate::keyed_params::row(ui, timeline, frame, path, label, value)
}

fn int_row(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    let mut shown = *value as f32;
    let changed = crate::keyed_params::row(ui, timeline, frame, path, label, &mut shown);
    let next = timeline
        .value(path, frame as f32)
        .unwrap_or(shown)
        .round()
        .clamp(*range.start() as f32, *range.end() as f32) as u32;
    if next != *value {
        *value = next;
        true
    } else {
        changed
    }
}

fn diamond(ui: &mut Ui, timeline: &mut Timeline, frame: u32, path: &str, value: f32) -> bool {
    let here = timeline.has_key_at(path, frame);
    let icon = if here { "diamond" } else { "circle" };
    let colour = if here {
        theme::accent()
    } else {
        theme::faint()
    };
    let button = openember_ui::icons::small_icon_button(
        ui,
        icon,
        12.0,
        colour,
        if here {
            "remove the key on this frame"
        } else {
            "key this value on this frame"
        },
    );
    if button.clicked() {
        if here {
            timeline.remove_key(path, frame);
        } else {
            timeline.set_key(path, frame, value);
        }
        true
    } else {
        false
    }
}

fn checkbox(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    value: &mut bool,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let keyed = !timeline.keys_of(path).is_empty();
    if let Some(key_value) = timeline.value(path, frame as f32) {
        let key_on = key_value >= 0.5;
        if key_on != *value {
            *value = key_on;
        }
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= ui
            .add_enabled(!keyed, egui::Checkbox::new(value, label))
            .changed();
        changed |= diamond(ui, timeline, frame, path, f32::from(u8::from(*value)));
        openember_ui::details::chip(ui, label);
    });
    changed
}

#[allow(clippy::too_many_arguments)]
fn choice<T: Copy + PartialEq, const N: usize>(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    value: &mut T,
    get: impl Fn(&ParticleParams) -> T,
    set: impl Fn(&mut ParticleParams, T),
    all: [T; N],
    name: impl Fn(T) -> &'static str,
    code: impl Fn(T) -> f32,
) -> bool {
    let _ = (get, set);
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let keyed = !timeline.keys_of(path).is_empty();
    if let Some(key_value) = timeline.value(path, frame as f32) {
        let wanted = key_value.round() as usize;
        if let Some(next) = all.get(wanted) {
            *value = *next;
        }
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt((label, path))
            .selected_text(name(*value))
            .show_ui(ui, |ui| {
                if !keyed {
                    for option in all {
                        if ui
                            .selectable_label(*value == option, name(option))
                            .clicked()
                        {
                            *value = option;
                            changed = true;
                        }
                    }
                }
            });
        changed |= diamond(ui, timeline, frame, path, code(*value));
        openember_ui::details::chip(ui, label);
    });
    changed
}

/// A curve of four points, 0 at birth and 1 at death. Drag a point to move it.
fn curve(ui: &mut Ui, points: &mut [f32; 4]) -> bool {
    let width = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 54.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let top = 1.5;
    let x_of = |index: usize| rect.min.x + 8.0 + index as f32 / 3.0 * (rect.width() - 16.0);
    let y_of =
        |value: f32| rect.max.y - 6.0 - (value / top).clamp(0.0, 1.0) * (rect.height() - 12.0);
    let mut changed = false;
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        let index = ((at.x - rect.min.x - 8.0) / (rect.width() - 16.0) * 3.0)
            .round()
            .clamp(0.0, 3.0) as usize;
        let value = ((rect.max.y - 6.0 - at.y) / (rect.height() - 12.0) * top).clamp(0.0, top);
        if (points[index] - value).abs() > 1.0e-4 {
            points[index] = value;
            changed = true;
        }
    }
    let line: Vec<_> = (0..4).map(|i| pos2(x_of(i), y_of(points[i]))).collect();
    painter.add(egui::Shape::line(
        line.clone(),
        Stroke::new(1.5, theme::accent()),
    ));
    for point in &line {
        painter.circle_filled(*point, 3.5, theme::text());
    }
    changed
}

/// A ramp of colour stops. Drag a stop along the bar; click a swatch to edit.
fn ramp(ui: &mut Ui, params: &mut ParticleParams) -> bool {
    let mut changed = false;
    let width = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 22.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let bar = egui::Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + 12.0));
    let mut stops = params.colour_over_life.clone();
    stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    for step in 0..24 {
        let a = step as f32 / 24.0;
        let b = (step + 1) as f32 / 24.0;
        let colour = mix(&stops, a);
        let left = bar.min.x + a * bar.width();
        let right = bar.min.x + b * bar.width();
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(left, bar.min.y), pos2(right, bar.max.y)),
            0.0,
            Color32::from_rgb(
                (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
            ),
        );
    }
    painter.rect_stroke(
        bar,
        2.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    for stop in &stops {
        let x = bar.min.x + stop.at.clamp(0.0, 1.0) * bar.width();
        painter.add(egui::Shape::convex_polygon(
            vec![
                pos2(x, bar.max.y + 1.0),
                pos2(x - 4.0, bar.max.y + 7.0),
                pos2(x + 4.0, bar.max.y + 7.0),
            ],
            theme::text(),
            Stroke::NONE,
        ));
    }
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        let value = ((at.x - bar.min.x) / bar.width()).clamp(0.0, 1.0);
        if let Some(nearest) = params
            .colour_over_life
            .iter_mut()
            .min_by(|a, b| (a.at - value).abs().total_cmp(&(b.at - value).abs()))
            && (nearest.at - value).abs() > 1.0e-4
        {
            nearest.at = value;
            changed = true;
        }
    }
    ui.horizontal_wrapped(|ui| {
        for stop in params.colour_over_life.iter_mut() {
            let mut rgb = stop.rgb;
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                stop.rgb = rgb;
                changed = true;
            }
        }
    });
    changed
}

/// The colour of the ramp at `at`.
fn mix(stops: &[openember_graph::params::ColourStop], at: f32) -> [f32; 3] {
    if stops.is_empty() {
        return [1.0; 3];
    }
    if at <= stops[0].at {
        return stops[0].rgb;
    }
    for pair in stops.windows(2) {
        if at <= pair[1].at {
            let span = (pair[1].at - pair[0].at).max(1.0e-5);
            let f = (at - pair[0].at) / span;
            return [
                pair[0].rgb[0] + (pair[1].rgb[0] - pair[0].rgb[0]) * f,
                pair[0].rgb[1] + (pair[1].rgb[1] - pair[0].rgb[1]) * f,
                pair[0].rgb[2] + (pair[1].rgb[2] - pair[0].rgb[2]) * f,
            ];
        }
    }
    stops[stops.len() - 1].rgb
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
