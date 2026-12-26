//! The Emitter inspector: fuel, heat, timing, push and the region mask.
//!
//! The rows write the document, so a change saves with the scene. Two lines
//! under the rows name the Force and Mask nodes linked into this emitter alone,
//! so a user can see which ones push it and which ones cut it.

use egui::{RichText, Ui};
use openember_graph::params::{EmitterParams, MaskKind};
use openember_graph::{Graph, NodeId, NodeKind, PinKind};
use openember_ui::theme;

/// Draws the emitter rows. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let pinned = pinned_names(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Emitter(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Activity", "when the emitter fires");
            changed |= row(ui, "Start (s)", &mut params.start_time, 0.01, 0.0..=30.0);
            let mut hold = params.duration.is_none();
            if ui.checkbox(&mut hold, "Fires for the whole run").changed() {
                params.duration = if hold { None } else { Some(1.0) };
                changed = true;
            }
            if let Some(duration) = &mut params.duration {
                changed |= row(ui, "Duration of burst", duration, 0.01, 0.01..=60.0);
            }
        }
        1 => {
            section(ui, "Transform", "where the emitter shape sits in the box");
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Position {}", ["X", "Y", "Z"][axis]),
                    &mut params.shape.position[axis],
                    0.02,
                    -10.0..=10.0,
                );
            }
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Rotation {}", ["X", "Y", "Z"][axis]),
                    &mut params.shape.rotation[axis],
                    0.5,
                    -360.0..=360.0,
                );
            }
            changed |= row(ui, "Scale", &mut params.shape.scale, 0.01, 0.01..=10.0);
        }
        2 => {
            section(ui, "Emission", "the source of fuel and heat");
            changed |= row(ui, "Fuel, Smoke Rate", &mut params.rate, 0.01, 0.0..=20.0);
            changed |= row(ui, "Fuel", &mut params.fuel, 0.05, 0.0..=40.0);
            changed |= row(ui, "Temperature", &mut params.temperature, 0.05, 0.0..=20.0);
            changed |= row(ui, "Blend weight", &mut params.weight, 0.01, 0.0..=1.0);
            ui.label(
                RichText::new(
                    "Relative mix with other emitters on the same Simulation; 0 turns it off.",
                )
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
            );
        }
        3 => {
            section(ui, "Pressure", "outward push from the emitter shape");
            changed |= row(ui, "Pressure", &mut params.pressure, 0.05, 0.0..=20.0);
            changed |= row(
                ui,
                "Pressure falloff (m)",
                &mut params.pressure_falloff,
                0.02,
                0.0..=10.0,
            );
            ui.label(
                RichText::new("Every injected cell gets a radial push in m/s, strongest at the shape centre, zero at the shape edge plus the falloff distance.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        4 => {
            section(ui, "Forces", "the push on each new cell");
            changed |= row(
                ui,
                "Velocity transfer",
                &mut params.velocity_rate,
                0.05,
                0.0..=20.0,
            );
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Velocity {}", ["X", "Y", "Z"][axis]),
                    &mut params.velocity[axis],
                    0.05,
                    -10.0..=10.0,
                );
            }
        }
        _ => {
            section(ui, "Visuals", "the emitter outline and the region it fills");
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Show shape")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui.checkbox(&mut params.show_shape, "").changed();
            });
            changed |= row(
                ui,
                "Visual scale",
                &mut params.visual_scale,
                0.05,
                0.05..=10.0,
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Display color")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui.color_edit_button_rgb(&mut params.visual_color).changed();
            });
            changed |= mask_rows(ui, params);
        }
    }
    ui.separator();
    ui.add(
        egui::Label::new(
            RichText::new(format!("Pushed by: {}", pinned.forces.join(", ")))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        )
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            RichText::new(format!("Cut by: {}", pinned.masks.join(", ")))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        )
        .wrap(),
    );
    ui.label(
        RichText::new("These two act on this emitter alone; the Simulation keeps its own.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// The region that limits where this emitter may inject.
fn mask_rows(ui: &mut Ui, params: &mut EmitterParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Region")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt("emitter_region")
            .selected_text(params.mask.kind.label())
            .width(88.0)
            .show_ui(ui, |ui| {
                for kind in [MaskKind::All, MaskKind::Box, MaskKind::Sphere] {
                    if ui
                        .selectable_label(params.mask.kind == kind, kind.label())
                        .clicked()
                    {
                        params.mask.kind = kind;
                        changed = true;
                    }
                }
            });
    });
    if params.mask.kind != MaskKind::All {
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Size {}", ["x", "y", "z"][axis]),
                &mut params.mask.size[axis],
                0.02,
                0.01..=10.0,
            );
        }
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Centre {}", ["x", "y", "z"][axis]),
                &mut params.mask.position[axis],
                0.02,
                -5.0..=5.0,
            );
        }
    }
    changed
}

/// Names of the nodes linked into this emitter's own force and mask inputs.
struct Pinned {
    forces: Vec<String>,
    masks: Vec<String>,
}

fn pinned_names(graph: &Graph, id: NodeId) -> Pinned {
    let names = |kind: PinKind| -> Vec<String> {
        let pin = openember_graph::PinRef::new(id, openember_graph::Pin::input(kind));
        let mut found: Vec<(NodeId, String)> = graph
            .links_into(pin)
            .iter()
            .filter_map(|link| graph.node(link.from.node))
            .map(|node| (node.id, node.name.clone()))
            .collect();
        found.sort();
        found.into_iter().map(|(_, name)| name).collect()
    };
    Pinned {
        forces: names(PinKind::Force),
        masks: names(PinKind::Mask),
    }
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
