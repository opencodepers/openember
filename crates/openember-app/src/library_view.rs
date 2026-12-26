//! The Library window: search, filters, recents and the preset grid.

use egui::{RichText, Stroke, Ui};
use openember_library::{Kind, PresetSource, Sort};
use openember_ui::theme;

use crate::library_card::{CARD_GAP, CARD_HEIGHT, CARD_WIDTH, CardAction, card};

/// Whole rows the window shows before it scrolls.
const GRID_ROWS: f32 = 2.0;

/// Height of the two rows of cards, gap included.
fn grid_height() -> f32 {
    // A card is its own height plus the frame's inner margin top and bottom.
    let card = CARD_HEIGHT + theme::SPACE_20;
    GRID_ROWS * card + (GRID_ROWS + 1.0) * CARD_GAP
}

/// Everything above the grid: search row, two chip rows, the filter row, the
/// recent row, the separator and the window margin.
fn chrome_height() -> f32 {
    theme::CONTROL_HEIGHT_SMALL * 3.0
        + theme::CHIP_ROW_HEIGHT * theme::CHIP_ROWS
        + theme::SPACE_24
        + theme::SPACE_32
        + theme::SPACE_32
}
use crate::library_state::LibraryState;

/// Draws the window when it is open and returns what the user clicked.
pub fn window(ui: &mut Ui, state: &mut LibraryState) -> Vec<CardAction> {
    let mut actions = Vec::new();
    if !state.open {
        return actions;
    }
    state.poll(ui.ctx());
    state.prepare(ui.ctx());
    let mut open = state.open;
    let frame = egui::Frame::window(ui.style())
        .fill(theme::surface())
        .stroke(Stroke::new(1.0, theme::line()));
    egui::Window::new("Library")
        .open(&mut open)
        // A tool window must be opaque on its first frame: no fade.
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .fixed_size([
            4.0 * CARD_WIDTH + 120.0,
            chrome_height() + grid_height() + theme::SPACE_40,
        ])
        .default_pos(egui::pos2(150.0, 38.0))
        .show(ui.ctx(), |ui| {
            toolbar(ui, state);
            recents(ui, state, &mut actions);
            ui.separator();
            // Show the largest number of whole rows that fits, and scroll for
            // the rest: no card is ever cut in half.
            let card = CARD_HEIGHT + theme::SPACE_20;
            let fits = ((ui.available_height() + CARD_GAP) / (card + CARD_GAP)).floor();
            let rows = fits.clamp(1.0, GRID_ROWS);
            let height = rows * card + (rows - 1.0) * CARD_GAP;
            egui::ScrollArea::vertical()
                .id_salt("library_grid")
                .max_height(height)
                .min_scrolled_height(height)
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                    grid(ui, state, &mut actions);
                });
        });
    state.open = open;
    actions
}

/// Search box, tag chips, the three filters and the result count.
fn toolbar(ui: &mut Ui, state: &mut LibraryState) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.filter.query)
                .hint_text("search presets")
                .desired_width(220.0),
        );
        ui.label(
            RichText::new(format!("{} preset(s)", state.presets().len()))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    });
    egui::ScrollArea::vertical()
        .id_salt("library_tags")
        .max_height(theme::CHIP_ROW_HEIGHT * theme::CHIP_ROWS)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(theme::SPACE_4, theme::SPACE_4);
                let tags = state.tags.clone();
                for tag in tags {
                    let active = state.filter.tags.contains(&tag);
                    if ui
                        .selectable_label(active, RichText::new(&tag).size(theme::FONT_SMALL))
                        .clicked()
                    {
                        if active {
                            state.filter.tags.retain(|kept| kept != &tag);
                        } else {
                            state.filter.tags.push(tag);
                        }
                    }
                }
            });
        });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("size")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("library_size")
            .selected_text(match state.filter.size {
                Some(size) => format!("{size}³"),
                None => "any".to_string(),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.filter.size, None, "any");
                for size in [32, 64, 128] {
                    ui.selectable_value(&mut state.filter.size, Some(size), format!("{size}³"));
                }
            });
        ui.label(
            RichText::new("kind")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("library_kind")
            .selected_text(match state.filter.kind {
                Some(kind) => kind.label().to_string(),
                None => "any".to_string(),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.filter.kind, None, "any");
                for kind in Kind::ALL {
                    ui.selectable_value(&mut state.filter.kind, Some(kind), kind.label());
                }
            });
        ui.label(
            RichText::new("source")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("library_source")
            .selected_text(match state.filter.source {
                Some(source) => source.label().to_string(),
                None => "any".to_string(),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.filter.source, None, "any");
                for source in PresetSource::ALL {
                    ui.selectable_value(&mut state.filter.source, Some(source), source.label());
                }
            });
        ui.label(
            RichText::new("sort")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("library_sort")
            .selected_text(state.filter.sort.label())
            .show_ui(ui, |ui| {
                for sort in Sort::ALL {
                    ui.selectable_value(&mut state.filter.sort, sort, sort.label());
                }
            });
        if let Some(message) = &state.message {
            ui.label(
                RichText::new(message)
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
    });
}

/// The last opened scenes, above the grid.
fn recents(ui: &mut Ui, state: &mut LibraryState, actions: &mut Vec<CardAction>) {
    if state.settings.recent.is_empty() {
        return;
    }
    ui.label(
        RichText::new("Recent")
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    ui.horizontal_wrapped(|ui| {
        let recent = state.settings.recent.clone();
        for entry in recent.iter().take(8) {
            let label = RichText::new(&entry.title).size(theme::FONT_SMALL);
            if ui
                .button(label)
                .on_hover_text(entry.path.display().to_string())
                .clicked()
            {
                actions.push(CardAction::OpenPath(entry.path.clone()));
            }
        }
    });
}

/// Cards across: four on a wide window, two on a narrow one.
pub(crate) fn columns_for(width: f32) -> usize {
    if width >= 860.0 { 4 } else { 2 }
}

/// The cards, four across on a wide window and two on a narrow one.
fn grid(ui: &mut Ui, state: &mut LibraryState, actions: &mut Vec<CardAction>) {
    let width = ui.available_width();
    let columns = columns_for(width);
    let presets = state.presets();
    if presets.is_empty() {
        ui.label(
            RichText::new(
                "No preset matches. Clear the search or the filters, or pick another source.",
            )
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
        );
        return;
    }
    // The window's own scroll area scrolls this grid: no second one here.
    egui::Grid::new("library_grid")
        .num_columns(columns)
        .spacing([CARD_GAP, CARD_GAP])
        .show(ui, |ui| {
            for (index, preset) in presets.iter().enumerate() {
                let thumbnail = state.texture(&preset.id);
                let is_open = state.open_preset.as_deref() == Some(preset.id.as_str());
                if let Some(action) = card(ui, preset, thumbnail, is_open) {
                    actions.push(action);
                }
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
}
