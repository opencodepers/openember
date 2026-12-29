//! The timeline panel: transport, one lane per animated parameter, keys, a
//! ruler and the playhead, with snapping, a loop area, zoom and pan.
//!
//! The panel is one Primer surface with light and dark tokens. Every button is
//! a real Octicon from `openember_ui::icons`; there are no typed glyphs.

use std::collections::BTreeSet;

use egui::{Align2, FontId, Key, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use openember_graph::Timeline;
use openember_ui::{icons, theme};

/// Width of the parameter tree on the left of the editor.
const TREE_WIDTH: f32 = 252.0;
/// Height of the numbers ruler along the bottom.
const RULER_HEIGHT: f32 = 22.0;
/// Height of one parameter row and its lane.
const ROW_HEIGHT: f32 = 22.0;

/// State the editor keeps between frames.
pub struct TimelineUi {
    /// True while the curve editor window is open.
    pub curve_open: bool,
    /// Frame a scrub is solving towards, shown on the bar.
    pub scrubbing: Option<u32>,
    /// Seconds the last seek took, when it was slow.
    pub last_seek: Option<f32>,
    /// True when the clock shows seconds instead of frames, which Shift+F
    /// switches.
    pub show_seconds: bool,
    /// Groups of the parameter tree the user closed.
    pub collapsed: BTreeSet<String>,
    /// The parameter row the user picked.
    pub selected: Option<String>,
    /// Points per frame of the scrub track, which the key list follows.
    pub pixels_per_frame: f32,
    /// Horizontal zoom of the timeline and the curve editor: 1 shows the whole
    /// range, larger values show a shorter window.
    pub zoom: f32,
    /// Left edge of the visible window in frames from the range start.
    pub pan: f32,
    /// The key the curve editor has selected: (path, frame).
    pub curve_selected: Option<(String, u32)>,
    /// A key copied with Ctrl+C in the curve editor: (path, key).
    pub curve_clip: Option<(String, openember_graph::Key)>,
    /// Emitter node whose emission curves the curve editor is showing.
    pub curve_emitter: Option<u64>,
    /// True while the curve editor shows an emitter's emission curves instead
    /// of the timeline's keyed channels.
    pub curve_emitter_mode: bool,
    /// The emission curve point the editor has selected: (kind, index). Kind 0
    /// is density and kind 1 is temperature.
    pub curve_emitter_selected: Option<(u8, usize)>,
    /// Copied emission curves for pasting into another emitter: index 0 is
    /// density and index 1 is temperature.
    pub curve_emitter_clip: [Option<openember_graph::EmissionCurve>; 2],
}

impl Default for TimelineUi {
    fn default() -> Self {
        Self {
            curve_open: false,
            scrubbing: None,
            last_seek: None,
            show_seconds: false,
            collapsed: BTreeSet::new(),
            selected: None,
            pixels_per_frame: 1.0,
            zoom: 1.0,
            pan: 0.0,
            curve_selected: None,
            curve_clip: None,
            curve_emitter: None,
            curve_emitter_mode: false,
            curve_emitter_selected: None,
            curve_emitter_clip: [None, None],
        }
    }
}

impl TimelineUi {
    /// The visible frame window as (first frame, span in frames).
    pub fn view_range(&self, timeline: &Timeline) -> (f32, f32) {
        let total = timeline.end.saturating_sub(timeline.start).max(1) as f32;
        let zoom = self.zoom.clamp(1.0, 200.0);
        let visible = (total / zoom).max(2.0).min(total);
        let pan = self.pan.clamp(0.0, (total - visible).max(0.0));
        (timeline.start as f32 + pan, visible)
    }

    /// Keeps zoom and pan inside what the range allows.
    pub fn clamp_view(&mut self, timeline: &Timeline) {
        let total = timeline.end.saturating_sub(timeline.start).max(1) as f32;
        self.zoom = self.zoom.clamp(1.0, 200.0);
        let visible = (total / self.zoom).max(2.0).min(total);
        self.pan = self.pan.clamp(0.0, (total - visible).max(0.0));
    }

    /// Shows the whole range again.
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = 0.0;
    }

    /// Fits the given key frames in view with a little air on each side.
    pub fn fit_frames(&mut self, timeline: &Timeline, frames: &[u32]) {
        if frames.is_empty() {
            self.reset_view();
            return;
        }
        let lo = *frames.iter().min().unwrap_or(&timeline.start) as f32;
        let hi = *frames.iter().max().unwrap_or(&timeline.end) as f32;
        let margin = ((hi - lo) * 0.08).max(1.0);
        let first = (lo - margin).max(timeline.start as f32);
        let last = (hi + margin).min(timeline.end as f32);
        let total = timeline.end.saturating_sub(timeline.start).max(1) as f32;
        let span = (last - first).max(2.0).min(total);
        self.zoom = (total / span).clamp(1.0, 200.0);
        self.pan = (first - timeline.start as f32).clamp(0.0, (total - span).max(0.0));
    }

    /// Zooms by `factor` around a frame, which stays under the pointer.
    pub fn zoom_at(&mut self, timeline: &Timeline, anchor: f32, factor: f32) {
        let (start, span) = self.view_range(timeline);
        let total = timeline.end.saturating_sub(timeline.start).max(1) as f32;
        let fraction = ((anchor - start) / span.max(1.0e-4)).clamp(0.0, 1.0);
        let zoom = (self.zoom * factor).clamp(1.0, 200.0);
        let visible = (total / zoom).max(2.0).min(total);
        let new_start = anchor - fraction * visible;
        self.zoom = zoom;
        self.pan = (new_start - timeline.start as f32).clamp(0.0, (total - visible).max(0.0));
    }

    /// Moves the visible window by `frames`, clamped to the range.
    pub fn pan_by(&mut self, timeline: &Timeline, frames: f32) {
        self.pan += frames;
        self.clamp_view(timeline);
    }
}

