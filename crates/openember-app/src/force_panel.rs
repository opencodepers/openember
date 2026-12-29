//! The Force node settings in the right panel.
//!
//! Only the rows the chosen kind reads are shown, so no field sits there doing
//! nothing: wind shows its direction, vortex its axis and radius, drag only its
//! strength, turbulence its strength and scale. The box, the centre and the
//! falloff are shared by every kind.

use egui::{RichText, Ui};
use openember_graph::{
    ForceFalloff, ForceFalloffShape, ForceKind, ForceMode, Graph, NodeId, NodeKind,
};
use openember_ui::theme;

/// Draws the selected Force node's settings. True when one was edited.
pub(crate) fn force_panel(
    ui: &mut Ui,
    id: NodeId,
    graph: &mut Graph,
    timeline: &mut openember_graph::Timeline,
    frame: u32,
    tab: usize,
) -> bool {
    // The turbulence library sits above the turbulence rows and writes the
    // whole graph (Simulation plus every Turbulence force), so it draws before
    // the node is borrowed.
    let is_turbulence_tab = tab == 0
        && graph.node(id).is_some_and(|node| {
            matches!(
                &node.kind,
                NodeKind::Force(params) if params.kind == ForceKind::Turbulence
            )
        });
    let library_changed = if is_turbulence_tab {
        turbulence_library(ui, graph, id, "force")
    } else {
        false
    };
    let Some(node) = graph.node_mut(id) else {
        return library_changed;
    };
    let NodeKind::Force(params) = &mut node.kind else {
        return library_changed;
    };
    let mut changed = false;
    if params.kind == ForceKind::Vorticles {
        match tab {
            0 => {
                section(ui, "Main", "vorticle count and seed");
                changed |= kind_row(ui, id, params);
                changed |= mode_row(ui, id, params);
                changed |= count(ui, "Vorticles count", &mut params.vorticles);
                changed |= count(ui, "Vorticles seed", &mut params.seed);
            }
            1 => {
                section(ui, "Transform", "scale of the force box");
                changed |= axes(ui, "Scale", &mut params.size);
            }
            2 => {
                section(ui, "Position", "centre of the force box");
                changed |= axes(ui, "Position", &mut params.position);
            }
            3 => {
                section(ui, "Orientation", "turn of the force box");
                changed |= axes(ui, "Rotation", &mut params.rotation);
            }
            4 => {
                section(ui, "Life", "vorticle spin");
                changed |= number(ui, "Spin", &mut params.spin);
            }
            5 => {
                section(ui, "Force", "strength, falloff and mask");
                changed |= number(ui, "Strength", &mut params.strength);
                changed |= falloff_rows(ui, id, params);
                changed |= mask_rows(ui, params);
                if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
                    changed = true;
                }
            }
            _ => {
                section(ui, "Size", "vorticle radius");
                changed |= number(ui, "Size", &mut params.vorticle_size);
            }
        }
        return changed;
    }
    if tab == 1 {
        section(ui, "Transform", "where the force sits in the box");
        changed |= axes(ui, "Position", &mut params.position);
        changed |= axes(ui, "Rotation", &mut params.rotation);
        changed |= axes(ui, "Scale", &mut params.size);
        return changed;
    }
    if params.kind == ForceKind::Line {
        match tab {
            0 => {
                section(ui, "General", "direction, length and strength");
                changed |= kind_row(ui, id, params);
                changed |= mode_row(ui, id, params);
                changed |= axes(ui, "Direction", &mut params.direction);
                changed |= number(ui, "Segment length", &mut params.length);
                changed |= number(ui, "Radius", &mut params.radius);
                changed |= number(ui, "Push Strength", &mut params.strength);
                if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
                    changed = true;
                }
            }
            2 => {
                section(ui, "Chaos", "falloff of the line force");
                changed |= falloff_rows(ui, id, params);
            }
            _ => {
                section(ui, "Masking", "channels the force may touch");
                changed |= mask_rows(ui, params);
            }
        }
        return changed;
    }
    section(ui, "General", "the force and its region");
    changed |= kind_row(ui, id, params);
    changed |= mode_row(ui, id, params);
    match params.kind {
        ForceKind::Wind => {
            changed |= axes(ui, "Direction", &mut params.direction);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Vortex => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Push Strength", &mut params.strength);
            changed |= number(ui, "Pull", &mut params.pull);
        }
        ForceKind::Drag => {
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Turbulence => {
            changed |= library_changed;
            changed |= number(ui, "Strength", &mut params.strength);
            let mut frequency = params.effective_frequency();
            if number(ui, "Frequency (1/m)", &mut frequency) {
                params.frequency = frequency.clamp(0.01, 100.0);
                changed = true;
            }
            changed |= number(ui, "Time scale", &mut params.time_scale);
            if ui
                .checkbox(&mut params.animated, "Animated")
                .on_hover_text("Evolve the curl-noise field over time; off keeps a steady field")
                .changed()
            {
                changed = true;
            }
            changed |= count(ui, "Octaves", &mut params.octaves);
            changed |= count(ui, "Seed", &mut params.seed);
        }
        ForceKind::Toroidal => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Swirl", &mut params.swirl);
            changed |= number(ui, "Pull", &mut params.pull);
            changed |= number(ui, "Push Strength", &mut params.strength);
        }
        ForceKind::Point => {
            changed |= axes(ui, "Position", &mut params.position);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Push Strength", &mut params.strength);
            changed |= number(ui, "Pull", &mut params.pull);
        }
        ForceKind::VectorField => {
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Size", &mut params.scale);
            changed |= count(ui, "Seed", &mut params.seed);
        }
        ForceKind::Line | ForceKind::Vorticles => {}
    }
    changed |= falloff_rows(ui, id, params);
    changed |= mask_rows(ui, params);
    if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
        changed = true;
    }
    changed
}

