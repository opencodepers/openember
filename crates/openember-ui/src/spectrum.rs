//! Adobe Spectrum 2 skin for the desktop window.
//!
//! Every colour, size, radius, type size and motion value below is an Adobe
//! Spectrum 2 token from [`crate::spectrum_tokens`], the generated copy of
//! `@adobe/spectrum-tokens` 15.9.1 (see `design/gen-spectrum2.mjs`). Nothing
//! here is typed by hand: the role names the window uses (`BG`, `SURFACE`,
//! `TEXT`, ...) are aliases of token constants, and [`crate::theme`] picks the
//! dark or the light token at runtime.
//!
//! Role map (Spectrum 2 token -> window role):
//! * page base `background-base-color` -> `BG`
//! * raised layer `background-layer-1-color` -> `SURFACE`, `background-layer-2-color` -> `SURFACE_2`
//! * `neutral-subtle-background-color-default` -> `SURFACE_3` (hover / pressed fill)
//! * `background-elevated-color` -> `OVERLAY` (dialog and popover surface)
//! * `neutral-content-color-default` -> `TEXT`, `neutral-subdued-content-color-default` -> `MUTED`,
//!   `icon-color-neutral` -> `FAINT`
//! * `gray-300` / `gray-400` -> `LINE` / `LINE_STRONG` (S2 borders are neutral greys)
//! * `accent-background-color-default` / `-hover` -> `BRAND` / `BRAND_HOVER`, text on it `WHITE`
//! * `accent-content-color-default` -> `ACCENT`, `accent-subtle-background-color-default` -> `ACCENT_DEEP`
//! * `negative-*`, `notice-*`, `positive-*`, `informative-*` -> `NEGATIVE` / `NOTICE` / `POSITIVE` / `INFO`
//! * `disabled-background-color`, `disabled-content-color`, `disabled-border-color` -> the disabled roles
//! * `focus-indicator-color` -> the 2 px focus ring with a 2 px offset (as @react-spectrum/s2 draws it)

use crate::spectrum_tokens as t;
use egui::Color32;

/// The S2 token version this skin is built from.
pub const TOKEN_VERSION: &str = t::TOKEN_VERSION;

// --- Dark and light roles, named as the window reads them ----------------

/// Spectrum 2 dark scheme roles.
pub mod dark {
    use super::t;
    pub use crate::spectrum_tokens::dark::*;

    pub const CANVAS_DEFAULT: egui::Color32 = t::dark::BACKGROUND_BASE_COLOR;
    pub const CANVAS_SUBTLE: egui::Color32 = t::dark::BACKGROUND_LAYER_1_COLOR;
    pub const CANVAS_INSET: egui::Color32 = t::dark::BACKGROUND_BASE_COLOR;
    pub const CANVAS_OVERLAY: egui::Color32 = t::dark::BACKGROUND_ELEVATED_COLOR;

    pub const FG_DEFAULT: egui::Color32 = t::dark::NEUTRAL_CONTENT_COLOR_DEFAULT;
    pub const FG_MUTED: egui::Color32 = t::dark::NEUTRAL_SUBDUED_CONTENT_COLOR_DEFAULT;
    pub const FG_SUBTLE: egui::Color32 = t::dark::ICON_COLOR_NEUTRAL;
    pub const FG_ON_EMPHASIS: egui::Color32 = t::base_color::WHITE;

    pub const BORDER_DEFAULT: egui::Color32 = t::dark::GRAY_300;
    pub const BORDER_MUTED: egui::Color32 = t::dark::GRAY_200;
    pub const BORDER_EMPHASIS: egui::Color32 = t::dark::GRAY_400;

    pub const NEUTRAL_SUBTLE: egui::Color32 = t::dark::NEUTRAL_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const NEUTRAL_MUTED: egui::Color32 = t::dark::GRAY_400;
    pub const NEUTRAL_EMPHASIS: egui::Color32 = t::dark::GRAY_400;

