//! The timeline panel: transport, one lane per animated parameter, keys, a
//! ruler and the playhead.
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
#[derive(Default)]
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
            if labeled_toggle(ui, "graph", "Curves", state.curve_open, &curve_tip).clicked() {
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
    child.add_space(4.0);

    // The body: the parameter tree on the left, lanes on the right.
    let body = child.available_rect_before_wrap();
    if body.width() < 60.0 || body.height() < ROW_HEIGHT + RULER_HEIGHT {
        return actions;
    }
    let tree_width = TREE_WIDTH.min(body.width() * 0.42);
    let track_min = body.min.x + tree_width;
    let track_width = (body.max.x - track_min).max(1.0);

    // The key list beside the curve editor reads the same scale, so a frame
    // sits at the same place in both.
    let frames = timeline.end.saturating_sub(timeline.start) + 1;
    state.pixels_per_frame = track_width / frames.max(1) as f32;
    crate::key_list::publish(child.ctx(), rail.selected, state.pixels_per_frame);
    for request in crate::key_list::take(child.ctx()) {
        match request {
            crate::key_list::Request::Seek(target) => actions.push(Action::Seek(target)),
            crate::key_list::Request::Remove { path, frame } => {
                crate::key_list::remove(timeline, &path, frame);
            }
        }
    }

    let span = timeline.end.saturating_sub(timeline.start).max(1) as f32;
    let x_of = |value: f32| track_min + (value - timeline.start as f32) / span * track_width;
    let head = x_of(frame as f32);
    let tick = tick_step(span, track_width);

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
                    let mut grid = (timeline.start as f32 / tick as f32).ceil() * tick as f32;
                    while grid <= timeline.end as f32 {
                        painter.vline(
                            x_of(grid),
                            lane.y_range(),
                            Stroke::new(1.0, theme::line_muted()),
                        );
                        grid += tick as f32;
                    }
                    for key_frame_value in key_frames(timeline, path) {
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
                            timeline.clamp(timeline.start as f32 + t * span),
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

    // The ruler numbers, spaced so a label has room.
    let painter = child.painter_at(body);
    let mut value = (timeline.start as f32 / tick as f32).ceil() * tick as f32;
    let fps = timeline.fps.max(1) as f32;
    while value <= timeline.end as f32 {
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

    // The tree divider and the blue playhead across the whole panel.
    painter.vline(track_min, body.y_range(), Stroke::new(1.0, theme::line()));
    let playhead = Stroke::new(1.5, theme::accent());
    painter.vline(head, body.y_range(), playhead);
    let tab = Rect::from_min_max(
        pos2(head - 4.0, body.min.y),
        pos2(head + 4.0, body.min.y + 8.0),
    );
    painter.rect_filled(tab, 2.0, theme::accent());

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
            timeline.clamp(timeline.start as f32 + t * span),
        ));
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
fn key_frames(timeline: &Timeline, path: &str) -> Vec<u32> {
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
}
