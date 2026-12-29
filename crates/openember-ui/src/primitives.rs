//! Base primitives of the OpenEmber design system.
//!
//! Every primitive takes its sizes, colours, radii, type and density from
//! [`crate::design_tokens`] (Tier 1/2/3) or the Spectrum role aliases in
//! [`crate::theme`]. No primitive holds a literal colour, font size, radius
//! or spacing step; `design/check-literals.mjs` fails CI if one appears.
//!
//! Layout rules that every primitive owns:
//! * text is measured before it is placed, and shortened with an ellipsis
//!   when it does not fit, with the full text in a tooltip;
//! * rows have a reserved height from the density tokens, so two rows can
//!   never share space;
//! * a label column, a control column and a value column have fixed widths
//!   from the component tokens, so controls line up down a panel.

use crate::design_tokens::{tier1, tier2, tier3};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Stroke, StrokeKind, Ui, Vec2, pos2,
    vec2,
};

/// Density switch: true = compact. Every primitive asks these functions for
/// its row heights and gaps, so one switch changes the whole specimen and
/// every panel built from the primitives.
static COMPACT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets the density. `false` = comfortable (the default), `true` = compact.
pub fn set_compact(on: bool) {
    COMPACT.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// True when the compact density is on.
pub fn compact() -> bool {
    COMPACT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Gap between two items in a row or between two stacked rows, px.
pub fn density_gap() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_GAP
    } else {
        tier2::density::comfortable::DENSITY_GAP
    }
}

/// Height of a button or icon button, px.
pub fn control_h() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_CONTROL_H
    } else {
        tier2::density::comfortable::DENSITY_CONTROL_H
    }
}

/// Height of a field, picker, segmented control or slider row, px.
pub fn field_h() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_FIELD_H
    } else {
        tier2::density::comfortable::DENSITY_FIELD_H
    }
}

/// Height of a list or table row, px.
pub fn row_h() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_ROW_H
    } else {
        tier2::density::comfortable::DENSITY_ROW_H
    }
}

/// Padding inside a panel, px.
pub fn panel_pad() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_PANEL_PAD
    } else {
        tier2::density::comfortable::DENSITY_PANEL_PAD
    }
}

/// Gap between two sections of a panel, px.
pub fn section_gap() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_SECTION_GAP
    } else {
        tier2::density::comfortable::DENSITY_SECTION_GAP
    }
}

/// Gap between two stacked overlay rows, in px (Tier 2 density gap).
pub fn stack_gap() -> f32 {
    density_gap()
}

/// Height of a toolbar row, in px.
pub fn toolbar_height() -> f32 {
    toolbar_h()
}

/// Height of a toolbar or tab row, px.
pub fn toolbar_h() -> f32 {
    if compact() {
        tier2::density::compact::DENSITY_TOOLBAR_H
    } else {
        tier2::density::comfortable::DENSITY_TOOLBAR_H
    }
}

/// Maximum summary lines a node card body reserves.
pub fn node_card_body_lines() -> usize {
    tier3::node_card::BODY_LINES as usize
}