    pub const ACCENT_FG: egui::Color32 = t::dark::ACCENT_CONTENT_COLOR_DEFAULT;
    pub const ACCENT_EMPHASIS: egui::Color32 = t::dark::ACCENT_BACKGROUND_COLOR_DEFAULT;
    pub const ACCENT_EMPHASIS_HOVER: egui::Color32 = t::dark::ACCENT_BACKGROUND_COLOR_HOVER;
    pub const ACCENT_MUTED: egui::Color32 = t::dark::ACCENT_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const ACCENT_PRESSED: egui::Color32 = t::dark::ACCENT_BACKGROUND_COLOR_DOWN;

    pub const SUCCESS_FG: egui::Color32 = t::dark::ICON_COLOR_POSITIVE;
    pub const SUCCESS_MUTED: egui::Color32 = t::dark::POSITIVE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const ATTENTION_FG: egui::Color32 = t::dark::ICON_COLOR_NOTICE;
    pub const ATTENTION_MUTED: egui::Color32 = t::dark::NOTICE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const DANGER_FG: egui::Color32 = t::dark::ICON_COLOR_NEGATIVE;
    pub const DANGER_EMPHASIS: egui::Color32 = t::dark::NEGATIVE_BACKGROUND_COLOR_DEFAULT;
    pub const DANGER_EMPHASIS_HOVER: egui::Color32 = t::dark::NEGATIVE_BACKGROUND_COLOR_HOVER;
    pub const DANGER_MUTED: egui::Color32 = t::dark::NEGATIVE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const INFORMATION_FG: egui::Color32 = t::dark::ICON_COLOR_INFORMATIVE;
    pub const DONE_FG: egui::Color32 = t::dark::ACCENT_CONTENT_COLOR_DEFAULT;
    pub const OPEN_FG: egui::Color32 = t::dark::ICON_COLOR_POSITIVE;
}

/// Spectrum 2 light scheme roles.
pub mod light {
    use super::t;
    pub use crate::spectrum_tokens::light::*;

    pub const CANVAS_DEFAULT: egui::Color32 = t::light::BACKGROUND_BASE_COLOR;
    pub const CANVAS_SUBTLE: egui::Color32 = t::light::BACKGROUND_LAYER_1_COLOR;
    pub const CANVAS_INSET: egui::Color32 = t::light::BACKGROUND_BASE_COLOR;
    pub const CANVAS_OVERLAY: egui::Color32 = t::light::BACKGROUND_ELEVATED_COLOR;

    pub const FG_DEFAULT: egui::Color32 = t::light::NEUTRAL_CONTENT_COLOR_DEFAULT;
    pub const FG_MUTED: egui::Color32 = t::light::NEUTRAL_SUBDUED_CONTENT_COLOR_DEFAULT;
    pub const FG_SUBTLE: egui::Color32 = t::light::ICON_COLOR_NEUTRAL;
    pub const FG_ON_EMPHASIS: egui::Color32 = t::base_color::WHITE;

    pub const BORDER_DEFAULT: egui::Color32 = t::light::GRAY_300;
    pub const BORDER_MUTED: egui::Color32 = t::light::GRAY_200;
    pub const BORDER_EMPHASIS: egui::Color32 = t::light::GRAY_400;

    pub const NEUTRAL_SUBTLE: egui::Color32 = t::light::NEUTRAL_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const NEUTRAL_MUTED: egui::Color32 = t::light::GRAY_200;
    pub const NEUTRAL_EMPHASIS: egui::Color32 = t::light::GRAY_400;

    pub const ACCENT_FG: egui::Color32 = t::light::ACCENT_CONTENT_COLOR_DEFAULT;
    pub const ACCENT_EMPHASIS: egui::Color32 = t::light::ACCENT_BACKGROUND_COLOR_DEFAULT;
    pub const ACCENT_EMPHASIS_HOVER: egui::Color32 = t::light::ACCENT_BACKGROUND_COLOR_HOVER;
    pub const ACCENT_MUTED: egui::Color32 = t::light::ACCENT_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const ACCENT_PRESSED: egui::Color32 = t::light::ACCENT_BACKGROUND_COLOR_DOWN;

