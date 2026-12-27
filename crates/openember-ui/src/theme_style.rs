//! The egui styles: Adobe Spectrum 2 (the default look), the old Meridian 1.1
//! dark look, and legacy.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals, vec2};

use crate::meridian::{
    ACCENT, ACCENT_DEEP, ANIM_SM, BUTTON_PAD, CONTROL_HEIGHT_SMALL, CONTROL_WIDTH, FOCUS_WIDTH,
    FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL, LINE, LINE_STRONG, NEGATIVE, NOTICE,
    RADIUS_CONTROL, RADIUS_PANEL, SHADOW_3, SHADOW_COLOR, SPACE_4, SPACE_8, SPACE_12, SURFACE,
    SURFACE_2, SURFACE_3, TEXT,
};

/// The Meridian 1.1 style: ink surfaces, hairlines, one accent for selection,
/// status colours for meaning, and the 4 / 8 / 12 / 20 radius scale.
pub fn meridian_dark() -> egui::Style {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(SPACE_8, SPACE_4);
    style.spacing.button_padding = vec2(BUTTON_PAD.0, BUTTON_PAD.1);
    style.spacing.interact_size = vec2(CONTROL_WIDTH, CONTROL_HEIGHT_SMALL);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(SPACE_4 as i8);
    style.animation_time = ANIM_SM;
    // A solid scroll bar with a visible track: a short window still reads.
    style.spacing.scroll = egui::style::ScrollStyle::solid();

    let radius = CornerRadius::same(RADIUS_CONTROL);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = SURFACE;
    visuals.window_fill = SURFACE;
    visuals.faint_bg_color = SURFACE_2;
    visuals.extreme_bg_color = crate::meridian::BG;
    visuals.window_stroke = Stroke::new(1.0, LINE);
    // Elevation 3: `--shadow-3`.
    let (dy, blur, alpha) = SHADOW_3;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: SHADOW_COLOR.gamma_multiply(alpha as f32 / 255.0),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.window_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = NOTICE;
    visuals.error_fg_color = NEGATIVE;
    visuals.selection = egui::style::Selection {
        bg_fill: ACCENT_DEEP,
        stroke: Stroke::new(1.0, ACCENT),
    };
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.weak_bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.corner_radius = radius;
    // Inputs and fields sit on `--surface-2` with a strong border.
    visuals.widgets.inactive.bg_fill = SURFACE_2;
    visuals.widgets.inactive.weak_bg_fill = SURFACE_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    // Hover fills with `--surface-3`.
    visuals.widgets.hovered.bg_fill = SURFACE_3;
    visuals.widgets.hovered.weak_bg_fill = SURFACE_3;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = SURFACE_3;
    visuals.widgets.active.weak_bg_fill = SURFACE_3;
    visuals.widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = SURFACE_3;
    visuals.widgets.open.weak_bg_fill = SURFACE_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;

    let proportional = FontFamily::Proportional;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(FONT_SMALL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(FONT_BODY, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(FONT_LABEL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(FONT_SECTION, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(FONT_LABEL, FontFamily::Monospace),
    );
    style
}

/// The Spectrum 2 egui style for the dark scheme, built only from the
/// generated token skin in [`crate::spectrum`]: `background-base-color`
/// panels, `background-layer-2-color` fields, `gray-300` hairlines,
/// `accent-background-color-*` for the accent, `neutral-subtle-background-color`
/// hover fills, the 8 px `corner-radius-medium-default` radius, 24 px controls
/// (`component-height-75`) and the `@react-spectrum/s2` motion duration.
fn spectrum2_style(light: bool) -> egui::Style {
    use crate::spectrum as s;
    let (panel, layer1, layer2, elevated, border, border_strong, text, accent, accent_text) =
        if light {
            (
                crate::spectrum::light::CANVAS_DEFAULT,
                crate::spectrum::light::CANVAS_SUBTLE,
                crate::spectrum::light::BACKGROUND_LAYER_2_COLOR,
                crate::spectrum::light::CANVAS_OVERLAY,
                crate::spectrum::light::BORDER_DEFAULT,
                crate::spectrum::light::BORDER_EMPHASIS,
                crate::spectrum::light::FG_DEFAULT,
                crate::spectrum::light::ACCENT_EMPHASIS,
                crate::spectrum::light::ACCENT_FG,
            )
        } else {
            (
                crate::spectrum::dark::CANVAS_DEFAULT,
                crate::spectrum::dark::CANVAS_SUBTLE,
                crate::spectrum::dark::BACKGROUND_LAYER_2_COLOR,
                crate::spectrum::dark::CANVAS_OVERLAY,
                crate::spectrum::dark::BORDER_DEFAULT,
                crate::spectrum::dark::BORDER_EMPHASIS,
                crate::spectrum::dark::FG_DEFAULT,
                crate::spectrum::dark::ACCENT_EMPHASIS,
                crate::spectrum::dark::ACCENT_FG,
            )
        };
    let subtle = if light {
        crate::spectrum::light::NEUTRAL_SUBTLE
    } else {
        crate::spectrum::dark::NEUTRAL_SUBTLE
    };
    let hover = if light {
        crate::spectrum::light::NEUTRAL_MUTED
    } else {
        crate::spectrum::dark::NEUTRAL_MUTED
    };
    let accent_muted = if light {
        crate::spectrum::light::ACCENT_MUTED
    } else {
        crate::spectrum::dark::ACCENT_MUTED
    };
    let focus = if light {
        s::FOCUS_RING_LIGHT
    } else {
        s::FOCUS_RING_DARK
    };

    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(s::SPACE_8, s::SPACE_4);
    style.spacing.button_padding = vec2(s::BUTTON_PAD.0, s::BUTTON_PAD.1);
    style.spacing.interact_size = vec2(40.0, s::CONTROL_HEIGHT);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = s::SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(s::SPACE_4 as i8);
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.animation_time = s::ANIM_MD;
    spectrum2_type(&mut style);

    let radius = CornerRadius::same(s::RADIUS_CONTROL);
    let mut visuals = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    visuals.dark_mode = !light;
    visuals.override_text_color = Some(text);
    visuals.panel_fill = layer1;
    visuals.window_fill = elevated;
    visuals.faint_bg_color = subtle;
    visuals.extreme_bg_color = panel;
    visuals.window_stroke = Stroke::new(s::BORDER_WIDTH, border);
    let (dy, blur, alpha) = s::SHADOW_MEDIUM;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.window_corner_radius = CornerRadius::same(s::RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(s::RADIUS_PANEL);
    visuals.hyperlink_color = accent_text;
    visuals.warn_fg_color = if light {
        crate::spectrum::light::ATTENTION_FG
    } else {
        crate::spectrum::dark::ATTENTION_FG
    };
    visuals.error_fg_color = if light {
        crate::spectrum::light::DANGER_FG
    } else {
        crate::spectrum::dark::DANGER_FG
    };
    visuals.selection = egui::style::Selection {
        bg_fill: accent_muted,
        stroke: Stroke::new(s::BORDER_WIDTH, accent_text),
    };
    visuals.widgets.noninteractive.bg_fill = layer1;
    visuals.widgets.noninteractive.weak_bg_fill = layer1;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(s::BORDER_WIDTH, border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(s::BORDER_WIDTH, text);
    visuals.widgets.noninteractive.corner_radius = radius;
    // S2 secondary button / field: `neutral-subtle-background-color-default`
    // fill, `gray-300` border, `background-layer-2-color` for filled fields.
    visuals.widgets.inactive.bg_fill = subtle;
    visuals.widgets.inactive.weak_bg_fill = layer2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(s::BORDER_WIDTH, border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(s::BORDER_WIDTH, text);
    visuals.widgets.inactive.corner_radius = radius;
    // Hover: one neutral step stronger, `gray-400` border.
    visuals.widgets.hovered.bg_fill = hover;
    visuals.widgets.hovered.weak_bg_fill = hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(s::BORDER_WIDTH, border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(s::BORDER_WIDTH, text);
    visuals.widgets.hovered.corner_radius = radius;
    // Down / keyboard focus: the 2 px `focus-indicator-color` ring.
    visuals.widgets.active.bg_fill = hover;
    visuals.widgets.active.weak_bg_fill = hover;
    visuals.widgets.active.bg_stroke = Stroke::new(s::FOCUS_WIDTH, focus);
    visuals.widgets.active.fg_stroke = Stroke::new(s::BORDER_WIDTH, text);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = subtle;
    visuals.widgets.open.weak_bg_fill = layer2;
    visuals.widgets.open.bg_stroke = Stroke::new(s::BORDER_WIDTH, border_strong);
    visuals.widgets.open.fg_stroke = Stroke::new(s::BORDER_WIDTH, text);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;
    let _ = (accent, s::FOCUS_WIDTH);
    style
}

fn spectrum2_type(style: &mut egui::Style) {
    use crate::spectrum as s;
    let family = FontFamily::Proportional;
    style
        .text_styles
        .insert(TextStyle::Small, FontId::new(s::FONT_SMALL, family.clone()));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(s::FONT_BODY, family.clone()));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(s::FONT_LABEL, family.clone()),
    );
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::new(s::FONT_SECTION, family));
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(s::FONT_LABEL, FontFamily::Monospace),
    );
}

/// The Spectrum 2 dark style.
pub fn spectrum2_dark() -> egui::Style {
    spectrum2_style(false)
}

/// The Spectrum 2 light style.
pub fn spectrum2_light() -> egui::Style {
    spectrum2_style(true)
}

/// The egui look the window had before this piece.
pub fn legacy() -> egui::Style {
    egui::Style::default()
}