/// The turbulence and noise library: one dropdown of named profiles. A pick
/// writes the profile onto the Simulation node and every Turbulence force.
/// Returns true when a profile was applied this frame.
pub(crate) fn turbulence_library(
    ui: &mut Ui,
    graph: &mut Graph,
    node_id: NodeId,
    salt: &str,
) -> bool {
    use openember_graph::turbulence::{self, TURBULENCE_PRESETS};
    let key = ui.make_persistent_id(("turbulence_library", salt, node_id.to_string()));
    let mut picked: Option<&'static str> = ui.data(|data| data.get_temp::<&'static str>(key));
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Turbulence library")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        let selected = picked
            .and_then(turbulence::by_id)
            .map(|preset| preset.name)
            .unwrap_or("Choose a preset");
        egui::ComboBox::from_id_salt(("turbulence_library_pick", salt, node_id.to_string()))
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for preset in &TURBULENCE_PRESETS {
                    let active = picked == Some(preset.id);
                    if ui
                        .selectable_label(active, preset.name)
                        .on_hover_text(preset.description)
                        .clicked()
                        && turbulence::apply_to_graph(graph, preset)
                    {
                        picked = Some(preset.id);
                        changed = true;
                    }
                }
            });
    });
    if let Some(preset) = picked.and_then(turbulence::by_id) {
        ui.label(
            RichText::new(preset.description)
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
        ui.label(
            RichText::new(preset.tags.join(" · "))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    ui.data_mut(|data| data.insert_temp(key, picked));
    changed
}

/// The force kind dropdown.
fn kind_row(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Type")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_kind", id.to_string()))
            .selected_text(params.kind.label())
            .show_ui(ui, |ui| {
                for kind in ForceKind::ALL {
                    if ui
                        .selectable_label(params.kind == kind, kind.label())
                        .clicked()
                    {
                        params.kind = kind;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// What the force moves: the volume, the particles, or both.
fn mode_row(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_mode", id.to_string()))
            .selected_text(params.mode.label())
            .show_ui(ui, |ui| {
                for mode in ForceMode::ALL {
                    if ui
                        .selectable_label(params.mode == mode, mode.label())
                        .clicked()
                    {
                        params.mode = mode;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// Falloff strength and curve.
fn falloff_rows(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = number(ui, "Falloff", &mut params.falloff);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Inverse falloff")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_falloff", id.to_string()))
            .selected_text(params.falloff_mode.label())
            .show_ui(ui, |ui| {
                for mode in ForceFalloff::ALL {
                    if ui
                        .selectable_label(params.falloff_mode == mode, mode.label())
                        .clicked()
                    {
                        params.falloff_mode = mode;
                        changed = true;
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Falloff shape")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_falloff_shape", id.to_string()))
            .selected_text(params.falloff_shape.label())
            .show_ui(ui, |ui| {
                for shape in ForceFalloffShape::ALL {
                    if ui
                        .selectable_label(params.falloff_shape == shape, shape.label())
                        .on_hover_text(match shape {
                            ForceFalloffShape::Box => {
                                "A box of Size; the bounds are drawn in the viewport"
                            }
                            ForceFalloffShape::Sphere => "A sphere with radius Size X / 2",
                            ForceFalloffShape::Cylinder => {
                                "A cylinder along Y with radius Size X / 2 and height Size Y"
                            }
                        })
                        .clicked()
                    {
                        params.falloff_shape = shape;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// Channel mask rows: velocity X/Y/Z, temperature and smoke.
fn mask_rows(ui: &mut Ui, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Velocity")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for axis in 0..3 {
            changed |= ui
                .checkbox(&mut params.mask.velocity[axis], ["X", "Y", "Z"][axis])
                .changed();
        }
    });
    changed |= ui
        .checkbox(&mut params.mask.temperature, "Temperature")
        .changed();
    changed |= ui
        .checkbox(&mut params.mask.density, "Smoke mask")
        .changed();
    changed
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

/// One labelled drag value.
/// A whole-number row, for counts.
fn count(ui: &mut Ui, label: &str, value: &mut u32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let changed = ui
        .horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            ui.add(egui::DragValue::new(value).range(1..=64)).changed()
        })
        .inner;
    openember_ui::details::chip(ui, label);
    changed
}

fn number(ui: &mut Ui, label: &str, value: &mut f32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        changed = ui.add(egui::DragValue::new(value).speed(0.01)).changed();
    });
    changed
}

/// Three rows for one vector.
fn axes(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    let mut changed = false;
    for (axis, item) in ["x", "y", "z"].iter().zip(value.iter_mut()) {
        changed |= number(ui, &format!("{label} {axis}"), item);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turbulence_force_panel_draws_frequency_time_scale_animated_and_octaves() {
        let mut graph = Graph::default();
        let force = graph
            .add_node(NodeKind::Force(openember_graph::ForceParams {
                kind: ForceKind::Turbulence,
                strength: 3.2,
                frequency: 0.5,
                time_scale: 1.5,
                animated: false,
                octaves: 3,
                seed: 42,
                ..openember_graph::ForceParams::default()
            }))
            .expect("force");
        let mut timeline = openember_graph::Timeline::default();
        let context = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(420.0, 900.0),
                )),
                ..egui::RawInput::default()
            };
            let mut result = context.run_ui(input, |ui| {
                assert!(!force_panel(ui, force, &mut graph, &mut timeline, 0, 0));
            });
            result.textures_delta.clear();
        }
        let NodeKind::Force(params) = &graph.node(force).expect("node").kind else {
            panic!("force kind");
        };
        assert_eq!(params.kind, ForceKind::Turbulence);
        assert_eq!(params.octaves, 3);
        assert_eq!(params.seed, 42);
        assert!(!params.animated);
        assert!((params.effective_frequency() - 0.5).abs() < 1e-6);
    }
}