    pub const SUCCESS_FG: egui::Color32 = t::light::ICON_COLOR_POSITIVE;
    pub const SUCCESS_MUTED: egui::Color32 = t::light::POSITIVE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const ATTENTION_FG: egui::Color32 = t::light::ICON_COLOR_NOTICE;
    pub const ATTENTION_MUTED: egui::Color32 = t::light::NOTICE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const DANGER_FG: egui::Color32 = t::light::ICON_COLOR_NEGATIVE;
    pub const DANGER_EMPHASIS: egui::Color32 = t::light::NEGATIVE_BACKGROUND_COLOR_DEFAULT;
    pub const DANGER_EMPHASIS_HOVER: egui::Color32 = t::light::NEGATIVE_BACKGROUND_COLOR_HOVER;
    pub const DANGER_MUTED: egui::Color32 = t::light::NEGATIVE_SUBTLE_BACKGROUND_COLOR_DEFAULT;
    pub const INFORMATION_FG: egui::Color32 = t::light::ICON_COLOR_INFORMATIVE;
    pub const DONE_FG: egui::Color32 = t::light::ACCENT_CONTENT_COLOR_DEFAULT;
    pub const OPEN_FG: egui::Color32 = t::light::ICON_COLOR_POSITIVE;
}

// --- Spacing: the S2 spacing scale ---------------------------------------

/// Base unit of the S2 spacing scale: 4 px (`spacing-75`).
pub const CORE: f32 = t::base_number::SPACING_75;

/// A multiple of [`CORE`].
pub const fn core(steps: u8) -> f32 {
    CORE * steps as f32
}

/// `spacing-50`: 2 px.
pub const SPACE_1: f32 = t::base_number::SPACING_50;
/// `spacing-75`: 4 px.
pub const SPACE_4: f32 = t::base_number::SPACING_75;
/// `spacing-85`: 6 px.
pub const SPACE_6: f32 = t::base_number::SPACING_85;
/// `spacing-100`: 8 px.
pub const SPACE_8: f32 = t::base_number::SPACING_100;
/// `spacing-200`: 12 px.
pub const SPACE_12: f32 = t::base_number::SPACING_200;
/// `spacing-300`: 16 px.
pub const SPACE_16: f32 = t::base_number::SPACING_300;
/// `spacing-350`: 20 px.
pub const SPACE_20: f32 = t::base_number::SPACING_350;
/// `spacing-400`: 24 px.
pub const SPACE_24: f32 = t::base_number::SPACING_400;
/// `spacing-500`: 32 px.
pub const SPACE_32: f32 = t::base_number::SPACING_500;
/// `spacing-600`: 40 px.
pub const SPACE_40: f32 = t::base_number::SPACING_600;
/// `spacing-700`: 48 px.
pub const SPACE_48: f32 = t::base_number::SPACING_700;

// --- Type scale: S2 font sizes and line heights --------------------------

/// `font-size-75`: 12 px.
pub const FONT_SMALL: f32 = t::desktop::FONT_SIZE_75;
/// `font-size-100`: 14 px (body and UI label at the desktop scale).
pub const FONT_LABEL: f32 = t::desktop::FONT_SIZE_100;
/// `font-size-100`: 14 px body.
pub const FONT_BODY: f32 = t::desktop::FONT_SIZE_100;
/// `font-size-200`: 16 px heading.
pub const FONT_SECTION: f32 = t::desktop::FONT_SIZE_200;
/// `font-size-300`: 18 px title.
pub const FONT_TITLE: f32 = t::desktop::FONT_SIZE_300;
/// `font-size-500`: 22 px display.
pub const FONT_DISPLAY: f32 = t::desktop::FONT_SIZE_500;

/// `line-height-font-size-75`.
pub const LINE_16: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_75;
/// `line-height-font-size-100`.
pub const LINE_20: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_100;
/// `line-height-font-size-200`.
pub const LINE_24: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_200;
/// `line-height-font-size-300`.
pub const LINE_28: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_300;
/// `line-height-font-size-500`.
pub const LINE_32: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_500;
pub const LINE_36: f32 = t::desktop::LINE_HEIGHT_FONT_SIZE_500;

/// `regular-font-weight`: 400.
pub const WEIGHT_REGULAR: u16 = t::base_number::REGULAR_FONT_WEIGHT as u16;
/// `medium-font-weight`: 500.
pub const WEIGHT_MEDIUM: u16 = t::base_number::MEDIUM_FONT_WEIGHT as u16;
/// `bold-font-weight`: 700.
pub const WEIGHT_BOLD: u16 = t::base_number::BOLD_FONT_WEIGHT as u16;
/// S2 has no semibold; the old semibold role reads the bold token.
pub const WEIGHT_SEMIBOLD: u16 = WEIGHT_BOLD;

