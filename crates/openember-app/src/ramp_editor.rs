//! A small gradient editor: a colour bar with four draggable stops.
//!
//! It edits the `[r, g, b, position]` stops of an emission or density ramp. A
//! click on the bar selects the nearest stop and drags it along the bar; the
//! colour picker and position field below edit the selected stop. All four
//! stops stay in position order, so the bar is always a left-to-right ramp.

use egui::{Color32, RichText, Sense, Stroke, Ui};
use openember_ui::theme;

/// The ramp colour at `position`, 0 at the first stop and 1 at the last.
pub fn sample(stops: &[[f32; 4]; 4], position: f32) -> [f32; 3] {
    let position = position.clamp(0.0, 1.0);
    let mut colour = [stops[0][0], stops[0][1], stops[0][2]];
    for index in 1..4 {
        let previous = stops[index - 1][3];
        let span = (stops[index][3] - previous).max(1.0e-5);
        let t = ((position - previous) / span).clamp(0.0, 1.0);
        for channel in 0..3 {
            colour[channel] += (stops[index][channel] - colour[channel]) * t;
        }
    }
    colour
}

fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn colour_of(stop: &[f32; 4]) -> Color32 {
    Color32::from_rgb(byte(stop[0]), byte(stop[1]), byte(stop[2]))
}

/// Draws the gradient editor. True when a stop changed.
///
/// `id_salt` keeps the selected stop and the drag state of this editor apart
/// from the other ramp editor on the same panel.
pub fn gradient(ui: &mut Ui, id_salt: &str, stops: &mut [[f32; 4]; 4]) -> bool {
    let mut changed = false;
    let id = ui.make_persistent_id(id_salt);
    let mut selected = ui.data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0));
    if selected > 3 {
        selected = 0;
    }

    let width = ui.available_width().clamp(200.0, 460.0);
    let (bar, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), Sense::click_and_drag());
    let painter = ui.painter_at(bar);
    let rounding = theme::RADIUS_SMALL;
    painter.rect_filled(bar, rounding, theme::overlay());
    let stripes = 56;
    for stripe in 0..stripes {
        let t = (stripe as f32 + 0.5) / stripes as f32;
        let colour = sample(stops, t);
        let left = bar.left() + bar.width() * stripe as f32 / stripes as f32;
        let right = bar.left() + bar.width() * (stripe + 1) as f32 / stripes as f32;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(left, bar.top() + 2.0),
                egui::pos2(right + 0.5, bar.bottom() - 2.0),
            ),
            0.0,
            Color32::from_rgb(byte(colour[0]), byte(colour[1]), byte(colour[2])),
        );
    }
    painter.rect_stroke(
        bar,
        rounding,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );

    // Hit test and drag. A press picks the nearest handle; dragging moves it.
    if (response.clicked() || response.dragged())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let t = ((pointer.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0);
        if response.dragged() {
            let index = selected;
            let low = if index == 0 {
                0.0
            } else {
                stops[index - 1][3] + 0.005
            };
            let high = if index == 3 {
                1.0
            } else {
                stops[index + 1][3] - 0.005
            };
            let placed = t.clamp(low.min(high), high.max(low));
            if (stops[index][3] - placed).abs() > 1.0e-6 {
                stops[index][3] = placed;
                changed = true;
            }
        } else {
            let mut nearest = 0;
            let mut best = f32::MAX;
            for (index, stop) in stops.iter().enumerate() {
                let distance = (stop[3] - t).abs();
                if distance < best {
                    best = distance;
                    nearest = index;
                }
            }
            selected = nearest;
        }
    }
    let _ = response;

    // Handles: a white ring with the stop colour, taller for the selected one.
    for (index, stop) in stops.iter().enumerate() {
        let x = bar.left() + bar.width() * stop[3].clamp(0.0, 1.0);
        let active = index == selected;
        let height = if active { 9.0 } else { 6.5 };
        let centre = egui::pos2(x, bar.center().y);
        let points = egui::Rect::from_center_size(centre, egui::vec2(height * 2.0, height * 2.0));
        painter.rect_filled(bar.intersect(points), 2.0, colour_of(stop));
        painter.rect_stroke(
            points,
            2.0,
            Stroke::new(
                if active { 2.5 } else { 1.2 },
                if active { theme::text() } else { theme::line() },
            ),
            egui::StrokeKind::Inside,
        );
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Stop {} of 4", selected + 1))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.add_space(6.0);
        let low = if selected == 0 {
            0.0
        } else {
            stops[selected - 1][3] + 0.005
        };
        let high = if selected == 3 {
            1.0
        } else {
            stops[selected + 1][3] - 0.005
        };
        let stop = &mut stops[selected];
        let mut rgb = [stop[0], stop[1], stop[2]];
        if ui.color_edit_button_rgb(&mut rgb).changed() {
            stop[..3].copy_from_slice(&rgb);
            changed = true;
        }
        ui.add_space(6.0);
        if ui
            .add(
                egui::DragValue::new(&mut stop[3])
                    .speed(0.005)
                    .range(low.min(high)..=high.max(low))
                    .prefix("pos "),
            )
            .changed()
        {
            changed = true;
        }
        ui.add_space(6.0);
        for index in 0..4 {
            let label = RichText::new(format!("{}", index + 1)).size(theme::FONT_SMALL);
            if ui.selectable_label(index == selected, label).clicked() {
                selected = index;
            }
        }
    });
    ui.data_mut(|data| data.insert_temp(id, selected));
    changed
}

