//! One preset card in the library grid.

use egui::{Align, Layout, RichText, Sense, Stroke, TextureHandle, Ui, Vec2};
use openember_library::PresetInfo;
use openember_ui::theme;

/// What the user asked for on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardAction {
    /// Load this preset.
    Open(String),
    /// Load a renamed copy.
    Duplicate(String),
    /// Flip the favourite star.
    Favourite(String),
    /// Open a scene file from the recents.
    OpenPath(std::path::PathBuf),
}

/// Width of one card, thumbnail included.
pub const CARD_WIDTH: f32 = 200.0;
/// Height of one card, thumbnail included. The library window fits whole rows
/// of these, so no card is ever cut in half.
pub const CARD_HEIGHT: f32 = 186.0;
/// Gap between two cards in the grid.
pub const CARD_GAP: f32 = 10.0;

/// Draws one card and returns what the user clicked.
pub fn card(
    ui: &mut Ui,
    preset: &PresetInfo,
    thumbnail: Option<&TextureHandle>,
    is_open: bool,
) -> Option<CardAction> {
    let mut action = None;
    let size = Vec2::new(CARD_WIDTH, CARD_HEIGHT);
    let frame = egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(
            if is_open { 2.0 } else { 1.0 },
            if is_open {
                theme::accent()
            } else {
                theme::card_edge()
            },
        ))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(theme::SPACE_8 as i8));
    frame.show(ui, |ui| {
        ui.set_width(size.x - 12.0);
        ui.set_height(size.y - 12.0);
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(size.x - 12.0, 76.0), Sense::hover());
            match thumbnail {
                Some(texture) => {
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        theme::text(),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        theme::RADIUS_CONTROL,
                        Stroke::new(1.0, theme::card_edge()),
                        egui::StrokeKind::Inside,
                    );
                }
                None => {
                    ui.painter().rect_filled(rect, 3.0, theme::bg());
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        &preset.title,
                        egui::FontId::proportional(theme::FONT_SMALL),
                        theme::muted(),
                    );
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&preset.title)
                        .size(theme::FONT_SMALL)
                        .color(theme::text())
                        .strong(),
                );
                if is_open {
                    ui.label(
                        RichText::new("open")
                            .size(theme::FONT_SMALL)
                            .color(theme::accent()),
                    );
                }
            });
            let place = if preset.builtin {
                "built-in".to_string()
            } else if preset.example {
                preset.folder.clone()
            } else if preset.folder.is_empty() {
                "saved".to_string()
            } else {
                format!("presets / {}", preset.folder)
            };
            if !place.is_empty() {
                ui.label(
                    RichText::new(place)
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                )
                .on_hover_text("where this preset comes from");
            }
            ui.label(
                RichText::new(one_line(&preset.description, 26))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            )
            .on_hover_text(&preset.description);
            ui.label(
                RichText::new(preset.tags.join(" · "))
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
            ui.label(
                RichText::new(format!("{}³ · {} frames", preset.resolution, preset.frames))
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
            ui.horizontal(|ui| {
                if theme::primary_button(ui, "Open").clicked() {
                    action = Some(CardAction::Open(preset.id.clone()));
                }
                if ui.small_button("Duplicate").clicked() {
                    action = Some(CardAction::Duplicate(preset.id.clone()));
                }
                let star = if preset.favourite {
                    RichText::new("fav").color(theme::accent())
                } else {
                    RichText::new("fav")
                };
                if ui.small_button(star).on_hover_text("favourite").clicked() {
                    action = Some(CardAction::Favourite(preset.id.clone()));
                }
            });
        });
    });
    action
}

/// Shortens a line to a word boundary near `limit` characters.
fn one_line(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    if let Some(cut) = out.rfind(' ') {
        out.truncate(cut);
    }
    out.push('…');
    out
}