/// One thing the user asked the timeline to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Start playing.
    Play,
    /// Stop playing.
    Pause,
    /// Move by whole frames.
    Step(i32),
    /// Jump to the first frame.
    Start,
    /// Jump to the last frame.
    End,
    /// Move to one frame.
    Seek(u32),
    /// Jump to the previous key.
    PrevKey,
    /// Jump to the next key.
    NextKey,
    /// Turn looping on or off.
    Loop(bool),
    /// Open or close the curve editor.
    Curve,
    /// Fill the window with the editor.
    Maximize,
    /// Add a key on this path at the current frame.
    AddKey(String),
    /// Remove the key on this frame and path.
    RemoveKey(String, u32),
    /// Add a full 360 degree orbit over the selected range.
    Turntable,
    /// A key or timeline field changed directly, so the values need applying.
    Changed,
}

/// What the scrub track marks besides the playhead.
pub struct Rail<'a> {
    /// Keyed paths of the selected node, or empty for every key in the scene.
    pub selected: &'a [&'static str],
    /// MIDI notes as (start frame, end frame, channel).
    pub notes: &'a [(u32, u32, u8)],
}

/// Draws the editor inside `rect` and returns what the user asked for.
#[allow(clippy::too_many_arguments)]
pub fn editor(
    ui: &mut Ui,
    rect: Rect,
    timeline: &mut Timeline,
    frame: u64,
    playing: bool,
    state: &mut TimelineUi,
    groups: &[(String, Vec<&'static str>)],
    rail: Rail<'_>,
    keys: &crate::shortcuts::KeyMap,
) -> Vec<Action> {
    use crate::shortcuts::{Command, tip};
    let mut actions = Vec::new();
    if rect.width() < 4.0 || rect.height() < 4.0 {
        return actions;
    }
    state.clamp_view(timeline);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);

    // The transport row: Octicon buttons, the clock and the loop toggle.
    child.horizontal(|ui| {
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.x = 2.0;
        if transport_button(
            ui,
            "screen-full",
            false,
            false,
            "fill the window with the timeline",
        )
        .clicked()
        {
            actions.push(Action::Maximize);
        }
        if transport_button(
            ui,
            "chevron-left",
            false,
            false,
            &tip(keys, Command::ScrubStart, "jump to the start"),
        )
        .clicked()
        {
            actions.push(Action::Start);
        }
        let prev_key_tip = tip(keys, Command::PrevKey, "jump to the previous key");
        if transport_button(ui, "diamond", false, false, &prev_key_tip).clicked() {
            actions.push(Action::PrevKey);
        }
        let back_tip = format!(
            "{} · or Arrow Left for the previous key",
            tip(keys, Command::NextFrame, "step one frame")
        );
        if transport_button(ui, "arrow-left", false, false, &back_tip).clicked() {
            actions.push(Action::Step(-1));
        }
        let (icon, tip_text) = if playing {
            ("pause", tip(keys, Command::PlayPause, "pause playback"))
        } else {
            ("play", tip(keys, Command::PlayPause, "play the timeline"))
        };
        if transport_button(ui, icon, true, true, &tip_text).clicked() {
            actions.push(if playing { Action::Pause } else { Action::Play });
        }
        if transport_button(
            ui,
            "arrow-right",
            false,
            false,
            &tip(keys, Command::NextFrame, "step one frame"),
        )
        .clicked()
        {
            actions.push(Action::Step(1));
        }
        let next_key_tip = tip(keys, Command::NextKey, "jump to the next key");
        if transport_button(ui, "diamond", false, false, &next_key_tip).clicked() {
            actions.push(Action::NextKey);
        }
        if transport_button(
            ui,
            "chevron-right",
            false,
            false,
            &tip(keys, Command::ScrubEnd, "jump to the end"),
        )
        .clicked()
        {
            actions.push(Action::End);
        }
        ui.add_space(6.0);
        let loop_tip = tip(keys, Command::Loop, "loop the timeline");
        if transport_button(ui, "sync", timeline.looping, false, &loop_tip).clicked() {
            actions.push(Action::Loop(!timeline.looping));
        }
        ui.add_space(4.0);
        let fps = timeline.fps.max(1) as f32;
        let clock = if state.show_seconds {
            format!(
                "frame {} · {:.2} s / {:.2} s",
                frame,
                frame as f32 / fps,
                timeline.frame_count() as f32 / fps
            )
        } else {
            format!(
                "frame {} / {} · {:.2} s / {:.2} s",
                frame,
                timeline.end,
                frame as f32 / fps,
                timeline.end as f32 / fps
            )
        };
        icons::paint_icon(
            ui.ctx(),
            ui.painter(),
            "clock",
            Rect::from_center_size(
                pos2(ui.cursor().left() + 8.0, ui.cursor().top() + 13.0),
                vec2(12.0, 12.0),
            ),
            theme::muted(),
        );
        ui.add_space(16.0);
        ui.label(
            RichText::new(clock)
                .size(theme::FONT_SMALL)
                .color(theme::text()),
        )
        .on_hover_text(tip(keys, Command::FramesSeconds, "frames or seconds"));
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("{} fps", timeline.fps))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("{} frames", timeline.frame_count()))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(6.0);
            let curve_tip = tip(keys, Command::CurveEditor, "open the curve editor");
            if labeled_toggle(ui, "graph", "Curve editor", state.curve_open, &curve_tip).clicked() {
                actions.push(Action::Curve);
            }
            ui.add_space(4.0);
            let turntable_tip = "add a full 360 orbit over the selected duration";
            if labeled_toggle(ui, "sync", "Turntable", false, turntable_tip).clicked() {
                actions.push(Action::Turntable);
            }
            if let Some(target) = state.scrubbing {
                ui.label(
                    RichText::new(format!("solving to frame {target}"))
                        .size(theme::FONT_SMALL)
                        .color(theme::accent()),
                );
            } else if let Some(seconds) = state.last_seek {
                ui.label(
                    RichText::new(format!("last scrub {seconds:.1}s"))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
            }
        });
    });

    // The view row: snapping, fit, zoom, pan and the loop markers, all on
    // controls::toolbar. It drops labels to icons, then moves items into the
    // overflow button by priority, so no control is ever clipped. The loop
    // range keeps a reserved width on the right.
    child.add_space(openember_ui::design_tokens::tier3::toolbar::ROW_GAP);
    let row_h = openember_ui::primitives::toolbar_h();
    let (row, _) = child.allocate_exact_size(
        vec2(child.available_width().max(1.0), row_h),
        Sense::hover(),
    );
    let gap = openember_ui::primitives::density_gap();
    let loop_font = egui::FontId::proportional(openember_ui::design_tokens::tier1::FONT_75.0);
    let loop_w = child
        .painter()
        .layout_no_wrap("loop 000–000".to_owned(), loop_font, egui::Color32::WHITE)
        .size()
        .x
        + gap * 2.0;
    let tools_rect = egui::Rect::from_min_max(
        row.min,
        egui::pos2((row.max.x - loop_w).max(row.min.x), row.max.y),
    );
    let snap_cell = std::cell::Cell::new(timeline.snap_step as f32);
    let items = [
        openember_ui::controls::ToolbarItem {
            label: "Snap step",
            icon: "pin",
            tip: "snap key and loop drags to frames (on by default)",
            priority: 9,
            enabled: timeline.snap,
            number: Some(&snap_cell),
            number_range: (1.0, 500.0),
            number_suffix: " f",
        },
        openember_ui::controls::ToolbarItem::plain(
            "Fit keys",
            "zoom-in",
            "fit the keyed frames of the selection in view",
            8,
        ),
        openember_ui::controls::ToolbarItem::plain(
            "Reset zoom",
            "undo",
            "show the whole range again",
            7,
        ),
        openember_ui::controls::ToolbarItem::plain(
            "Zoom out",
            "zoom-out",
            "zoom the timeline out",
            5,
        ),
        openember_ui::controls::ToolbarItem::plain("Zoom in", "zoom-in", "zoom the timeline in", 5),
        openember_ui::controls::ToolbarItem::plain(
            "Pan left",
            "chevron-left",
            "pan the timeline left",
            4,
        ),
        openember_ui::controls::ToolbarItem::plain(
            "Pan right",
            "chevron-right",
            "pan the timeline right",
            4,
        ),
        openember_ui::controls::ToolbarItem::plain(
            "Loop in",
            "diamond",
            "set the loop in mark to the current frame",
            6,
        ),
        openember_ui::controls::ToolbarItem::plain(
            "Loop out",
            "diamond",
            "set the loop out mark to the current frame",
            6,
        ),
    ];
    let chosen;
    {
        let mut tools = child.new_child(
            egui::UiBuilder::new()
                .max_rect(tools_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        tools.set_clip_rect(tools_rect);
        chosen =
            openember_ui::controls::toolbar(&mut tools, &items, &mut |_| {}, "more timeline tools");
    }
    let stepped = snap_cell.get().round().max(1.0) as u32;
    if stepped != timeline.snap_step {
        timeline.snap_step = stepped;
        actions.push(Action::Changed);
    }
    if let Some(index) = chosen {
        let (lo, hi) = timeline.loop_range();
        match index {
            0 => {
                timeline.snap = !timeline.snap;
                actions.push(Action::Changed);
            }
            1 => {
                let fit_frames = if rail.selected.is_empty() {
                    timeline
                        .keys
                        .iter()
                        .map(|key| key.frame)
                        .collect::<Vec<_>>()
                } else {
                    rail.selected
                        .iter()
                        .flat_map(|path| key_frames(timeline, path))
                        .collect::<Vec<_>>()
                };
                state.fit_frames(timeline, &fit_frames);
            }
            2 => state.reset_view(),
            3 => {
                let (vs, vsp) = state.view_range(timeline);
                state.zoom_at(timeline, vs + vsp * 0.5, 1.0 / 1.25);
            }
            4 => {
                let (vs, vsp) = state.view_range(timeline);
                state.zoom_at(timeline, vs + vsp * 0.5, 1.25);
            }
            5 => {
                let (_, vsp) = state.view_range(timeline);
                state.pan_by(timeline, -vsp * 0.25);
            }
            6 => {
                let (_, vsp) = state.view_range(timeline);
                state.pan_by(timeline, vsp * 0.25);
            }
            7 => {
                let target = frame as u32;
                timeline.set_loop_area(Some(target.min(hi)), timeline.loop_out);
                actions.push(Action::Changed);
            }
            8 => {
                let target = frame as u32;
                timeline.set_loop_area(timeline.loop_in, Some(target.max(lo)));
                actions.push(Action::Changed);
            }
            _ => {}
        }
    }
    // Reserved right cluster: the clear button (when marks are set) and the
    // loop range text, in fixed-width cells so they never move the toolbar.
    let right_rect = egui::Rect::from_min_max(
        egui::pos2((row.max.x - loop_w).max(row.min.x), row.min.y),
        row.max,
    );
    {
        let mut right = child.new_child(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        let (lo, hi) = timeline.loop_range();
        right.label(
            RichText::new(format!("loop {lo}–{hi}"))
                .size(theme::FONT_SMALL - 1.0)
                .color(if timeline.looping {
                    theme::accent()
                } else {
                    theme::muted()
                }),
        );
        if (timeline.loop_in.is_some() || timeline.loop_out.is_some())
            && icons::small_icon_button(
                &mut right,
                "x",
                12.0,
                theme::muted(),
                "clear the loop area",
            )
            .clicked()
        {
            timeline.loop_in = None;
            timeline.loop_out = None;
            actions.push(Action::Changed);
        }
    }
    child.add_space(4.0);

    // The body: the parameter tree on the left, lanes on the right.
    let body = child.available_rect_before_wrap();
    if body.width() < 60.0 || body.height() < ROW_HEIGHT + RULER_HEIGHT {
        return actions;
    }
    let tree_width = TREE_WIDTH.min(body.width() * 0.42);
    let track_min = body.min.x + tree_width;
    let track_width = (body.max.x - track_min).max(1.0);

    let (view_start, view_span) = state.view_range(timeline);
    let view_end = view_start + view_span;
    state.pixels_per_frame = track_width / view_span.max(1.0);
    crate::key_list::publish(
        child.ctx(),
        rail.selected,
        state.pixels_per_frame,
        view_start,
    );
    for request in crate::key_list::take(child.ctx()) {
        match request {
            crate::key_list::Request::Seek(target) => actions.push(Action::Seek(target)),
            crate::key_list::Request::Remove { path, frame } => {
                crate::key_list::remove(timeline, &path, frame);
                actions.push(Action::Changed);
            }
        }
    }

    let x_of = |value: f32| track_min + (value - view_start) / view_span * track_width;
    let head = x_of(frame as f32);
    let tick = tick_step(view_span, track_width);

    let body_painter = child.painter_at(body);
    body_painter.rect_filled(body, 0.0, theme::surface_2());
    let ruler_rect = Rect::from_min_max(pos2(track_min, body.max.y - RULER_HEIGHT), body.max);
    body_painter.rect_filled(ruler_rect, 0.0, theme::surface_3());
    body_painter.hline(
        ruler_rect.x_range(),
        ruler_rect.min.y,
        Stroke::new(1.0, theme::line()),
    );

    // Lanes scroll vertically while the ruler and the playhead stay put.
    let mut lane_area = child.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                body.min,
                pos2(body.max.x, ruler_rect.min.y),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    lane_area.set_clip_rect(Rect::from_min_max(
        body.min,
        pos2(body.max.x, ruler_rect.min.y),
    ));
    let row_width = body.width();
    egui::ScrollArea::vertical()
        .id_salt("openember_timeline_lanes")
        .auto_shrink([false, false])
        .show(&mut lane_area, |ui| {
            if groups.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("no animated parameters yet")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                return;
            }
            let mut stripe = false;
            for (group_name, paths) in groups {
                let open = !state.collapsed.contains(group_name);
                let (row, response) =
                    ui.allocate_exact_size(vec2(row_width, ROW_HEIGHT), Sense::click());
                let painter = ui.painter_at(row);
                painter.rect_filled(row, 0.0, theme::surface());
                painter.hline(
                    row.x_range(),
                    row.max.y,
                    Stroke::new(1.0, theme::line_muted()),
                );
                let chevron = if open {
                    "chevron-down"
                } else {
                    "chevron-right"
                };
                icons::paint_icon(
                    ui.ctx(),
                    &painter,
                    chevron,
                    Rect::from_center_size(
                        pos2(row.min.x + 12.0, row.center().y),
                        vec2(12.0, 12.0),
                    ),
                    theme::muted(),
                );
                let count: usize = paths
                    .iter()
                    .map(|path| key_frames(timeline, path).len())
                    .sum();
                painter.text(
                    pos2(row.min.x + 24.0, row.center().y),
                    Align2::LEFT_CENTER,
                    group_name.to_uppercase(),
                    FontId::proportional(theme::FONT_SMALL - 1.0),
                    theme::muted(),
                );
                painter.text(
                    pos2(track_min - 10.0, row.center().y),
                    Align2::RIGHT_CENTER,
                    format!("{count}"),
                    FontId::proportional(theme::FONT_SMALL - 1.5),
                    theme::faint(),
                );
                if response
                    .on_hover_text("show or hide this group's tracks")
                    .clicked()
                {
                    if open {
                        state.collapsed.insert(group_name.clone());
                    } else {
                        state.collapsed.remove(group_name);
                    }
                }
                if !open {
                    continue;
                }
                for path in paths {
                    let last = path.rsplit('.').next().unwrap_or(path);
                    let picked = state.selected.as_deref() == Some(*path);
                    let (row, response) = ui
                        .allocate_exact_size(vec2(row_width, ROW_HEIGHT), Sense::click_and_drag());
                    let painter = ui.painter_at(row);
                    let lane = Rect::from_min_max(
                        pos2(track_min, row.min.y + 1.0),
                        pos2(row.max.x, row.max.y - 1.0),
                    );
                    let fill = if picked {
                        theme::accent_muted()
                    } else if stripe {
                        theme::surface_3()
                    } else {
                        theme::surface_2()
                    };
                    painter.rect_filled(lane, 0.0, fill);
                    let label_colour = if picked {
                        theme::accent()
                    } else {
                        theme::text()
                    };
                    painter.text(
                        pos2(row.min.x + 24.0, row.center().y),
                        Align2::LEFT_CENTER,
                        label_for(path, last),
                        FontId::proportional(theme::FONT_SMALL),
                        label_colour,
                    );
                    let raw_count = key_frames(timeline, path).len();
                    painter.text(
                        pos2(track_min - 28.0, row.center().y),
                        Align2::RIGHT_CENTER,
                        format!("{raw_count}"),
                        FontId::proportional(theme::FONT_SMALL - 1.5),
                        theme::faint(),
                    );

                    // Vertical frame grid, kept faint so the keys read first.
                    let mut grid = (view_start / tick as f32).ceil() * tick as f32;
                    while grid <= view_end {
                        painter.vline(
                            x_of(grid),
                            lane.y_range(),
                            Stroke::new(1.0, theme::line_muted()),
                        );
                        grid += tick as f32;
                    }
                    for key_frame_value in key_frames(timeline, path) {
                        if !(view_start..=view_end).contains(&(key_frame_value as f32)) {
                            continue;
                        }
                        let key_rect = Rect::from_center_size(
                            pos2(x_of(key_frame_value as f32), row.center().y),
                            vec2(11.0, 11.0),
                        );
                        icons::paint_icon(
                            ui.ctx(),
                            &painter,
                            "diamond",
                            key_rect,
                            if picked {
                                theme::accent()
                            } else {
                                theme::accent_deep()
                            },
                        );
                    }
                    let key_here = has_key(timeline, path, frame as u32);
                    let button_rect = Rect::from_center_size(
                        pos2(track_min - 12.0, row.center().y),
                        vec2(18.0, 18.0),
                    );
                    let button = ui.interact(
                        button_rect,
                        ui.scope_id()
                            .with(("openember_timeline_key", *path, frame as u32)),
                        Sense::click(),
                    );
                    if button.hovered() {
                        painter.rect_filled(
                            button_rect,
                            egui::CornerRadius::same(theme::RADIUS_MEDIUM),
                            theme::hover_fill(),
                        );
                    }
                    icons::paint_icon(
                        ui.ctx(),
                        &painter,
                        if key_here { "diamond" } else { "plus" },
                        Rect::from_center_size(button_rect.center(), vec2(12.0, 12.0)),
                        if key_here {
                            theme::accent()
                        } else {
                            theme::muted()
                        },
                    );
                    let button = button.on_hover_text(if key_here {
                        format!("remove the key on frame {frame}")
                    } else {
                        format!("add a key on frame {frame}")
                    });
                    let mut consumed = false;
                    if button.clicked() {
                        consumed = true;
                        actions.push(if key_here {
                            Action::RemoveKey((*path).to_string(), frame as u32)
                        } else {
                            Action::AddKey((*path).to_string())
                        });
                    }
                    if response.clicked() {
                        state.selected = Some((*path).to_string());
                    }
                    if !consumed
                        && (response.clicked() || response.dragged())
                        && let Some(pointer) = response.interact_pointer_pos()
                    {
                        let t = ((pointer.x - track_min) / track_width).clamp(0.0, 1.0);
                        actions.push(Action::Seek(
                            timeline.snap_frame(view_start + t * view_span),
                        ));
                    }
                    stripe = !stripe;
                }
            }
            if !rail.notes.is_empty() {
                let (row, _) = ui.allocate_exact_size(vec2(row_width, ROW_HEIGHT), Sense::hover());
                let painter = ui.painter_at(row);
                painter.rect_filled(row, 0.0, theme::surface());
                painter.text(
                    pos2(row.min.x + 24.0, row.center().y),
                    Align2::LEFT_CENTER,
                    "MIDI notes",
                    FontId::proportional(theme::FONT_SMALL),
                    theme::muted(),
                );
                for (start, end, channel) in rail.notes {
                    let left = x_of(*start as f32);
                    let right = x_of(*end as f32).max(left + 2.0);
                    let block = Rect::from_min_max(
                        pos2(left, row.center().y - 3.0),
                        pos2(right, row.center().y + 3.0),
                    );
                    painter.rect_filled(block, 1.0, theme::notice());
                    if *channel == 9 {
                        painter.rect_stroke(
                            block,
                            1.0,
                            Stroke::new(1.0, theme::accent_deep()),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            }
            ui.add_space(4.0);
        });

    // The loop area shade and its two drag marks on the ruler.
    let (loop_in, loop_out) = timeline.loop_range();
    let loop_left = x_of(loop_in as f32).clamp(track_min, body.max.x);
    let loop_right = x_of(loop_out as f32).clamp(track_min, body.max.x);
    if loop_right > loop_left {
        let custom = timeline.loop_in.is_some() || timeline.loop_out.is_some();
        body_painter.rect_filled(
            Rect::from_min_max(pos2(loop_left, body.min.y), pos2(loop_right, body.max.y)),
            0.0,
            theme::accent().gamma_multiply(if custom { 0.07 } else { 0.025 }),
        );
        if custom {
            body_painter.rect_filled(
                Rect::from_min_max(
                    pos2(loop_left, body.min.y),
                    pos2(loop_left + 2.0, body.max.y),
                ),
                0.0,
                theme::accent().gamma_multiply(0.55),
            );
            body_painter.rect_filled(
                Rect::from_min_max(
                    pos2(loop_right - 2.0, body.min.y),
                    pos2(loop_right, body.max.y),
                ),
                0.0,
                theme::accent().gamma_multiply(0.55),
            );
        }
    }

    // The ruler numbers, spaced so a label has room.
    let painter = child.painter_at(body);
    let mut value = (view_start / tick as f32).ceil() * tick as f32;
    let fps = timeline.fps.max(1) as f32;
    while value <= view_end {
        let x = x_of(value);
        painter.vline(
            x,
            egui::Rangef::new(ruler_rect.min.y, ruler_rect.min.y + 4.0),
            Stroke::new(1.0, theme::line_strong()),
        );
        let text = if state.show_seconds {
            format!("{:.1}s", value / fps)
        } else {
            format!("{value:.0}")
        };
        if x + 26.0 <= ruler_rect.max.x {
            painter.text(
                pos2(x + 3.0, ruler_rect.max.y - 2.0),
                Align2::LEFT_BOTTOM,
                text,
                FontId::proportional(theme::FONT_SMALL - 1.0),
                theme::muted(),
            );
        }
        value += tick as f32;
    }
    // The loop marks sit on top of the ruler.
    if timeline.loop_in.is_some() || timeline.loop_out.is_some() {
        for (is_out, x) in [(false, loop_left), (true, loop_right)] {
            let mark = Rect::from_min_max(
                pos2(x - 4.0, ruler_rect.min.y),
                pos2(x + 4.0, ruler_rect.min.y + 8.0),
            );
            painter.rect_filled(mark, 1.0, theme::accent());
            let hit = Rect::from_min_max(
                pos2(x - 7.0, ruler_rect.min.y),
                pos2(x + 7.0, ruler_rect.max.y),
            );
            let response = child.interact(
                hit,
                child.scope_id().with(("openember_loop_mark", is_out)),
                Sense::click_and_drag(),
            );
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let t = ((pointer.x - track_min) / track_width).clamp(0.0, 1.0);
                let target = timeline.snap_frame(view_start + t * view_span);
                if is_out {
                    timeline.set_loop_area(timeline.loop_in, Some(target.max(loop_in)));
                } else {
                    timeline.set_loop_area(Some(target.min(loop_out)), timeline.loop_out);
                }
                actions.push(Action::Changed);
            }
            let _ = response.on_hover_text(if is_out {
                "drag the loop out mark"
            } else {
                "drag the loop in mark"
            });
        }
    }

    // The tree divider and the blue playhead across the whole panel.
    painter.vline(track_min, body.y_range(), Stroke::new(1.0, theme::line()));
    if (view_start..=view_end).contains(&(frame as f32)) {
        let playhead = Stroke::new(1.5, theme::accent());
        painter.vline(head, body.y_range(), playhead);
        let tab = Rect::from_min_max(
            pos2(head - 4.0, body.min.y),
            pos2(head + 4.0, body.min.y + 8.0),
        );
        painter.rect_filled(tab, 2.0, theme::accent());
    }

    // Clicking or dragging the ruler seeks; the lanes do the same per track.
    let ruler_hit = child.interact(
        ruler_rect,
        child.scope_id().with("openember_timeline_ruler"),
        Sense::click_and_drag(),
    );
    if (ruler_hit.dragged() || ruler_hit.clicked())
        && let Some(pointer) = ruler_hit.interact_pointer_pos()
    {
        let t = ((pointer.x - track_min) / track_width).clamp(0.0, 1.0);
        actions.push(Action::Seek(
            timeline.snap_frame(view_start + t * view_span),
        ));
    }

    // Wheel zoom and pan over the track. Ctrl or Command zooms around the
    // pointer; Shift or a horizontal wheel pans.
    let hovered = body.contains(
        child
            .ctx()
            .pointer_interact_pos()
            .unwrap_or(pos2(-1.0, -1.0)),
    );
    if hovered && !child.ctx().egui_wants_keyboard_input() {
        let (scroll, zoom_held, shift_held, pointer) = child.input(|input| {
            (
                input.smooth_scroll_delta,
                input.modifiers.ctrl || input.modifiers.command,
                input.modifiers.shift,
                input.pointer.hover_pos(),
            )
        });
        if let Some(pointer) = pointer
            && pointer.x >= track_min
        {
            let t = ((pointer.x - track_min) / track_width).clamp(0.0, 1.0);
            let anchor = view_start + t * view_span;
            if zoom_held && scroll.y != 0.0 {
                state.zoom_at(timeline, anchor, (scroll.y * 0.006).exp());
            } else if shift_held || scroll.x != 0.0 {
                let delta = if scroll.x.abs() > 0.01 {
                    scroll.x
                } else {
                    -scroll.y
                };
                state.pan_by(timeline, -delta / state.pixels_per_frame.max(0.01));
            }
        }
    }

    ui.advance_cursor_after_rect(rect);
    stepper_keys(ui, &mut actions);
    actions
}

/// The label of a timeline row. Camera vectors show a short name; component
/// rows show the axis when there is one.
fn label_for(path: &str, last: &str) -> String {
    if let Some((_, label)) = openember_graph::camera_keys::CAMERA
        .iter()
        .find(|(camera_path, _)| *camera_path == path)
    {
        return (*label).to_string();
    }
    capitalise(last)
}

/// The frames on which a path has a key. A vector camera path has a key only
/// when all three components sit on that frame.
pub fn key_frames(timeline: &Timeline, path: &str) -> Vec<u32> {
    if openember_graph::camera_keys::is_vector(path) {
        let mut frames: Vec<u32> = timeline
            .keys_of(&format!("{path}.0"))
            .into_iter()
            .map(|key| key.frame)
            .filter(|frame| {
                (1..3).all(|axis| {
                    !timeline
                        .keys_of(&format!("{path}.{axis}"))
                        .iter()
                        .all(|key| key.frame != *frame)
                })
            })
            .collect();
        frames.sort_unstable();
        frames.dedup();
        frames
    } else {
        timeline
            .keys_of(path)
            .into_iter()
            .map(|key| key.frame)
            .collect()
    }
}

/// True when the path has a key on this frame.
fn has_key(timeline: &Timeline, path: &str, frame: u32) -> bool {
    if openember_graph::camera_keys::is_vector(path) {
        (0..3).all(|axis| timeline.has_key_at(&format!("{path}.{axis}"), frame))
    } else {
        timeline.has_key_at(path, frame)
    }
}

/// A 24 point icon button: primary carries an accent wash, `on` marks a toggle.
fn transport_button(
    ui: &mut Ui,
    icon: &str,
    on: bool,
    primary: bool,
    tip_text: &str,
) -> egui::Response {
    let side = 26.0;
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let painter = ui.painter();
    if primary || on {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(theme::RADIUS_MEDIUM),
            if response.hovered() {
                theme::active_fill()
            } else {
                theme::accent_muted()
            },
        );
    } else if response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(theme::RADIUS_MEDIUM),
            theme::hover_fill(),
        );
    } else if response.is_pointer_button_down_on() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(theme::RADIUS_MEDIUM),
            theme::active_fill(),
        );
    }
    let colour = if primary || on {
        theme::accent()
    } else {
        theme::muted()
    };
    icons::paint_icon(
        ui.ctx(),
        painter,
        icon,
        Rect::from_center_size(rect.center(), vec2(14.0, 14.0)),
        colour,
    );
    response.on_hover_text(tip_text)
}

