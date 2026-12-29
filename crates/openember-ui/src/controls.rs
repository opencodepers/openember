//! Second half of the OpenEmber primitive set: tabs, segmented controls,
//! pickers, combobox, checkbox, tooltip, disclosure, split pane, table, toast,
//! dialog, scroll list, status bar and the toolbar with owned overflow.
//!
//! Same rules as [`crate::primitives`]: every size, colour, radius, font size
//! and density step comes from [`crate::design_tokens`] or the Spectrum role
//! aliases in [`crate::theme`]. Text is measured and elided with the full text
//! in a tooltip. Every primitive owns its minimum sizes and reserved rows.

use crate::design_tokens::{tier1, tier2, tier3};
use crate::primitives::{control_h, density_gap, elide, field_h, ring, row_h, toolbar_h};
use egui::{
    Align2, Color32, FontId, Rect, Response, RichText, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

/// Lays out a row of `widths` columns inside `area` and returns one rect per
/// column. Never overlaps and never passes `area.max.x`.
pub use crate::primitives::row_rects as columns_in;

/// Shrinks `natural` column widths proportionally so that they and their gaps
/// fit in `avail` px. A column never gets less than `min` px and the result
/// never sums past `avail`, so two columns can never overlap or be clipped at
/// the right edge (it is cut with an ellipsis inside its own column instead).
pub fn fit_columns(natural: &[f32], gap: f32, avail: f32, min: f32) -> Vec<f32> {
    let n = natural.len();
    if n == 0 {
        return Vec::new();
    }
    let gaps = gap * n.saturating_sub(1) as f32;
    let room = (avail - gaps).max(0.0);
    let total: f32 = natural.iter().sum();
    if total <= room || total <= 0.0 {
        return natural.to_vec();
    }
    // Water-fill: give every column `min`, share the rest by natural width.
    let floor = min.min(room / n as f32);
    let flex = room - floor * n as f32;
    let extra: f32 = natural.iter().map(|w| (w - floor).max(0.0)).sum();
    natural
        .iter()
        .map(|w| {
            if extra > 0.0 {
                floor + (w - floor).max(0.0) * flex / extra
            } else {
                floor
            }
        })
        .collect()
}

/// Fills `area` with a row of `widths` columns, separated by `gap`, with the
/// left edge of every column. The last column ends at `area.max.x` or before,
/// never after it.
pub fn row_rects(area: Rect, widths: &[f32], gap: f32, height: f32) -> Vec<Rect> {
    let mut x = area.min.x;
    let mut out = Vec::with_capacity(widths.len());
    for w in widths {
        let r = Rect::from_min_size(pos2(x, area.min.y), vec2(*w, height.min(area.height())));
        out.push(r);
        x += *w + gap;
    }
    out
}

/// One tab: measured label with padding; the active tab gets an underline from
/// `tabs::INDICATOR`. Selection changes on click. Returns true on change.
pub fn tabs(ui: &mut Ui, labels: &[&str], selected: &mut usize, enabled: bool) -> bool {
    let font = FontId::proportional(tier1::FONT_100.0);
    let pad = tier3::tabs::ITEM_PAD_X;
    let natural: Vec<f32> = labels
        .iter()
        .map(|l| {
            ui.painter()
                .layout_no_wrap((*l).to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
                + pad * 2.0
        })
        .collect();
    let avail = ui.available_width().max(1.0);
    let widths = fit_columns(
        &natural,
        tier3::tabs::GAP,
        avail,
        pad * 2.0 + tier1::FONT_100.0,
    );
    let (row, _) = ui.allocate_exact_size(vec2(avail, toolbar_h()), egui::Sense::hover());
    let rects = row_rects(row, &widths, tier3::tabs::GAP, toolbar_h());
    let mut changed = false;
    for (i, rect) in rects.iter().enumerate() {
        let resp = ui.interact(
            *rect,
            ui.scope_id().with(("tabs", i)),
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        let active = i == *selected;
        let ink = if !enabled {
            crate::theme::faint()
        } else if active || resp.hovered() {
            crate::theme::text()
        } else {
            crate::theme::muted()
        };
        let (shown, cut) = elide(
            ui.painter(),
            labels[i],
            font.clone(),
            rect.width() - pad * 2.0,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            &shown,
            font.clone(),
            ink,
        );
        if active {
            let y = rect.max.y - tier3::tabs::INDICATOR;
            ui.painter().hline(
                rect.x_range(),
                y,
                Stroke::new(tier3::tabs::INDICATOR, crate::theme::brand()),
            );
        }
        if resp.has_focus() {
            ring(ui.painter(), rect.shrink(tier3::tabs::INDICATOR));
        }
        let resp = if cut {
            resp.on_hover_text(labels[i])
        } else {
            resp
        };
        if enabled && resp.clicked() && !active {
            *selected = i;
            changed = true;
        }
    }
    changed
}

/// A tab strip with a measured trailing cluster on the right, such as a
/// filter field and its icon buttons. The tabs get the remaining width, elide
/// inside it, and never overlap the trailing controls. Returns true when the
/// selected tab changed.
pub fn tabs_with_trailing(
    ui: &mut Ui,
    labels: &[&str],
    selected: &mut usize,
    enabled: bool,
    trailing_width: f32,
    trailing: impl FnOnce(&mut Ui),
) -> bool {
    let height = toolbar_h();
    let gap = tier3::tabs::GAP;
    let avail = ui.available_width().max(1.0);
    let min_tabs = tier1::FONT_100.0 + tier3::tabs::ITEM_PAD_X * 2.0;
    let reserved = trailing_width
        .max(0.0)
        .min((avail - min_tabs - gap).max(0.0));
    let (row, _) = ui.allocate_exact_size(vec2(avail, height), egui::Sense::hover());
    let tabs_w = (avail - reserved - if reserved > 0.0 { gap } else { 0.0 }).max(0.0);
    let tabs_rect = Rect::from_min_size(row.min, vec2(tabs_w, height));
    let mut changed = false;
    {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(tabs_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let mut pick = *selected;
        if tabs(&mut child, labels, &mut pick, enabled) {
            *selected = pick;
            changed = true;
        }
    }
    if reserved > 0.0 {
        let trailing_rect = Rect::from_min_size(
            pos2(row.max.x - reserved, row.min.y),
            vec2(reserved, height),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(trailing_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.spacing_mut().item_spacing.x = tier3::tabs::GAP;
        trailing(&mut child);
    }
    changed
}

/// A single-line filter field in the current row width, at the field height.
pub fn filter_field(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    let width = ui.available_width().max(1.0);
    ui.add_sized(
        vec2(width, field_h()),
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .font(egui::TextStyle::Small),
    )
}

/// Equal-width segmented control: one of `options` is on. `error` draws the
/// negative border (a value outside its allowed set), `enabled = false` the
/// disabled look. Returns true when the selection changed.
pub fn segmented(
    ui: &mut Ui,
    options: &[&str],
    selected: &mut usize,
    enabled: bool,
    error: bool,
) -> bool {
    let n = options.len();
    if n == 0 {
        return false;
    }
    let font = FontId::proportional(tier1::FONT_75.0);
    let avail = ui.available_width().max(1.0);
    let gap = tier3::segmented::GAP;
    let each = ((avail - gap * (n - 1) as f32) / n as f32).max(0.0);
    let widths = vec![each; n];
    let (row, _) = ui.allocate_exact_size(vec2(avail, field_h()), egui::Sense::hover());
    let rects = row_rects(row, &widths, gap, field_h());
    let radius = egui::CornerRadius::same(tier3::segmented::RADIUS as u8);
    let mut changed = false;
    for (i, rect) in rects.iter().enumerate() {
        let resp = ui.interact(
            *rect,
            ui.scope_id().with(("seg", i)),
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        let on = i == *selected;
        let fill = if !enabled {
            crate::theme::surface_2()
        } else if on {
            crate::theme::brand()
        } else if resp.hovered() {
            crate::theme::surface_3()
        } else {
            crate::theme::surface_2()
        };
        let ink = if !enabled {
            crate::theme::faint()
        } else if on {
            crate::theme::on_brand()
        } else {
            crate::theme::text()
        };
        ui.painter().rect_filled(*rect, radius, fill);
        if error {
            ui.painter().rect_stroke(
                *rect,
                radius,
                Stroke::new(tier2::ring::FOCUS_RING_WIDTH, crate::theme::negative()),
                StrokeKind::Inside,
            );
        }
        let (shown, cut) = elide(
            ui.painter(),
            options[i],
            font.clone(),
            rect.width() - tier3::segmented::ITEM_PAD_X,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            &shown,
            font.clone(),
            ink,
        );
        if resp.has_focus() {
            ring(ui.painter(), *rect);
        }
        let resp = if cut {
            resp.on_hover_text(options[i])
        } else {
            resp
        };
        if enabled && resp.clicked() && !on {
            *selected = i;
            changed = true;
        }
    }
    changed
}

/// A picker field: shows the current value, measured and elided, with a
/// chevron in a reserved slot. The caller shows the options (a popup, a
/// `combobox`, a dialog) when the response is clicked.
pub fn picker(ui: &mut Ui, value: &str, enabled: bool) -> Response {
    let font = FontId::proportional(tier1::FONT_100.0);
    let avail = ui.available_width().max(1.0);
    let (rect, response) = ui.allocate_exact_size(
        vec2(avail, field_h()),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let radius = egui::CornerRadius::same(tier3::field::RADIUS as u8);
    ui.painter()
        .rect_filled(rect, radius, crate::theme::surface_2());
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, crate::theme::line()),
        StrokeKind::Inside,
    );
    let chevron = tier3::field::PAD_X * 2.0;
    let (shown, cut) = elide(
        ui.painter(),
        value,
        font.clone(),
        rect.width() - tier3::field::PAD_X * 2.0 - chevron,
    );
    let ink = if enabled {
        crate::theme::text()
    } else {
        crate::theme::faint()
    };
    ui.painter().text(
        pos2(rect.min.x + tier3::field::PAD_X, rect.center().y),
        Align2::LEFT_CENTER,
        &shown,
        font,
        ink,
    );
    // Chevron: two strokes in the reserved right slot.
    let c = pos2(
        rect.max.x - tier3::field::PAD_X - chevron * 0.25,
        rect.center().y,
    );
    let w = chevron * 0.22;
    let stroke = Stroke::new(
        1.5,
        if enabled {
            crate::theme::muted()
        } else {
            crate::theme::faint()
        },
    );
    ui.painter().line_segment(
        [pos2(c.x - w, c.y - w * 0.5), pos2(c.x, c.y + w * 0.5)],
        stroke,
    );
    ui.painter().line_segment(
        [pos2(c.x, c.y + w * 0.5), pos2(c.x + w, c.y - w * 0.5)],
        stroke,
    );
    if response.has_focus() {
        ring(ui.painter(), rect);
    }
    if cut {
        response.on_hover_text(value)
    } else {
        response
    }
}

/// Searchable combobox: a query field and, when `open`, a list of measured
/// rows under it. Empty options show `empty_text` (the empty state). Returns
/// the clicked option.
pub fn combobox(
    ui: &mut Ui,
    query: &mut String,
    options: &[&str],
    open: bool,
    enabled: bool,
    error: bool,
    empty_text: &str,
) -> Option<usize> {
    let radius = egui::CornerRadius::same(tier3::field::RADIUS as u8);
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.add_enabled_ui(enabled, |ui| {
            let field = ui.add(
                egui::TextEdit::singleline(query)
                    .hint_text("Search")
                    .desired_width(tier3::field::VALUE_COL * 2.0)
                    .font(egui::TextStyle::Small),
            );
            if error {
                ui.painter().rect_stroke(
                    field.rect,
                    radius,
                    Stroke::new(1.0, crate::theme::negative()),
                    StrokeKind::Outside,
                );
            }
        });
    });
    if !open {
        return None;
    }
    let font = FontId::proportional(tier1::FONT_100.0);
    let row_h = row_h();
    let avail = ui.available_width().max(1.0);
    if options.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(avail, row_h), egui::Sense::hover());
        ui.painter()
            .rect_filled(r, radius, crate::theme::surface_2());
        ui.painter().text(
            pos2(r.min.x + tier3::field::PAD_X, r.center().y),
            Align2::LEFT_CENTER,
            empty_text,
            font,
            crate::theme::faint(),
        );
        return None;
    }
    for (i, option) in options.iter().enumerate() {
        let (r, resp) = ui.allocate_exact_size(vec2(avail, row_h), egui::Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(
                r,
                egui::CornerRadius::same(tier3::field::RADIUS as u8),
                crate::theme::surface_3(),
            );
        }
        let (shown, cut) = elide(
            ui.painter(),
            option,
            font.clone(),
            r.width() - tier3::field::PAD_X * 2.0,
        );
        ui.painter().text(
            pos2(r.min.x + tier3::field::PAD_X, r.center().y),
            Align2::LEFT_CENTER,
            &shown,
            font.clone(),
            crate::theme::text(),
        );
        if cut {
            resp.clone().on_hover_text(*option);
        }
        if enabled && resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// Checkbox with a measured label. Toggles `on` on click. Unchecked, checked,
/// hover, focus and disabled states are distinct.
pub fn checkbox(ui: &mut Ui, label: &str, on: &mut bool, enabled: bool) -> Response {
    let font = FontId::proportional(tier1::FONT_100.0);
    let box_side = tier1::FONT_100.0;
    let gap = tier3::segmented::GAP + tier3::segmented::ITEM_PAD_X * 0.5;
    let natural = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let width = (box_side + gap + natural).min(ui.available_width().max(box_side));
    let height = control_h();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, height),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    if enabled && response.clicked() {
        *on = !*on;
    }
    let b = Rect::from_min_size(
        pos2(rect.min.x, rect.center().y - box_side * 0.5),
        vec2(box_side, box_side),
    );
    let radius = egui::CornerRadius::same(tier3::segmented::RADIUS as u8);
    let fill = if !enabled {
        crate::theme::surface_2()
    } else if *on {
        crate::theme::brand()
    } else if response.hovered() {
        crate::theme::surface_3()
    } else {
        crate::theme::surface_2()
    };
    ui.painter().rect_filled(b, radius, fill);
    ui.painter().rect_stroke(
        b,
        radius,
        Stroke::new(1.0, crate::theme::line_strong()),
        StrokeKind::Inside,
    );
    if *on {
        let s = Stroke::new(
            2.0,
            if enabled {
                crate::theme::on_brand()
            } else {
                crate::theme::faint()
            },
        );
        ui.painter().line_segment(
            [
                pos2(b.min.x + box_side * 0.22, b.center().y),
                pos2(b.min.x + box_side * 0.44, b.max.y - box_side * 0.28),
            ],
            s,
        );
        ui.painter().line_segment(
            [
                pos2(b.min.x + box_side * 0.44, b.max.y - box_side * 0.28),
                pos2(b.max.x - box_side * 0.2, b.min.y + box_side * 0.3),
            ],
            s,
        );
    }
    let text_x = b.max.x + gap;
    let (shown, cut) = elide(
        ui.painter(),
        label,
        font.clone(),
        (rect.max.x - text_x).max(0.0),
    );
    let ink = if enabled {
        crate::theme::text()
    } else {
        crate::theme::faint()
    };
    ui.painter().text(
        pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        &shown,
        font,
        ink,
    );
    if response.has_focus() {
        ring(ui.painter(), b);
    }
    if cut {
        response.on_hover_text(label)
    } else {
        response
    }
}

/// Tooltip wrapper: shows the full text only when the primitive shortened it.
pub fn tooltip(response: Response, full: &str, shown: &str) -> Response {
    if shown == full || full.is_empty() {
        response
    } else {
        response.on_hover_text(full)
    }
}

/// Disclosure triangle and measured label; toggles `open` on click.
pub fn disclosure(ui: &mut Ui, label: &str, open: &mut bool, enabled: bool) -> Response {
    let font = FontId::proportional(tier1::FONT_100.0);
    let caret = tier3::field::PAD_X;
    let gap = tier3::toolbar::GAP;
    let natural = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let width = (caret + gap + natural).min(ui.available_width().max(caret));
    let height = row_h();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, height),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    if enabled && response.clicked() {
        *open = !*open;
    }
    let ink = if enabled {
        crate::theme::text()
    } else {
        crate::theme::faint()
    };
    let c = pos2(rect.min.x + caret * 0.5, rect.center().y);
    let r = caret * 0.35;
    let s = Stroke::new(1.5, crate::theme::muted());
    if *open {
        ui.painter()
            .line_segment([pos2(c.x - r, c.y - r * 0.5), pos2(c.x, c.y + r * 0.6)], s);
        ui.painter()
            .line_segment([pos2(c.x, c.y + r * 0.6), pos2(c.x + r, c.y - r * 0.5)], s);
    } else {
        ui.painter()
            .line_segment([pos2(c.x - r * 0.5, c.y - r), pos2(c.x + r * 0.6, c.y)], s);
        ui.painter()
            .line_segment([pos2(c.x + r * 0.6, c.y), pos2(c.x - r * 0.5, c.y + r)], s);
    }
    let text_x = c.x + caret * 0.5 + gap;
    let (shown, cut) = elide(
        ui.painter(),
        label,
        font.clone(),
        (rect.max.x - text_x).max(0.0),
    );
    ui.painter().text(
        pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        &shown,
        font,
        ink,
    );
    if response.has_focus() {
        ring(ui.painter(), rect);
    }
    if cut {
        response.on_hover_text(label)
    } else {
        response
    }
}

/// Three rects of a split pane: first side, divider handle, second side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub first: Rect,
    pub divider: Rect,
    pub second: Rect,
}

/// Splits `area` at `ratio` (0..1) along `vertical` (true: left and right)
/// and keeps both sides at least `min_first` / `min_second` px. The divider
/// is 4 px thick and is its own rect, so neither side can sit under the handle.
pub fn split_rects(
    area: Rect,
    ratio: f32,
    vertical: bool,
    min_first: f32,
    min_second: f32,
) -> Split {
    let thick = tier1::SPACE_50.0;
    let total = if vertical {
        area.width()
    } else {
        area.height()
    };
    let usable = (total - thick).max(0.0);
    let lo = min_first.min(usable);
    let hi = (usable - min_second).max(lo);
    let at = (usable * ratio.clamp(0.0, 1.0)).clamp(lo, hi);
    if vertical {
        let x0 = area.min.x;
        let first = Rect::from_min_max(area.min, pos2(x0 + at, area.max.y));
        let divider =
            Rect::from_min_max(pos2(x0 + at, area.min.y), pos2(x0 + at + thick, area.max.y));
        let second = Rect::from_min_max(pos2(x0 + at + thick, area.min.y), area.max);
        Split {
            first,
            divider,
            second,
        }
    } else {
        let y0 = area.min.y;
        let first = Rect::from_min_max(area.min, pos2(area.max.x, y0 + at));
        let divider =
            Rect::from_min_max(pos2(area.min.x, y0 + at), pos2(area.max.x, y0 + at + thick));
        let second = Rect::from_min_max(pos2(area.min.x, y0 + at + thick), area.max);
        Split {
            first,
            divider,
            second,
        }
    }
}

/// Draws a split-pane divider on `divider` and returns its drag response.
pub fn split_pane(ui: &mut Ui, split: Split) -> Response {
    let id = ui.scope_id().with("split_pane_divider");
    let response = ui.interact(split.divider, id, egui::Sense::drag());
    let colour = if response.hovered() || response.dragged() {
        crate::theme::brand()
    } else {
        crate::theme::line()
    };
    ui.painter().rect_filled(split.divider, 0.0, colour);
    if response.has_focus() {
        ring(ui.painter(), split.divider);
    }
    response
}

/// Column widths for a table: each column is at least `min_col`, shares the
/// rest by weight, and all columns plus gaps fit in `avail`.
pub fn column_widths(weights: &[f32], min_col: f32, gap: f32, avail: f32) -> Vec<f32> {
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let room = (avail - gap * n.saturating_sub(1) as f32).max(0.0);
    let total: f32 = weights.iter().map(|w| w.max(0.0)).sum();
    let floor = min_col.min(room / n as f32);
    let natural: Vec<f32> = if total > 0.0 {
        weights
            .iter()
            .map(|w| (room * w.max(0.0) / total).max(floor))
            .collect()
    } else {
        vec![room / n as f32; n]
    };
    fit_columns(&natural, gap, avail, floor)
}

/// Table: header row, data rows measured and elided in their own columns, an
/// empty state line when there are no rows. Returns the clicked row.
pub fn table(
    ui: &mut Ui,
    headers: &[&str],
    rows: &[Vec<String>],
    weights: &[f32],
    row_h: f32,
    empty_text: &str,
) -> Option<usize> {
    let font = FontId::proportional(tier1::FONT_75.0);
    let gap = density_gap();
    let avail = ui.available_width().max(1.0);
    let widths = column_widths(weights, tier1::FONT_75.0 * 2.0, gap, avail);
    let (head, _) = ui.allocate_exact_size(vec2(avail, row_h), egui::Sense::hover());
    ui.painter()
        .rect_filled(head, 0.0, crate::theme::surface_2());
    let mut clicked = None;
    for (c, cell) in row_rects(head, &widths, gap, row_h).iter().enumerate() {
        let text = headers.get(c).copied().unwrap_or("");
        let (shown, cut) = elide(ui.painter(), text, font.clone(), cell.width() - gap);
        ui.painter().text(
            pos2(cell.min.x + gap, cell.center().y),
            Align2::LEFT_CENTER,
            &shown,
            font.clone(),
            crate::theme::muted(),
        );
        if cut {
            let _ = ui
                .interact(*cell, ui.scope_id().with(("th", c)), egui::Sense::hover())
                .on_hover_text(text);
        }
    }
    if rows.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(avail, row_h), egui::Sense::hover());
        let (shown, _) = elide(
            ui.painter(),
            empty_text,
            font.clone(),
            r.width() - gap * 2.0,
        );
        ui.painter().text(
            pos2(r.min.x + gap, r.center().y),
            Align2::LEFT_CENTER,
            &shown,
            font,
            crate::theme::faint(),
        );
        return None;
    }
    for (ri, row) in rows.iter().enumerate() {
        let (r, resp) = ui.allocate_exact_size(vec2(avail, row_h), egui::Sense::click());
        if ri % 2 == 1 || resp.hovered() {
            ui.painter().rect_filled(
                r,
                0.0,
                if resp.hovered() {
                    crate::theme::surface_3()
                } else {
                    crate::theme::surface_2()
                },
            );
        }
        for (c, cell) in row_rects(r, &widths, gap, row_h).iter().enumerate() {
            let text = row.get(c).map(String::as_str).unwrap_or("");
            let (shown, cut) = elide(ui.painter(), text, font.clone(), cell.width() - gap);
            ui.painter().text(
                pos2(cell.min.x + gap, cell.center().y),
                Align2::LEFT_CENTER,
                &shown,
                font.clone(),
                crate::theme::text(),
            );
            if cut {
                let _ = ui
                    .interact(
                        *cell,
                        ui.scope_id().with(("td", ri, c)),
                        egui::Sense::hover(),
                    )
                    .on_hover_text(text);
            }
        }
        if resp.clicked() {
            clicked = Some(ri);
        }
    }
    clicked
}

