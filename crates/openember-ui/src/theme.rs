//! The window theme: Adobe Spectrum 2 by default, with the old Meridian dark
//! look and the plain egui look still selectable through `OPENEMBER_THEME`.
//!
//! Colour roles come from [`crate::spectrum`], the Spectrum 2 token skin. The
//! palette is dark when the app starts; [`set_light_mode`] switches every role
//! accessor and the egui style to the Spectrum 2 light roles.

use egui::{Color32, Id, RichText, Stroke, Ui, vec2};

use crate::theme_style::{legacy, meridian_dark, spectrum2_dark, spectrum2_light};

pub use crate::spectrum::*;

/// Which look the window draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Adobe Spectrum 2, light or dark, the design system the window uses.
    #[default]
    Spectrum2,
    /// The old Meridian 1.1 dark look.
    Meridian,
    /// The egui look the window had before.
    Legacy,
}

impl Theme {
    /// The theme named by `OPENEMBER_THEME`, Spectrum 2 when it is unset.
    pub fn from_env() -> Self {
        match std::env::var("OPENEMBER_THEME").as_deref() {
            Ok("meridian") | Ok("basis") => Self::Meridian,
            Ok("legacy") => Self::Legacy,
            _ => Self::Spectrum2,
        }
    }

    /// True for the Spectrum 2 theme.
    pub fn is_spectrum2(self) -> bool {
        self == Self::Spectrum2
    }

    /// True for the old Meridian theme.
    pub fn is_meridian(self) -> bool {
        self == Self::Meridian
    }

    /// True for the Spectrum 2 theme (the old `is_primer` name, kept as an alias).
    pub fn is_spectrum(self) -> bool {
        self == Self::Spectrum2
    }

    /// True for the plain egui look.
    pub fn is_legacy(self) -> bool {
        self == Self::Legacy
    }

    /// The egui style for this theme (the dark palette for Spectrum 2).
    pub fn style(self) -> egui::Style {
        match self {
            Self::Spectrum2 => spectrum2_dark(),
            Self::Meridian => meridian_dark(),
            Self::Legacy => legacy(),
        }
    }

    /// Stores the theme so the panel helpers can read it back.
    pub fn set_current(self, context: &egui::Context) {
        context.data_mut(|data| data.insert_temp(Id::NULL, self));
    }
}

/// The theme stored by [`Theme::set_current`].
pub fn current(context: &egui::Context) -> Theme {
    context
        .data(|data| data.get_temp::<Theme>(Id::NULL))
        .unwrap_or_default()
}

