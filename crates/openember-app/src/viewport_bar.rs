//! The pass selector over the viewport and the pass name in its corner.

use egui::{Align2, Area, FontId, Order, Rect, RichText, Stroke, Ui, pos2};
use openember_render::Pass;
use openember_ui::{DomainView, theme};

use crate::pass_kind::PassKind;

/// A row of labelled pass buttons at the top of the viewport.
///
/// Returns true on the frame the user picks another pass.
pub fn bar(ui: &mut Ui, viewport: Rect, pass: &mut Pass) -> bool {
    let mut chosen = None;
    let area = Area::new(egui::Id::unique("openember_pass_bar"))
        .order(Order::Middle)
        .fixed_pos(viewport.min + egui::vec2(8.0, 6.0))
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for option in Pass::ALL {
                        let active = *pass == option;
                        let label = RichText::new(option.label()).size(theme::FONT_SMALL).color(
                            if active {
                                theme::text()
                            } else {
                                theme::muted()
                            },
                        );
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
    // The bottom right corner, clear of the pass tabs and the Library button.
    let at = pos2(viewport.max.x - 24.0, viewport.max.y - 40.0);
    let title = kind.map_or(pass.label(), PassKind::label);
    chip_text(ui, at, Align2::RIGHT_TOP, title, 13.0, theme::text());
    if let Some(kind) = kind {
        // The note, then the channels the file of this pass writes.
        chip_text(
            ui,
            at + egui::vec2(0.0, 22.0),
            Align2::RIGHT_TOP,
            &format!("{} · {}", kind.note(), kind.channels().join(", ")),
            11.0,
            theme::muted(),
        );
        if !note.is_empty() {
            chip_text(
                ui,
                pos2(viewport.min.x + 12.0, viewport.max.y - 18.0),
                Align2::LEFT_TOP,
                note,
                11.0,
                theme::muted(),
            );
        }
        return;
    }
    let sub = match pass {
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
    };
    chip_text(
        ui,
        at + egui::vec2(0.0, 22.0),
        Align2::RIGHT_TOP,
        sub,
        11.0,
        theme::muted(),
    );
    if !note.is_empty() {
        chip_text(
            ui,
            pos2(viewport.min.x + 12.0, viewport.max.y - 18.0),
            Align2::LEFT_TOP,
            note,
            11.0,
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
    let area = Area::new(egui::Id::unique("openember_library_button"))
        .order(Order::Middle)
        .fixed_pos(egui::pos2(viewport.max.x - 78.0, viewport.min.y + 56.0))
        .constrain_to(viewport);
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
    let area = Area::new(egui::Id::unique("openember_domain_bar"))
        .order(Order::Middle)
        .fixed_pos(viewport.min + egui::vec2(8.0, 62.0))
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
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