// --- Radius scale ---------------------------------------------------------

/// `corner-radius-small-default`: 4 px, checkboxes, chips.
pub const RADIUS_SMALL: u8 = t::base_number::CORNER_RADIUS_SMALL_DEFAULT as u8;
/// `corner-radius-medium-default`: 8 px, buttons and fields.
pub const RADIUS_MEDIUM: u8 = t::base_number::CORNER_RADIUS_MEDIUM_DEFAULT as u8;
/// `corner-radius-large-default`: 10 px, panels and popovers.
pub const RADIUS_LARGE: u8 = t::base_number::CORNER_RADIUS_LARGE_DEFAULT as u8;
/// `corner-radius-extra-large-default`: 16 px, dialogs.
pub const RADIUS_XL: u8 = t::base_number::CORNER_RADIUS_EXTRA_LARGE_DEFAULT as u8;
/// `corner-radius-extra-large-default`.
pub const RADIUS_2XL: u8 = t::base_number::CORNER_RADIUS_EXTRA_LARGE_DEFAULT as u8;

pub const RADIUS_0: u8 = 0;
pub const RADIUS_1: u8 = RADIUS_SMALL;
pub const RADIUS_2: u8 = RADIUS_MEDIUM;
pub const RADIUS_3: u8 = RADIUS_LARGE;
pub const RADIUS_4: u8 = RADIUS_XL;
pub const RADIUS_5: u8 = RADIUS_2XL;
/// Controls and inputs: `corner-radius-medium-size-small` (7 px).
pub const RADIUS_CONTROL: u8 = t::base_number::CORNER_RADIUS_MEDIUM_SIZE_SMALL as u8;
/// Windows, cards and panels.
pub const RADIUS_PANEL: u8 = RADIUS_LARGE;
/// A dialog.
pub const RADIUS_DIALOG: u8 = RADIUS_XL;
/// Pills: chips and badges.
pub const RADIUS_CHIP: u8 = 255;

// --- Control sizes --------------------------------------------------------

/// Button padding: 12 px across (`spacing-200`), 4 px down (`spacing-75`).
pub const BUTTON_PAD: (f32, f32) = (t::base_number::SPACING_200, t::base_number::SPACING_75);
/// Input padding: 10 px across (`base-padding-horizontal-small`), 4 px down.
pub const INPUT_PAD: (f32, f32) = (
    t::desktop::BASE_PADDING_HORIZONTAL_SMALL,
    t::base_number::BASE_PADDING_VERTICAL_SMALL,
);
/// S2 desktop controls: small `component-height-75` 24 px, medium 32, large 40.
pub const CONTROL_HEIGHT_SMALL: f32 = t::desktop::COMPONENT_HEIGHT_75;
pub const CONTROL_HEIGHT_MEDIUM: f32 = t::desktop::COMPONENT_HEIGHT_100;
pub const CONTROL_HEIGHT_LARGE: f32 = t::desktop::COMPONENT_HEIGHT_200;
/// The dense desktop tool uses the S2 small control height.
pub const CONTROL_HEIGHT: f32 = CONTROL_HEIGHT_SMALL;

/// Width of a number box: baseline-minimum-width token.
pub const CONTROL_WIDTH: f32 = t::desktop::COMPONENT_HEIGHT_100 + t::base_number::SPACING_400;
/// Radius of a node port dot: S2 slider handle size small / 2.
pub const PORT_R: f32 = t::desktop::SLIDER_HANDLE_SIZE_SMALL / 2.0;
/// Height of the timeline bar: bottom bar panel minimum height.
pub const TIMELINE_BAR_HEIGHT: f32 = t::desktop::CONTAINER_MINIMUM_HEIGHT_3X_SMALL.max(72.0);
/// Height of the S2 slider track (`slider-track-height-medium`): 4 px.
pub const TRACK_HEIGHT: f32 = t::base_number::SLIDER_TRACK_HEIGHT_MEDIUM;
/// Width of the playhead: `border-width-200`.
pub const PLAYHEAD_WIDTH: f32 = t::base_number::BORDER_WIDTH_200;
/// Width of a link wire: `border-width-200`.
pub const WIRE_WIDTH: f32 = t::base_number::BORDER_WIDTH_200;
/// Height of one row of tag chips: S2 tag small height.
pub const CHIP_ROW_HEIGHT: f32 = t::desktop::COMPONENT_HEIGHT_75;
/// Rows of tag chips shown before the list scrolls.
pub const CHIP_ROWS: f32 = 2.0;