/// Shortens `text` to fit `room` px with a trailing ellipsis. Returns the
/// shown string and whether it was cut. Pure function over a measure closure
/// so it can be tested without egui.
pub fn elide_with(text: &str, room: f32, measure: &dyn Fn(&str) -> f32) -> (String, bool) {
    if room <= 0.0 || text.is_empty() {
        return (String::new(), !text.is_empty());
    }
    if measure(text) <= room {
        return (text.to_owned(), false);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if measure(&candidate) <= room {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    (chars[..lo].iter().collect::<String>() + "…", true)
}

/// Shortens `text` to fit `room` px using the painter's font metrics.
pub fn elide(painter: &Painter, text: &str, font: FontId, room: f32) -> (String, bool) {
    elide_with(text, room, &|s| {
        painter
            .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    })
}

/// Lays `text` out on at most `max_lines` lines of `room` px, cutting with an
/// ellipsis at the end of the last line. Used for node summaries and toast
/// bodies so wrapped text can never spill out of its reserved body box.
pub fn elide_lines(
    painter: &Painter,
    text: &str,
    font: FontId,
    room: f32,
    max_lines: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut rest = text.trim().to_owned();
    while !rest.is_empty() && lines.len() < max_lines {
        if lines.len() + 1 == max_lines {
            let (line, cut) = elide_with(&rest, room, &|s| {
                painter
                    .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
                    .size()
                    .x
            });
            lines.push(line);
            let _ = cut;
            break;
        }
        let words: Vec<&str> = rest.split_whitespace().collect();
        let mut line = String::new();
        let mut used = 0usize;
        for (index, word) in words.iter().enumerate() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            let w = painter
                .layout_no_wrap(candidate.clone(), font.clone(), Color32::WHITE)
                .size()
                .x;
            if w > room && !line.is_empty() {
                break;
            }
            line = candidate;
            used = index + 1;
        }
        if used == 0 {
            break;
        }
        let (shown, _) = elide_with(&line, room, &|s| {
            painter
                .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
        });
        lines.push(shown);
        rest = words[used..].join(" ");
    }
    lines
}

/// One row of a vertical overlay stack: hand out measured rects top to bottom
/// so no two rows can overlap, whatever their content height.
pub struct Stack {
    /// Left edge of every row.
    pub x: f32,
    /// Next free y.
    pub y: f32,
    /// Width every row may use.
    pub width: f32,
    /// Vertical gap between rows.
    pub gap: f32,
}

impl Stack {
    /// A stack at `origin` with the given available width.
    pub fn new(origin: Pos2, width: f32) -> Self {
        Self {
            x: origin.x,
            y: origin.y,
            width,
            gap: stack_gap(),
        }
    }

    /// Reserves `height` px and returns the rect.
    pub fn row(&mut self, height: f32) -> Rect {
        let rect = Rect::from_min_size(pos2(self.x, self.y), vec2(self.width, height));
        self.y = rect.max.y + self.gap;
        rect
    }
}

/// A badge: the one small status/label mark in the system.
pub fn badge(ui: &mut Ui, text: &str, colour: Color32) -> Response {
    let font = FontId::proportional(tier1::FONT_75.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), colour);
    let size = vec2(
        galley.size().x + tier3::badge::PAD_X * 2.0,
        tier3::badge::HEIGHT,
    );
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same(tier3::badge::RADIUS as u8),
        crate::theme::surface_3(),
    );
    ui.painter().galley(
        pos2(
            rect.min.x + tier3::badge::PAD_X,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        colour,
    );
    response
}

/// A section header with a reserved height and a hairline under it.
pub fn section(ui: &mut Ui, title: &str) -> Response {
    let height = tier3::panel::HEADER_H;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let font = FontId::proportional(tier1::FONT_75.0);
    let (shown, cut) = elide(&painter, title, font.clone(), rect.width());
    painter.text(
        pos2(rect.min.x, rect.center().y),
        Align2::LEFT_CENTER,
        shown,
        font,
        crate::theme::muted(),
    );
    painter.hline(
        rect.x_range(),
        rect.max.y,
        Stroke::new(1.0, crate::theme::line()),
    );
    if cut {
        response.on_hover_text(title)
    } else {
        response
    }
}