/// Status kind for toasts and inline messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Positive,
    Notice,
    Negative,
}

fn status_colour(kind: StatusKind) -> Color32 {
    match kind {
        StatusKind::Info => crate::theme::accent(),
        StatusKind::Positive => crate::theme::positive(),
        StatusKind::Notice => crate::theme::notice(),
        StatusKind::Negative => crate::theme::negative(),
    }
}

/// Toast card: status stripe, measured text (elided, tooltip with the full
/// text), optional action. Width never passes the available width.
pub fn toast(ui: &mut Ui, kind: StatusKind, text: &str, action: &str) -> Response {
    let font = FontId::proportional(tier1::FONT_100.0);
    let pad = tier3::toast::PAD;
    let gap = tier3::toast::GAP;
    let avail = ui.available_width().max(1.0);
    let natural = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let action_w = if action.is_empty() {
        0.0
    } else {
        (ui.painter()
            .layout_no_wrap(action.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
            + tier3::button::PAD_X * 2.0
            + gap)
            .min(avail * 0.4)
    };
    let width = (natural + pad * 3.0 + action_w).min(avail);
    let height = control_h() + pad;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    let radius = egui::CornerRadius::same(tier3::toast::RADIUS as u8);
    ui.painter()
        .rect_filled(rect, radius, crate::theme::surface_3());
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, crate::theme::line()),
        StrokeKind::Inside,
    );
    let stripe = Rect::from_min_size(
        pos2(rect.min.x + pad * 0.5, rect.min.y + pad * 0.5),
        vec2(tier3::tabs::INDICATOR, rect.height() - pad),
    );
    ui.painter()
        .rect_filled(stripe, egui::CornerRadius::same(1), status_colour(kind));
    let text_x = stripe.max.x + gap;
    let room = (rect.max.x - pad - action_w - text_x).max(0.0);
    let (shown, cut) = elide(ui.painter(), text, font.clone(), room);
    ui.painter().text(
        pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        &shown,
        font,
        crate::theme::text(),
    );
    if !action.is_empty() {
        let a = Rect::from_min_size(
            pos2(
                rect.max.x - pad - action_w + pad,
                rect.center().y - control_h() * 0.5,
            ),
            vec2(action_w - pad * 2.0, control_h()),
        );
        ui.painter().text(
            a.center(),
            Align2::CENTER_CENTER,
            action,
            FontId::proportional(tier1::FONT_100.0),
            crate::theme::brand(),
        );
    }
    if cut { resp.on_hover_text(text) } else { resp }
}

