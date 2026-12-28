//! The pass selector over the viewport and the pass name in its corner.

use egui::{Align2, Area, FontId, Order, Rect, RichText, Stroke, Ui, pos2};
use openember_render::Pass;
use openember_ui::{DomainView, theme};

use crate::pass_kind::PassKind;

/// Reserved height of one viewport overlay row (Tier 3 `toolbar.height`).
fn row_h() -> f32 {
    openember_ui::design_tokens::tier3::toolbar::HEIGHT
}
/// Gap between viewport overlay rows (Tier 2 density gap).
fn row_gap() -> f32 {
    openember_ui::design_tokens::tier2::density::comfortable::DENSITY_GAP
}
/// Width kept clear at the right of row 0 for the quality chip.
fn quality_slot_w() -> f32 {
    openember_ui::design_tokens::tier3::toolbar::PAD_X * 2.0 + 96.0
}

/// The reserved rect of overlay row `row` (0 pass strip, 1 camera strip,
/// 2 domain strip) at the top-left of the viewport. Rows come from the
/// toolbar tokens, so two overlay rows can never share space. Row 0 leaves
/// room on its right for the quality chip; rows are 16 px in from the edge.
pub fn slot(viewport: Rect, row: usize) -> Rect {
    let top = viewport.min.y + 6.0 + row as f32 * (row_h() + row_gap());
    let width = if row == 0 {
        viewport.width() - 16.0 - quality_slot_w()
    } else {
        viewport.width() - 16.0
    };
    Rect::from_min_size(
        pos2(viewport.min.x + 8.0, top),
        egui::vec2(width.max(0.0), row_h()),
    )
}

/// The rect of the quality chip at the right of row 0.
pub fn quality_rect(viewport: Rect) -> Rect {
    let full = slot(viewport, 0);
    let top = viewport.min.y + 6.0;
    Rect::from_min_max(
        pos2(full.max.x + row_gap(), top),
        pos2(viewport.max.x - 8.0, top + row_h()),
    )
}

/// A row of labelled pass buttons at the top of the viewport.
///
/// Returns true on the frame the user picks another pass.
pub fn bar(ui: &mut Ui, viewport: Rect, pass: &mut Pass) -> bool {
    let mut chosen = None;
    let slot = slot(viewport, 0);
    let area = Area::new(egui::Id::unique("openember_pass_bar"))
        .order(Order::Middle)
        .fixed_pos(slot.min)
        .constrain_to(slot);
    area.show(ui.ctx(), |ui| {
        ui.set_max_size(slot.size());
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                // One scrolling strip, confined to its reserved row, so the
                // pass list can never run past the viewport edge.
                egui::ScrollArea::horizontal()
                    .id_salt("openember_pass_strip")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for option in Pass::ALL {
                                let active = *pass == option;
                                let label = RichText::new(option.label())
                                    .size(theme::FONT_SMALL)
                                    .color(if active {
                                        theme::text()
                                    } else {
                                        theme::muted()
                                    });
                                let button = ui.selectable_label(active, label);
                                let button = if option == Pass::Pressure {
                                    button.on_hover_text("pressure field of the projection solve")
                                } else {
                                    button
                                };
                                if button.clicked() {
                                    chosen = Some(option);
                                }
                            }
                        });
                    });
            });
    });
    match chosen {
        Some(option) if option != *pass => {
            *pass = option;
            true
        }
        _ => false,
    }
}

/// Paints a line of text on an overlay chip, so it reads on any picture.
fn chip_text(ui: &Ui, at: egui::Pos2, align: Align2, text: &str, size: f32, colour: egui::Color32) {
    let painter = ui.painter();
    let font = FontId::proportional(size);
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), colour);
    let size = galley.size();
    let (left, right) = match align {
        Align2::RIGHT_TOP => (at.x - size.x - 6.0, at.x + 6.0),
        _ => (at.x - 6.0, at.x + size.x + 6.0),
    };
    let chip = Rect::from_min_max(pos2(left, at.y - 3.0), pos2(right, at.y + size.y + 3.0));
    painter.rect_filled(chip, theme::RADIUS_PANEL, theme::overlay());
    painter.text(at, align, text, font, colour);
    let _ = painter;
}

