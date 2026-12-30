//! The per-node key list beside the curve editor.
//!
//! The left side of the curve editor lists the keyed parameters of the node
//! the timeline tree has picked (or every animated path when no node is
//! picked). Every key is a row with an editable frame, value and interpolation,
//! a strip that shows where the key sits on the track, a jump button and a
//! cross that removes the key. Edits change the timeline directly; the frame
//! gesture in `frame.rs` groups one drag or typing session into one undo step.

use egui::{Align2, FontId, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::{Interpolation, Key, Timeline};
use openember_ui::theme;

/// Width of the list in points.
pub const WIDTH: f32 = 336.0;
/// Height of the frame ruler above the rows.
const RULER: f32 = 16.0;

/// One keyed parameter of the picked node.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Parameter path, for example `sim.buoyancy`.
    pub path: String,
    /// Short name for the row.
    pub label: String,
    /// The keys, sorted by frame.
    pub keys: Vec<Key>,
}

/// Something the list asks the timeline bar to do on the next frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Move the playhead to this frame.
    Seek(u32),
    /// Remove this one key.
    Remove { path: String, frame: u32 },
}

/// What the bar tells the list about the picked node and the visible window.
#[derive(Clone, Default)]
struct Picked {
    paths: Vec<&'static str>,
    pixels_per_frame: f32,
    view_start: f32,
}

fn queue_id() -> egui::Id {
    egui::Id::unique("openember_key_list_requests")
}

fn picked_id() -> egui::Id {
    egui::Id::unique("openember_key_list_picked")
}

/// The rows for one node: only its paths, only the paths that hold keys, and
/// every path sorted by frame.
pub fn rows(timeline: &Timeline, paths: &[&str]) -> Vec<Row> {
    let mut rows = Vec::new();
    for path in paths {
        let keys = timeline.keys_of(path);
        if keys.is_empty() {
            continue;
        }
        rows.push(Row {
            path: (*path).to_string(),
            label: label_of(path),
            keys,
        });
    }
    rows
}

/// Every keyed path of the timeline, when no single node is picked.
pub fn all_rows(timeline: &Timeline) -> Vec<Row> {
    let paths = timeline.keyed_paths();
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    rows(timeline, &refs)
}