/// Dialog over `area`: title, measured body lines, footer buttons in reserved
/// cells (never overlapping). Returns the clicked button index.
pub fn dialog(
    ui: &mut Ui,
    area: Rect,
    title: &str,
    body: &[&str],
    buttons: &[&str],
) -> Option<usize> {
    let pad = tier3::dialog::PAD;
    let gap = tier3::dialog::GAP;
    let width = (tier3::node_card::WIDTH * 2.0).min((area.width() - pad * 2.0).max(0.0));
    let lines_h = tier1::LINE_BODY.0 * tier1::FONT_100.0;
    let height = (tier3::panel::HEADER_H
        + pad
        + body.len() as f32 * lines_h
        + gap
        + tier3::dialog::FOOTER_H
        + pad)
        .min(area.height());
    let rect = Rect::from_center_size(area.center(), vec2(width, height));
    let painter = ui.painter().clone();
    painter.rect_filled(area, 0.0, crate::theme::bg().linear_multiply(0.6));
    let radius = egui::CornerRadius::same(tier3::dialog::RADIUS as u8);
    painter.rect_filled(rect, radius, crate::theme::surface());
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, crate::theme::line_strong()),
        StrokeKind::Inside,
    );
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), tier3::panel::HEADER_H));
    let (shown_title, _) = elide(
        &painter,
        title,
        FontId::proportional(tier1::FONT_100.0),
        rect.width() - pad * 2.0,
    );
    painter.text(
        pos2(rect.min.x + pad, head.center().y),
        Align2::LEFT_CENTER,
        shown_title,
        FontId::proportional(tier1::FONT_100.0),
        crate::theme::text(),
    );
    painter.hline(
        rect.x_range(),
        head.max.y,
        Stroke::new(1.0, crate::theme::line()),
    );
    let mut y = head.max.y + pad * 0.5;
    for line in body {
        let (shown, cut) = elide(
            &painter,
            line,
            FontId::proportional(tier1::FONT_100.0),
            rect.width() - pad * 2.0,
        );
        painter.text(
            pos2(rect.min.x + pad, y),
            Align2::LEFT_TOP,
            &shown,
            FontId::proportional(tier1::FONT_100.0),
            crate::theme::muted(),
        );
        if cut {
            let r = Rect::from_min_size(
                pos2(rect.min.x + pad, y),
                vec2(rect.width() - pad * 2.0, lines_h),
            );
            let _ = ui
                .interact(
                    r,
                    ui.scope_id().with(("dialog_line", y as i32)),
                    egui::Sense::hover(),
                )
                .on_hover_text(*line);
        }
        y += lines_h;
    }
    // Footer buttons laid out right to left from the dialog edge.
    let mut x = rect.max.x - pad;
    let mut clicked = None;
    for (i, label) in buttons.iter().enumerate().rev() {
        let natural = painter
            .layout_no_wrap(
                (*label).to_owned(),
                FontId::proportional(tier1::FONT_100.0),
                Color32::WHITE,
            )
            .size()
            .x
            + tier3::button::PAD_X * 2.0;
        let w = natural.min(rect.width() - pad * 2.0);
        x -= w;
        let b = Rect::from_min_size(
            pos2(x, rect.max.y - pad - control_h()),
            vec2(w, control_h()),
        );
        let resp = ui.interact(
            b,
            ui.scope_id().with(("dialog_btn", i)),
            egui::Sense::click(),
        );
        let primary = i + 1 == buttons.len();
        let fill = if primary {
            crate::theme::brand()
        } else if resp.hovered() {
            crate::theme::surface_3()
        } else {
            crate::theme::surface_2()
        };
        let ink = if primary {
            crate::theme::on_brand()
        } else {
            crate::theme::text()
        };
        painter.rect_filled(
            b,
            egui::CornerRadius::same(tier3::button::RADIUS as u8),
            fill,
        );
        let (shown, cut) = elide(
            &painter,
            label,
            FontId::proportional(tier1::FONT_100.0),
            b.width() - tier3::button::PAD_X * 2.0,
        );
        painter.text(
            b.center(),
            Align2::CENTER_CENTER,
            &shown,
            FontId::proportional(tier1::FONT_100.0),
            ink,
        );
        if resp.has_focus() {
            ring(&painter, b);
        }
        if cut {
            resp.clone().on_hover_text(*label);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
        x -= gap;
    }
    clicked
}

