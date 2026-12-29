//! The curve editor: one row per animated channel, draggable keys, Bezier
//! handles, a right-click menu and the editable per-node key list on the left.
//!
//! The window sits below the timeline panel and shares its Primer surface,
//! light and dark tokens, and the timeline's horizontal zoom and pan.

use egui::{Align2, FontId, Key, RichText, Sense, Stroke, Ui, Window, pos2, vec2};
use openember_graph::{
    Document, EmissionCurve, EmissionPoint, EmissionPreset, Interpolation, Key as TimelineKey,
    NodeId, NodeKind, Timeline,
};
use openember_ui::{icons, theme};

use crate::timeline_bar::TimelineUi;

/// Height of one channel row in points.
const ROW: f32 = 92.0;
/// Height of the two panes of the window, in points.
const HEIGHT: f32 = 440.0;

/// What a right-click menu asked to change after the row is drawn.
enum Edit {
    Add {
        path: String,
        frame: u32,
        value: f32,
    },
    Delete {
        path: String,
        frame: u32,
    },
    Interp {
        path: String,
        frame: u32,
        kind: Interpolation,
    },
    ResetHandles {
        path: String,
        frame: u32,
    },
    Copy {
        path: String,
        frame: u32,
    },
    Paste {
        frame: u32,
    },
    Fit,
}

/// Draws the curve editor. Returns true when the timeline changed.
pub fn window(
    ui: &Ui,
    open: &mut bool,
    document: &mut Document,
    frame: u32,
    view: &mut TimelineUi,
    selected: Option<NodeId>,
) -> bool {
    if !*open {
        return false;
    }
    let mut changed = false;
    let mut still_open = *open;
    let selected_emitter = selected.filter(|id| {
        matches!(
            document.graph.node(*id).map(|node| &node.kind),
            Some(NodeKind::Emitter(_))
        )
    });
    let emitter_id = view
        .curve_emitter
        .map(NodeId)
        .or(selected_emitter)
        .filter(|id| {
            matches!(
                document.graph.node(*id).map(|node| &node.kind),
                Some(NodeKind::Emitter(_))
            )
        });
    if emitter_id.is_none() {
        view.curve_emitter_mode = false;
    }
    let emitter_name = emitter_id
        .and_then(|id| document.graph.node(id))
        .map(|node| node.name.clone());
    Window::new("Curve editor")
        .open(&mut still_open)
        .fade_in(false)
        .collapsible(false)
        .resizable(true)
        .order(egui::Order::Foreground)
        .default_pos([210.0, 150.0])
        .default_size([1020.0, 520.0])
        .min_width(760.0)
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                let timeline_active = !view.curve_emitter_mode;
                if editor_tab(
                    ui,
                    "Timeline keys",
                    timeline_active,
                    "keyed timeline channels",
                )
                .clicked()
                {
                    view.curve_emitter_mode = false;
                }
                if let (Some(id), Some(name)) = (emitter_id, emitter_name.as_deref()) {
                    let label = format!("Emitter curves: {name}");
                    if editor_tab(
                        ui,
                        &label,
                        view.curve_emitter_mode,
                        "density and temperature curves over normalized age",
                    )
                    .clicked()
                    {
                        view.curve_emitter = Some(id.0);
                        view.curve_emitter_mode = true;
                    }
                }
            });
            ui.separator();
            if view.curve_emitter_mode
                && let Some(id) = emitter_id
            {
                let mut curve_changed = false;
                if let Some(node) = document.graph.node_mut(id)
                    && let NodeKind::Emitter(params) = &mut node.kind
                {
                    curve_changed = emitter_curves(ui, params, view);
                }
                changed |= curve_changed;
            } else {
                let timeline = &mut document.timeline;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(crate::key_list::WIDTH, HEIGHT),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            changed |= crate::key_list::panel(ui, timeline, frame);
                        },
                    );
                    ui.separator();
                    let width = ui.available_width().max(360.0);
                    ui.allocate_ui_with_layout(
                        vec2(width, HEIGHT),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            changed |= curves(ui, timeline, frame, view);
                        },
                    );
                });
            }
        });
    *open = still_open;
    changed
}

/// One of the curve editor's mode tabs.
fn editor_tab(ui: &mut Ui, text: &str, active: bool, tip: &str) -> egui::Response {
    let colour = if active {
        theme::accent()
    } else {
        theme::text()
    };
    let response = icons::icon_text_button(ui, "graph", 13.0, text, theme::FONT_LABEL, colour, tip);
    if active {
        icons::icon(ui, "check", 11.0, theme::accent());
    }
    response
}

/// Extra height of one emission curve row.
const EMITTER_ROW: f32 = 156.0;

