//! Dev-only workbench view: every primitive of the design system in every
//! state. Shown by `openember --ui-shot <png> --view workbench` (dark) and
//! with `OPENEMBER_LIGHT=1` (light). It is a specimen page, not a product
//! screen: it draws only the primitives in `openember_ui::primitives` and
//! `openember_ui::controls`, so a design defect shows up here first.

use crate::app::{DrawOut, State};
use egui::{Align, FontId, Layout, Rect, RichText, Ui, vec2};
use openember_ui::design_tokens::{tier1, tier3};
use openember_ui::primitives::{self, ButtonKind};
use openember_ui::{controls, theme};

impl State {
    pub(crate) fn draw_workbench(&mut self, ui: &mut Ui) -> DrawOut {
        ui.painter().rect_filled(ui.max_rect(), 0.0, theme::bg());
        let page = egui::Frame::NONE
            .fill(theme::bg())
            .inner_margin(primitives::panel_pad());
        page.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("OpenEmber workbench")
                        .font(FontId::proportional(tier1::FONT_200.0))
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new(if theme::light_mode() { "light" } else { "dark" })
                        .font(FontId::proportional(tier1::FONT_100.0))
                        .color(theme::muted()),
                );
                ui.label(
                    RichText::new(if primitives::compact() {
                        "compact"
                    } else {
                        "comfortable"
                    })
                    .font(FontId::proportional(tier1::FONT_100.0))
                    .color(theme::muted()),
                );
            });
            ui.add_space(primitives::section_gap());
            egui::ScrollArea::vertical()
                .id_salt("workbench")
                .show(ui, |ui| {
                    ui.columns(3, |cols| {
                        // Column 1: the Node Info specimen, buttons, badges, tabs.
                        node_info_case(&mut cols[0]);
                        buttons(&mut cols[0]);
                        tabs_and_segments(&mut cols[0]);
                        fields(&mut cols[0]);
                        // Column 2: text controls, lists, table, toast, status.
                        text_controls(&mut cols[1]);
                        lists_and_table(&mut cols[1]);
                        messages(&mut cols[1]);
                        // Column 3: toolbar overflow, split pane, dialog.
                        toolbars(&mut cols[2]);
                        split(&mut cols[2]);
                        dialog_case(&mut cols[2]);
                    });
                });
        });
        DrawOut::default()
    }
}

fn heading(ui: &mut Ui, title: &str) {
    primitives::section(ui, title);
}

fn node_info_case(ui: &mut Ui) {
    heading(ui, "Node Info");
    let mut info_tab = 0usize;
    let mut query = String::from("temperature");
    let icon_side = 12.0f32.max(theme::FONT_SMALL).max(12.0 + theme::SPACE_8);
    let icons_w = icon_side * 2.0 + theme::SPACE_4;
    let avail = ui.available_width().max(1.0);
    controls::tabs_with_trailing(
        ui,
        &["Properties", "Stats"],
        &mut info_tab,
        true,
        (avail * 0.48).max(icons_w),
        |ui| {
            let room = ui.available_width().max(0.0);
            let filter_w = (room - icons_w - theme::SPACE_4).max(0.0);
            if filter_w >= theme::FONT_LABEL * 4.0 + theme::SPACE_8 * 2.0 {
                let mut field_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            ui.cursor().min,
                            vec2(filter_w, primitives::toolbar_h()),
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                controls::filter_field(&mut field_ui, &mut query, "filter rows");
                ui.add_space(filter_w + theme::SPACE_4);
            }
            openember_ui::icons::icon_button(ui, "ellipsis", 12.0, theme::muted(), "row menu");
            openember_ui::icons::icon_button(ui, "key", 12.0, theme::muted(), "key filter");
        },
    );
    let mut tab = 1usize;
    controls::tabs(
        ui,
        &[
            "General",
            "A very long parameter tab name that has to elide",
        ],
        &mut tab,
        true,
    );
    primitives::section_action(ui, "TIMING CONTROL", "Reset");
    let mut dt = 0.016f32;
    primitives::slider_field(ui, "dt (s)", &mut dt, 0.001..=0.05);
    let mut substeps = 2.0f32;
    primitives::slider_field(ui, "Substeps", &mut substeps, 1.0..=4.0);
    let mut quality = 2usize;
    controls::segmented(
        ui,
        &["Low", "Medium", "High", "Ultra"],
        &mut quality,
        true,
        false,
    );
    primitives::field_row_wide(ui, "A very long node name that must elide", |ui, _| {
        primitives::text_line(
            ui,
            "a very long value that cannot collide with the label",
            theme::FONT_SMALL,
            theme::text(),
        );
    });
    primitives::text_line(
        ui,
        "Summary: a very long node summary that elides inside its row with a tooltip",
        theme::FONT_SMALL,
        theme::muted(),
    );
    ui.add_space(primitives::density_gap());
}

