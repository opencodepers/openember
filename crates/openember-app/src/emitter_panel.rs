//! The Emitter inspector: fuel, heat, timing, push and the region mask.
//!
//! The rows write the document, so a change saves with the scene. Two lines
//! under the rows name the Force and Mask nodes linked into this emitter alone,
//! so a user can see which ones push it and which ones cut it.

use egui::{RichText, Sense, Stroke, Ui, pos2, vec2};
use openember_graph::params::{EmissionCurve, EmitterParams, MaskKind};
use openember_graph::{Graph, NodeId, NodeKind, PinKind};
use openember_ui::{icons, theme};

/// Egui temp-memory key: the emitter panel stores the node id here when the
/// user presses an Edit curves button, and the panel host opens the curve
/// editor on that emitter.
pub(crate) const CURVE_REQUEST_KEY: &str = "openember_emitter_curve_request";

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
            ui.add_space(4.0);
            ui.label(
                RichText::new("Emission curves")
                    .size(theme::FONT_LABEL)
                    .strong()
                    .color(theme::muted()),
            );
            ui.label(
                RichText::new(
                    "Multipliers over the emitter's normalized age. Off keeps constant emission.",
                )
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
            );
            changed |= curve_block(
                ui,
                "Density curve",
                "density",
                &mut params.density_curve,
                id,
            );
            changed |= curve_block(
                ui,
                "Temperature curve",
                "temperature",
                &mut params.temperature_curve,
                id,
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
            section(
                ui,
                "Flame sheet and soot",
                "thin reaction sheet and carried soot",
            );
            changed |= row(ui, "Flame sheet", &mut params.flame_sheet, 0.02, 0.0..=1.0);
            changed |= row(
                ui,
                "Sheet speed (m/s)",
                &mut params.sheet_speed,
                0.05,
                0.0..=10.0,
            );
            changed |= row(
                ui,
                "Sheet height (m)",
                &mut params.sheet_height,
                0.02,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Lean angle (deg)",
                &mut params.lean_angle,
                0.5,
                -45.0..=45.0,
            );
            changed |= row(ui, "Soot", &mut params.soot, 0.02, 0.0..=2.0);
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

/// One curve's enable row, ramp preview and edit button.
fn curve_block(ui: &mut Ui, label: &str, key: &str, curve: &mut EmissionCurve, id: NodeId) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let mut on = curve.enabled;
        let label_id = ui.make_persistent_id(("emitter_curve_toggle", key));
        if ui.checkbox(&mut on, "").changed() {
            if on && curve.points.is_empty() {
                *curve = EmissionCurve::flat();
            } else {
                curve.enabled = on;
            }
            changed = true;
        }
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        )
        .labelled_by(label_id);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::icon_text_button(
                ui,
                "graph",
                13.0,
                "Edit",
                theme::FONT_SMALL,
                theme::accent(),
                "edit in the curve editor",
            )
            .clicked()
            {
                ui.ctx().data_mut(|data| {
                    data.insert_temp(egui::Id::unique(CURVE_REQUEST_KEY), id.0);
                });
            }
        });
    });
    changed |= ramp_preview(ui, curve, curve.enabled);
    ui.add_space(2.0);
    changed
}

/// A compact ramp preview of one emission curve in the current theme.
fn ramp_preview(ui: &mut Ui, curve: &EmissionCurve, enabled: bool) -> bool {
    let width = ui.available_width().max(140.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 46.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, theme::line_muted()),
        egui::StrokeKind::Inside,
    );
    let track = rect.shrink2(vec2(8.0, 6.0));
    if track.width() <= 1.0 || track.height() <= 1.0 {
        return false;
    }
    let y_of = |value: f32| track.max.y - (value.clamp(0.0, 2.0) / 2.0) * track.height();
    let x_of = |age: f32| track.min.x + age.clamp(0.0, 1.0) * track.width();
    // White baseline at multiplier 1 and bottom line at 0.
    painter.hline(
        track.x_range(),
        y_of(1.0),
        Stroke::new(1.0, theme::line_muted()),
    );
    painter.hline(
        track.x_range(),
        y_of(0.0),
        Stroke::new(1.0, theme::line_muted()),
    );
    let steps = (track.width() / 2.0).clamp(16.0, 240.0) as usize;
    let mut line = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let age = index as f32 / steps as f32;
        let value = if curve.is_empty() {
            1.0
        } else {
            curve.sample(age)
        };
        line.push(pos2(x_of(age), y_of(value)));
    }
    let colour = if enabled {
        theme::accent()
    } else {
        theme::muted().gamma_multiply(0.75)
    };
    if line.len() > 1 {
        painter.add(egui::Shape::line(line.clone(), Stroke::new(1.6, colour)));
    }
    for point in &curve.points {
        let at = pos2(x_of(point.age), y_of(point.value));
        painter.circle_filled(at, 3.0, colour);
        painter.circle_stroke(at, 3.0, Stroke::new(1.0, theme::bg()));
    }
    painter.text(
        pos2(track.max.x, rect.min.y + 7.0),
        egui::Align2::RIGHT_TOP,
        if curve.is_empty() || !enabled {
            "constant 1.0".to_owned()
        } else {
            format!("{} points", curve.points.len())
        },
        egui::FontId::proportional(theme::FONT_SMALL - 1.0),
        theme::faint(),
    );
    false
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emission_tab_draws_both_curve_rows_without_editing() {
        let mut graph = Graph::default();
        let emitter = graph
            .add_node(NodeKind::Emitter(EmitterParams {
                density_curve: EmissionCurve {
                    enabled: true,
                    points: vec![
                        openember_graph::EmissionPoint::new(0.0, 0.2),
                        openember_graph::EmissionPoint::new(1.0, 1.0),
                    ],
                },
                ..EmitterParams::default()
            }))
            .expect("emitter");
        let context = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(420.0, 900.0),
                )),
                ..egui::RawInput::default()
            };
            let mut result = context.run_ui(input, |ui| {
                assert!(
                    !panel(ui, &mut graph, emitter, 2),
                    "an idle frame edits nothing"
                );
            });
            result.textures_delta.clear();
        }
        let NodeKind::Emitter(params) = &graph.node(emitter).expect("node").kind else {
            panic!("emitter kind");
        };
        assert!(params.density_curve.enabled);
        assert_eq!(params.density_curve.points.len(), 2);
        assert!(!params.temperature_curve.enabled);
    }
}