/// A section header with an action button in a reserved right column. The
/// title is measured inside the remaining width and elided with a tooltip, so
/// a long title never runs under the button. Returns true when the action was
/// clicked.
pub fn section_action(ui: &mut Ui, title: &str, action: &str) -> bool {
    let height = tier3::panel::HEADER_H;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), height),
        egui::Sense::hover(),
    );
    let action_font = FontId::proportional(tier1::FONT_100.0);
    let action_text = ui
        .painter()
        .layout_no_wrap(action.to_owned(), action_font, Color32::WHITE)
        .size()
        .x;
    let action_w = (action_text + tier3::button::PAD_X * 2.0)
        .max(control_h())
        .min(rect.width() * 0.45);
    let gap = tier3::field::GAP;
    let title_w = (rect.width() - action_w - gap).max(0.0);
    let painter = ui.painter_at(rect);
    let font = FontId::proportional(tier1::FONT_75.0);
    let (shown, cut) = elide(&painter, title, font.clone(), title_w);
    painter.text(
        pos2(rect.min.x, rect.center().y),
        Align2::LEFT_CENTER,
        shown,
        font,
        crate::theme::muted(),
    );
    painter.hline(
        rect.x_range(),
        rect.max.y,
        Stroke::new(1.0, crate::theme::line()),
    );
    if cut {
        response.on_hover_text(title);
    }
    let button_rect = Rect::from_min_size(
        pos2(rect.max.x - action_w, rect.min.y),
        vec2(action_w, rect.height()),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(button_rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    button(&mut child, action, ButtonKind::Quiet, true).clicked()
}

/// One line of text in a measured row. Long text is shortened with an ellipsis
/// and the full text sits in a tooltip, so it never runs into the next column.
pub fn text_line(ui: &mut Ui, text: &str, size: f32, colour: Color32) -> Response {
    let font = FontId::proportional(size);
    let height = (size + density_gap()).max(tier1::FONT_100.0 + density_gap());
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    let (shown, cut) = elide(&painter, text, font.clone(), rect.width());
    painter.text(rect.left_center(), Align2::LEFT_CENTER, shown, font, colour);
    if cut {
        response.on_hover_text(text)
    } else {
        response
    }
}

/// Button kinds. Colour encodes the job, never decoration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    /// Ordinary action.
    Primary,
    /// Accent action.
    Accent,
    /// Destructive action.
    Negative,
    /// Quiet action in a toolbar.
    Quiet,
}

/// One button with unmistakable default, hover, active (pressed), focus and
/// disabled states. Good for one-shot actions. Returns the response.
pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    let font = FontId::proportional(tier1::FONT_100.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE);
    let width = (galley.size().x + tier3::button::PAD_X * 2.0)
        .min(ui.available_width())
        .max(control_h());
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, control_h()),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let hovered = enabled && response.hovered();
    let down = enabled && response.is_pointer_button_down_on();
    let (fill, ink) = if !enabled {
        (tier2::dark::DISABLED_BG, tier2::dark::DISABLED_INK)
    } else {
        match kind {
            ButtonKind::Accent => (
                if down {
                    tier2::dark::ACCENT_DOWN
                } else if hovered {
                    tier2::dark::ACCENT_HOVER
                } else {
                    tier2::dark::ACCENT
                },
                tier2::dark::INK_ON_ACCENT,
            ),
            ButtonKind::Negative => (crate::theme::negative(), tier2::dark::INK_ON_ACCENT),
            ButtonKind::Primary => (
                if down {
                    crate::theme::surface_3()
                } else if hovered {
                    crate::theme::hover_fill()
                } else {
                    crate::theme::surface_2()
                },
                crate::theme::text(),
            ),
            ButtonKind::Quiet => (
                if down {
                    crate::theme::surface_3()
                } else if hovered {
                    crate::theme::hover_fill()
                } else {
                    Color32::TRANSPARENT
                },
                crate::theme::text(),
            ),
        }
    };
    let round = egui::CornerRadius::same(tier3::button::RADIUS as u8);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, round, fill);
    if kind != ButtonKind::Quiet && kind != ButtonKind::Accent && kind != ButtonKind::Negative {
        painter.rect_stroke(
            rect,
            round,
            Stroke::new(1.0, crate::theme::line()),
            StrokeKind::Inside,
        );
    }
    if response.has_focus() {
        ring(&painter, rect);
    }
    let room = rect.width() - tier3::button::PAD_X * 2.0;
    let (shown, cut) = elide(&painter, label, font.clone(), room);
    painter.text(rect.center(), Align2::CENTER_CENTER, shown, font, ink);
    let response = if cut {
        response.on_hover_text(label)
    } else {
        response
    };
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// The 2 px focus ring with the 2 px offset that every focusable primitive
/// draws when it has keyboard focus.
pub fn ring(painter: &Painter, rect: Rect) {
    let w = tier2::ring::FOCUS_RING_WIDTH;
    let o = tier2::ring::FOCUS_RING_OFFSET;
    painter.rect_stroke(
        rect.expand(o),
        egui::CornerRadius::same(tier3::button::RADIUS as u8),
        Stroke::new(w, crate::theme::accent()),
        StrokeKind::Outside,
    );
}