/// Scrollable list of measured rows, with an empty state. Returns the clicked
/// row. The scroll area has its own id so several lists can live in one panel.
pub fn scroll_list(
    ui: &mut Ui,
    id_salt: &str,
    rows: &[&str],
    height: f32,
    selected: Option<usize>,
    empty_text: &str,
) -> Option<usize> {
    let font = FontId::proportional(tier1::FONT_100.0);
    let row_h = row_h();
    let width = ui.available_width().max(1.0);
    let height = height.min(ui.available_height()).max(row_h);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let mut clicked = None;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .max_height(height)
        .show(&mut child, |ui| {
            if rows.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(width, row_h), egui::Sense::hover());
                let (shown, _) = elide(
                    ui.painter(),
                    empty_text,
                    font.clone(),
                    r.width() - tier3::field::PAD_X * 2.0,
                );
                ui.painter().text(
                    pos2(r.min.x + tier3::field::PAD_X, r.center().y),
                    Align2::LEFT_CENTER,
                    &shown,
                    font.clone(),
                    crate::theme::faint(),
                );
                return;
            }
            let radius = egui::CornerRadius::same(tier3::field::RADIUS as u8);
            for (i, row) in rows.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(width, row_h), egui::Sense::click());
                if selected == Some(i) {
                    ui.painter()
                        .rect_filled(r, radius, crate::theme::surface_3());
                } else if resp.hovered() {
                    ui.painter()
                        .rect_filled(r, radius, crate::theme::surface_2());
                }
                if resp.has_focus() {
                    ring(ui.painter(), r);
                }
                let (shown, cut) = elide(
                    ui.painter(),
                    row,
                    font.clone(),
                    r.width() - tier3::field::PAD_X * 2.0,
                );
                ui.painter().text(
                    pos2(r.min.x + tier3::field::PAD_X, r.center().y),
                    Align2::LEFT_CENTER,
                    &shown,
                    font.clone(),
                    crate::theme::text(),
                );
                if cut {
                    resp.clone().on_hover_text(*row);
                }
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        });
    clicked
}

