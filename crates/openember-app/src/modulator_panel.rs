//! The Modulator inspector: its own rows, the live value, its curve and the
//! parameter of another node that it writes onto.
//!
//! The rows write the document. The readout shows what the modulator gives on
//! the current frame, and the plot draws it over the timeline range, so a wave
//! can be seen before it is wired to anything.

use egui::{RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::{BlendKind, MathOp, ModulatorKind, WaveShape};
use openember_graph::{Graph, NodeId, NodeKind, PinKind, Timeline, WritePath, WriteTarget};
use openember_ui::theme;

/// Draws the modulator rows. `tab` is 0 for the main tab and 1 for the
/// EmberGen Output tab, which holds the parameters the modulator writes onto.
pub fn panel(
    ui: &mut Ui,
    graph: &mut Graph,
    id: NodeId,
    frame: f32,
    timeline: &Timeline,
    tab: usize,
) -> bool {
    let pinned = pinned_targets(graph, id);
    let writable = writable_nodes(graph, id);
    let choices = crate::param_target::choices(graph, id);
    let value = openember_graph::modulator_value(graph, id, frame, 60.0);
    let curve = openember_graph::modulator_curve(
        graph,
        id,
        timeline.start as f32,
        timeline.end as f32,
        120,
    );
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let forced = match &node.kind {
        NodeKind::ModConstant(_) => Some(ModulatorKind::Constant),
        NodeKind::ModCycle(_) => Some(ModulatorKind::Cycle),
        NodeKind::ModCombine(_) => Some(ModulatorKind::Combine),
        NodeKind::ModAdsr(_) => Some(ModulatorKind::Adsr),
        _ => None,
    };
    let Some(params) = node.kind.modulator_params_mut() else {
        return false;
    };
    if let Some(kind) = forced {
        params.kind = kind;
    }
    if tab == 1 {
        section(ui, "Output", "parameters this modulator writes onto");
        let mut changed = crate::param_target::rows(
            ui,
            id,
            "Target parameter",
            &choices,
            &mut params.target_param,
        );
        changed |= row(
            ui,
            "Output min",
            &mut params.output_min,
            0.01,
            -100.0..=100.0,
        );
        changed |= row(
            ui,
            "Output max",
            &mut params.output_max,
            0.01,
            -100.0..=100.0,
        );
        changed |= row(ui, "Response curve", &mut params.response, 0.01, 0.01..=8.0);
        changed |= row(
            ui,
            "Output range min",
            &mut params.range_min,
            0.1,
            -100.0..=100.0,
        );
        changed |= row(
            ui,
            "Output range max",
            &mut params.range_max,
            0.1,
            -100.0..=100.0,
        );
        let low = params.range_min.min(params.range_max);
        let high = params.range_min.max(params.range_max);
        ui.label(
            RichText::new(format!("Output range: {low:+.2} .. {high:+.2}"))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
        ui.separator();
        changed |= write_rows(ui, id, &writable, &mut params.target, &mut params.amount);
        if !pinned.is_empty() {
            ui.add(
                egui::Label::new(
                    RichText::new(format!("Drives: {}", pinned.join(", ")))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                )
                .wrap(),
            );
        } else {
            ui.label(
                RichText::new("Wire the Mod output into a Force, an Emitter or a Shape.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        let _ = (value, curve);
        return changed;
    }
    let mut changed = false;
    section(ui, "Modulator", "a number that moves over the timeline");
    changed |= crate::param_target::rows(ui, id, "Input parameter", &choices, &mut params.source);
    if params.source.is_some() {
        changed |= row(ui, "Input min", &mut params.input_min, 0.01, -100.0..=100.0);
        changed |= row(ui, "Input max", &mut params.input_max, 0.01, -100.0..=100.0);
        changed |= row(ui, "Response curve", &mut params.response, 0.01, 0.01..=8.0);
        ui.label(
            RichText::new("The source value is remapped through the input range, response curve and output range.")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    if forced.is_none() {
        changed |= kind_row(ui, id, &mut params.kind);
    }
    match params.kind {
        ModulatorKind::Constant => {
            changed |= row(ui, "Value", &mut params.value, 0.01, -100.0..=100.0);
        }
        ModulatorKind::Oscillator => {
            changed |= wave_row(ui, id, &mut params.shape);
            changed |= row(ui, "Frequency", &mut params.rate, 0.01, 0.0..=20.0);
            changed |= row(ui, "Phase", &mut params.phase, 0.01, 0.0..=1.0);
            changed |= row(ui, "Amount", &mut params.value, 0.01, -100.0..=100.0);
        }
        ModulatorKind::Cycle => {
            for (axis, label) in [(0usize, "Mode 1"), (1, "Mode 2"), (2, "Mode 3")] {
                changed |= ui
                    .horizontal(|ui| {
                        ui.label(
                            RichText::new(label)
                                .size(theme::FONT_LABEL)
                                .color(theme::muted()),
                        );
                        let mut value = params.cycle_modes[axis];
                        let changed = egui::ComboBox::from_id_salt(("cycle_mode", axis))
                            .selected_text(match value {
                                0 => "Off",
                                1 => "Normal",
                                _ => "Inverted",
                            })
                            .show_ui(ui, |ui| {
                                axis_mode(ui, &mut value, 0, "Off")
                                    || axis_mode(ui, &mut value, 1, "Normal")
                                    || axis_mode(ui, &mut value, 2, "Inverted")
                            })
                            .inner
                            .unwrap_or(false);
                        params.cycle_modes[axis] = value;
                        changed
                    })
                    .inner;
            }
            changed |= row(ui, "Frequency", &mut params.frequency, 0.01, 0.0..=20.0);
            changed |= row(ui, "Phase", &mut params.phase, 0.01, 0.0..=1.0);
            changed |= row(ui, "Amount", &mut params.value, 0.01, -100.0..=100.0);
        }
        ModulatorKind::Math => {
            changed |= op_row(ui, id, &mut params.operation);
        }
        ModulatorKind::TimeShift => {
            changed |= row(
                ui,
                "Temporal Offset",
                &mut params.offset,
                0.5,
                -600.0..=600.0,
            );
        }
        ModulatorKind::Combine => {
            changed |= blend_row(ui, id, &mut params.blend);
            changed |= row(ui, "Mix", &mut params.weight, 0.01, 0.0..=1.0);
        }
        ModulatorKind::Adsr => {
            changed |= row(ui, "Amount", &mut params.value, 0.01, -100.0..=100.0);
            changed |= row(ui, "Attack (frames)", &mut params.attack, 1.0, 0.0..=600.0);
            changed |= row(ui, "Decay (frames)", &mut params.decay, 1.0, 0.0..=600.0);
            changed |= row(ui, "Sustain", &mut params.sustain, 0.01, 0.0..=1.0);
            changed |= row(
                ui,
                "Release (frames)",
                &mut params.release,
                1.0,
                0.0..=600.0,
            );
        }
    }
    ui.separator();
    // The live value on this frame.
    ui.label(
        RichText::new(format!("Value here: {value:+.3}"))
            .size(theme::FONT_LABEL)
            .color(theme::text())
            .monospace(),
    );
    // The curve over the timeline range, with a mark on the play head.
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 56.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let low = curve.iter().copied().fold(f32::MAX, f32::min).min(0.0);
    let high = curve.iter().copied().fold(f32::MIN, f32::max).max(0.0);
    let span = (high - low).max(1.0e-3);
    let x_of = |index: usize| {
        rect.min.x + 6.0 + (rect.width() - 12.0) * index as f32 / (curve.len().max(2) - 1) as f32
    };
    let y_of = |value: f32| rect.max.y - 6.0 - (value - low) / span * (rect.height() - 12.0);
    painter.line_segment(
        [
            pos2(rect.min.x + 6.0, y_of(0.0)),
            pos2(rect.max.x - 6.0, y_of(0.0)),
        ],
        Stroke::new(1.0, theme::line()),
    );
    let line: Vec<_> = curve
        .iter()
        .enumerate()
        .map(|(index, value)| pos2(x_of(index), y_of(*value)))
        .collect();
    painter.add(egui::Shape::line(line, Stroke::new(1.4, theme::accent())));
    let frames = (timeline.end.saturating_sub(timeline.start)).max(1) as f32;
    let here = ((frame - timeline.start as f32) / frames).clamp(0.0, 1.0);
    let head = rect.min.x + 6.0 + (rect.width() - 12.0) * here;
    painter.line_segment(
        [pos2(head, rect.min.y), pos2(head, rect.max.y)],
        Stroke::new(1.0, theme::text().gamma_multiply(0.6)),
    );
    ui.label(
        RichText::new(format!(
            "{:+.2} .. {:+.2} over {} frames",
            low, high, frames as u32
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    if !pinned.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new(format!("Drives: {}", pinned.join(", ")))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            )
            .wrap(),
        );
    } else {
        ui.label(
            RichText::new("Wire the Mod output into a Force, an Emitter or a Shape.")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    changed
}

/// The nodes that hold a parameter a modulator can write, with their names and
/// the parameters each one owns.
fn writable_nodes(graph: &Graph, me: NodeId) -> Vec<(NodeId, String, Vec<WritePath>)> {
    let mut out: Vec<(NodeId, String, Vec<WritePath>)> = graph
        .nodes()
        .iter()
        .filter(|node| node.id != me)
        .filter_map(|node| {
            let paths: Vec<WritePath> = WritePath::ALL
                .iter()
                .copied()
                .filter(|path| path.read(&node.kind).is_some())
                .collect();
            if paths.is_empty() {
                return None;
            }
            Some((node.id, node.name.clone(), paths))
        })
        .collect();
    out.sort_by_key(|(id, _, _)| *id);
    out
}

/// The target node, the parameter and the amount of the write.
fn write_rows(
    ui: &mut Ui,
    id: NodeId,
    writable: &[(NodeId, String, Vec<WritePath>)],
    target: &mut Option<WriteTarget>,
    amount: &mut f32,
) -> bool {
    let mut changed = false;
    ui.separator();
    ui.label(
        RichText::new("Write onto")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new("the output is added to a parameter of the chosen node")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    if writable.is_empty() {
        ui.label(
            RichText::new("no node with a writable parameter yet")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        return false;
    }
    let chosen = target
        .and_then(|target| {
            writable
                .iter()
                .find(|(node, _, _)| *node == target.node)
                .map(|(_, name, _)| name.clone())
        })
        .unwrap_or_else(|| "none".to_string());
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Node")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("modulator_write_node", id.to_string()))
            .selected_text(chosen)
            .width(150.0)
            .show_ui(ui, |ui| {
                if ui.selectable_label(target.is_none(), "none").clicked() {
                    *target = None;
                    changed = true;
                }
                for (node, name, paths) in writable {
                    let picked = target.map(|target| target.node == *node).unwrap_or(false);
                    if ui.selectable_label(picked, name.as_str()).clicked() {
                        let path = paths.first().copied().unwrap_or(WritePath::ForceStrength);
                        *target = Some(WriteTarget { node: *node, path });
                        changed = true;
                    }
                }
            });
    });
    if let Some(mut picked) = *target {
        let paths = writable
            .iter()
            .find(|(node, _, _)| *node == picked.node)
            .map(|(_, _, paths)| paths.clone())
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Parameter")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            egui::ComboBox::from_id_salt(("modulator_write_path", id.to_string()))
                .selected_text(picked.path.label())
                .width(160.0)
                .show_ui(ui, |ui| {
                    for each in &paths {
                        if ui
                            .selectable_label(picked.path == *each, each.label())
                            .clicked()
                        {
                            picked.path = *each;
                            changed = true;
                        }
                    }
                });
        });
        *target = target_after(picked, paths, &mut changed);
        changed |= row(ui, "Modulator amount", amount, 0.01, -10.0..=10.0);
    }
    changed
}

/// The target with the parameter the combo picked, or `None` when the node no
/// longer owns it.
fn target_after(
    mut target: WriteTarget,
    paths: Vec<WritePath>,
    changed: &mut bool,
) -> Option<WriteTarget> {
    if paths.is_empty() {
        *changed = true;
        return None;
    }
    if !paths.contains(&target.path) {
        target.path = paths[0];
        *changed = true;
    }
    Some(target)
}

/// Names of the nodes this modulator is wired into.
fn pinned_targets(graph: &Graph, id: NodeId) -> Vec<String> {
    let mut out: Vec<String> = graph
        .links()
        .iter()
        .filter(|link| {
            link.from.node == id
                && link.from.pin.kind == PinKind::Modulator
                && link.from.pin.direction == openember_graph::Direction::Output
        })
        .filter_map(|link| graph.node(link.to.node))
        .map(|node| node.name.clone())
        .collect();
    out.sort();
    out.dedup();
    out
}

fn axis_mode(ui: &mut Ui, value: &mut u8, code: u8, label: &str) -> bool {
    if ui.selectable_label(*value == code, label).clicked() {
        *value = code;
        return true;
    }
    false
}

fn kind_row(ui: &mut Ui, id: NodeId, kind: &mut ModulatorKind) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("modulator_kind", id.to_string()))
            .selected_text(kind.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in ModulatorKind::ALL {
                    if ui.selectable_label(*kind == each, each.label()).clicked() {
                        *kind = each;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn wave_row(ui: &mut Ui, id: NodeId, shape: &mut WaveShape) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Waveform X,Y,Z")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("modulator_wave", id.to_string()))
            .selected_text(shape.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in WaveShape::ALL {
                    if ui.selectable_label(*shape == each, each.label()).clicked() {
                        *shape = each;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn op_row(ui: &mut Ui, id: NodeId, operation: &mut MathOp) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Operation")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("modulator_op", id.to_string()))
            .selected_text(operation.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in MathOp::ALL {
                    if ui
                        .selectable_label(*operation == each, each.label())
                        .clicked()
                    {
                        *operation = each;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn blend_row(ui: &mut Ui, id: NodeId, blend: &mut BlendKind) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Blend")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("modulator_blend", id.to_string()))
            .selected_text(blend.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in BlendKind::ALL {
                    if ui.selectable_label(*blend == each, each.label()).clicked() {
                        *blend = each;
                        changed = true;
                    }
                }
            });
    });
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