fn buttons(ui: &mut Ui) {
    heading(ui, "Buttons");
    for kind in [
        ButtonKind::Primary,
        ButtonKind::Accent,
        ButtonKind::Negative,
        ButtonKind::Quiet,
    ] {
        ui.horizontal(|ui| {
            primitives::button(ui, "Apply", kind, true);
            primitives::button(ui, "Disabled", kind, false);
        });
    }
    ui.horizontal(|ui| {
        primitives::badge(ui, "Live", theme::positive());
        primitives::badge(ui, "Cached", theme::accent());
        primitives::badge(ui, "Stale", theme::notice());
        primitives::badge(ui, "Error", theme::negative());
    });
}

fn tabs_and_segments(ui: &mut Ui) {
    heading(ui, "Tabs");
    let labels = [
        "Parameters",
        "Solver",
        "Timing control",
        "Rendering",
        "Shading",
    ];
    let mut selected = 0usize;
    controls::tabs(ui, &labels, &mut selected, true);
    let mut selected = 1usize;
    controls::tabs(ui, &labels, &mut selected, false);

    heading(ui, "Segmented");
    let opts = ["Low", "Medium", "High", "Ultra"];
    let mut sel = 1usize;
    controls::segmented(ui, &opts, &mut sel, true, false);
    let mut sel = 2usize;
    controls::segmented(ui, &opts, &mut sel, true, true);
    let mut sel = 0usize;
    controls::segmented(ui, &opts, &mut sel, false, false);
}

fn fields(ui: &mut Ui) {
    heading(ui, "Fields");
    // 0.58.0 flame sheets and smoke column controls: the same token-styled
    // slider rows as the Simulation and Render Settings panels.
    let mut reaction = 12.0f32;
    primitives::slider_field(ui, "Reaction sheet", &mut reaction, 0.0..=32.0);
    let mut thickness = 0.14f32;
    primitives::slider_field(ui, "Sheet thickness (T)", &mut thickness, 0.02..=2.0);
    let mut curl = 3.2f32;
    primitives::slider_field(ui, "Curl strength (1/s)", &mut curl, 0.0..=8.0);
    let mut tear = 6.0f32;
    primitives::slider_field(ui, "Tear threshold (1/s)", &mut tear, 0.0..=50.0);
    let mut lean = 14.0f32;
    primitives::slider_field(ui, "Lean angle (deg)", &mut lean, -45.0..=45.0);
    let mut split = 0.9f32;
    primitives::slider_field(ui, "Smoke/fire split", &mut split, 0.0..=1.0);
    let mut absorption = 3.0f32;
    primitives::slider_field(ui, "Smoke absorption", &mut absorption, 0.0..=8.0);
    let mut soot = 7.0f32;
    primitives::slider_field(ui, "Soot density", &mut soot, 0.0..=8.0);
    controls::picker(ui, "Reaction sheet — disabled", false);
    controls::picker(ui, "Curl strength — disabled", false);
    controls::picker(ui, "Smoke/fire split — disabled", false);
    ui.add_space(primitives::density_gap());
    // 0.59.0 solver speed: Fast projection switch and pressure tolerance.
    let mut fast = true;
    controls::checkbox(ui, "Fast projection", &mut fast, true);
    let mut tol = 0.05f32;
    primitives::slider_field(ui, "Pressure tolerance", &mut tol, 0.0..=1.0);
    controls::picker(ui, "Fast projection — disabled", false);
    ui.add_space(primitives::density_gap());
    let mut dt = 0.016f32;
    primitives::slider_field(ui, "dt", &mut dt, 0.001..=0.1);
    let mut substeps = 2.0f32;
    primitives::slider_field(ui, "Substeps", &mut substeps, 1.0..=8.0);
    controls::picker(ui, "High quality", true);
    ui.add_space(primitives::density_gap());
    controls::picker(ui, "High quality — disabled", false);
    ui.add_space(primitives::density_gap());
    let mut query = String::from("vor");
    controls::combobox(
        ui,
        &mut query,
        &["vortex_plume", "volcano", "volume"],
        true,
        true,
        false,
        "No matches",
    );
    ui.add_space(primitives::density_gap());
    let mut query = String::from("zzz");
    controls::combobox(ui, &mut query, &[], true, true, false, "No matches");
    ui.add_space(primitives::density_gap());
    let mut query = String::new();
    controls::combobox(ui, &mut query, &["a"], true, true, true, "No matches");
}

