//! The Adobe Spectrum 2 skin tokens and the egui styles built from them.

use egui::{CornerRadius, vec2};
use openember_ui::spectrum::{
    self, ACCENT, ACCENT_DEEP, BG, BRAND, BRAND_HOVER, BUTTON_PAD, CONTROL_HEIGHT,
    CONTROL_HEIGHT_LARGE, CONTROL_HEIGHT_MEDIUM, CONTROL_HEIGHT_SMALL, CORE, FAINT, FOCUS_WIDTH,
    FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL, FONT_TITLE, INPUT_PAD, LINE, LINE_STRONG,
    MUTED, NOTICE, ON_BRAND, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PANEL, SPACE_4, SPACE_8, SPACE_12,
    SPACE_16, SPACE_20, SPACE_24, SPACE_32, SURFACE, SURFACE_2, SURFACE_3, TEXT, TOKEN_VERSION,
};
use std::sync::Mutex;

use openember_ui::theme::{self, Theme};

/// The light switch is one process-wide flag, so the tests that flip it take
/// turns instead of racing each other.
static LIGHT_SWITCH: Mutex<()> = Mutex::new(());
use openember_ui::theme_style::{legacy, meridian_dark, spectrum2_dark, spectrum2_light};

#[test]
fn the_scales_are_the_spectrum_2_tokens() {
    assert_eq!(CORE, 4.0);
    assert_eq!(spectrum::core(3), 12.0);
    assert_eq!(
        [
            SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_20, SPACE_24, SPACE_32
        ],
        [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0]
    );
    assert_eq!(
        [FONT_SMALL, FONT_LABEL, FONT_BODY, FONT_SECTION, FONT_TITLE],
        [12.0, 14.0, 14.0, 16.0, 18.0]
    );
    assert_eq!((RADIUS_CONTROL, RADIUS_PANEL), (7, 10));
    assert_eq!(RADIUS_CHIP, 255);
    assert_eq!(BUTTON_PAD, (12.0, 4.0));
    assert_eq!(INPUT_PAD, (10.0, 4.0));
    assert_eq!(CONTROL_HEIGHT_SMALL, 24.0);
    assert_eq!(CONTROL_HEIGHT_MEDIUM, 32.0);
    assert_eq!(CONTROL_HEIGHT_LARGE, 40.0);
    assert_eq!(CONTROL_HEIGHT, 24.0);
    assert_eq!(FOCUS_WIDTH, 2.0);
    assert_eq!(TOKEN_VERSION, "15.9.1");
}

#[test]
fn the_semantic_colours_are_the_spectrum_2_tokens() {
    use openember_ui::spectrum_tokens as t;
    assert_eq!(BG, t::dark::BACKGROUND_BASE_COLOR);
    assert_eq!(SURFACE, t::dark::BACKGROUND_LAYER_1_COLOR);
    assert_eq!(SURFACE_2, t::dark::BACKGROUND_LAYER_2_COLOR);
    assert_eq!(SURFACE_3, t::dark::NEUTRAL_SUBTLE_BACKGROUND_COLOR_DEFAULT);
    assert_eq!(LINE, t::dark::GRAY_300);
    assert_eq!(LINE_STRONG, t::dark::GRAY_400);
    assert_eq!(TEXT, t::dark::NEUTRAL_CONTENT_COLOR_DEFAULT);
    assert_eq!(MUTED, t::dark::NEUTRAL_SUBDUED_CONTENT_COLOR_DEFAULT);
    assert_eq!(FAINT, t::dark::ICON_COLOR_NEUTRAL);
    assert_eq!(ACCENT, t::dark::ACCENT_CONTENT_COLOR_DEFAULT);
    assert_eq!(BRAND, t::dark::ACCENT_BACKGROUND_COLOR_DEFAULT);
    assert_eq!(ON_BRAND, t::base_color::WHITE);
    assert_eq!(BRAND_HOVER, t::dark::ACCENT_BACKGROUND_COLOR_HOVER);
    assert_eq!(ACCENT_DEEP, t::dark::ACCENT_SUBTLE_BACKGROUND_COLOR_DEFAULT);
    assert_eq!(NOTICE, t::dark::ICON_COLOR_NOTICE);
    assert_eq!(spectrum::POSITIVE, t::dark::ICON_COLOR_POSITIVE);
    assert_eq!(spectrum::NEGATIVE, t::dark::ICON_COLOR_NEGATIVE);
    assert_ne!(ACCENT, BG);
    assert_ne!(ACCENT, TEXT);
    assert_ne!(TEXT, BG);
}