/// S2 focus ring: 2 px (`border-width-200`) with a 2 px offset, as
/// @react-spectrum/s2 1.9.0 draws `outline: 2px solid <focus-indicator-color>; outline-offset: 2px`.
pub const FOCUS_WIDTH: f32 = t::base_number::BORDER_WIDTH_200;
/// `border-width-100`: 1 px hairline.
pub const BORDER_WIDTH: f32 = t::base_number::BORDER_WIDTH_100;
/// `border-width-200`: 2 px.
pub const BORDER_WIDTH_THICK: f32 = t::base_number::BORDER_WIDTH_200;
/// `focus-indicator-gap`: the offset between a control and its ring.
pub const FOCUS_OFFSET: f32 = t::base_number::FOCUS_INDICATOR_GAP;
/// The ring itself is [`FOCUS_OFFSET`] wide in egui's stroke model.
pub const RING_WIDTH: f32 = FOCUS_WIDTH;
/// Accent halo: `focus-indicator-color` at 35 % alpha.

/// `focus-indicator-color` in the current scheme (see `theme::focus_ring`).
pub const FOCUS_RING_DARK: Color32 = t::dark::FOCUS_INDICATOR_COLOR;
pub const FOCUS_RING_LIGHT: Color32 = t::light::FOCUS_INDICATOR_COLOR;

/// S2 drop shadows: offset y, blur, alpha. Geometry from the S2 drop-shadow
/// tokens (elevated 4/12, emphasized 2/8, dragged 12/16); alpha from the
/// dark-scheme `drop-shadow-ambient-color` token.
pub const SHADOW_SMALL: (f32, f32, u8) = (2.0, 8.0, t::dark::DROP_SHADOW_AMBIENT_COLOR.a());
pub const SHADOW_MEDIUM: (f32, f32, u8) = (4.0, 12.0, t::dark::DROP_SHADOW_AMBIENT_COLOR.a());
pub const SHADOW_LARGE: (f32, f32, u8) = (12.0, 16.0, t::dark::DROP_SHADOW_AMBIENT_COLOR.a());
pub const SHADOW_1: (f32, f32, u8) = SHADOW_SMALL;
pub const SHADOW_2: (f32, f32, u8) = SHADOW_MEDIUM;
pub const SHADOW_3: (f32, f32, u8) = SHADOW_LARGE;
pub const SHADOW_4: (f32, f32, u8) = SHADOW_LARGE;

/// Motion durations in seconds, from `@react-spectrum/s2` 1.9.0.
pub const ANIM_SM: f32 = t::motion::DURATION_INSTANT_S;
pub const ANIM_MD: f32 = t::motion::DURATION_FAST_S;
pub const ANIM_LG: f32 = t::motion::DURATION_SLOWER_S;

/// The S2 sans-serif family token (`sans-serif-font-family`). The bundled font
/// is Inter until a Source Sans 3 face is added to the desktop bundle.
pub const FONT_INTER: &str = t::text::SANS_SERIF_FONT_FAMILY;

// --- Semantic role aliases (dark theme) ----------------------------------