/// Both emission curves of the selected emitter.
fn emitter_curves(
    ui: &mut Ui,
    params: &mut openember_graph::params::EmitterParams,
    view: &mut TimelineUi,
) -> bool {
    let mut changed = false;
    ui.label(
        RichText::new(
            "Drag a point to change age and multiplier · double-click the graph to add a point · right-click a point to delete it · 0 to 2 multiplier over age 0 to 1 · Copy and Paste carry a curve to another emitter",
        )
        .size(theme::FONT_SMALL - 1.0)
        .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        if ui.button("Copy both curves").clicked() {
            view.curve_emitter_clip[0] = Some(params.density_curve.clone());
            view.curve_emitter_clip[1] = Some(params.temperature_curve.clone());
        }
        let can_paste = view.curve_emitter_clip.iter().any(Option::is_some);
        if ui
            .add_enabled(can_paste, egui::Button::new("Paste both curves"))
            .on_disabled_hover_text("copy a curve first")
            .clicked()
        {
            if let Some(clip) = view.curve_emitter_clip[0].clone() {
                params.density_curve = clip;
                params.density_curve.enabled = true;
            }
            if let Some(clip) = view.curve_emitter_clip[1].clone() {
                params.temperature_curve = clip;
                params.temperature_curve.enabled = true;
            }
            view.curve_emitter_selected = None;
            changed = true;
        }
    });
    ui.add_space(2.0);
    egui::ScrollArea::vertical()
        .id_salt("openember_emitter_curve_rows")
        .auto_shrink([false, true])
        .max_height(HEIGHT - 12.0)
        .show(ui, |ui| {
            changed |= emitter_curve_row(ui, "Density curve", 0, &mut params.density_curve, view);
            ui.add_space(8.0);
            changed |= emitter_curve_row(
                ui,
                "Temperature curve",
                1,
                &mut params.temperature_curve,
                view,
            );
        });
    changed
}

/// Sorts control points by age after an add or reset.
fn sort_curve_points(curve: &mut EmissionCurve) {
    curve
        .points
        .sort_by(|a, b| a.age.total_cmp(&b.age).then(b.value.total_cmp(&a.value)));
}