/// A label/value/control row: label column, control column, value column,
/// all measured. `control` gets the middle rect. The row height comes from
/// the field tokens, so rows line up down a panel.
pub fn field_row<R>(
    ui: &mut Ui,
    label: &str,
    control: impl FnOnce(&mut Ui, Rect) -> R,
) -> (Response, Option<R>) {
    let height = field_h().max(tier1::FONT_100.0 + density_gap());
    let total = ui.available_width();
    let label_w = tier3::field::LABEL_COL.min(total * 0.45);
    let value_w = tier3::field::VALUE_COL;
    let gap = tier3::field::GAP;
    let control_w = (total - label_w - value_w - gap * 2.0).max(0.0);
    let (rect, response) = ui.allocate_exact_size(vec2(total, height), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let font = FontId::proportional(tier1::FONT_100.0);
    let label_rect = Rect::from_min_size(rect.min, vec2(label_w, height));
    let (shown, cut) = elide(&painter, label, font.clone(), label_rect.width());
    painter.text(
        label_rect.left_center(),
        Align2::LEFT_CENTER,
        shown,
        font,
        crate::theme::muted(),
    );
    let response = if cut {
        response.on_hover_text(label)
    } else {
        response
    };
    let control_rect = Rect::from_min_size(
        pos2(rect.min.x + label_w + gap, rect.min.y),
        vec2(control_w, height),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(control_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let out = control(&mut child, control_rect);
    (response, Some(out))
}

/// A row with an elided label column and the whole remaining width handed to
/// `control`. Use this when the control needs more room than the fixed value
/// column leaves, such as a slider with its own action icons.
pub fn field_row_wide<R>(
    ui: &mut Ui,
    label: &str,
    control: impl FnOnce(&mut Ui, Rect) -> R,
) -> (Response, Option<R>) {
    let height = field_h().max(tier1::FONT_100.0 + density_gap());
    let total = ui.available_width();
    let label_w = tier3::field::LABEL_COL.min(total * 0.45);
    let gap = tier3::field::GAP;
    let (rect, response) = ui.allocate_exact_size(vec2(total, height), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let font = FontId::proportional(tier1::FONT_100.0);
    let label_rect = Rect::from_min_size(rect.min, vec2(label_w, height));
    let (shown, cut) = elide(&painter, label, font.clone(), label_rect.width());
    painter.text(
        label_rect.left_center(),
        Align2::LEFT_CENTER,
        shown,
        font,
        crate::theme::muted(),
    );
    let response = if cut {
        response.on_hover_text(label)
    } else {
        response
    };
    let control_rect = Rect::from_min_size(
        pos2(rect.min.x + label_w + gap, rect.min.y),
        vec2((rect.width() - label_w - gap).max(0.0), height),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(control_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let out = control(&mut child, control_rect);
    (response, Some(out))
}

/// A slider with its own number field: the one control for a value with a
/// range. The number field sits in the value column, right aligned.
pub fn slider_field(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    slider_field_actions(ui, label, value, range, 0.01, 0.0, |_, _| {})
}

/// A slider row with a measured trailing cluster for action icons or badges.
/// The slider takes the room left between the label, the number field and the
/// trailing width, so words and values never overlap.
#[allow(clippy::too_many_arguments)]
pub fn slider_field_actions(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
    trailing_width: f32,
    trailing: impl FnOnce(&mut Ui, &mut f32),
) -> bool {
    let mut changed = false;
    field_row_wide(ui, label, |ui, rect| {
        let gap = tier3::field::GAP;
        let trail_w = trailing_width.max(0.0).min(rect.width() * 0.5);
        let number_w = (rect.width() * 0.27).min(tier3::field::VALUE_COL);
        let gaps = if trail_w > 0.0 { gap * 2.0 } else { gap };
        let slider_w = (rect.width() - trail_w - number_w - gaps).max(0.0);
        if slider_w >= tier1::SPACE_400.0 {
            let slider = egui::Slider::new(value, range.clone()).show_value(false);
            if ui.add_sized([slider_w, rect.height()], slider).changed() {
                changed = true;
            }
        }
        ui.add_space(gap);
        let field = egui::DragValue::new(value).range(range).speed(speed);
        if ui.add_sized([number_w, field_h()], field).changed() {
            changed = true;
        }
        if trail_w > 0.0 {
            ui.add_space(gap);
            let trail_rect = Rect::from_min_size(
                pos2(ui.cursor().min.x, rect.min.y),
                vec2(trail_w, rect.height()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(trail_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            child.spacing_mut().item_spacing.x = tier1::SPACE_50.0;
            trailing(&mut child, value);
        }
    });
    changed
}

/// A switch with a label.
pub fn switch(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    field_row(ui, label, |ui, _| ui.checkbox(on, "")).0
}

// ---------------------------------------------------------------- node card

/// One measured port row of a node card.
#[derive(Clone, Debug, PartialEq)]
pub struct NodePort {
    /// Label shown (possibly elided).
    pub label: String,
    /// True when the label was cut and needs a tooltip.
    pub cut: bool,
    /// Left edge of the label, in card units.
    pub x: f32,
    /// Centre y of the row, in card units.
    pub y: f32,
    /// True for an input on the left, false for an output on the right.
    pub input: bool,
}

/// Everything the node-card primitive places. All coordinates are card units
/// (the card's own top-left is 0,0). Titles, chips, port rows and summary
/// lines each own a slot, so they cannot overlap whatever the text says.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeCardLayout {
    /// Card width and height in card units.
    pub size: Vec2,
    /// Title bar height.
    pub header_h: f32,
    /// Shown (possibly elided) title.
    pub title: String,
    /// Title was cut.
    pub title_cut: bool,
    /// Shown kind chip, if the node has one.
    pub chip: Option<String>,
    /// Measured port rows, inputs first then outputs.
    pub ports: Vec<NodePort>,
    /// Summary lines, already cut to the reserved body box.
    pub summary: Vec<String>,
    /// True when port labels are hidden because the zoom is below the LOD.
    pub labels_hidden: bool,
}

/// Lays out a node card from measured text. `measure(text, px)` returns the
/// width in card units of `text` at font size `px`. `zoom` is the current
/// graph zoom; below [`tier3::node_card::MIN_ZOOM`] the card drops its port
/// labels and summary and keeps only the header, so dense zoomed-out graphs
/// stay readable instead of overprinting.
#[allow(clippy::too_many_arguments)]
pub fn node_card_layout(
    title: &str,
    chip: Option<&str>,
    inputs: &[&str],
    outputs: &[&str],
    summary: &str,
    zoom: f32,
    wrap_summary: &dyn Fn(&str, f32) -> Vec<String>,
    measure: &dyn Fn(&str, f32) -> f32,
) -> NodeCardLayout {
    let width = tier3::node_card::WIDTH;
    let pad_x = tier3::node_card::PAD_X;
    let gap = tier3::node_card::GAP;
    let header_h = tier3::node_card::HEADER_H;
    let row_h = tier3::node_card::ROW_H;
    let labels_hidden = zoom < tier3::node_card::MIN_ZOOM;
    let font_small = tier1::FONT_75.0;
    let font_label = tier1::FONT_100.0;

    // Title slot: from the left pad to the chip slot (or the right pad).
    let chip_w = chip
        .map(|c| measure(c, font_small) + pad_x * 2.0)
        .unwrap_or(0.0);
    let title_room = (width - pad_x * 2.0 - gap - chip_w - gap).max(0.0);
    let (shown_title, title_cut) = elide_with(title, title_room, &|s| measure(s, font_label));

    let rows = inputs.len().max(outputs.len());
    let half =
        width * 0.5 - pad_x - tier3::node_card::PORT_R - crate::design_tokens::tier1::SPACE_100.0;
    let mut ports = Vec::new();
    if !labels_hidden {
        for (index, label) in inputs.iter().enumerate() {
            let (shown, cut) = elide_with(label, half, &|s| measure(s, font_small));
            ports.push(NodePort {
                label: shown,
                cut,
                x: tier3::node_card::PORT_R + crate::design_tokens::tier1::SPACE_100.0,
                y: header_h + row_h * (index as f32 + 0.5),
                input: true,
            });
        }
        for (index, label) in outputs.iter().enumerate() {
            let (shown, cut) = elide_with(label, half, &|s| measure(s, font_small));
            ports.push(NodePort {
                label: shown,
                cut,
                x: width - tier3::node_card::PORT_R - crate::design_tokens::tier1::SPACE_100.0,
                y: header_h + row_h * (index as f32 + 0.5),
                input: false,
            });
        }
    }
    let rows_h = if labels_hidden {
        0.0
    } else {
        rows as f32 * row_h + gap
    };
    let body_w = width - pad_x * 2.0;
    let max_lines = tier3::node_card::BODY_LINES as usize;
    let summary_lines: Vec<String> = if labels_hidden {
        Vec::new()
    } else {
        let mut lines = wrap_summary(summary, body_w);
        lines.truncate(max_lines);
        lines
    };
    let line_h = font_small * tier1::LINE_TIGHT.0;
    let body_h = if labels_hidden {
        0.0
    } else {
        summary_lines.len() as f32 * line_h + tier3::node_card::PAD_Y
    };
    let size = vec2(width, header_h + rows_h + body_h + tier3::node_card::PAD_Y);
    NodeCardLayout {
        size,
        header_h,
        title: shown_title,
        title_cut,
        chip: chip.map(str::to_owned),
        ports,
        summary: summary_lines,
        labels_hidden,
    }
}

// ---------------------------------------------------------------------------
// Row fitting shared by tabs, segmented controls, toolbars and tables.
// ---------------------------------------------------------------------------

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

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(s: &str, px: f32) -> f32 {
        s.chars().count() as f32 * px * 0.55
    }

    #[test]
    fn elide_cuts_with_ellipsis_only_when_it_must() {
        let (shown, cut) = elide_with("sphere", 100.0, &|s| measure(s, 11.0));
        assert_eq!((shown.as_str(), cut), ("sphere", false));
        let (shown, cut) = elide_with("mass flow rate", 40.0, &|s| measure(s, 11.0));
        assert!(cut && shown.ends_with('…') && measure(&shown, 11.0) <= 40.0);
    }

    #[test]
    fn node_card_reserves_slots_and_hides_labels_when_zoomed_out() {
        let wrap = |s: &str, room: f32| -> Vec<String> {
            let (line, _) = elide_with(s, room, &|x| measure(x, 11.0));
            vec![line]
        };
        let layout = node_card_layout(
            "Simulation",
            Some("emitter"),
            &["emitter", "force", "collision"],
            &["volume"],
            "128^3 at 60",
            1.0,
            &wrap,
            &measure,
        );
        // Title and chip never share a slot.
        let title_w = measure(&layout.title, 13.0);
        let chip_w = measure(layout.chip.as_deref().unwrap(), 11.0) + 2.0 * tier3::node_card::PAD_X;
        assert!(title_w + chip_w + 3.0 * tier3::node_card::GAP <= tier3::node_card::WIDTH);
        // Port rows are one row height apart and inside the body.
        let ins: Vec<f32> = layout
            .ports
            .iter()
            .filter(|p| p.input)
            .map(|p| p.y)
            .collect();
        for pair in ins.windows(2) {
            assert!((pair[1] - pair[0] - tier3::node_card::ROW_H).abs() < 0.01);
        }
        for port in &layout.ports {
            assert!(
                port.y >= layout.header_h
                    && port.y <= tier3::node_card::HEADER_H + 3.0 * tier3::node_card::ROW_H
            );
        }
        // Input labels and output labels never cross the midline.
        let mid = tier3::node_card::WIDTH * 0.5;
        for port in &layout.ports {
            if port.input {
                assert!(port.x + measure(&port.label, 11.0) <= mid);
            } else {
                assert!(port.x - measure(&port.label, 11.0) >= mid);
            }
        }
        // Summary never exceeds the reserved line box.
        assert!(layout.summary.len() <= tier3::node_card::BODY_LINES as usize);
        // Zoomed out: header only.
        let far = node_card_layout(
            "Simulation",
            Some("emitter"),
            &["emitter"],
            &["volume"],
            "128^3",
            0.4,
            &wrap,
            &measure,
        );
        assert!(far.labels_hidden && far.ports.is_empty() && far.summary.is_empty());
        assert!(far.size.y < layout.size.y);
    }

    #[test]
    fn stack_rows_never_overlap() {
        let mut stack = Stack::new(pos2(8.0, 6.0), 300.0);
        let a = stack.row(28.0);
        let b = stack.row(28.0);
        assert!(b.min.y >= a.max.y);
    }
}
