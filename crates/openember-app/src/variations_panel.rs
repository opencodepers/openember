//! The export variations window: a seeded plan, its full preview list and one
//! batch job through the render queue.
//!
//! The window edits [`VariationPlan`] inside the document, so a saved scene
//! opens with the same seed, count and axes. Every row can be copied into the
//! running scene as one undo step, and Run batch adds one job to the shared
//! render queue.

use egui::{RichText, Ui};
use openember_graph::{Document, VARIATION_PARAMS, VariationMode, VariationPlan, VariationRow};
use openember_io::export::ExportSettings;
use openember_ui::theme;

use crate::queue_panel::QueueUi;

/// What the window asked the frame to do after it closed.
#[derive(Default)]
pub struct VariationOutcome {
    /// True when the plan changed and the document needs saving.
    pub changed: bool,
    /// A row the artist asked to copy into the running scene.
    pub apply: Option<VariationRow>,
}

/// The window state.
pub struct VariationsPanel {
    /// True while the window is open.
    pub open: bool,
    note: String,
}

impl Default for VariationsPanel {
    fn default() -> Self {
        Self {
            open: false,
            note: "Run batch adds one render queue job: one subfolder per variation plus variations.json."
                .to_string(),
        }
    }
}

fn axis_icon(key: &str) -> &'static str {
    match key {
        "pressure_iterations" => "hash",
        "subgrid_strength" | "subgrid_scale" | "turbulence" => "graph",
        "resolution" => "apps",
        "projection_relax" => "sliders",
        "mac_cormack" => "workflow",
        "frames" => "clock",
        "fuel" | "colour" => "flame",
        "rate" => "rocket",
        "buoyancy" => "arrow-up",
        "vorticity" => "sync",
        _ => "gear",
    }
}