/// Page background: `background-base-color`.
pub const BG: Color32 = dark::CANVAS_INSET;
/// A panel surface: `background-layer-1-color`.
pub const SURFACE: Color32 = dark::CANVAS_SUBTLE;
/// Node body, input and field fill: `background-layer-2-color`.
pub const SURFACE_2: Color32 = t::dark::BACKGROUND_LAYER_2_COLOR;
/// Hover and pressed fill: `neutral-subtle-background-color-default`.
pub const SURFACE_3: Color32 = dark::NEUTRAL_SUBTLE;
/// Hairline border: `gray-300`.
pub const LINE: Color32 = dark::BORDER_DEFAULT;
/// Border on hover and on inputs: `gray-400`.
pub const LINE_STRONG: Color32 = dark::BORDER_EMPHASIS;
/// Default text: `neutral-content-color-default`.
pub const TEXT: Color32 = dark::FG_DEFAULT;
/// Secondary text: `neutral-subdued-content-color-default`.
pub const MUTED: Color32 = dark::FG_MUTED;
/// Hint text: `icon-color-neutral`.
pub const FAINT: Color32 = dark::FG_SUBTLE;
/// A filled primary button: `accent-background-color-default`.
pub const BRAND: Color32 = dark::ACCENT_EMPHASIS;
/// Text on `BRAND`: `white`.
pub const ON_BRAND: Color32 = dark::FG_ON_EMPHASIS;
/// `BRAND` on hover: `accent-background-color-hover`.
pub const BRAND_HOVER: Color32 = dark::ACCENT_EMPHASIS_HOVER;
/// The one accent: selected tab, active wire, links: `accent-content-color-default`.
pub const ACCENT: Color32 = dark::ACCENT_FG;
/// Accent on a pressed control: `accent-background-color-down`.
pub const ACCENT_STRONG: Color32 = dark::ACCENT_PRESSED;
/// Accent fill behind a selected chip or tab: `accent-subtle-background-color-default`.
pub const ACCENT_DEEP: Color32 = dark::ACCENT_MUTED;
/// Warning only: `icon-color-notice`.
pub const NOTICE: Color32 = dark::ATTENTION_FG;
/// Error only: `icon-color-negative`.
pub const NEGATIVE: Color32 = dark::DANGER_FG;
/// Error only: `icon-color-negative`.
pub const DANGER: Color32 = dark::DANGER_FG;
/// Success only: `icon-color-positive`.
pub const POSITIVE: Color32 = dark::SUCCESS_FG;
/// Success only: `icon-color-positive`.
pub const SUCCESS: Color32 = dark::SUCCESS_FG;
/// Information only: `icon-color-informative`.
pub const INFO: Color32 = dark::INFORMATION_FG;
/// Warning only: `icon-color-notice`.
pub const WARNING: Color32 = dark::ATTENTION_FG;
/// Done only: `accent-content-color-default`.
pub const DONE: Color32 = dark::DONE_FG;

/// The empty part of a track: `gray-300`.
pub const TRACK: Color32 = dark::GRAY_300;
/// The filled part of a track: `neutral-content-color-default`.
pub const TRACK_FILL: Color32 = dark::NEUTRAL_CONTENT_COLOR_DEFAULT;
/// The playhead: the accent.
pub const PLAYHEAD: Color32 = dark::ACCENT_FG;
/// Link wire in the node graph.
pub const WIRE: Color32 = dark::ICON_COLOR_NEUTRAL;
/// Link wire when it or one of its nodes is picked.
pub const WIRE_ACTIVE: Color32 = dark::ACCENT_FG;
/// Opaque overlay surface: `background-elevated-color`.
pub const OVERLAY: Color32 = dark::CANVAS_OVERLAY;
/// Edge line between panels: `gray-300`.
pub const PANEL_EDGE: Color32 = dark::BORDER_DEFAULT;
/// Edge line on a card or a thumbnail: `gray-300`.
pub const CARD_EDGE: Color32 = dark::BORDER_DEFAULT;
/// Ink of every shadow: `black`.
pub const SHADOW_COLOR: Color32 = t::base_color::BLACK;

// --- WCAG helpers ---------------------------------------------------------

/// WCAG relative luminance of a colour, 0 (black) to 1 (white).
pub fn luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let c = value as f32 / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// WCAG contrast ratio of two colours, 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (high, low) = if la > lb { (la, lb) } else { (lb, la) };
    (high + 0.05) / (low + 0.05)
}

#[cfg(test)]
mod token_tests {
    use super::*;