/// True when the window draws the light Spectrum 2 palette.
static LIGHT_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True when the light palette is on. The app starts dark.
pub fn light_mode() -> bool {
    LIGHT_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Switches between the dark palette and the light one.
pub fn set_light_mode(on: bool) {
    LIGHT_MODE.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn pick(dark: Color32, light: Color32) -> Color32 {
    if light_mode() { light } else { dark }
}

// --- Spectrum 2 colour roles, dark and light -----------------------------

/// Page background: `background-base-color`.
pub fn bg() -> Color32 {
    pick(BG, crate::spectrum::light::CANVAS_INSET)
}

/// A panel surface: `background-layer-1-color`.
pub fn surface() -> Color32 {
    pick(SURFACE, crate::spectrum::light::CANVAS_SUBTLE)
}

/// A raised surface and field fill: `background-layer-2-color`.
pub fn surface_2() -> Color32 {
    pick(SURFACE_2, crate::spectrum::light::BACKGROUND_LAYER_2_COLOR)
}

/// A hover or sunken surface: `neutral-subtle-background-color-default`.
pub fn surface_3() -> Color32 {
    pick(SURFACE_3, crate::spectrum::light::NEUTRAL_SUBTLE)
}

/// A hairline: `gray-300`.
pub fn line() -> Color32 {
    pick(LINE, crate::spectrum::light::BORDER_DEFAULT)
}

/// A quiet hairline: `gray-200`.
pub fn line_muted() -> Color32 {
    pick(
        crate::spectrum::dark::BORDER_MUTED,
        crate::spectrum::light::BORDER_MUTED,
    )
}

/// A strong border: `gray-400`.
pub fn line_strong() -> Color32 {
    pick(LINE_STRONG, crate::spectrum::light::BORDER_EMPHASIS)
}

/// Body text: `neutral-content-color-default`.
pub fn text() -> Color32 {
    pick(TEXT, crate::spectrum::light::FG_DEFAULT)
}

/// Secondary text: `neutral-subdued-content-color-default`.
pub fn muted() -> Color32 {
    pick(MUTED, crate::spectrum::light::FG_MUTED)
}

/// Quiet text and marks: `icon-color-neutral`.
pub fn faint() -> Color32 {
    pick(FAINT, crate::spectrum::light::FG_SUBTLE)
}

/// The S2 focus ring: `focus-indicator-color`, 2 px wide with a 2 px offset.
pub fn focus_ring() -> Color32 {
    pick(FOCUS_RING_DARK, FOCUS_RING_LIGHT)
}

/// Accent marks: `accent-content-color-default`.
pub fn accent() -> Color32 {
    pick(ACCENT, crate::spectrum::light::ACCENT_FG)
}

/// A deep accent fill: `accent-subtle-background-color-default`.
pub fn accent_deep() -> Color32 {
    pick(ACCENT_DEEP, crate::spectrum::light::ACCENT_MUTED)
}

/// The primary button fill: `accent-background-color-default`.
pub fn brand() -> Color32 {
    pick(BRAND, crate::spectrum::light::ACCENT_EMPHASIS)
}

/// The primary button hover fill: `accent-background-color-hover`.
pub fn brand_hover() -> Color32 {
    pick(BRAND_HOVER, crate::spectrum::light::ACCENT_EMPHASIS_HOVER)
}

/// The primary button down fill: `accent-background-color-down`.
pub fn brand_down() -> Color32 {
    pick(
        crate::spectrum::dark::ACCENT_PRESSED,
        crate::spectrum::light::ACCENT_PRESSED,
    )
}

/// Text on the primary button: `white`.
pub fn on_brand() -> Color32 {
    pick(ON_BRAND, crate::spectrum::light::FG_ON_EMPHASIS)
}

/// A notice mark: `icon-color-notice`.
pub fn notice() -> Color32 {
    pick(NOTICE, crate::spectrum::light::ATTENTION_FG)
}

/// A positive mark: `icon-color-positive`.
pub fn positive() -> Color32 {
    pick(POSITIVE, crate::spectrum::light::SUCCESS_FG)
}

/// A negative mark: `icon-color-negative`.
pub fn negative() -> Color32 {
    pick(NEGATIVE, crate::spectrum::light::DANGER_FG)
}

/// A danger mark: `icon-color-negative`.
pub fn danger() -> Color32 {
    pick(DANGER, crate::spectrum::light::DANGER_FG)
}

/// The danger button fill: `negative-background-color-default`.
pub fn danger_fill() -> Color32 {
    pick(
        crate::spectrum::dark::DANGER_EMPHASIS,
        crate::spectrum::light::DANGER_EMPHASIS,
    )
}

/// A card edge: `gray-300`.
pub fn card_edge() -> Color32 {
    pick(CARD_EDGE, crate::spectrum::light::BORDER_DEFAULT)
}

/// The hover fill of a secondary button or an icon button: one neutral step
/// above the subtle fill.
pub fn hover_fill() -> Color32 {
    pick(
        crate::spectrum::dark::NEUTRAL_MUTED,
        crate::spectrum::light::NEUTRAL_MUTED,
    )
}

/// The pressed fill of a control: `neutral-subtle-background-color-default`.
pub fn active_fill() -> Color32 {
    pick(SURFACE_3, crate::spectrum::light::NEUTRAL_SUBTLE)
}

/// A dialog or popover surface: `background-elevated-color`.
pub fn overlay() -> Color32 {
    pick(OVERLAY, crate::spectrum::light::CANVAS_OVERLAY)
}

/// An idle wire.
pub fn wire() -> Color32 {
    pick(WIRE, crate::spectrum::light::ICON_COLOR_NEUTRAL)
}

/// A live wire: the accent.
pub fn wire_active() -> Color32 {
    pick(WIRE_ACTIVE, crate::spectrum::light::ACCENT_FG)
}

/// The timeline track: `gray-300`.
pub fn track() -> Color32 {
    pick(TRACK, crate::spectrum::light::GRAY_300)
}

/// The filled part of a track: `neutral-content-color-default`.
pub fn track_fill() -> Color32 {
    pick(
        TRACK_FILL,
        crate::spectrum::light::NEUTRAL_CONTENT_COLOR_DEFAULT,
    )
}

/// The playhead: the accent.
pub fn playhead() -> Color32 {
    pick(PLAYHEAD, crate::spectrum::light::ACCENT_FG)
}

/// A drop shadow.
pub fn shadow_color() -> Color32 {
    pick(SHADOW_COLOR, SHADOW_COLOR)
}

/// A muted accent wash: `accent-subtle-background-color-default`.
pub fn accent_muted() -> Color32 {
    pick(ACCENT_DEEP, crate::spectrum::light::ACCENT_MUTED)
}

/// A success wash: `positive-subtle-background-color-default`.
pub fn success_muted() -> Color32 {
    pick(
        crate::spectrum::dark::SUCCESS_MUTED,
        crate::spectrum::light::SUCCESS_MUTED,
    )
}

/// A warning wash: `notice-subtle-background-color-default`.
pub fn attention_muted() -> Color32 {
    pick(
        crate::spectrum::dark::ATTENTION_MUTED,
        crate::spectrum::light::ATTENTION_MUTED,
    )
}

/// A danger wash: `negative-subtle-background-color-default`.
pub fn danger_muted() -> Color32 {
    pick(
        crate::spectrum::dark::DANGER_MUTED,
        crate::spectrum::light::DANGER_MUTED,
    )
}

/// Fill and border of one node card in the graph panel.
pub fn node_colors(selected: bool) -> (egui::Color32, Stroke) {
    if selected {
        (surface_2(), Stroke::new(FOCUS_WIDTH, accent()))
    } else {
        (surface_2(), Stroke::new(BORDER_WIDTH, line()))
    }
}

/// Colour of a link line in the graph panel.
pub fn link_color(active: bool) -> egui::Color32 {
    if active { accent() } else { muted() }
}

/// One inspector row: muted label on the left, control on the right, an 8 px
/// gap.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    // The node details filters hide a row before it draws anything.
    if !crate::details::row_visible(ui, label) {
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(FONT_LABEL).color(muted()));
        ui.add_space(SPACE_8);
        add(ui);
        crate::details::chip(ui, label);
        crate::details::arrived(ui, label);
    });
}