impl VariationsPanel {
    /// Draws the window. The caller applies the returned row or marks the
    /// document dirty.
    pub fn show(
        &mut self,
        ui: &Ui,
        document: &mut Document,
        base: &ExportSettings,
        queue: &mut QueueUi,
    ) -> VariationOutcome {
        let mut outcome = VariationOutcome::default();
        if !self.open {
            return outcome;
        }
        let mut open = self.open;
        let frame = egui::Frame::window(&ui.ctx().style_of(egui::Theme::Dark))
            .fill(theme::surface())
            .stroke(egui::Stroke::new(1.0, theme::line()));
        egui::Window::new("Export variations")
            .open(&mut open)
            .collapsible(false)
            .frame(frame)
            .default_pos(egui::pos2(170.0, 62.0))
            .default_size([850.0, 760.0])
            .min_width(760.0)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                outcome.changed |= self.settings(ui, &mut document.variation_plan);
                ui.add_space(8.0);
                theme::section_header(ui, "Varied parameters");
                self.axes(ui, &mut document.variation_plan, &mut outcome.changed);
                ui.add_space(8.0);
                theme::section_header(ui, "Preview list");
                let rows = document.variation_plan.rows();
                self.preview(ui, &rows, &mut outcome);
                ui.add_space(8.0);
                ui.separator();
                self.buttons(ui, document, base, queue, &rows);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&self.note)
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
            });
        self.open = open;
        outcome
    }

    /// Seed, count and a short summary line.
    fn settings(&mut self, ui: &mut Ui, plan: &mut VariationPlan) -> bool {
        let mut changed = false;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "workflow", 16.0, theme::accent());
            ui.label(
                RichText::new("Export variations")
                    .size(theme::FONT_TITLE)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                RichText::new("Seeded plan, full preview, one batch job")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        });
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(theme::surface_2())
            .stroke(egui::Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    openember_ui::icons::icon(ui, "tag", 14.0, theme::muted());
                    ui.label(
                        RichText::new("Seed")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut plan.seed)
                                .speed(1.0)
                                .range(0..=u32::MAX),
                        )
                        .on_hover_text("The same seed gives the same list and the same output")
                        .changed();
                    ui.add_space(14.0);
                    openember_ui::icons::icon(ui, "list-unordered", 14.0, theme::muted());
                    ui.label(
                        RichText::new("Variations")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut plan.count)
                                .speed(1.0)
                                .range(1..=64),
                        )
                        .on_hover_text("How many rows the plan makes, 1 to 64")
                        .changed();
                    ui.add_space(14.0);
                    let enabled = plan.axes.iter().filter(|axis| axis.enabled).count();
                    ui.label(
                        RichText::new(format!(
                            "{enabled} parameter(s) vary · {} row(s)",
                            plan.count
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                });
            });
        changed
    }

    /// One row per parameter: on/off, mode and the bounds or step.
    fn axes(&mut self, ui: &mut Ui, plan: &mut VariationPlan, changed: &mut bool) {
        for axis in &mut plan.axes {
            let Some(param) = openember_graph::variation_param(&axis.key) else {
                continue;
            };
            let whole = param.whole;
            ui.horizontal(|ui| {
                openember_ui::icons::icon(ui, axis_icon(&axis.key), 14.0, theme::muted());
                *changed |= ui.checkbox(&mut axis.enabled, "").changed();
                ui.add_sized(
                    [175.0, 20.0],
                    egui::Label::new(RichText::new(param.label).size(theme::FONT_LABEL).color(
                        if axis.enabled {
                            theme::text()
                        } else {
                            theme::faint()
                        },
                    ))
                    .truncate(),
                )
                .on_hover_text(format!("{} · plan key {}", param.label, param.key));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let speed = if whole { 1.0 } else { 0.01 };
                    ui.add_enabled_ui(axis.enabled, |ui| {
                        ui.label(RichText::new("Step").small().color(theme::muted()));
                        *changed |= ui
                            .add(
                                egui::DragValue::new(&mut axis.step)
                                    .speed(speed)
                                    .range(0.0..=1000.0),
                            )
                            .on_hover_text("Step; zero means free seeded values in the range")
                            .changed();
                        ui.label(RichText::new("Max").small().color(theme::muted()));
                        *changed |= ui
                            .add(
                                egui::DragValue::new(&mut axis.max)
                                    .speed(speed)
                                    .range(-1000.0..=1000.0),
                            )
                            .changed();
                        ui.label(RichText::new("Min").small().color(theme::muted()));
                        *changed |= ui
                            .add(
                                egui::DragValue::new(&mut axis.min)
                                    .speed(speed)
                                    .range(-1000.0..=1000.0),
                            )
                            .changed();
                        // Right-to-left layout: add Step first so the pair
                        // reads Min/max · Step from left to right.
                        for mode in [VariationMode::Step, VariationMode::Range] {
                            let selected = axis.mode == mode;
                            if ui.selectable_label(selected, mode.label()).clicked() {
                                axis.mode = mode;
                                *changed = true;
                            }
                        }
                    });
                });
            });
        }
        // A saved document may predate a new axis; the normalization adds it
        // and the row appears on the next frame.
        let before = plan.axes.len();
        *plan = plan.normalized();
        if plan.axes.len() != before {
            // Only add missing rows without changing the artist's values.
            let mut existing = std::mem::take(&mut plan.axes);
            for param in VARIATION_PARAMS {
                if !existing.iter().any(|axis| axis.key == param.key) {
                    existing.push(openember_graph::VariationAxis::for_param(param));
                }
            }
            plan.axes = existing;
            *changed = true;
        }
    }

    /// The full list of rows to preview before render.
    fn preview(&mut self, ui: &mut Ui, rows: &[VariationRow], outcome: &mut VariationOutcome) {
        let enabled: Vec<&str> = rows
            .first()
            .map(|row| row.values.keys().map(String::as_str).collect())
            .unwrap_or_default();
        egui::Frame::new()
            .fill(theme::surface_2())
            .stroke(egui::Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("variation_plan_preview")
                    .max_height(300.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        egui::Grid::new("variation_plan_rows")
                            .num_columns(enabled.len() + 4)
                            .min_col_width(48.0)
                            .spacing([10.0, 5.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.label(RichText::new("Variation").size(theme::FONT_SMALL).color(theme::muted()));
                                ui.label(RichText::new("Seed").size(theme::FONT_SMALL).color(theme::muted()));
                                for key in &enabled {
                                    let label = openember_graph::variation_param(key)
                                        .map(|param| param.label)
                                        .unwrap_or(key);
                                    ui.label(
                                        RichText::new(label)
                                            .size(theme::FONT_SMALL)
                                            .color(theme::muted()),
                                    );
                                }
                                ui.label(RichText::new("Folder").size(theme::FONT_SMALL).color(theme::muted()));
                                ui.label("");
                                ui.end_row();
                                for row in rows {
                                    ui.label(
                                        RichText::new(&row.name)
                                            .size(theme::FONT_LABEL)
                                            .strong()
                                            .color(theme::text()),
                                    );
                                    ui.label(
                                        RichText::new(row.seed.to_string())
                                            .size(theme::FONT_SMALL)
                                            .color(theme::muted()),
                                    );
                                    for key in &enabled {
                                        let value = row.values.get(*key).copied().unwrap_or(0.0);
                                        let whole = openember_graph::variation_param(key)
                                            .is_some_and(|param| param.whole);
                                        let text = if whole {
                                            format!("{value:.0}")
                                        } else {
                                            format!("{value:.2}")
                                        };
                                        ui.label(
                                            RichText::new(text)
                                                .size(theme::FONT_LABEL)
                                                .color(theme::text()),
                                        );
                                    }
                                    ui.label(
                                        RichText::new(&row.folder)
                                            .size(theme::FONT_SMALL)
                                            .color(theme::muted()),
                                    );
                                    if openember_ui::icons::icon_text_button(
                                        ui,
                                        "copy",
                                        12.0,
                                        "Use",
                                        theme::FONT_SMALL,
                                        theme::accent(),
                                        "Copy this variation into the running scene as one undo step",
                                    )
                                    .clicked()
                                    {
                                        outcome.apply = Some(row.clone());
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });
        ui.label(
            RichText::new(format!(
                "{} variation(s) · each writes <out>/<name>/<folder>/ and the batch writes variations.json with seed, values, paths and hashes",
                rows.len()
            ))
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
        );
    }

    /// Run batch and Open queue.
    fn buttons(
        &mut self,
        ui: &mut Ui,
        document: &Document,
        base: &ExportSettings,
        queue: &mut QueueUi,
        rows: &[VariationRow],
    ) {
        ui.horizontal(|ui| {
            let run = ui
                .add_enabled(
                    !rows.is_empty(),
                    egui::Button::new(RichText::new("Run batch").strong()),
                )
                .on_hover_text("Add one batch job to the render queue and start it");
            if run.clicked() {
                match queue.enqueue_variation_batch(document, base, &document.variation_plan) {
                    Ok(id) => {
                        self.note = format!(
                            "Queued batch job #{id}: {} variation(s), one job. Open the render queue to watch it.",
                            rows.len()
                        );
                    }
                    Err(error) => self.note = error,
                }
            }
            if openember_ui::icons::icon_text_button(
                ui,
                "list-unordered",
                14.0,
                "Open render queue",
                theme::FONT_LABEL,
                theme::text(),
                "Show the render queue with the batch job",
            )
            .clicked()
            {
                queue.open = true;
            }
            ui.label(
                RichText::new(format!(
                    "{} · {}x{} · {} frame(s) at the batch default",
                    base.format.label(),
                    base.width,
                    base.height,
                    base.frames().max(1)
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_axis_icons_are_real_octicons() {
        for param in VARIATION_PARAMS {
            let icon = axis_icon(param.key);
            assert!(
                openember_ui::icons::has(icon),
                "{icon} for {} is not an Octicon",
                param.key
            );
        }
    }

    #[test]
    fn the_window_starts_closed() {
        let panel = VariationsPanel::default();
        assert!(!panel.open);
        assert!(panel.note.contains("variations.json"));
    }
}