/// Status bar row: label and value cells, each value elided in its cell.
/// Cells never overlap and the row stops at the right edge with an ellipsis.
pub fn status_bar(ui: &mut Ui, cells: &[(&str, &str)]) {
    let font = FontId::proportional(tier1::FONT_75.0);
    let pad = tier3::statusbar::PAD_X;
    let gap = tier3::statusbar::GAP;
    let avail = ui.available_width().max(1.0);
    let (row, _) =
        ui.allocate_exact_size(vec2(avail, tier3::statusbar::HEIGHT), egui::Sense::hover());
    ui.painter()
        .rect_filled(row, 0.0, crate::theme::surface_2());
    let mut x = row.min.x + pad;
    let end = row.max.x - pad;
    for (label, value) in cells {
        let lw = ui
            .painter()
            .layout_no_wrap((*label).to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x;
        if x + lw > end {
            break;
        }
        ui.painter().text(
            pos2(x, row.center().y),
            Align2::LEFT_CENTER,
            *label,
            font.clone(),
            crate::theme::faint(),
        );
        x += lw + gap * 0.5;
        let room = end - x;
        if room <= 0.0 {
            break;
        }
        let (shown, cut) = elide(ui.painter(), value, font.clone(), room);
        let vw = ui
            .painter()
            .layout_no_wrap(shown.clone(), font.clone(), Color32::WHITE)
            .size()
            .x;
        ui.painter().text(
            pos2(x, row.center().y),
            Align2::LEFT_CENTER,
            &shown,
            font.clone(),
            crate::theme::text(),
        );
        if cut {
            let r = Rect::from_min_size(pos2(x, row.min.y), vec2(vw.max(1.0), row.height()));
            let _ = ui
                .interact(
                    r,
                    ui.scope_id().with(("status", label)),
                    egui::Sense::hover(),
                )
                .on_hover_text(*value);
        }
        x += vw + gap;
        if x >= end {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Toolbar with owned overflow behaviour.
// ---------------------------------------------------------------------------

/// One toolbar item. `priority` orders what gets shortened first: the item
/// with the lowest `priority` drops its label first; then the lowest-priority
/// items move into the overflow menu. Ties go to the item further right.
#[derive(Clone, Debug)]
pub struct ToolbarItem<'a> {
    pub label: &'a str,
    pub icon: &'a str,
    pub tip: &'a str,
    pub priority: u8,
    pub enabled: bool,
    /// Optional number field drawn in the same control as the label (a label
    /// plus icon plus number field, like "Snap step 1 f"). It is dropped
    /// together with the label when the item shrinks to an icon.
    pub number: Option<&'a std::cell::Cell<f32>>,
    pub number_range: (f32, f32),
    pub number_suffix: &'a str,
}

impl<'a> ToolbarItem<'a> {
    /// A plain icon and label item, no number field.
    pub fn plain(label: &'a str, icon: &'a str, tip: &'a str, priority: u8) -> Self {
        Self {
            label,
            icon,
            tip,
            priority,
            enabled: true,
            number: None,
            number_range: (0.0, 1.0),
            number_suffix: "",
        }
    }
}

/// Width of the number field inside a toolbar item, px.
fn toolbar_field_w() -> f32 {
    tier3::field::VALUE_COL * 0.75
}

/// What a toolbar slot shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarMode {
    /// Icon and label.
    Label,
    /// Icon only, tooltip with the label.
    Icon,
    /// Hidden in the overflow menu at the right end.
    Overflow,
}

/// One placed toolbar slot. `index` is the item index, or `usize::MAX` for
/// the overflow button itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolbarSlot {
    pub index: usize,
    pub mode: ToolbarMode,
    pub rect: Rect,
}

/// Lays out a toolbar row: first labels are dropped to icons in priority
/// order, then the lowest-priority items move to the overflow button. No slot
/// ends past `avail`, so a control is never clipped.
pub fn toolbar_layout(
    items: &[ToolbarItem],
    avail: f32,
    measure: &dyn Fn(&str) -> f32,
) -> Vec<ToolbarSlot> {
    let pad = tier3::toolbar::PAD_X;
    let gap = tier3::toolbar::GAP;
    let icon_w = tier3::button::ICON_SIZE + pad * 2.0;
    let overflow_w = icon_w;
    let n = items.len();
    let mut modes = vec![ToolbarMode::Label; n];
    let widths: Vec<f32> = items
        .iter()
        .map(|it| {
            let field = if it.number.is_some() {
                tier3::button::GAP + toolbar_field_w()
            } else {
                0.0
            };
            icon_w + tier3::button::GAP + measure(it.label) + field + pad
        })
        .collect();
    let mut shown = vec![true; n];
    let total = |modes: &[ToolbarMode], shown: &[bool], overflow: bool| -> f32 {
        let mut w = 0.0;
        let mut count = 0usize;
        for i in 0..n {
            if !shown[i] {
                continue;
            }
            w += match modes[i] {
                ToolbarMode::Label => widths[i],
                _ => icon_w,
            };
            count += 1;
        }
        if overflow {
            w += overflow_w;
            count += 1;
        }
        if count > 0 {
            w + gap * (count - 1) as f32
        } else {
            0.0
        }
    };
    let any_overflow = |shown: &[bool]| shown.iter().any(|s| !s);
    // 1. Drop labels to icons, lowest priority first.
    loop {
        if total(&modes, &shown, any_overflow(&shown)) <= avail {
            break;
        }
        let cand = (0..n)
            .filter(|&i| shown[i] && modes[i] == ToolbarMode::Label)
            .min_by(|&a, &b| items[a].priority.cmp(&items[b].priority).then(b.cmp(&a)));
        match cand {
            Some(i) => modes[i] = ToolbarMode::Icon,
            None => break,
        }
    }
    // 2. Move lowest-priority items into overflow until the row fits.
    loop {
        if total(&modes, &shown, any_overflow(&shown)) <= avail {
            break;
        }
        let cand = (0..n)
            .filter(|&i| shown[i])
            .min_by(|&a, &b| items[a].priority.cmp(&items[b].priority).then(b.cmp(&a)));
        match cand {
            Some(i) => {
                shown[i] = false;
                modes[i] = ToolbarMode::Overflow;
            }
            None => break,
        }
    }
    // 3. Place left to right inside `avail`.
    let mut out = Vec::new();
    let mut x = 0.0f32;
    for i in 0..n {
        if !shown[i] {
            continue;
        }
        let w = match modes[i] {
            ToolbarMode::Label => widths[i],
            _ => icon_w,
        };
        if x + w > avail + 0.5 {
            break;
        }
        out.push(ToolbarSlot {
            index: i,
            mode: modes[i],
            rect: Rect::from_min_size(pos2(x, 0.0), vec2(w, toolbar_h())),
        });
        x += w + gap;
    }
    if any_overflow(&shown) && x + overflow_w <= avail + 0.5 {
        out.push(ToolbarSlot {
            index: usize::MAX,
            mode: ToolbarMode::Overflow,
            rect: Rect::from_min_size(pos2(x, 0.0), vec2(overflow_w, toolbar_h())),
        });
    }
    out
}

/// Draws a toolbar with overflow. Returns the clicked item index (items in
/// the overflow menu count too). Never clips: see [`toolbar_layout`].
pub fn toolbar(
    ui: &mut Ui,
    items: &[ToolbarItem],
    on_click: &mut dyn FnMut(usize),
    overflow_tip: &str,
) -> Option<usize> {
    let pad = tier3::toolbar::PAD_X;
    let avail = ui.available_width().max(1.0);
    let font = FontId::proportional(tier1::FONT_100.0);
    let measure = |label: &str| {
        ui.painter()
            .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    let slots = toolbar_layout(items, avail, &measure);
    let (row, _) = ui.allocate_exact_size(vec2(avail, toolbar_h()), egui::Sense::hover());
    let row = Rect::from_min_size(row.min, vec2(avail, toolbar_h()));
    let origin = row.min;
    let mut clicked = None;
    let radius = egui::CornerRadius::same(tier3::button::RADIUS as u8);
    for slot in &slots {
        let r = slot.rect.translate(origin.to_vec2());
        if slot.index == usize::MAX {
            let resp = ui.interact(
                r,
                ui.scope_id().with("toolbar_overflow"),
                egui::Sense::click(),
            );
            let fill = if resp.hovered() || resp.is_pointer_button_down_on() {
                crate::theme::surface_3()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(r, radius, fill);
            let c = r.center();
            for dy in [
                -tier3::button::ICON_SIZE * 0.35,
                0.0,
                tier3::button::ICON_SIZE * 0.35,
            ] {
                ui.painter().circle_filled(
                    pos2(c.x, c.y + dy),
                    tier3::button::ICON_SIZE * 0.08,
                    crate::theme::text(),
                );
            }
            if resp.has_focus() {
                ring(ui.painter(), r);
            }
            let popup = egui::Popup::menu(&resp);
            let chosen = std::cell::Cell::new(None);
            popup.show(|ui| {
                for (i, item) in items.iter().enumerate() {
                    if !slots.iter().any(|s| s.index == i) {
                        let text = if item.enabled {
                            RichText::new(item.label).color(crate::theme::text())
                        } else {
                            RichText::new(item.label).color(crate::theme::faint())
                        };
                        if ui
                            .add_enabled(item.enabled, egui::Button::new(text))
                            .clicked()
                        {
                            chosen.set(Some(i));
                            ui.close();
                        }
                    }
                }
            });
            resp.on_hover_text(overflow_tip);
            if let Some(i) = chosen.get() {
                clicked = Some(i);
            }
        } else {
            let item = &items[slot.index];
            let resp = ui.interact(
                r,
                ui.scope_id().with(("toolbar", slot.index)),
                if item.enabled {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                },
            );
            let fill = if !item.enabled {
                Color32::TRANSPARENT
            } else if resp.is_pointer_button_down_on() {
                crate::theme::surface_3()
            } else if resp.hovered() {
                crate::theme::surface_2()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(r, radius, fill);
            let ink = if item.enabled {
                crate::theme::text()
            } else {
                crate::theme::faint()
            };
            let icon_rect = Rect::from_center_size(
                pos2(r.min.x + pad + tier3::button::ICON_SIZE * 0.5, r.center().y),
                Vec2::splat(tier3::button::ICON_SIZE),
            );
            if crate::icons::has(item.icon) {
                crate::icons::paint_icon(ui.ctx(), ui.painter(), item.icon, icon_rect, ink);
            }
            match slot.mode {
                ToolbarMode::Label => {
                    let x = icon_rect.max.x + tier3::button::GAP;
                    let (shown, cut) = elide(
                        ui.painter(),
                        item.label,
                        font.clone(),
                        (r.max.x - pad - x).max(0.0),
                    );
                    ui.painter().text(
                        pos2(x, r.center().y),
                        Align2::LEFT_CENTER,
                        &shown,
                        font.clone(),
                        ink,
                    );
                    if cut {
                        resp.clone().on_hover_text(item.label);
                    }
                    if let Some(cell) = item.number {
                        let fw = toolbar_field_w();
                        let fh = (control_h() - tier3::button::GAP).max(tier1::FONT_100.0);
                        let field_rect = Rect::from_min_size(
                            pos2(r.max.x - pad - fw, r.center().y - fh * 0.5),
                            vec2(fw, fh),
                        );
                        let mut v = cell.get();
                        let field = ui.put(
                            field_rect,
                            egui::DragValue::new(&mut v)
                                .range(item.number_range.0..=item.number_range.1)
                                .speed(1.0)
                                .suffix(item.number_suffix),
                        );
                        if field.changed() {
                            cell.set(v);
                        }
                    }
                }
                ToolbarMode::Icon | ToolbarMode::Overflow => {
                    let tip = if item.tip.is_empty() {
                        item.label
                    } else {
                        item.tip
                    };
                    resp.clone().on_hover_text(tip);
                }
            }
            if resp.has_focus() {
                ring(ui.painter(), r);
            }
            if item.enabled && resp.clicked() {
                clicked = Some(slot.index);
                on_click(slot.index);
            }
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(s: &str, px: f32) -> f32 {
        s.chars().count() as f32 * px * 0.55
    }

    fn item(label: &str, priority: u8) -> ToolbarItem<'_> {
        ToolbarItem::plain(label, "circle", "", priority)
    }

    #[test]
    fn timeline_toolbar_never_clips_or_overlaps_from_1100_to_1600() {
        let labels = [
            ("Snap step", 9u8),
            ("Fit keys", 8),
            ("Reset zoom", 7),
            ("Zoom out", 5),
            ("Zoom in", 5),
            ("Pan left", 4),
            ("Pan right", 4),
            ("Loop in", 6),
            ("Loop out", 6),
        ];
        let items: Vec<ToolbarItem> = labels
            .iter()
            .map(|(label, priority)| ToolbarItem::plain(label, "circle", "", *priority))
            .collect();
        let m = |s: &str| measure(s, 14.0);
        for full in [1100.0f32, 1200.0, 1440.0, 1600.0] {
            // Timeline panel is about 72% of the window; the loop text keeps
            // its own reserved cell on the right.
            let avail = full * 0.72 - 2.0 * 8.0 - 90.0;
            let slots = toolbar_layout(&items, avail, &m);
            assert!(!slots.is_empty(), "something must stay visible at {full}");
            for s in &slots {
                assert!(
                    s.rect.min.x >= -0.01 && s.rect.max.x <= avail + 0.5,
                    "clip at {full}: {:?} of {avail}",
                    s.rect
                );
                assert!(s.rect.min.x >= 0.0 || s.index == 0);
            }
            for (i, a) in slots.iter().enumerate() {
                for b in &slots[i + 1..] {
                    assert!(a.rect.max.x <= b.rect.min.x + 0.01, "overlap at {full}");
                }
            }
            let shown: Vec<usize> = slots
                .iter()
                .filter(|s| s.index != usize::MAX)
                .map(|s| s.index)
                .collect();
            let hidden: Vec<usize> = (0..items.len()).filter(|i| !shown.contains(i)).collect();
            assert_eq!(
                slots.iter().any(|s| s.index == usize::MAX),
                !hidden.is_empty(),
                "overflow button iff items are hidden at {full}"
            );
        }
    }

    #[test]
    fn compact_density_shortens_rows_and_gaps() {
        crate::primitives::set_compact(false);
        let (c, f, r, g, t) = (control_h(), field_h(), row_h(), density_gap(), toolbar_h());
        crate::primitives::set_compact(true);
        assert!(
            control_h() < c && field_h() < f && row_h() < r && density_gap() < g && toolbar_h() < t
        );
        crate::primitives::set_compact(false);
    }

    #[test]
    fn fit_columns_never_passes_the_available_width() {
        let w = fit_columns(&[100.0, 100.0, 100.0], 8.0, 200.0, 20.0);
        let sum: f32 = w.iter().sum::<f32>() + 16.0;
        assert!(sum <= 200.01, "sum {sum}");
        assert!(w.iter().all(|x| *x >= 20.0 - 0.01));
    }

    #[test]
    fn toolbar_drops_labels_before_it_overflows() {
        let items = [
            item("Snap step", 3),
            item("Fit keys", 2),
            item("Reset zoom", 1),
        ];
        let m = |s: &str| measure(s, 14.0);
        let full =
            3.0 * (30.0 + 8.0 + 8.0) + m("Snap step") + m("Fit keys") + m("Reset zoom") + 16.0;
        let wide = toolbar_layout(&items, full + 100.0, &m);
        assert!(wide.iter().all(|s| s.mode == ToolbarMode::Label));
        // Room for the lowest priority ("Reset zoom") as an icon only.
        let one = full - m("Reset zoom") - 15.0;
        let tight = toolbar_layout(&items, one, &m);
        let reset = tight.iter().find(|s| s.index == 2).unwrap();
        assert_eq!(reset.mode, ToolbarMode::Icon);
        assert!(
            tight
                .iter()
                .filter(|s| s.index != 2 && s.index != usize::MAX)
                .all(|s| s.mode == ToolbarMode::Label)
        );
        assert!(
            tight.iter().all(|s| s.index != usize::MAX),
            "no overflow yet"
        );
    }

    #[test]
    fn toolbar_moves_items_to_overflow_instead_of_clipping() {
        let items = [
            item("Snap step", 3),
            item("Fit keys", 1),
            item("Reset zoom", 2),
        ];
        let m = |s: &str| measure(s, 14.0);
        for avail in [10.0f32, 40.0, 60.0, 90.0, 120.0, 160.0] {
            let slots = toolbar_layout(&items, avail, &m);
            for s in &slots {
                assert!(
                    s.rect.max.x <= avail + 0.5,
                    "slot at {:?} past {avail}",
                    s.rect
                );
            }
            for (i, a) in slots.iter().enumerate() {
                for b in &slots[i + 1..] {
                    assert!(
                        a.rect.max.x <= b.rect.min.x + 0.01,
                        "slots overlap at {avail}"
                    );
                }
            }
        }
        let small = toolbar_layout(&items, 40.0, &m);
        assert_eq!(small.len(), 1);
        assert_eq!(small[0].index, usize::MAX, "only the overflow button");
        let mid = toolbar_layout(&items, 90.0, &m);
        assert!(mid.iter().any(|s| s.index == usize::MAX));
        assert!(
            !mid.iter().any(|s| s.index == 1),
            "lowest priority went to overflow"
        );
    }

    #[test]
    fn split_pane_keeps_both_sides_at_their_minimum() {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0));
        let s = split_rects(area, 0.0, true, 120.0, 80.0);
        assert!(s.first.width() >= 120.0 - 0.01);
        assert!(s.second.width() >= 80.0 - 0.01);
        let s = split_rects(area, 1.0, true, 120.0, 80.0);
        assert!(s.second.width() >= 80.0 - 0.01);
        assert_eq!(s.first.max.x, s.divider.min.x);
        assert_eq!(s.divider.max.x, s.second.min.x);
        let h = split_rects(area, 0.5, false, 40.0, 40.0);
        assert_eq!(h.first.max.y, h.divider.min.y);
        assert_eq!(h.divider.max.y, h.second.min.y);
    }

    #[test]
    fn table_columns_fill_the_width_without_overlap() {
        let w = column_widths(&[3.0, 1.0, 1.0], 30.0, 8.0, 300.0);
        let sum: f32 = w.iter().sum::<f32>() + 16.0;
        assert!(sum <= 300.01);
        assert!(w[0] > w[1]);
        assert!(w.iter().all(|x| *x >= 30.0 - 0.01));
        let tiny = column_widths(&[1.0, 1.0, 1.0], 30.0, 8.0, 40.0);
        assert!(tiny.iter().sum::<f32>() + 16.0 <= 40.01);
    }
}
