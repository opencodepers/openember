//! The Oscillator inspector: the wave, its rate and its amplitude, the value
//! on this frame and the curve over the timeline range.

use egui::{RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::WaveShape;
use openember_graph::{Graph, NodeId, NodeKind, OSCILLATOR_AMPLITUDE_MAX, OSCILLATOR_RATE_MAX};
use openember_ui::theme;

/// Draws the oscillator rows. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, frame: f32, fps: f32, tab: usize) -> bool {
    let choices = crate::param_target::choices(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Oscillator(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    if tab == 1 {
        section(
            ui,
            "Output",
            "phase, offset and any numeric parameter of the graph",
        );
        changed |=
            crate::param_target::rows(ui, id, "Target parameter", &choices, &mut params.target);
        changed |= row(ui, "Phase", &mut params.phase, 0.01, 0.0..=1.0);
        changed |= row(
            ui,
            "Temporal Offset",
            &mut params.offset,
            0.01,
            -OSCILLATOR_AMPLITUDE_MAX..=OSCILLATOR_AMPLITUDE_MAX,
        );
    } else {
        section(ui, "Oscillator", "one wave that drives a number");
        changed |= wave_row(ui, id, &mut params.shape);
        changed |= row(
            ui,
            "Frequency",
            &mut params.rate,
            0.01,
            0.0..=OSCILLATOR_RATE_MAX,
        );
        changed |= row(
            ui,
            "Amount",
            &mut params.amplitude,
            0.01,
            -OSCILLATOR_AMPLITUDE_MAX..=OSCILLATOR_AMPLITUDE_MAX,
        );
    }

    let seconds = frame / fps.max(1.0);
    let value = params.value(seconds);
    ui.label(
        RichText::new(format!("Value here: {value:+.3}"))
            .size(theme::FONT_LABEL)
            .color(theme::text())
            .monospace(),
    );
    // The wave over two seconds, so the shape reads at any rate.
    let curve = params.curve(0.0, 2.0, 120);
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 52.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let low = curve.iter().copied().fold(f32::MAX, f32::min);
    let high = curve.iter().copied().fold(f32::MIN, f32::max);
    let span = (high - low).max(1.0e-3);
    let x_of = |index: usize| {
        rect.min.x + 6.0 + (rect.width() - 12.0) * index as f32 / (curve.len().max(2) - 1) as f32
    };
    let y_of = |value: f32| rect.max.y - 6.0 - (value - low) / span * (rect.height() - 12.0);
    let line: Vec<_> = curve
        .iter()
        .enumerate()
        .map(|(index, value)| pos2(x_of(index), y_of(*value)))
        .collect();
    painter.add(egui::Shape::line(line, Stroke::new(1.4, theme::accent())));
    ui.label(
        RichText::new(format!("{low:+.2} .. {high:+.2} over 2 s"))
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    ui.label(
        RichText::new("Pick any numeric parameter in the Output tab, or link Mod into a Force, an Emitter or a Shape.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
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
        egui::ComboBox::from_id_salt(("oscillator_wave", id.to_string()))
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