fn text_controls(ui: &mut Ui) {
    heading(ui, "Checkbox, switch, disclosure");
    let mut on = true;
    controls::checkbox(ui, "Show grid", &mut on, true);
    let mut off = false;
    controls::checkbox(ui, "Disabled checkbox", &mut off, false);
    let mut sw = true;
    primitives::switch(ui, "Looping", &mut sw);
    let mut open = true;
    controls::disclosure(ui, "Grids", &mut open, true);
    let mut closed = false;
    controls::disclosure(ui, "Emitters (closed)", &mut closed, true);
    let mut disabled = false;
    controls::disclosure(ui, "Disabled disclosure", &mut disabled, false);
}

fn lists_and_table(ui: &mut Ui) {
    heading(ui, "Scroll list");
    let rows = [
        "vortex_plume",
        "campfire",
        "volcano",
        "ink drop",
        "a very long preset name that must elide with a tooltip",
    ];
    controls::scroll_list(
        ui,
        "wb_list",
        &rows,
        4.0 * primitives::row_h(),
        Some(1),
        "Nothing here",
    );
    controls::scroll_list(
        ui,
        "wb_list_empty",
        &[],
        primitives::row_h(),
        None,
        "No presets in this folder",
    );
    heading(ui, "Table");
    let headers = ["Preset", "Grid", "Time"];
    let data = vec![
        vec![
            "vortex_plume".to_string(),
            "128³".to_string(),
            "4.2 s".to_string(),
        ],
        vec![
            "campfire".to_string(),
            "256³".to_string(),
            "236 s".to_string(),
        ],
        vec![
            "a very long preset name that must elide".to_string(),
            "256³".to_string(),
            "999 s".to_string(),
        ],
    ];
    controls::table(
        ui,
        &headers,
        &data,
        &[3.0, 1.0, 1.0],
        primitives::row_h(),
        "No rows",
    );
    controls::table(
        ui,
        &headers,
        &[],
        &[3.0, 1.0, 1.0],
        primitives::row_h(),
        "No rows",
    );
}

fn messages(ui: &mut Ui) {
    heading(ui, "Toast");
    for kind in [
        controls::StatusKind::Info,
        controls::StatusKind::Positive,
        controls::StatusKind::Notice,
        controls::StatusKind::Negative,
    ] {
        controls::toast(
            ui,
            kind,
            "Saved vortex_plume.ember with a long note that has to elide",
            "Undo",
        );
        ui.add_space(tier3::toast::GAP);
    }
    heading(ui, "Status bar");
    let cells = [
        ("VRAM", "3.2 / 8.0 GB"),
        ("GPU", "41 %"),
        ("Sim", "12.9 ms"),
        ("Particles", "1 204 553"),
    ];
    controls::status_bar(ui, &cells);
    heading(ui, "CPU notice banner");
    egui::Frame::new()
        .fill(theme::notice())
        .stroke(egui::Stroke::new(1.0, theme::line()))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                openember_ui::icons::icon(ui, "alert", 14.0, theme::text());
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Running on the CPU: CPU simulation is forced (OPENEMBER_CPU=1).",
                    )
                    .size(theme::FONT_SMALL)
                    .color(theme::text()),
                );
            });
        });
}

fn toolbars(ui: &mut Ui) {
    heading(ui, "Toolbar overflow");
    let items = [
        controls::ToolbarItem::plain("Snap step", "circle", "", 4),
        controls::ToolbarItem::plain("Fit keys", "circle", "", 3),
        controls::ToolbarItem::plain("Reset zoom", "circle", "", 2),
        controls::ToolbarItem::plain("Loop in", "circle", "", 1),
        controls::ToolbarItem {
            enabled: false,
            ..controls::ToolbarItem::plain("Loop out", "circle", "", 0)
        },
    ];
    for width in [520.0f32, 340.0, 150.0] {
        let (area, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), primitives::toolbar_h()),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(area, 0.0, theme::surface());
        let rect = egui::Rect::from_min_size(area.min, egui::vec2(width, primitives::toolbar_h()));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        controls::toolbar(&mut child, &items, &mut |_| {}, "More tools");
    }
}

fn split(ui: &mut Ui) {
    heading(ui, "Split pane");
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 4.0 * primitives::toolbar_h()),
        egui::Sense::hover(),
    );
    let s = controls::split_rects(
        area,
        0.5,
        true,
        tier3::field::LABEL_COL,
        tier3::field::VALUE_COL,
    );
    ui.painter().rect_filled(s.first, 0.0, theme::surface());
    ui.painter().rect_filled(s.second, 0.0, theme::surface_2());
    controls::split_pane(ui, s);
}

fn dialog_case(ui: &mut Ui) {
    heading(ui, "Dialog");
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 7.0 * primitives::toolbar_h()),
        egui::Sense::hover(),
    );
    controls::dialog(
        ui,
        area,
        "Delete preset",
        &[
            "This removes vortex_plume from the library folder.",
            "The file cannot be restored.",
        ],
        &["Cancel", "Delete"],
    );
}
