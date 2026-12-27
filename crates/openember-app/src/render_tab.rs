//! The Render tab: one small dropdown per pass, the way EmberGen does it.
//!
//! Every pass of the scene gets a row with its name and a dropdown of the four
//! outputs: Combined, Motion Vector, Six Point and Data. The choice is kept in
//! the view settings, so the viewport corner, the written file name and the
//! channels of that file all follow it.

use egui::{Area, Order, Rect, RichText, Stroke};
use openember_library::settings::ViewSettings;
use openember_render::Pass;
use openember_ui::theme;

use crate::pass_kind::{PassKind, kind_for, set_kind};

/// Draws the per-pass panel over the viewport.
///
/// `layer_names` are the pass names of the scene, for example `beauty` and
/// `velocity`. Clicking a name shows that pass in the viewport; a dropdown
/// picks what the pass shows and writes. True when something changed.
pub fn panel(
    ui: &mut egui::Ui,
    viewport: Rect,
    view: &mut ViewSettings,
    layer_names: &[&'static str],
    current: &mut Pass,
) -> bool {
    if layer_names.is_empty() {
        return false;
    }
    // Clear of the pass buttons and the camera bar at the top of the view.
    let at = viewport.min + egui::vec2(8.0, 78.0);
    let mut changed = false;
    let area = Area::new(egui::Id::unique("openember_render_passes"))
        .order(Order::Middle)
        .fixed_pos(at)
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_min_width(268.0);
                ui.label(
                    RichText::new("Render passes")
                        .size(theme::FONT_SMALL)
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new("each pass picks what it shows and writes")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                ui.add_space(2.0);
                for name in layer_names {
                    if row(ui, view, name, current) {
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// One pass row: its name and the kind dropdown. True when it changed.
fn row(ui: &mut egui::Ui, view: &mut ViewSettings, name: &'static str, current: &mut Pass) -> bool {
    let pass = Pass::from_name(name);
    let shown = pass.is_some_and(|pass| pass == *current);
    let kind = kind_for(view, name);
    let mut changed = false;
    ui.horizontal(|ui| {
        let label = RichText::new(pass.map_or(name, Pass::label))
            .size(theme::FONT_SMALL)
            .color(if shown {
                theme::accent()
            } else {
                theme::text()
            });
        let response = ui
            .add(egui::Label::new(label).sense(egui::Sense::click()))
            .on_hover_text("show this pass in the viewport");
        if response.clicked()
            && let Some(pass) = pass
        {
            let shown_pass = kind.view_pass(pass);
            if *current != shown_pass {
                *current = shown_pass;
                changed = true;
            }
        }
        ui.add_space(8.0);
        egui::ComboBox::from_id_salt(("openember_pass_kind", name))
            .selected_text(RichText::new(kind.label()).size(theme::FONT_SMALL))
            .width(128.0)
            .show_ui(ui, |ui| {
                for option in PassKind::ALL {
                    let item = ui.selectable_label(option == kind, option.label());
                    if item.on_hover_text(option.note()).clicked() && option != kind {
                        set_kind(view, name, option);
                        // The dropdown picks the image now on screen, so the
                        // viewport never shows a pass that disagrees with it.
                        *current = option.view_pass(pass.unwrap_or(*current));
                        changed = true;
                    }
                }
            })
            .response
            .on_hover_text(kind.note());
    });
    changed
}