#[test]
fn the_spectrum_2_dark_style_uses_the_tokens() {
    use openember_ui::spectrum_tokens as t;
    let style = spectrum2_dark();
    assert_eq!(style.visuals.panel_fill, t::dark::BACKGROUND_LAYER_1_COLOR);
    assert_eq!(
        style.visuals.window_fill,
        t::dark::BACKGROUND_ELEVATED_COLOR
    );
    assert_eq!(style.visuals.override_text_color, Some(TEXT));
    assert_eq!(
        style.visuals.window_corner_radius,
        CornerRadius::same(RADIUS_PANEL)
    );
    assert_eq!(
        style.visuals.widgets.active.bg_stroke.color,
        t::dark::FOCUS_INDICATOR_COLOR
    );
    assert_eq!(style.visuals.widgets.active.bg_stroke.width, 2.0);
    assert_eq!(style.visuals.widgets.hovered.bg_fill, t::dark::GRAY_400);
    assert_eq!(
        style.visuals.widgets.inactive.bg_fill,
        t::dark::NEUTRAL_SUBTLE_BACKGROUND_COLOR_DEFAULT
    );
    assert_eq!(
        style.visuals.widgets.inactive.bg_stroke.color,
        t::dark::GRAY_300
    );
    assert_eq!(style.visuals.hyperlink_color, ACCENT);
    assert_eq!(style.visuals.warn_fg_color, NOTICE);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT);
    assert_eq!(
        style.spacing.button_padding,
        vec2(BUTTON_PAD.0, BUTTON_PAD.1)
    );
    assert_eq!(style.text_styles[&egui::TextStyle::Button].size, FONT_LABEL);
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(
        style.animation_time,
        openember_ui::spectrum_tokens::motion::DURATION_FAST_S
    );
    for widget in [
        &style.visuals.widgets.inactive,
        &style.visuals.widgets.hovered,
        &style.visuals.widgets.active,
        &style.visuals.widgets.noninteractive,
    ] {
        assert_eq!(widget.corner_radius, CornerRadius::same(RADIUS_CONTROL));
    }
}

#[test]
fn the_spectrum_2_light_style_is_fully_light() {
    use openember_ui::spectrum_tokens as t;
    let style = spectrum2_light();
    assert!(!style.visuals.dark_mode);
    assert_eq!(style.visuals.panel_fill, t::light::BACKGROUND_LAYER_1_COLOR);
    assert_eq!(
        style.visuals.window_fill,
        t::light::BACKGROUND_ELEVATED_COLOR
    );
    assert_eq!(
        style.visuals.override_text_color,
        Some(t::light::NEUTRAL_CONTENT_COLOR_DEFAULT)
    );
    assert_eq!(
        style.visuals.extreme_bg_color,
        t::light::BACKGROUND_BASE_COLOR
    );
    assert_eq!(
        style.visuals.widgets.inactive.bg_fill,
        t::light::NEUTRAL_SUBTLE_BACKGROUND_COLOR_DEFAULT
    );
    assert_eq!(style.visuals.widgets.hovered.bg_fill, t::light::GRAY_200);
    assert_eq!(
        style.visuals.widgets.inactive.fg_stroke.color,
        t::light::NEUTRAL_CONTENT_COLOR_DEFAULT
    );
    assert_eq!(
        style.visuals.hyperlink_color,
        t::light::ACCENT_CONTENT_COLOR_DEFAULT
    );
    assert_eq!(
        style.visuals.widgets.active.bg_stroke.color,
        t::light::FOCUS_INDICATOR_COLOR
    );
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT);
}