/// The primary button: the S2 accent fill (`accent-background-color-default`)
/// with the white label, the accent hover fill on hover, the accent down fill
/// pressed, and the 2 px `focus-indicator-color` ring when it has keyboard
/// focus. S2 allows one primary action per view.
pub fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(on_brand());
        let widgets = &mut ui.style_mut().visuals.widgets;
        let fill = brand();
        widgets.inactive.bg_fill = fill;
        widgets.inactive.weak_bg_fill = fill;
        widgets.inactive.bg_stroke = Stroke::new(BORDER_WIDTH, fill);
        widgets.inactive.fg_stroke = Stroke::new(BORDER_WIDTH, on_brand());
        let hover = brand_hover();
        widgets.hovered.bg_fill = hover;
        widgets.hovered.weak_bg_fill = hover;
        widgets.hovered.bg_stroke = Stroke::new(BORDER_WIDTH, hover);
        widgets.hovered.fg_stroke = Stroke::new(BORDER_WIDTH, on_brand());
        let down = brand_down();
        widgets.active.bg_fill = down;
        widgets.active.weak_bg_fill = down;
        widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, focus_ring());
        widgets.active.fg_stroke = Stroke::new(BORDER_WIDTH, on_brand());
        ui.add(
            egui::Button::new(RichText::new(text).size(FONT_LABEL).strong())
                .min_size(vec2(0.0, CONTROL_HEIGHT)),
        )
    })
    .inner
}

/// A default (secondary) S2 button: `neutral-subtle-background-color-default`
/// fill, `gray-300` edge, `corner-radius-medium-size-small` radius and the
/// 24 px S2 small control height.
pub fn button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(FONT_LABEL)).min_size(vec2(0.0, CONTROL_HEIGHT)),
    )
}

/// The danger button: `negative-background-color-default` fill, white label.
pub fn danger_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(Color32::WHITE);
        let fill = danger_fill();
        let hover = pick(
            crate::spectrum::dark::DANGER_EMPHASIS_HOVER,
            crate::spectrum::light::DANGER_EMPHASIS_HOVER,
        );
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = fill;
        widgets.inactive.weak_bg_fill = fill;
        widgets.inactive.bg_stroke = Stroke::new(BORDER_WIDTH, fill);
        widgets.inactive.fg_stroke = Stroke::new(BORDER_WIDTH, Color32::WHITE);
        widgets.hovered.bg_fill = hover;
        widgets.hovered.weak_bg_fill = hover;
        widgets.hovered.bg_stroke = Stroke::new(BORDER_WIDTH, hover);
        widgets.hovered.fg_stroke = Stroke::new(BORDER_WIDTH, Color32::WHITE);
        widgets.active.bg_fill = hover;
        widgets.active.weak_bg_fill = hover;
        widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, focus_ring());
        widgets.active.fg_stroke = Stroke::new(BORDER_WIDTH, Color32::WHITE);
        ui.add(
            egui::Button::new(RichText::new(text).size(FONT_LABEL))
                .min_size(vec2(0.0, CONTROL_HEIGHT)),
        )
    })
    .inner
}

/// A small status badge: a role wash with role text, like an S2 Badge.
pub fn badge(ui: &mut Ui, text: &str, fill: Color32, text_color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(RADIUS_SMALL))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(text).size(FONT_SMALL).color(text_color))
                    .selectable(false),
            )
        })
        .inner
}

/// An S2 accent badge (accent subtle wash, accent text).
pub fn accent_badge(ui: &mut Ui, text: &str) -> egui::Response {
    badge(ui, text, accent_muted(), accent())
}

/// A section header: 12 px bold, subdued, with a 1 px rule under it.
pub fn section_header(ui: &mut Ui, title: &str) {
    if current(ui.ctx()).is_legacy() {
        ui.strong(title);
    } else {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(FONT_SMALL)
                .strong()
                .color(muted()),
        );
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, BORDER_WIDTH), egui::Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            Stroke::new(BORDER_WIDTH, line()),
        );
    }
}

/// The Spectrum 2 style with the light palette.
pub fn light_style() -> egui::Style {
    spectrum2_light()
}

/// The Spectrum 2 style with the dark palette (the default).
pub fn dark_style() -> egui::Style {
    spectrum2_dark()
}