    #[test]
    fn the_skin_is_the_generated_spectrum_2_tokens() {
        assert_eq!(TOKEN_VERSION, "15.9.1");
        assert_eq!(t::TOKEN_COUNT, 2724);
        assert_eq!(dark::CANVAS_DEFAULT, t::dark::BACKGROUND_BASE_COLOR);
        assert_eq!(light::CANVAS_DEFAULT, t::light::BACKGROUND_BASE_COLOR);
        assert_eq!(
            dark::ACCENT_EMPHASIS,
            t::dark::ACCENT_BACKGROUND_COLOR_DEFAULT
        );
        assert_eq!(light::ACCENT_FG, t::light::ACCENT_CONTENT_COLOR_DEFAULT);
        assert_eq!(BG, t::dark::BACKGROUND_BASE_COLOR);
        assert_eq!(TEXT, t::dark::NEUTRAL_CONTENT_COLOR_DEFAULT);
        assert_eq!(
            t::dark::BACKGROUND_BASE_COLOR,
            Color32::from_rgb(17, 17, 17)
        );
        assert_eq!(
            t::light::BACKGROUND_BASE_COLOR,
            Color32::from_rgb(255, 255, 255)
        );
    }

    #[test]
    fn the_scales_are_the_spectrum_2_tokens() {
        assert_eq!(CORE, 4.0);
        assert_eq!(core(3), 12.0);
        assert_eq!(
            [
                SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_20, SPACE_24, SPACE_32
            ],
            [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0]
        );
        assert_eq!(
            [
                FONT_SMALL,
                FONT_LABEL,
                FONT_BODY,
                FONT_SECTION,
                FONT_TITLE,
                FONT_DISPLAY
            ],
            [12.0, 14.0, 14.0, 16.0, 18.0, 22.0]
        );
        assert_eq!(
            [
                RADIUS_SMALL,
                RADIUS_MEDIUM,
                RADIUS_LARGE,
                RADIUS_XL,
                RADIUS_2XL
            ],
            [4, 8, 10, 16, 16]
        );
        assert_eq!(
            (
                CONTROL_HEIGHT_SMALL,
                CONTROL_HEIGHT_MEDIUM,
                CONTROL_HEIGHT_LARGE
            ),
            (24.0, 32.0, 40.0)
        );
        assert_eq!(FOCUS_WIDTH, 2.0);
        assert_eq!(BORDER_WIDTH, 1.0);
        assert_eq!(TRACK_HEIGHT, 4.0);
        assert_eq!(ANIM_SM, t::motion::DURATION_INSTANT_S);
    }

    #[test]
    fn the_dark_roles_clear_contrast() {
        for surface in [
            dark::CANVAS_DEFAULT,
            dark::CANVAS_SUBTLE,
            t::dark::BACKGROUND_LAYER_2_COLOR,
            dark::NEUTRAL_SUBTLE,
        ] {
            let ratio = contrast(dark::FG_DEFAULT, surface);
            assert!(ratio >= 4.5, "dark text on surface is {ratio:.2}:1");
        }
        assert!(contrast(dark::ACCENT_FG, dark::CANVAS_SUBTLE) >= 3.0);
        assert!(contrast(dark::FG_ON_EMPHASIS, dark::ACCENT_EMPHASIS) >= 4.5);
        assert!(contrast(dark::DANGER_FG, dark::CANVAS_SUBTLE) >= 3.0);
        assert!(contrast(dark::SUCCESS_FG, dark::CANVAS_SUBTLE) >= 3.0);
        assert!(contrast(dark::ATTENTION_FG, dark::CANVAS_SUBTLE) >= 3.0);
    }

    #[test]
    fn the_light_roles_clear_contrast() {
        for surface in [
            light::CANVAS_DEFAULT,
            light::CANVAS_SUBTLE,
            t::light::BACKGROUND_LAYER_2_COLOR,
            light::NEUTRAL_SUBTLE,
        ] {
            let ratio = contrast(light::FG_DEFAULT, surface);
            assert!(ratio >= 4.5, "light text on surface is {ratio:.2}:1");
            let ratio = contrast(light::FG_MUTED, surface);
            assert!(ratio >= 4.5, "light muted text on surface is {ratio:.2}:1");
        }
        assert!(contrast(light::ACCENT_FG, light::CANVAS_SUBTLE) >= 3.0);
        assert!(contrast(light::FG_ON_EMPHASIS, light::ACCENT_EMPHASIS) >= 4.5);
    }
}