/// A short name for a path: the last segment, with its first letter up.
/// Vector components become "Position X", "Position Y" and "Position Z".
pub fn label_of(path: &str) -> String {
    let mut parts = path.rsplitn(2, '.');
    let last = parts.next().unwrap_or(path);
    let parent = parts.next().unwrap_or("");
    if let Some(axis) = match last {
        "0" => Some("X"),
        "1" => Some("Y"),
        "2" => Some("Z"),
        _ => None,
    } {
        let parent_label = parent.rsplit('.').next().unwrap_or(parent);
        let mut name = parent_label.replace('_', " ");
        if let Some(first) = name.get(0..1) {
            name = format!("{}{}", first.to_uppercase(), &name[1..]);
        }
        return format!("{name} {axis}");
    }
    let mut chars = last.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Removes one key and says whether it was there. The other keys of the same
/// path stay where they are.
pub fn remove(timeline: &mut Timeline, path: &str, frame: u32) -> bool {
    timeline.remove_key(path, frame)
}

/// Marks one key row as selected, for pointer clicks and keyboard navigation.
pub fn select_key(selected: &mut Option<(String, u32)>, path: &str, frame: u32) {
    *selected = Some((path.to_string(), frame));
}

/// Moves the selected key up or down the visible rows. Returns the new
/// selection, or keeps the current one when the list is empty.
pub fn step_selection(
    selected: Option<&(String, u32)>,
    rows: &[Row],
    delta: i32,
) -> Option<(String, u32)> {
    let flat: Vec<(&str, u32)> = rows
        .iter()
        .flat_map(|row| {
            row.keys
                .iter()
                .map(move |key| (row.path.as_str(), key.frame))
        })
        .collect();
    if flat.is_empty() {
        return selected.cloned();
    }
    let current = selected
        .and_then(|(path, frame)| {
            flat.iter()
                .position(|(p, f)| *p == path.as_str() && *f == *frame)
        })
        .unwrap_or(0) as i32;
    let next = (current + delta).clamp(0, flat.len() as i32 - 1) as usize;
    Some((flat[next].0.to_string(), flat[next].1))
}

/// Removes the selected key from the timeline. Clears the selection when the
/// key was there. The pointer cross and the Delete/Backspace keys both use it.
#[cfg(test)]
pub fn remove_selected(timeline: &mut Timeline, selected: &mut Option<(String, u32)>) -> bool {
    let Some((path, frame)) = selected.clone() else {
        return false;
    };
    let removed = timeline.remove_key(&path, frame);
    *selected = None;
    removed
}

/// The bar publishes the picked node's paths, the track scale and the left
/// edge of the visible window each frame.
pub fn publish(
    ctx: &egui::Context,
    paths: &[&'static str],
    pixels_per_frame: f32,
    view_start: f32,
) {
    let picked = Picked {
        paths: paths.to_vec(),
        pixels_per_frame,
        view_start,
    };
    ctx.data_mut(|data| data.insert_temp(picked_id(), picked));
}

/// Asks the bar for a seek or a delete at the end of this frame.
pub fn ask(ctx: &egui::Context, request: Request) {
    ctx.data_mut(|data| {
        let mut queue = data
            .get_temp::<Vec<Request>>(queue_id())
            .unwrap_or_default();
        queue.push(request);
        data.insert_temp(queue_id(), queue);
    });
}

/// Takes every ask since the last frame. The bar calls this once a frame.
pub fn take(ctx: &egui::Context) -> Vec<Request> {
    ctx.data_mut(|data| data.remove_temp::<Vec<Request>>(queue_id()))
        .unwrap_or_default()
}

/// Draws the editable key table. Returns true when an edit changed the
/// timeline. The left edge of the curve editor holds it.
pub fn panel(ui: &mut Ui, timeline: &mut Timeline, frame: u32) -> bool {
    let picked = ui
        .ctx()
        .data(|data| data.get_temp::<Picked>(picked_id()))
        .unwrap_or_default();
    let paths = picked.paths;
    let pixels_per_frame = if picked.pixels_per_frame > 0.0 {
        picked.pixels_per_frame
    } else {
        1.0
    };
    let view_start = picked.view_start;
    let rows = if paths.is_empty() {
        all_rows(timeline)
    } else {
        rows(timeline, &paths)
    };
    let key_count: usize = rows.iter().map(|row| row.keys.len()).sum();
    let selection_id = egui::Id::unique("openember_key_list_selection");
    let mut selected = ui.data(|data| data.get_temp::<(String, u32)>(selection_id));
    if let Some(entry) = &selected {
        let still_there = rows
            .iter()
            .any(|row| row.path == entry.0 && row.keys.iter().any(|key| key.frame == entry.1));
        if !still_there {
            selected = None;
        }
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Key list")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        ui.label(
            RichText::new(format!("{} keys · {} channels", key_count, rows.len()))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    });
    ui.label(
        RichText::new(if rows.is_empty() {
            "No keys yet. Use the diamond next to a timeline track or Add key here."
        } else if paths.is_empty() {
            "All animated channels, including preset keys. Pick a node to filter the list."
        } else {
            "Selected node. Click a key or use the arrow keys, then Delete removes it."
        })
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.add_space(2.0);
    ruler(ui, timeline, frame, pixels_per_frame, view_start);
    ui.add_space(2.0);
    let start = timeline.start;
    let end = timeline.end;
    egui::ScrollArea::vertical()
        .id_salt("openember_key_list")
        .max_height(380.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for row in &rows {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&row.label)
                            .size(theme::FONT_SMALL)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(&row.path)
                            .size(theme::FONT_SMALL - 1.0)
                            .color(theme::faint()),
                    );
                })
                .response
                .on_hover_text(row.path.as_str());
                for key in &row.keys {
                    let mut current_frame = key.frame;
                    let mut here = current_frame == frame;
                    ui.horizontal(|ui| {
                        // A slim strip: where this key sits on the track. It is
                        // also the pointer target that selects the row for the
                        // keyboard (Up/Down, Enter jump, Delete removes).
                        let is_selected = selected
                            .as_ref()
                            .is_some_and(|(p, f)| *p == row.path && *f == key.frame);
                        let (strip, strip_response) =
                            ui.allocate_exact_size(egui::vec2(26.0, 14.0), Sense::click());
                        let painter = ui.painter_at(strip);
                        painter.rect_filled(
                            strip,
                            1.0,
                            if is_selected {
                                theme::accent()
                            } else {
                                theme::surface_3()
                            },
                        );
                        let left = strip.min.x + 2.0;
                        let x = left + (current_frame as f32 - view_start) * pixels_per_frame;
                        if x >= left && x <= strip.max.x - 2.0 {
                            painter.vline(
                                x,
                                strip.y_range(),
                                Stroke::new(
                                    1.0,
                                    if is_selected {
                                        theme::surface_2()
                                    } else {
                                        theme::accent()
                                    },
                                ),
                            );
                        }
                        if strip_response.clicked() {
                            select_key(&mut selected, &row.path, key.frame);
                        }
                        if is_selected {
                            strip_response.on_hover_text(
                                "selected: Up/Down moves to another key, Enter jumps the playhead, Delete removes it",
                            );
                        } else {
                            strip_response.on_hover_text("click to select this key row");
                        }
                        // Editable frame.
                        let frame_edit = ui.add(
                            egui::DragValue::new(&mut current_frame)
                                .range(start..=end)
                                .speed(1.0)
                                .prefix("f ")
                                .max_decimals(0),
                        );
                        if frame_edit.changed() && current_frame != key.frame {
                            if timeline.move_key(&row.path, key.frame, current_frame, key.value) {
                                changed = true;
                            }
                            here = current_frame == frame;
                        }
                        // Editable value.
                        let mut value = key.value;
                        let value_edit =
                            ui.add(egui::DragValue::new(&mut value).speed(0.01).max_decimals(4));
                        if value_edit.changed()
                            && timeline.move_key(&row.path, current_frame, current_frame, value)
                        {
                            changed = true;
                        }
                        // Editable interpolation.
                        let mut interp = key.interpolation;
                        egui::ComboBox::from_id_salt((
                            "openember_key_list_interp",
                            row.path.as_str(),
                            key.frame,
                        ))
                        .width(62.0)
                        .selected_text(interp.label())
                        .show_ui(ui, |ui| {
                            for kind in Interpolation::ALL {
                                if ui
                                    .selectable_value(&mut interp, kind, kind.label())
                                    .clicked()
                                    && timeline.set_interpolation(&row.path, current_frame, kind)
                                {
                                    changed = true;
                                }
                            }
                        });
                        let jump = openember_ui::icons::small_icon_button(
                            ui,
                            "chevron-right",
                            12.0,
                            if here {
                                theme::accent()
                            } else {
                                theme::muted()
                            },
                            &format!("jump the playhead to frame {current_frame}"),
                        );
                        if jump.clicked() {
                            select_key(&mut selected, &row.path, current_frame);
                            ask(ui.ctx(), Request::Seek(current_frame));
                        }
                        if openember_ui::icons::small_icon_button(
                            ui,
                            "x",
                            12.0,
                            theme::muted(),
                            &format!("delete the key on frame {current_frame}"),
                        )
                        .clicked()
                        {
                            select_key(&mut selected, &row.path, current_frame);
                            ask(
                                ui.ctx(),
                                Request::Remove {
                                    path: row.path.clone(),
                                    frame: current_frame,
                                },
                            );
                        }
                    });
                }
                ui.add_space(4.0);
            }
        });
    if !ui.ctx().egui_wants_keyboard_input() {
        let (remove, seek, delta) = ui.input(|input| {
            (
                input.key_pressed(egui::Key::Delete) || input.key_pressed(egui::Key::Backspace),
                input.key_pressed(egui::Key::Enter),
                if input.key_pressed(egui::Key::ArrowDown) {
                    1
                } else if input.key_pressed(egui::Key::ArrowUp) {
                    -1
                } else {
                    0
                },
            )
        });
        if delta != 0 {
            selected = step_selection(selected.as_ref(), &rows, delta);
        }
        if let Some((path, target)) = selected.clone() {
            if remove {
                ask(
                    ui.ctx(),
                    Request::Remove {
                        path,
                        frame: target,
                    },
                );
                selected = None;
            } else if seek {
                ask(ui.ctx(), Request::Seek(target));
            }
        }
    }
    ui.data_mut(|data| data.insert_temp(selection_id, selected));
    changed
}