#[test]
fn the_three_themes_differ_in_background_and_text() {
    let spectrum = spectrum2_dark();
    let meridian = meridian_dark();
    let legacy = legacy();
    assert_eq!(spectrum.visuals.panel_fill, SURFACE);
    assert_eq!(spectrum.visuals.override_text_color, Some(TEXT));
    assert_ne!(
        spectrum.visuals.override_text_color,
        meridian.visuals.override_text_color
    );
    assert_eq!(legacy.visuals.override_text_color, None);
    assert_ne!(
        spectrum.visuals.override_text_color,
        legacy.visuals.override_text_color
    );
    assert_eq!(
        spectrum.visuals.window_corner_radius,
        CornerRadius::same(RADIUS_PANEL)
    );
    assert_ne!(
        spectrum.visuals.window_corner_radius,
        meridian.visuals.window_corner_radius
    );
    assert_eq!(Theme::Spectrum2.style().visuals.panel_fill, SURFACE);
    assert_eq!(
        Theme::Legacy.style().visuals.panel_fill,
        legacy.visuals.panel_fill
    );
}

#[test]
fn a_node_is_surface_2_with_a_hairline_and_an_accent_when_selected() {
    let _guard = LIGHT_SWITCH.lock().unwrap_or_else(|e| e.into_inner());
    theme::set_light_mode(false);
    let (fill, stroke) = theme::node_colors(false);
    assert_eq!(fill, SURFACE_2);
    assert_eq!(stroke.color, LINE);
    assert_eq!(stroke.width, 1.0);
    let (fill, stroke) = theme::node_colors(true);
    assert_eq!(fill, SURFACE_2);
    assert_eq!(stroke.color, ACCENT);
    assert_eq!(stroke.width, 2.0);
    assert_eq!(theme::link_color(false), MUTED);
    assert_eq!(theme::link_color(true), ACCENT);
}

#[test]
fn the_light_and_dark_accessors_follow_the_switch() {
    use openember_ui::spectrum_tokens as t;
    let _guard = LIGHT_SWITCH.lock().unwrap_or_else(|e| e.into_inner());
    theme::set_light_mode(false);
    assert_eq!(theme::bg(), t::dark::BACKGROUND_BASE_COLOR);
    assert_eq!(theme::text(), t::dark::NEUTRAL_CONTENT_COLOR_DEFAULT);
    assert_eq!(theme::accent(), t::dark::ACCENT_CONTENT_COLOR_DEFAULT);
    assert_eq!(theme::focus_ring(), t::dark::FOCUS_INDICATOR_COLOR);
    theme::set_light_mode(true);
    assert_eq!(theme::bg(), t::light::BACKGROUND_BASE_COLOR);
    assert_eq!(theme::text(), t::light::NEUTRAL_CONTENT_COLOR_DEFAULT);
    assert_eq!(theme::surface(), t::light::BACKGROUND_LAYER_1_COLOR);
    assert_eq!(theme::accent(), t::light::ACCENT_CONTENT_COLOR_DEFAULT);
    assert_eq!(theme::hover_fill(), t::light::GRAY_200);
    assert_eq!(theme::focus_ring(), t::light::FOCUS_INDICATOR_COLOR);
    theme::set_light_mode(false);
}

#[test]
fn the_theme_comes_from_the_environment() {
    if std::env::var("OPENEMBER_THEME").is_err() {
        assert_eq!(Theme::from_env(), Theme::Spectrum2);
    }
    assert!(Theme::Spectrum2.is_spectrum2());
    assert!(Theme::Meridian.is_meridian());
    assert!(!Theme::Spectrum2.is_legacy());
    assert!(Theme::Legacy.is_legacy());
}