/// A ghost toggle with a real Octicon and a text label.
fn labeled_toggle(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    on: bool,
    tip_text: &str,
) -> egui::Response {
    let font = FontId::proportional(theme::FONT_SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::text());
    let width = 14.0 + 5.0 + galley.size().x + 12.0;
    let height = 24.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    if on || response.hovered() {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(theme::RADIUS_MEDIUM),
            if on {
                theme::accent_muted()
            } else {
                theme::hover_fill()
            },
        );
    }
    let colour = if on { theme::accent() } else { theme::muted() };
    icons::paint_icon(
        ui.ctx(),
        painter,
        icon,
        Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), vec2(13.0, 13.0)),
        colour,
    );
    painter.galley(
        pos2(rect.left() + 23.0, rect.center().y - galley.size().y * 0.5),
        galley,
        colour,
    );
    response.on_hover_text(tip_text)
}

/// A ruler step in frames that leaves at least 46 points between numbers.
fn tick_step(span: f32, width: f32) -> u32 {
    let wanted = (span * 46.0 / width.max(1.0)).max(1.0);
    for step in [1u32, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000] {
        if step as f32 >= wanted {
            return step;
        }
    }
    10_000
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Home and End jump. Every other key is in the app's one key map.
fn stepper_keys(ui: &Ui, actions: &mut Vec<Action>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    ui.input(|input| {
        if input.key_pressed(Key::Home) {
            actions.push(Action::Start);
        }
        if input.key_pressed(Key::End) {
            actions.push(Action::End);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v0.38.0 measurement: timeline scrub frame time and key list load on
    /// this machine. Run with:
    /// `cargo test --release -p openember-app --bin openember timeline_scrub_bench -- --ignored --nocapture`
    #[test]
    #[ignore = "measurement, run with --ignored --nocapture"]
    fn timeline_scrub_bench() {
        use std::time::Instant;
        let mut timeline = Timeline {
            start: 0,
            end: 119,
            fps: 60,
            ..Default::default()
        };
        timeline.set_loop_area(Some(12), Some(100));
        let mut groups = Vec::new();
        for channel in 0..16 {
            let path: &'static str = Box::leak(format!("sim.channel_{channel}").into_boxed_str());
            for (index, frame) in [0u32, 20, 45, 70, 95, 119].into_iter().enumerate() {
                let value = (channel as f32 + 1.0) * (index as f32 * 0.4).sin();
                timeline.set_key(path, frame, value);
            }
            if channel % 3 == 0 {
                timeline.set_interpolation(path, 20, openember_graph::Interpolation::Bezier);
                timeline.set_handle(path, 20, true, [8.0, 0.4]);
            } else if channel % 3 == 1 {
                timeline.set_interpolation(path, 20, openember_graph::Interpolation::Smooth);
            }
            groups.push((format!("Channel {channel}"), vec![path]));
        }
        let rail = Rail {
            selected: &[],
            notes: &[],
        };
        let keys = crate::shortcuts::KeyMap::default();
        let ctx = egui::Context::default();
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1440.0, 360.0));
        let mut frames = Vec::new();
        for step in 0..320u32 {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1440.0, 900.0))),
                ..Default::default()
            };
            let started = Instant::now();
            let _ = ctx.run_ui(raw, |ui| {
                let mut state = TimelineUi {
                    zoom: if step % 120 < 60 { 1.0 } else { 2.0 },
                    ..TimelineUi::default()
                };
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                let _ = editor(
                    &mut child,
                    rect,
                    &mut timeline,
                    (step % 120) as u64,
                    false,
                    &mut state,
                    &groups,
                    Rail {
                        selected: rail.selected,
                        notes: rail.notes,
                    },
                    &keys,
                );
            });
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;
            if step >= 20 {
                frames.push(elapsed);
            }
        }
        frames.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = frames[frames.len() / 2];
        let p95 = frames[frames.len() * 95 / 100];
        let mean = frames.iter().sum::<f64>() / frames.len() as f64;
        // Key list load: build every row for 1000 keys, median of 200 loads.
        let mut keys_timeline = Timeline::default();
        for channel in 0..50 {
            for frame in 0..20u32 {
                let path = format!("sim.channel_{channel}");
                keys_timeline.set_key(&path, frame * 6, frame as f32 * 0.1);
            }
        }
        let mut loads = Vec::new();
        for _ in 0..200 {
            let started = Instant::now();
            let rows = crate::key_list::all_rows(&keys_timeline);
            std::hint::black_box(rows.len());
            loads.push(started.elapsed().as_secs_f64() * 1_000_000.0);
        }
        loads.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // Curve evaluation: every channel at every frame, median of 5 runs.
        let paths: Vec<String> = (0..16).map(|c| format!("sim.channel_{c}")).collect();
        let mut evals = Vec::new();
        for _ in 0..5 {
            let started = Instant::now();
            let mut calls = 0u32;
            for _ in 0..20 {
                for path in &paths {
                    for frame in 0..120u32 {
                        let value = timeline.value(path, frame as f32);
                        std::hint::black_box(value);
                        calls += 1;
                    }
                }
            }
            let ns = started.elapsed().as_nanos() as f64 / calls as f64;
            evals.push(ns);
        }
        evals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        println!(
            "TIMELINE_BENCH machine={} tracks=16 keys=96 frames=300 ui_median_ms={median:.3} ui_mean_ms={mean:.3} ui_p95_ms={p95:.3} key_list_rows=50 key_list_keys=1000 key_list_median_us={:.1} curve_eval_ns_per_value={:.1}",
            std::env::var("HOSTNAME").unwrap_or_else(|_| "unknown".into()),
            loads[loads.len() / 2],
            evals[evals.len() / 2]
        );
    }

    #[test]
    fn the_ruler_step_keeps_the_numbers_apart() {
        assert_eq!(tick_step(120.0, 900.0), 10);
        assert_eq!(tick_step(9.0, 900.0), 1);
        assert_eq!(tick_step(5000.0, 400.0), 1000);
    }

    #[test]
    fn a_group_name_is_capitalised() {
        assert_eq!(capitalise("buoyancy"), "Buoyancy");
        assert_eq!(capitalise(""), "");
    }

    #[test]
    fn vector_camera_keys_show_as_one_key_on_the_lane() {
        let mut timeline = Timeline::default();
        timeline.set_vector("camera.position", 10, [1.0, 2.0, 3.0]);
        assert_eq!(key_frames(&timeline, "camera.position"), vec![10]);
        assert!(has_key(&timeline, "camera.position", 10));
        // One component alone is not a complete vector key.
        timeline.remove_key("camera.position.2", 10);
        assert!(!has_key(&timeline, "camera.position", 10));
        assert!(key_frames(&timeline, "camera.position").is_empty());
    }

    #[test]
    fn the_view_window_zooms_pans_and_fits_keys() {
        let timeline = Timeline {
            start: 0,
            end: 100,
            ..Timeline::default()
        };
        let mut state = TimelineUi::default();
        assert_eq!(state.view_range(&timeline), (0.0, 100.0));
        state.zoom_at(&timeline, 50.0, 2.0);
        let (start, span) = state.view_range(&timeline);
        assert!((span - 50.0).abs() < 0.01, "zoom halves the window");
        assert!(
            (start - 25.0).abs() < 0.01,
            "the anchor stays under the pointer"
        );
        state.pan_by(&timeline, 100.0);
        assert_eq!(state.view_range(&timeline).0, 50.0);
        state.fit_frames(&timeline, &[40, 60]);
        let (start, span) = state.view_range(&timeline);
        assert!(start < 39.0 && start + span > 61.0);
        state.reset_view();
        assert_eq!(state.view_range(&timeline), (0.0, 100.0));
    }
}