/// The frame ruler: a tick every step frames, and the playhead in accent.
fn ruler(ui: &mut Ui, timeline: &Timeline, frame: u32, pixels_per_frame: f32, view_start: f32) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, RULER), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::surface_2());
    let step = tick_step(pixels_per_frame);
    let first = ((view_start / step as f32).ceil() * step as f32) as u32;
    let mut at = first;
    while at <= timeline.end {
        let x = rect.min.x + (at as f32 - view_start) * pixels_per_frame;
        if x > rect.max.x {
            break;
        }
        if x >= rect.min.x {
            painter.vline(
                x,
                egui::Rangef::new(rect.min.y, rect.min.y + 4.0),
                Stroke::new(1.0, theme::line()),
            );
            if x + 12.0 <= rect.max.x {
                painter.text(
                    pos2(x + 2.0, rect.max.y - 1.0),
                    Align2::LEFT_BOTTOM,
                    format!("{at}"),
                    FontId::monospace(theme::FONT_SMALL - 1.0),
                    theme::muted(),
                );
            }
        }
        at += step;
    }
    let head = rect.min.x + (frame as f32 - view_start) * pixels_per_frame;
    if head >= rect.min.x && head <= rect.max.x {
        painter.vline(head, rect.y_range(), Stroke::new(1.0, theme::accent()));
    }
}