/// One editable emission curve row: header controls and a draggable graph.
fn emitter_curve_row(
    ui: &mut Ui,
    title: &str,
    kind: u8,
    curve: &mut EmissionCurve,
    view: &mut TimelineUi,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(title)
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        let mut enabled = curve.enabled;
        if ui.checkbox(&mut enabled, "Enabled").changed() {
            if enabled && curve.points.is_empty() {
                *curve = EmissionCurve::flat();
            } else {
                curve.enabled = enabled;
            }
            changed = true;
        }
        if ui.button("Reset to 1").clicked() {
            *curve = EmissionCurve::flat();
            view.curve_emitter_selected = None;
            changed = true;
        }
        if ui.button("Add point").clicked() {
            let age = 0.5;
            let value = if curve.is_empty() {
                1.0
            } else {
                curve.sample(age)
            };
            curve.enabled = true;
            curve.points.push(EmissionPoint::new(age, value));
            sort_curve_points(curve);
            view.curve_emitter_selected = curve
                .points
                .iter()
                .position(|point| (point.age - age).abs() < 1.0e-4)
                .map(|index| (kind, index));
            changed = true;
        }
        if ui
            .button("Copy")
            .on_hover_text("copy this curve for another emitter")
            .clicked()
        {
            view.curve_emitter_clip[kind as usize] = Some(curve.clone());
        }
        let can_paste = view.curve_emitter_clip[kind as usize].is_some();
        if ui
            .add_enabled(can_paste, egui::Button::new("Paste"))
            .on_hover_text("paste the copied curve here")
            .on_disabled_hover_text("copy a curve first")
            .clicked()
            && let Some(clip) = view.curve_emitter_clip[kind as usize].clone()
        {
            *curve = clip;
            curve.enabled = true;
            view.curve_emitter_selected = None;
            changed = true;
        }
        if ui
            .button("Mirror")
            .on_hover_text("mirror multipliers around 1.0")
            .clicked()
        {
            curve.mirror();
            changed = true;
        }
        if ui
            .button("Reverse")
            .on_hover_text("reverse the curve over age")
            .clicked()
        {
            curve.reverse();
            view.curve_emitter_selected = None;
            changed = true;
        }
        let count = curve.points.len();
        ui.label(
            RichText::new(format!(
                "{count} point{} · {}",
                if count == 1 { "" } else { "s" },
                if curve.enabled && count > 0 {
                    "curve active"
                } else {
                    "constant 1.0"
                }
            ))
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Presets")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for preset in EmissionPreset::ALL {
            if ui.button(preset.label()).clicked() {
                *curve = EmissionPreset::curve(preset);
                view.curve_emitter_selected = None;
                changed = true;
            }
        }
    });
    let width = ui.available_width().max(300.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, EMITTER_ROW), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, theme::line_muted()),
        egui::StrokeKind::Inside,
    );
    let track = egui::Rect::from_min_max(
        pos2(rect.min.x + 24.0, rect.min.y + 24.0),
        pos2(rect.max.x - 12.0, rect.max.y - 18.0),
    );
    if track.width() <= 1.0 || track.height() <= 1.0 {
        return changed;
    }
    let x_of = |age: f32| track.min.x + age.clamp(0.0, 1.0) * track.width();
    let y_of = |value: f32| track.max.y - value.clamp(0.0, 2.0) / 2.0 * track.height();
    let age_of = |x: f32| ((x - track.min.x) / track.width()).clamp(0.0, 1.0);
    let value_of = |y: f32| (((track.max.y - y) / track.height()) * 2.0).clamp(0.0, 2.0);

    painter.text(
        pos2(rect.min.x + 10.0, rect.min.y + 12.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(theme::FONT_SMALL),
        theme::text(),
    );
    painter.text(
        pos2(rect.max.x - 12.0, rect.min.y + 12.0),
        Align2::RIGHT_CENTER,
        "age 0 to 1 · multiplier 0 to 2",
        FontId::monospace(theme::FONT_SMALL - 1.0),
        theme::faint(),
    );

    // Age grid and labels.
    for step in 0..=4 {
        let age = step as f32 / 4.0;
        let x = x_of(age);
        painter.vline(x, track.y_range(), Stroke::new(1.0, theme::line_muted()));
        painter.text(
            pos2(x, track.max.y + 8.0),
            Align2::CENTER_CENTER,
            format!("{age:.2}"),
            FontId::monospace(theme::FONT_SMALL - 1.0),
            theme::faint(),
        );
    }
    // Multiplier grid and labels.
    for value in [0.0_f32, 0.5, 1.0, 1.5, 2.0] {
        let y = y_of(value);
        let stroke = if (value - 1.0).abs() < 1.0e-4 {
            Stroke::new(1.0, theme::line_strong())
        } else {
            Stroke::new(1.0, theme::line_muted().gamma_multiply(0.6))
        };
        painter.hline(track.x_range(), y, stroke);
        painter.text(
            pos2(track.min.x - 5.0, y),
            Align2::RIGHT_CENTER,
            format!("{value:.1}"),
            FontId::monospace(theme::FONT_SMALL - 1.0),
            theme::faint(),
        );
    }

    // Curve sampled over age, and the ramp shading below it.
    let steps = (track.width() / 2.0).clamp(24.0, 480.0) as usize;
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
    let colour = if curve.enabled && !curve.is_empty() {
        theme::accent()
    } else {
        theme::muted().gamma_multiply(0.8)
    };
    if line.len() > 1 {
        painter.add(egui::Shape::line(line, Stroke::new(1.8, colour)));
    }

    // Double-click anywhere on the graph adds a point there.
    let track_response = ui.interact(
        track,
        ui.scope_id().with(("emitter_curve_track", kind)),
        Sense::click(),
    );
    if track_response.double_clicked()
        && let Some(pointer) = ui.ctx().pointer_latest_pos()
        && track.contains(pointer)
    {
        let age = age_of(pointer.x);
        let value = if curve.is_empty() {
            value_of(pointer.y)
        } else {
            curve.sample(age)
        };
        curve.enabled = true;
        curve.points.push(EmissionPoint::new(age, value));
        sort_curve_points(curve);
        changed = true;
    }

    // Points on top, draggable and removable with right-click.
    let count = curve.points.len();
    let mut remove: Option<usize> = None;
    for index in 0..count {
        let point = curve.points[index];
        let at = pos2(x_of(point.age), y_of(point.value));
        let selected = view.curve_emitter_selected == Some((kind, index));
        let radius = if selected { 5.5 } else { 4.5 };
        painter.circle_filled(at, radius, colour);
        painter.circle_stroke(at, radius, Stroke::new(1.0, theme::bg()));
        if selected {
            painter.circle_stroke(at, radius + 2.5, Stroke::new(1.2, theme::accent_deep()));
        }
        let (label_at, label_align) = if at.x > track.max.x - 78.0 {
            (pos2(at.x - 8.0, at.y - 7.0), Align2::RIGHT_BOTTOM)
        } else {
            (pos2(at.x + 8.0, at.y - 7.0), Align2::LEFT_BOTTOM)
        };
        painter.text(
            label_at,
            label_align,
            format!("{:.2}, {:.2}", point.age, point.value),
            FontId::monospace(10.0),
            if selected {
                theme::accent()
            } else {
                theme::muted()
            },
        );
        let hit = egui::Rect::from_center_size(at, vec2(16.0, 16.0));
        let response = ui.interact(
            hit,
            ui.scope_id().with(("emitter_curve_point", kind, index)),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            view.curve_emitter_selected = Some((kind, index));
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let age = age_of(pointer.x);
            let value = value_of(pointer.y);
            curve.points[index].age = age;
            curve.points[index].value = value;
            curve.enabled = true;
            view.curve_emitter_selected = Some((kind, index));
            changed = true;
        }
        response.context_menu(|ui| {
            ui.label(
                RichText::new(format!("Point {:.2}, {:.2}", point.age, point.value))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            ui.separator();
            if ui.button("Delete point").clicked() {
                remove = Some(index);
            }
        });
    }
    if let Some(index) = remove
        && index < curve.points.len()
    {
        curve.points.remove(index);
        view.curve_emitter_selected = None;
        changed = true;
    }
    changed
}

/// The curve rows of every keyed channel.
fn curves(ui: &mut Ui, timeline: &mut Timeline, frame: u32, view: &mut TimelineUi) -> bool {
    let mut changed = false;
    let paths = timeline.keyed_paths();
    if paths.is_empty() {
        ui.label(
            RichText::new("No keys yet. Use the diamond next to a timeline track, or Add key.")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        return false;
    }
    let (copy_now, paste_now) = ui.input(|input| {
        let held = (input.modifiers.ctrl || input.modifiers.command) && !input.modifiers.alt;
        (
            held && input.key_pressed(Key::C),
            held && input.key_pressed(Key::V),
        )
    });
    if ui.memory(|memory| memory.focused().is_none()) {
        if copy_now {
            copy_selected(timeline, view);
        }
        if paste_now && paste_at(timeline, frame, view) {
            changed = true;
        }
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Curves")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        let (start, span) = view.view_range(timeline);
        ui.label(
            RichText::new(format!("frames {:.0} to {:.0}", start, start + span))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        if icons::small_icon_button(ui, "zoom-in", 13.0, theme::muted(), "fit all keys in view")
            .clicked()
        {
            view.reset_view();
        }
    });
    ui.label(
        RichText::new(
            "Drag keys to change time and value · drag round Bezier handles · wheel zooms around the pointer, Shift+wheel pans · Ctrl+C copies the selected key, Ctrl+V pastes it at the playhead · right-click a row for copy, paste, add, delete, interpolation and fit view",
        )
        .size(theme::FONT_SMALL - 1.0)
        .color(theme::muted()),
    );
    ui.add_space(2.0);
    let (view_start, view_span) = view.view_range(timeline);
    let view_end = view_start + view_span;
    let mut edits: Vec<Edit> = Vec::new();
    egui::ScrollArea::vertical()
        .id_salt("openember_curve_rows")
        .auto_shrink([false, true])
        .max_height(HEIGHT - 44.0)
        .show(ui, |ui| {
            let width = ui.available_width().max(260.0);
            for path in &paths {
                let keys = timeline.keys_of(path);
                if keys.is_empty() {
                    continue;
                }
                // Vertical range from the keys and their handles, with air.
                let mut low = f32::MAX;
                let mut high = f32::MIN;
                for key in &keys {
                    low = low.min(key.value);
                    high = high.max(key.value);
                    let (hin, hout) = timeline.handles_of(path, key.frame);
                    for handle in [hin, hout] {
                        low = low.min(key.value + handle[1]);
                        high = high.max(key.value + handle[1]);
                    }
                }
                let pad = ((high - low).abs() * 0.18).max(0.05);
                let low = low - pad;
                let high = high + pad;
                let value_span = (high - low).max(1.0e-4);

                let (rect, row_response) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, theme::surface_2());
                painter.rect_stroke(
                    rect,
                    4.0,
                    Stroke::new(1.0, theme::line_muted()),
                    egui::StrokeKind::Inside,
                );
                let track = egui::Rect::from_min_max(
                    pos2(rect.min.x + 8.0, rect.min.y + 24.0),
                    pos2(rect.max.x - 8.0, rect.max.y - 8.0),
                );
                let x_of = |at: f32| track.min.x + (at - view_start) / view_span * track.width();
                let y_of = |value: f32| track.max.y - (value - low) / value_span * track.height();
                let frame_of = |x: f32| view_start + (x - track.min.x) / track.width() * view_span;
                let value_of = |y: f32| low + (track.max.y - y) / track.height() * value_span;

                // Row label and value range.
                painter.text(
                    pos2(rect.min.x + 8.0, rect.min.y + 12.0),
                    Align2::LEFT_CENTER,
                    crate::key_list::label_of(path),
                    FontId::proportional(theme::FONT_SMALL),
                    theme::text(),
                );
                painter.text(
                    pos2(rect.max.x - 8.0, rect.min.y + 12.0),
                    Align2::RIGHT_CENTER,
                    format!("{}  [{:.3} .. {:.3}]", path, low + pad, high - pad),
                    FontId::monospace(theme::FONT_SMALL - 1.0),
                    theme::faint(),
                );

                // Frame and value grid.
                let tick = crate::key_list::tick_step(track.width() / view_span.max(1.0));
                let mut at = (view_start / tick as f32).ceil() * tick as f32;
                while at <= view_end {
                    let x = x_of(at);
                    if x >= track.min.x && x <= track.max.x {
                        painter.vline(x, track.y_range(), Stroke::new(1.0, theme::line_muted()));
                    }
                    at += tick as f32;
                }
                for step in 0..=2 {
                    let value = low + value_span * step as f32 / 2.0;
                    let y = y_of(value);
                    painter.hline(
                        track.x_range(),
                        y,
                        Stroke::new(1.0, theme::line_muted().gamma_multiply(0.6)),
                    );
                }
                // The zero line when it is in range.
                if low < 0.0 && high > 0.0 {
                    painter.hline(
                        track.x_range(),
                        y_of(0.0),
                        Stroke::new(1.0, theme::line_strong()),
                    );
                }

                // The playhead.
                if (view_start..=view_end).contains(&(frame as f32)) {
                    painter.vline(
                        x_of(frame as f32),
                        track.y_range(),
                        Stroke::new(1.0, theme::accent().gamma_multiply(0.7)),
                    );
                }

                // The curve itself, sampled across the visible window.
                let steps = (track.width() / 2.0).clamp(16.0, 480.0) as usize;
                let mut line: Vec<egui::Pos2> = Vec::with_capacity(steps + 1);
                for index in 0..=steps {
                    let t = index as f32 / steps as f32;
                    let at = view_start + t * view_span;
                    if let Some(value) = timeline.value(path, at) {
                        line.push(pos2(x_of(at), y_of(value)));
                    }
                }
                if line.len() > 1 {
                    painter.add(egui::Shape::line(line, Stroke::new(1.6, theme::accent())));
                }

                // Bezier handles first, so the keys sit on top.
                for key in &keys {
                    if key.interpolation != Interpolation::Bezier {
                        continue;
                    }
                    let key_at = pos2(x_of(key.frame as f32), y_of(key.value));
                    let (hin, hout) = timeline.handles_of(path, key.frame);
                    let prev = keys
                        .iter()
                        .rev()
                        .find(|other| other.frame < key.frame)
                        .map(|other| other.frame)
                        .unwrap_or(timeline.start);
                    let next = keys
                        .iter()
                        .find(|other| other.frame > key.frame)
                        .map(|other| other.frame)
                        .unwrap_or(timeline.end);
                    for (out, handle) in [(false, hin), (true, hout)] {
                        let handle_at = pos2(
                            x_of(key.frame as f32 + handle[0]),
                            y_of(key.value + handle[1]),
                        );
                        painter.line_segment([key_at, handle_at], Stroke::new(1.0, theme::muted()));
                        painter.circle_filled(handle_at, 3.5, theme::accent_deep());
                        painter.circle_stroke(handle_at, 3.5, Stroke::new(1.0, theme::bg()));
                        let hit = egui::Rect::from_center_size(handle_at, vec2(13.0, 13.0));
                        let response = ui.interact(
                            hit,
                            ui.scope_id().with((
                                "openember_curve_handle",
                                path.as_str(),
                                key.frame,
                                out,
                            )),
                            Sense::drag(),
                        );
                        if response.dragged()
                            && let Some(pointer) = response.interact_pointer_pos()
                        {
                            let mut dx = (pointer.x - key_at.x) / track.width() * view_span;
                            let dy = -(pointer.y - key_at.y) / track.height() * value_span;
                            let step = timeline.snap_step() as f32;
                            if timeline.snap {
                                dx = (dx / step).round() * step;
                            }
                            // Handles keep their side of the key and stay inside
                            // the neighbouring key's frame.
                            let dx = if out {
                                dx.clamp(0.0, (next as f32 - key.frame as f32).max(0.0))
                            } else {
                                dx.clamp((prev as f32 - key.frame as f32).min(0.0), 0.0)
                            };
                            if timeline.set_handle(path, key.frame, out, [dx, dy]) {
                                changed = true;
                            }
                        }
                    }
                }

                // Keys as diamonds with their interpolation label.
                for key in &keys {
                    if !(view_start..=view_end).contains(&(key.frame as f32)) {
                        continue;
                    }
                    let at = pos2(x_of(key.frame as f32), y_of(key.value));
                    let chosen =
                        view.curve_selected
                            .as_ref()
                            .is_some_and(|(picked, picked_frame)| {
                                picked == path && *picked_frame == key.frame
                            });
                    let radius = if chosen { 5.0 } else { 4.0 };
                    let diamond = egui::Shape::convex_polygon(
                        vec![
                            pos2(at.x, at.y - radius),
                            pos2(at.x + radius, at.y),
                            pos2(at.x, at.y + radius),
                            pos2(at.x - radius, at.y),
                        ],
                        if chosen {
                            theme::accent()
                        } else {
                            theme::accent_deep()
                        },
                        Stroke::new(if chosen { 1.5 } else { 1.0 }, theme::bg()),
                    );
                    painter.add(diamond);
                    painter.text(
                        pos2(at.x + 7.0, at.y - 7.0),
                        Align2::LEFT_BOTTOM,
                        key.interpolation.label(),
                        FontId::proportional(10.0),
                        if chosen {
                            theme::accent()
                        } else {
                            theme::muted()
                        },
                    );
                    let hit = egui::Rect::from_center_size(at, vec2(15.0, 15.0));
                    let response = ui.interact(
                        hit,
                        ui.scope_id()
                            .with(("openember_curve_key", path.as_str(), key.frame)),
                        Sense::click_and_drag(),
                    );
                    if response.dragged()
                        && let Some(pointer) = response.interact_pointer_pos()
                    {
                        let new_frame = timeline.snap_frame(frame_of(pointer.x));
                        let value = value_of(pointer.y);
                        if timeline.move_key(path, key.frame, new_frame, value) {
                            view.curve_selected = Some((path.clone(), new_frame));
                            changed = true;
                        }
                    } else if response.clicked() || response.secondary_clicked() {
                        view.curve_selected = Some((path.clone(), key.frame));
                    }
                }

                // One right-click menu for the row: add key, delete key, set
                // interpolation and fit view.
                let selected_here = view
                    .curve_selected
                    .clone()
                    .filter(|(picked, picked_frame)| {
                        picked == path && timeline.has_key_at(path, *picked_frame)
                    });
                row_response.context_menu(|ui| {
                    let pointer = ui
                        .ctx()
                        .pointer_latest_pos()
                        .unwrap_or_else(|| track.center());
                    let add_frame = timeline.snap_frame(frame_of(pointer.x));
                    let add_value = value_of(pointer.y);
                    ui.label(
                        RichText::new(crate::key_list::label_of(path))
                            .strong()
                            .color(theme::text()),
                    );
                    ui.separator();
                    if ui.button("Add key here").clicked() {
                        edits.push(Edit::Add {
                            path: path.clone(),
                            frame: add_frame,
                            value: add_value,
                        });
                    }
                    if ui.button("Add key at playhead").clicked() {
                        let value = timeline.value(path, frame as f32).unwrap_or(add_value);
                        edits.push(Edit::Add {
                            path: path.clone(),
                            frame,
                            value,
                        });
                    }
                    let paste_frame = timeline.snap_frame(frame as f32);
                    let has_clip = view.curve_clip.is_some();
                    if ui
                        .add_enabled(
                            has_clip,
                            egui::Button::new(format!("Paste at frame {paste_frame}  (Ctrl+V)")),
                        )
                        .clicked()
                    {
                        edits.push(Edit::Paste { frame: paste_frame });
                    }
                    if let Some((_, picked_frame)) = selected_here.clone() {
                        if ui.button("Copy key  (Ctrl+C)").clicked() {
                            edits.push(Edit::Copy {
                                path: path.clone(),
                                frame: picked_frame,
                            });
                        }
                        if ui.button("Delete key").clicked() {
                            edits.push(Edit::Delete {
                                path: path.clone(),
                                frame: picked_frame,
                            });
                        }
                        ui.menu_button("Set interpolation", |ui| {
                            let current = timeline
                                .keys
                                .iter()
                                .find(|key| key.path == *path && key.frame == picked_frame)
                                .map(|key| key.interpolation)
                                .unwrap_or_default();
                            for kind in Interpolation::ALL {
                                if ui.selectable_label(current == kind, kind.label()).clicked() {
                                    edits.push(Edit::Interp {
                                        path: path.clone(),
                                        frame: picked_frame,
                                        kind,
                                    });
                                    ui.close();
                                }
                            }
                        });
                        if ui.button("Reset Bezier handles").clicked() {
                            edits.push(Edit::ResetHandles {
                                path: path.clone(),
                                frame: picked_frame,
                            });
                        }
                    } else {
                        ui.add_enabled(false, egui::Button::new("Delete key"))
                            .on_disabled_hover_text("click a key first");
                    }
                    ui.separator();
                    if ui.button("Fit view").clicked() {
                        edits.push(Edit::Fit);
                    }
                });
            }
        });

    // Apply the menu edits after the rows are drawn.
    for edit in edits {
        match edit {
            Edit::Add { path, frame, value } => {
                timeline.set_key(&path, frame, value);
                view.curve_selected = Some((path, frame));
                changed = true;
            }
            Edit::Delete { path, frame } => {
                if timeline.remove_key(&path, frame) {
                    view.curve_selected = None;
                    changed = true;
                }
            }
            Edit::Interp { path, frame, kind } => {
                if timeline.set_interpolation(&path, frame, kind) {
                    changed = true;
                }
            }
            Edit::ResetHandles { path, frame } => {
                timeline.set_handle(&path, frame, false, [0.0, 0.0]);
                timeline.set_handle(&path, frame, true, [0.0, 0.0]);
                changed = true;
            }
            Edit::Copy { path, frame } => {
                if let Some(key) = timeline
                    .keys_of(&path)
                    .into_iter()
                    .find(|key| key.frame == frame)
                {
                    view.curve_clip = Some((path, key));
                }
            }
            Edit::Paste { frame } => {
                if paste_at(timeline, frame, view) {
                    changed = true;
                }
            }
            Edit::Fit => view.reset_view(),
        }
    }

    // Wheel zoom and pan over the curve area.
    if ui.rect_contains_pointer(ui.max_rect()) {
        let (scroll, zoom_held, shift_held, pointer) = ui.input(|input| {
            (
                input.smooth_scroll_delta,
                input.modifiers.ctrl || input.modifiers.command,
                input.modifiers.shift,
                input.pointer.hover_pos(),
            )
        });
        if let Some(pointer) = pointer {
            let rect = ui.max_rect();
            let t = ((pointer.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            let anchor = view_start + t * view_span;
            if scroll.y != 0.0 && (zoom_held || !shift_held) {
                view.zoom_at(timeline, anchor, (scroll.y * 0.006).exp());
            } else if shift_held || scroll.x.abs() > 0.01 {
                let delta = if scroll.x.abs() > 0.01 {
                    scroll.x
                } else {
                    -scroll.y
                };
                let ppf = rect.width() / view_span.max(1.0);
                view.pan_by(timeline, -delta / ppf.max(0.01));
            }
        }
    }
    changed
}

/// Copies the selected key into the curve clipboard.
pub fn copy_selected(timeline: &Timeline, view: &mut TimelineUi) -> bool {
    let Some((path, frame)) = view.curve_selected.clone() else {
        return false;
    };
    let Some(key) = timeline
        .keys_of(&path)
        .into_iter()
        .find(|key| key.frame == frame)
    else {
        return false;
    };
    view.curve_clip = Some((path, key));
    true
}

/// Pastes the copied key at `frame` on its own path. A key already on that
/// frame is replaced, the same as in the web build. `frame` is snapped with
/// the timeline snap step.
pub fn paste_at(timeline: &mut Timeline, frame: u32, view: &mut TimelineUi) -> bool {
    let Some((path, key)) = view.curve_clip.clone() else {
        return false;
    };
    let at = timeline.snap_frame(frame as f32);
    timeline.set_key(&path, at, key.value);
    timeline.set_interpolation(&path, at, key.interpolation);
    timeline.set_handle(&path, at, false, key.handle_in);
    timeline.set_handle(&path, at, true, key.handle_out);
    view.curve_selected = Some((path, at));
    true
}

/// The keys of one channel as a compact one-line list, for tests and callers
/// that do not draw the rows.
#[allow(dead_code)]
pub fn channel_line(path: &str, keys: &[TimelineKey]) -> String {
    let mut text = format!("{path}:");
    for key in keys {
        text.push_str(&format!(
            " {}={:.3}({})",
            key.frame,
            key.value,
            key.interpolation.label()
        ));
    }
    text
}

/// Handles the Delete and Escape keys while the curve editor is open.
#[allow(dead_code)]
pub fn editor_keys(ui: &Ui) -> bool {
    ui.input(|input| input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emitter_curve_tools_ship_empty_clipboard_and_work_on_graph_curves() {
        use openember_graph::{EmissionPoint, EmissionPreset};

        let view = crate::timeline_bar::TimelineUi::default();
        assert!(view.curve_emitter_clip.iter().all(Option::is_none));

        // Copy both puts the paired curves into the clipboard slot; pasting
        // overwrites the target with independent copies.
        let mut clip = [None, None];
        let source = EmissionPreset::curve(EmissionPreset::Pulse);
        clip[1] = Some(source.clone());
        let mut target = openember_graph::EmissionCurve::default();
        if let Some(copied) = clip[1].clone() {
            target = copied;
            target.enabled = true;
        }
        assert!(target.enabled);
        assert_eq!(target.points.len(), source.points.len());
        assert_eq!(target.sample(0.5), 1.0);

        let mut mirrored = target.clone();
        mirrored.mirror();
        assert_eq!(mirrored.sample(0.0), 2.0, "pulse end mirrors to 2");
        assert_eq!(mirrored.sample(0.5), 1.0);

        let mut reversed = target;
        reversed.reverse();
        assert_eq!(reversed.points.first(), Some(&EmissionPoint::new(0.0, 0.0)));
        assert_eq!(reversed.sample(0.25), 0.5);
        assert!(reversed.enabled, "reverse keeps the curve enabled");
    }

    #[test]
    fn emitter_curve_editor_draws_both_curves_and_sorts_points() {
        use openember_graph::{
            EmitterParams, Graph, NodeKind, Pin, PinKind, PinRef, SimulationParams,
        };
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        let emitter = graph
            .add_node(NodeKind::Emitter(EmitterParams {
                density_curve: EmissionCurve {
                    enabled: true,
                    points: vec![EmissionPoint::new(0.0, 0.2), EmissionPoint::new(1.0, 1.0)],
                },
                temperature_curve: EmissionCurve {
                    enabled: true,
                    points: vec![
                        EmissionPoint::new(0.0, 0.3),
                        EmissionPoint::new(0.5, 1.0),
                        EmissionPoint::new(1.0, 0.1),
                    ],
                },
                ..EmitterParams::default()
            }))
            .expect("emitter");
        graph
            .add_link(
                PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .expect("link");
        let mut document = Document::new("curves", graph);
        let mut view = TimelineUi {
            curve_emitter: Some(emitter.0),
            curve_emitter_mode: true,
            curve_emitter_selected: Some((0, 1)),
            ..TimelineUi::default()
        };
        let mut open = true;
        let context = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(1440.0, 900.0),
                )),
                ..egui::RawInput::default()
            };
            let mut result = context.run_ui(input, |ui| {
                assert!(
                    !window(ui, &mut open, &mut document, 0, &mut view, Some(emitter)),
                    "an idle frame edits nothing"
                );
            });
            result.textures_delta.clear();
        }
        assert!(open);
        let NodeKind::Emitter(params) = &document.graph.node(emitter).expect("node").kind else {
            panic!("emitter kind");
        };
        assert_eq!(params.density_curve.points.len(), 2);
        assert_eq!(params.temperature_curve.points.len(), 3);
        let mut curve = EmissionCurve {
            enabled: true,
            points: vec![
                EmissionPoint::new(0.8, 0.4),
                EmissionPoint::new(0.2, 0.9),
                EmissionPoint::new(0.5, 0.6),
            ],
        };
        sort_curve_points(&mut curve);
        let ages: Vec<f32> = curve.points.iter().map(|point| point.age).collect();
        assert_eq!(ages, vec![0.2, 0.5, 0.8]);
    }

    #[test]
    fn a_channel_line_lists_its_keys_and_interpolation() {
        let mut timeline = Timeline::default();
        timeline.set_key("sim.buoyancy", 0, 1.0);
        timeline.set_key("sim.buoyancy", 30, 2.0);
        timeline.set_interpolation("sim.buoyancy", 0, Interpolation::Bezier);
        let keys = timeline.keys_of("sim.buoyancy");
        let line = channel_line("sim.buoyancy", &keys);
        assert!(line.contains("0=1.000(bezier)"));
        assert!(line.contains("30=2.000(linear)"));
    }

    #[test]
    fn copy_and_paste_keep_value_interpolation_and_handles() {
        let mut timeline = Timeline::default();
        timeline.set_key("sim.buoyancy", 0, 1.5);
        timeline.set_interpolation("sim.buoyancy", 0, Interpolation::Bezier);
        timeline.set_handle("sim.buoyancy", 0, false, [-4.0, 0.5]);
        timeline.set_handle("sim.buoyancy", 0, true, [6.0, -0.25]);
        let mut view = TimelineUi::default();
        assert!(!copy_selected(&timeline, &mut view), "nothing selected");
        view.curve_selected = Some(("sim.buoyancy".to_string(), 0));
        assert!(copy_selected(&timeline, &mut view));
        assert!(paste_at(&mut timeline, 30, &mut view));
        let pasted = timeline
            .keys_of("sim.buoyancy")
            .into_iter()
            .find(|key| key.frame == 30)
            .expect("the pasted key");
        assert!(
            (pasted.value - 1.5).abs() < 1.0e-6,
            "value {}",
            pasted.value
        );
        assert_eq!(pasted.interpolation, Interpolation::Bezier);
        assert_eq!(pasted.handle_in, [-4.0, 0.5]);
        assert_eq!(pasted.handle_out, [6.0, -0.25]);
        assert_eq!(view.curve_selected, Some(("sim.buoyancy".to_string(), 30)));
        // Pasting on a frame that already has a key replaces it, one key only.
        timeline.set_key("sim.buoyancy", 30, 9.0);
        assert!(paste_at(&mut timeline, 30, &mut view));
        let keys = timeline.keys_of("sim.buoyancy");
        assert_eq!(keys.iter().filter(|key| key.frame == 30).count(), 1);
        let replaced = keys.iter().find(|key| key.frame == 30).unwrap();
        assert!((replaced.value - 1.5).abs() < 1.0e-6);
        // Without a copied key, paste does nothing.
        let mut empty = TimelineUi::default();
        let mut other = Timeline::default();
        assert!(!paste_at(&mut other, 10, &mut empty));
        assert!(other.keys.is_empty());
    }
}
