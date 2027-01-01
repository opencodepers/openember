//! The thin status bar across the very bottom of the window.
//!
//! It shows the figures the app measures, and `-` for the ones it does not
//! have. The text comes from [`crate::layout::status_line`], so a test can read
//! the same string.

use egui::{RichText, Ui};
use openember_ui::{icons, theme};

use crate::layout::StatusFacts;

/// Height of the bar in logical points.
pub const HEIGHT: f32 = 22.0;

/// Draws the bar and returns the rect it took.
pub fn bar(ui: &mut Ui, facts: &StatusFacts) -> egui::Rect {
    egui::Panel::bottom("openember_status")
        .exact_size(HEIGHT)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(theme::surface())
                .stroke(egui::Stroke::new(1.0, theme::line())),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(crate::layout::status_line(facts))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
            });
        })
        .response
        .rect
}

/// A clear banner at the top of the window when the CPU reference solver
/// runs because no suitable GPU adapter was found. Uses theme tokens so it
/// follows light and dark mode, and an Octicon alert glyph.
pub fn cpu_notice(ui: &mut Ui) -> egui::Rect {
    egui::Panel::top("openember_cpu_notice")
        .frame(
            egui::Frame::new()
                .fill(theme::notice())
                .stroke(egui::Stroke::new(1.0, theme::line())),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);
                icons::icon(ui, "alert", 14.0, theme::text());
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Running on the CPU: no compatible GPU adapter was found. Simulation uses the CPU reference solver and rendering uses the software adapter.",
                    )
                    .size(theme::FONT_SMALL)
                    .color(theme::text()),
                );
            });
        })
        .response
        .rect
}