/// A ruler step in frames that leaves at least 46 points between numbers.
pub fn tick_step(pixels_per_frame: f32) -> u32 {
    let wanted = (46.0 / pixels_per_frame.max(1.0 / 512.0)).max(1.0);
    for step in [1u32, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000] {
        if step as f32 >= wanted {
            return step;
        }
    }
    10_000
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Timeline;

    /// A timeline with keys on three parameters, out of frame order.
    fn scene() -> Timeline {
        let mut timeline = Timeline::default();
        timeline.set_key("sim.buoyancy", 90, 1.5);
        timeline.set_key("sim.buoyancy", 0, 0.5);
        timeline.set_key("sim.buoyancy", 30, 1.0);
        timeline.set_key("emitter.fuel", 10, 2.0);
        timeline.set_key("render.exposure", 5, 3.0);
        timeline
    }

    #[test]
    fn only_the_picked_nodes_paths_come_out() {
        let timeline = scene();
        let sim: Vec<&str> = crate::keyed_params::SIM
            .iter()
            .map(|(path, _)| *path)
            .collect();
        let listed = rows(&timeline, &sim);
        assert_eq!(listed.len(), 1, "one keyed path on the node");
        assert_eq!(listed[0].path, "sim.buoyancy");
        assert_eq!(listed[0].label, "Buoyancy");
        assert_eq!(listed[0].keys.len(), 3);
        // A path the node does not own never comes out.
        assert!(!listed.iter().any(|row| row.path == "emitter.fuel"));
        // A node with no keys gives no rows.
        assert!(rows(&timeline, &["sim.cooling"]).is_empty());
    }

    #[test]
    fn the_keys_come_out_sorted_by_frame() {
        let timeline = scene();
        let rows = rows(&timeline, &["sim.buoyancy"]);
        let frames: Vec<u32> = rows[0].keys.iter().map(|key| key.frame).collect();
        assert_eq!(frames, vec![0, 30, 90]);
        let values: Vec<f32> = rows[0].keys.iter().map(|key| key.value).collect();
        assert_eq!(values, vec![0.5, 1.0, 1.5]);
    }

    #[test]
    fn deleting_a_key_removes_exactly_that_row() {
        let mut timeline = scene();
        assert!(remove(&mut timeline, "sim.buoyancy", 30));
        let listed = rows(&timeline, &["sim.buoyancy", "emitter.fuel"]);
        let buoyancy = listed
            .iter()
            .find(|row| row.path == "sim.buoyancy")
            .expect("the buoyancy row");
        let frames: Vec<u32> = buoyancy.keys.iter().map(|key| key.frame).collect();
        assert_eq!(frames, vec![0, 90], "only frame 30 went");
        // The other parameter keeps its key.
        let fuel = listed
            .iter()
            .find(|row| row.path == "emitter.fuel")
            .expect("the fuel row");
        assert_eq!(fuel.keys.len(), 1);
        // Removing a key twice is not a change the second time.
        assert!(!remove(&mut timeline, "sim.buoyancy", 30));
    }

    #[test]
    fn all_rows_lists_every_channel_and_vector_components() {
        let mut timeline = scene();
        timeline.set_vector("camera.position", 10, [1.0, 2.0, 3.0]);
        let listed = all_rows(&timeline);
        assert_eq!(listed.len(), 6);
        assert!(listed.iter().any(|row| row.path == "camera.position.0"));
        assert_eq!(label_of("camera.position.1"), "Position Y");
        assert_eq!(label_of("sim.buoyancy"), "Buoyancy");
    }

    #[test]
    fn the_key_table_move_updates_time_and_value() {
        let mut timeline = scene();
        assert!(timeline.move_key("sim.buoyancy", 30, 45, 2.5));
        let keys = timeline.keys_of("sim.buoyancy");
        let frames: Vec<u32> = keys.iter().map(|key| key.frame).collect();
        assert_eq!(frames, vec![0, 45, 90]);
        assert!((keys[1].value - 2.5).abs() < 1e-6);
        // Moving onto an existing frame replaces that key instead of duplicating.
        assert!(timeline.move_key("sim.buoyancy", 45, 90, 4.0));
        let keys = timeline.keys_of("sim.buoyancy");
        assert_eq!(keys.len(), 2);
        assert!((keys[1].value - 4.0).abs() < 1e-6);
    }

    #[test]
    fn adding_selecting_and_deleting_a_key_from_the_list_works_by_keyboard_and_pointer() {
        let mut timeline = Timeline::default();
        // Add a key, as the Add key button or double-click does.
        timeline.set_key("sim.buoyancy", 12, 2.5);
        let mut selected = None;
        // Pointer click on the key row's strip selects it.
        select_key(&mut selected, "sim.buoyancy", 12);
        assert_eq!(selected, Some(("sim.buoyancy".to_string(), 12)));
        let listed = all_rows(&timeline);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].keys[0].value, 2.5);
        // Keyboard Down/Up walks the visible keys.
        let mut second = timeline.clone();
        second.set_key("sim.buoyancy", 20, 1.5);
        let rows = all_rows(&second);
        let down = step_selection(selected.as_ref(), &rows, 1).expect("next key");
        assert_ne!(down, selected.clone().unwrap());
        let up = step_selection(Some(&down), &rows, -1).expect("previous key");
        assert_eq!(Some(up), selected.clone());
        // Delete/Backspace removes exactly the selected key and clears the row.
        assert!(remove_selected(&mut timeline, &mut selected));
        assert!(timeline.keys_of("sim.buoyancy").is_empty());
        assert_eq!(selected, None);
        assert!(!remove_selected(&mut timeline, &mut selected));
    }

    #[test]
    fn preset_keys_are_listed_when_no_node_is_picked() {
        let mut timeline = Timeline::default();
        timeline.set_key("preset.custom.shaft", 5, 1.25);
        timeline.set_key("sim.buoyancy", 0, 0.5);
        let listed = all_rows(&timeline);
        assert!(listed.iter().any(|row| row.path == "preset.custom.shaft"));
        assert_eq!(
            listed
                .iter()
                .find(|row| row.path == "preset.custom.shaft")
                .map(|row| row.keys.len()),
            Some(1)
        );
    }

    #[test]
    fn the_ruler_step_follows_the_track_scale() {
        // A wide track: a number every ten frames reads well.
        assert_eq!(tick_step(4.0), 20);
        assert_eq!(tick_step(8.0), 10);
        // A narrow track spreads the numbers out.
        assert_eq!(tick_step(0.5), 100);
    }
}