/// The pass name in the corner, with the EmberGen output chosen for the pass.
///
/// The first line is the output of the pass (`Combined`, `Motion Vector`,
/// `Six Point`, `Data`) and the second is what that output shows. A pass with
/// no choice keeps its own name and note.
pub fn corner_kind(ui: &Ui, viewport: Rect, pass: Pass, kind: Option<PassKind>, note: &str) {
    // A measured stack anchored to the bottom right corner: the title chip,
    // then the note line under it. Each row is measured before it is placed,
    // so the chip can never sit on the note line.
    let title = kind.map_or(pass.label(), PassKind::label);
    let sub = match kind {
        Some(kind) => format!("{} · {}", kind.note(), kind.channels().join(", ")),
        None => match pass {
            Pass::Beauty => "graded look",
            Pass::Density => "density, no lighting",
            Pass::Temperature => "temperature, fire ramp",
            Pass::Velocity => "velocity direction as RGB",
            Pass::Pressure => "solver pressure",
            Pass::Matte => "white on transparent",
            Pass::Depth => "depth between the box planes",
            Pass::Isosurface => "density surface, gradient shading",
            Pass::Shaded => "graded look, stronger light",
            Pass::SixPoint => "six point directional lighting",
            Pass::Fuel => "fuel field, fuel ramp",
            Pass::Emission => "emitted light only",
            Pass::MotionVector => "flow X and Y, biased to mid grey",
            Pass::Normal => "density gradient normal",
            Pass::Shadow => "shadow transmittance, white is lit",
            Pass::Scattering => "scattered light, no emission",
        }
        .to_owned(),
    };
    let right = viewport.max.x - 24.0;
    let room = (viewport.width() - 48.0).max(0.0);
    let title_font = FontId::proportional(openember_ui::design_tokens::tier1::FONT_100.0);
    let sub_font = FontId::proportional(openember_ui::design_tokens::tier1::FONT_75.0);
    let painter = ui.painter_at(viewport);
    let tsize = painter
        .layout_no_wrap(title.to_owned(), title_font.clone(), theme::text())
        .size();
    let ssize = painter
        .layout_no_wrap(sub.clone(), sub_font.clone(), theme::muted())
        .size();
    let pad = egui::vec2(6.0, 3.0);
    let bottom = viewport.max.y - 12.0;
    let sub_rect = Rect::from_min_size(
        pos2(right - ssize.x - pad.x, bottom - ssize.y - pad.y),
        ssize + pad * 2.0,
    );
    let title_rect = Rect::from_min_size(
        pos2(
            right - tsize.x - pad.x,
            sub_rect.min.y - 4.0 - (tsize.y + pad.y * 2.0),
        ),
        tsize + pad * 2.0,
    );
    let (shown_title, cut_title) =
        openember_ui::primitives::elide(&painter, title, title_font.clone(), room - pad.x * 2.0);
    let (shown_sub, cut_sub) =
        openember_ui::primitives::elide(&painter, &sub, sub_font.clone(), room - pad.x * 2.0);
    let _ = (cut_title, cut_sub);
    let round = egui::CornerRadius::same(openember_ui::design_tokens::tier1::RADIUS_MD.0);
    painter.rect_filled(title_rect, round, theme::overlay());
    painter.text(
        pos2(title_rect.min.x + pad.x, title_rect.min.y + pad.y),
        Align2::LEFT_TOP,
        shown_title,
        title_font,
        theme::text(),
    );
    painter.rect_filled(sub_rect, round, theme::overlay());
    painter.text(
        pos2(sub_rect.min.x + pad.x, sub_rect.min.y + pad.y),
        Align2::LEFT_TOP,
        shown_sub,
        sub_font,
        theme::muted(),
    );
    if !note.is_empty() {
        chip_text(
            ui,
            pos2(viewport.min.x + 12.0, viewport.max.y - 18.0),
            Align2::LEFT_TOP,
            note,
            openember_ui::design_tokens::tier1::FONT_75.0,
            theme::muted(),
        );
    }
}

/// The pass asked for by `OPENEMBER_PASS`, for a headless capture.
pub fn from_env() -> Option<Pass> {
    std::env::var("OPENEMBER_PASS")
        .ok()
        .and_then(|name| Pass::from_name(&name))
}

/// A Library button at the top right of the viewport, under the pass name.
pub fn library_button(ui: &mut Ui, viewport: Rect) -> bool {
    let mut clicked = false;
    // Row 1, right end: clear of the quality chip in row 0.
    let row = slot(viewport, 1);
    let area = Area::new(egui::Id::unique("openember_library_button"))
        .order(Order::Middle)
        .fixed_pos(egui::pos2(row.max.x, row.min.y))
        .pivot(egui::Align2::RIGHT_TOP)
        .constrain_to(row);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                if ui
                    .button(RichText::new("Library").size(theme::FONT_SMALL))
                    .clicked()
                {
                    clicked = true;
                }
            });
    });
    clicked
}

/// The domain picker over the viewport: Composite, one domain, or all domains
/// as boxes. Returns true when the pick changed.
pub fn domain_bar(ui: &mut Ui, viewport: Rect, names: &[String], view: &mut DomainView) -> bool {
    if names.is_empty() {
        return false;
    }
    let mut chosen = None;
    let slot = slot(viewport, 2);
    let area = Area::new(egui::Id::unique("openember_domain_bar"))
        .order(Order::Middle)
        .fixed_pos(slot.min)
        .constrain_to(slot);
    area.show(ui.ctx(), |ui| {
        ui.set_max_size(slot.size());
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.label(
                        RichText::new("Domains")
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                    let options = std::iter::once((DomainView::Composite, "Composite".to_string()))
                        .chain(
                            names
                                .iter()
                                .enumerate()
                                .map(|(index, name)| (DomainView::Single(index), name.clone())),
                        )
                        .chain(std::iter::once((DomainView::Boxes, "Boxes".to_string())));
                    for (option, label) in options {
                        let active = *view == option;
                        let text = RichText::new(label)
                            .size(theme::FONT_SMALL)
                            .color(if active {
                                theme::text()
                            } else {
                                theme::muted()
                            });
                        let button = ui.selectable_label(active, text);
                        let button = match option {
                            DomainView::Composite => button
                                .on_hover_text("show every enabled domain blended in list order"),
                            DomainView::Single(_) => button.on_hover_text("show this domain alone"),
                            DomainView::Boxes => {
                                button.on_hover_text("show every domain as a bounding box")
                            }
                        };
                        if button.clicked() {
                            chosen = Some(option);
                        }
                    }
                });
            });
    });
    match chosen {
        Some(option) if option != *view => {
            *view = option;
            true
        }
        _ => false,
    }
}