/// The colour of a variable ramp at `position`, with each stop weighted by
/// its intensity value.
pub fn sample_value(stops: &[[f32; 5]], position: f32) -> [f32; 3] {
    if stops.is_empty() {
        return [0.0; 3];
    }
    let position = position.clamp(0.0, 1.0);
    let mut colour = [
        stops[0][0] * stops[0][4],
        stops[0][1] * stops[0][4],
        stops[0][2] * stops[0][4],
    ];
    let mut value = stops[0][4];
    for index in 1..stops.len() {
        let point = stops[index];
        let previous = stops[index - 1][3];
        let span = (point[3] - previous).max(1.0e-5);
        let t = ((position - previous) / span).clamp(0.0, 1.0);
        for channel in 0..3 {
            colour[channel] += (point[channel] * point[4] - colour[channel]) * t;
        }
        value += (point[4] - value) * t;
    }
    let _ = value;
    colour
}

/// Draws a variable emission ramp with up to eight stops. Each stop carries a
/// colour, a position and an intensity value; stops can be added, moved and
/// deleted. `fallback` fills an empty ramp so the editor always shows stops.
pub fn value_gradient(
    ui: &mut Ui,
    id_salt: &str,
    stops: &mut Vec<[f32; 5]>,
    fallback: &[[f32; 5]],
) -> bool {
    if stops.is_empty() {
        stops.extend_from_slice(fallback);
        // Showing the fallback is not an edit; the caller sees no change.
    }
    let mut changed = false;
    let id = ui.make_persistent_id(id_salt);
    let mut selected = ui.data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0));
    if selected >= stops.len() {
        selected = stops.len().saturating_sub(1);
    }
    let width = ui.available_width().clamp(200.0, 460.0);
    let (bar, response) = ui.allocate_exact_size(egui::vec2(width, 26.0), Sense::click_and_drag());
    let painter = ui.painter_at(bar);
    let rounding = theme::RADIUS_SMALL;
    painter.rect_filled(bar, rounding, theme::overlay());
    let stripes = 56;
    for stripe in 0..stripes {
        let t = (stripe as f32 + 0.5) / stripes as f32;
        let colour = sample_value(stops, t);
        let left = bar.left() + bar.width() * stripe as f32 / stripes as f32;
        let right = bar.left() + bar.width() * (stripe + 1) as f32 / stripes as f32;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(left, bar.top() + 2.0),
                egui::pos2(right + 0.5, bar.bottom() - 2.0),
            ),
            0.0,
            Color32::from_rgb(byte(colour[0]), byte(colour[1]), byte(colour[2])),
        );
    }
    painter.rect_stroke(
        bar,
        rounding,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    if (response.clicked() || response.dragged())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let t = ((pointer.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0);
        if response.dragged() {
            let index = selected.min(stops.len().saturating_sub(1));
            let low = if index == 0 {
                0.0
            } else {
                stops[index - 1][3] + 0.005
            };
            let high = if index + 1 >= stops.len() {
                1.0
            } else {
                stops[index + 1][3] - 0.005
            };
            let placed = t.clamp(low.min(high), high.max(low));
            if (stops[index][3] - placed).abs() > 1.0e-6 {
                stops[index][3] = placed;
                changed = true;
            }
        } else {
            let mut nearest = 0;
            let mut best = f32::MAX;
            for (index, stop) in stops.iter().enumerate() {
                let distance = (stop[3] - t).abs();
                if distance < best {
                    best = distance;
                    nearest = index;
                }
            }
            selected = nearest;
        }
    }
    for (index, stop) in stops.iter().enumerate() {
        let x = bar.left() + bar.width() * stop[3].clamp(0.0, 1.0);
        let active = index == selected;
        let size = if active { 18.0 } else { 13.0 };
        let centre = egui::pos2(x, bar.center().y);
        let points = egui::Rect::from_center_size(centre, egui::vec2(size, size));
        painter.rect_filled(
            bar.intersect(points),
            2.0,
            colour_of(&[stop[0], stop[1], stop[2], stop[3]]),
        );
        painter.rect_stroke(
            points,
            2.0,
            Stroke::new(
                if active { 2.5 } else { 1.2 },
                if active { theme::text() } else { theme::line() },
            ),
            egui::StrokeKind::Inside,
        );
    }
    ui.add_space(4.0);
    selected = selected.min(stops.len().saturating_sub(1));
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Stop {} of {}", selected + 1, stops.len()))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        if openember_ui::icons::icon_text_button(
            ui,
            "plus",
            13.0,
            "Add stop",
            theme::FONT_SMALL,
            theme::text(),
            "add a stop after the selected one",
        )
        .clicked()
            && stops.len() < 8
        {
            let at = selected.min(stops.len() - 1);
            let next = (at + 1).min(stops.len() - 1);
            let position = if at == next {
                (stops[at][3] + 0.05).min(1.0)
            } else {
                (stops[at][3] + stops[next][3]) * 0.5
            };
            let sample = sample_value(stops, position);
            let value = stops[at][4];
            stops.insert(at + 1, [sample[0], sample[1], sample[2], position, value]);
            selected = at + 1;
            changed = true;
        }
        if openember_ui::icons::icon_text_button(
            ui,
            "trash",
            13.0,
            "Delete stop",
            theme::FONT_SMALL,
            theme::muted(),
            "delete the selected stop",
        )
        .clicked()
            && stops.len() > 2
        {
            stops.remove(selected);
            selected = selected.min(stops.len() - 1);
            changed = true;
        }
    });
    let low = if selected == 0 {
        0.0
    } else {
        stops[selected - 1][3] + 0.005
    };
    let high = if selected + 1 >= stops.len() {
        1.0
    } else {
        stops[selected + 1][3] - 0.005
    };
    if let Some(stop) = stops.get_mut(selected) {
        ui.horizontal(|ui| {
            let mut rgb = [stop[0], stop[1], stop[2]];
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                stop[..3].copy_from_slice(&rgb);
                changed = true;
            }
            if ui
                .add(
                    egui::DragValue::new(&mut stop[3])
                        .speed(0.005)
                        .range(low.min(high)..=high.max(low))
                        .prefix("pos "),
                )
                .changed()
            {
                changed = true;
            }
            if ui
                .add(
                    egui::DragValue::new(&mut stop[4])
                        .speed(0.01)
                        .range(0.0..=16.0)
                        .prefix("value "),
                )
                .changed()
            {
                changed = true;
            }
        });
    }
    ui.data_mut(|data| data.insert_temp(id, selected));
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_follows_the_stops() {
        let stops = openember_render::density_stops();
        assert_eq!(sample(&stops, 0.0), [stops[0][0], stops[0][1], stops[0][2]]);
        assert_eq!(sample(&stops, 1.0), [stops[3][0], stops[3][1], stops[3][2]]);
        let middle = sample(&stops, 0.5);
        assert!(middle[0] > stops[1][0] && middle[0] < stops[2][0]);
        assert_eq!(byte(0.0), 0);
        assert_eq!(byte(1.0), 255);
        assert_eq!(byte(2.0), 255);
    }
}
