//! Token bridge to `opencodepers-ui` (tag v0.1.0, commit
//! `7e8cac6fc7a433adb739ce981c0d655e93c001e4`), the OpenCodePers design system.
//!
//! The crate is pinned as a git dependency in `Cargo.toml` with
//! `default-features = false` so OpenEmber keeps its own fonts and its Primer
//! light and dark identity. `apply` builds an `opencodepers_ui::Theme` with an
//! OpenEmber accent, maps every design-system token onto OpenEmber's Primer
//! colour roles, and restyles egui's own widgets (windows, menus, tooltips,
//! buttons, scroll bars, text selection, focus) and Compact density metrics
//! (control height 26, gap 5, padding 9, corner radii, 140 ms motion) from
//! those tokens. OpenEmber's hand-drawn panels keep reading `theme::*`, so
//! they keep their look and only the egui surfaces change.

use egui::Color32;
use opencodepers_ui::tokens::{Accent, Density, Mode, Palette, mix};

/// OpenEmber's identity accent for the OpenCodePers theme: the Primer blue
/// fill with its light blue on-dark line colour.
pub const OPENEMBER: Accent = Accent {
    name: "OpenEmber",
    fill: 0x1F6FEB,
    on_dark: 0x58A6FF,
};

/// Maps the `opencodepers-ui` palette onto OpenEmber's current Primer roles
/// (call after `theme::set_light_mode`). Every token comes from OpenEmber,
/// so the shared system draws in OpenEmber's colours.
pub fn openember_palette(mode: Mode) -> Palette {
    use crate::theme;
    let mut p = Palette::new(OPENEMBER, mode);
    let danger = match mode {
        Mode::Dark => Color32::from_rgb(0xF8, 0x51, 0x49),
        Mode::Light => Color32::from_rgb(0xCF, 0x22, 0x2E),
    };
    p.canvas = theme::bg();
    p.surface = theme::surface();
    p.control = theme::surface_2();
    p.control_hover = mix(theme::surface_2(), theme::text(), 0.08);
    p.control_active = theme::surface_3();
    p.well = theme::bg();
    p.overlay = theme::surface();
    p.border = theme::line_muted();
    p.border_strong = theme::line_strong();
    p.text = theme::text();
    p.text_muted = theme::muted();
    p.text_faint = theme::faint();
    p.accent = theme::accent();
    p.accent_hover = mix(theme::accent(), theme::text(), 0.14);
    p.accent_active = mix(theme::accent(), theme::bg(), 0.2);
    p.on_accent = Color32::WHITE;
    p.accent_soft = mix(theme::surface(), theme::accent(), 0.25);
    p.accent_text = theme::accent_deep();
    p.danger = danger;
    p.danger_hover = mix(danger, theme::text(), 0.14);
    p.danger_active = mix(danger, theme::bg(), 0.2);
    p.on_danger = Color32::WHITE;
    p
}

/// The OpenCodePers theme for OpenEmber at the given mode.
pub fn theme(mode: Mode) -> opencodepers_ui::Theme {
    let mut t = opencodepers_ui::Theme::new(OPENEMBER, mode, Density::Compact);
    t.palette = openember_palette(mode);
    t
}

/// Applies the OpenCodePers widget style and Compact metrics to `style`,
/// keeping OpenEmber's text styles (fonts and sizes) as they were.
pub fn apply(style: &mut egui::Style, light: bool) {
    let mode = if light { Mode::Light } else { Mode::Dark };
    let fonts = style.text_styles.clone();
    theme(mode).apply(style);
    style.text_styles = fonts;
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencodepers_ui::tokens::contrast;
    use std::sync::Mutex;

    // The Primer roles read a process-wide light/dark switch, so the two tests
    // that change or read it must not overlap when the test runner is parallel.
    static THEME_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn the_identity_accent_keeps_white_text_readable() {
        let fill = Color32::from_rgb(0x1F, 0x6F, 0xEB);
        assert!(
            contrast(fill, Color32::WHITE) >= 4.5,
            "contrast {}",
            contrast(fill, Color32::WHITE)
        );
        assert_eq!(OPENEMBER.name, "OpenEmber");
    }

    #[test]
    fn tokens_are_mapped_onto_openember_roles_for_dark_and_light() {
        let _guard = THEME_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        for light in [false, true] {
            crate::theme::set_light_mode(light);
            let p = openember_palette(if light { Mode::Light } else { Mode::Dark });
            assert_eq!(p.canvas, crate::theme::bg());
            assert_eq!(p.surface, crate::theme::surface());
            assert_eq!(p.control, crate::theme::surface_2());
            assert_eq!(p.border, crate::theme::line_muted());
            assert_eq!(p.border_strong, crate::theme::line_strong());
            assert_eq!(p.text, crate::theme::text());
            assert_eq!(p.text_muted, crate::theme::muted());
            assert_eq!(p.text_faint, crate::theme::faint());
            assert_eq!(p.accent, crate::theme::accent());
            assert_eq!(p.accent_text, crate::theme::accent_deep());
            let t = theme(if light { Mode::Light } else { Mode::Dark });
            assert_eq!(t.density, Density::Compact);
            assert_eq!(t.metrics.control, 26.0);
            assert_eq!(t.metrics.gap, 5.0);
        }
        crate::theme::set_light_mode(false);
    }

    #[test]
    fn apply_keeps_openember_fonts_and_takes_compact_metrics() {
        let _guard = THEME_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        crate::theme::set_light_mode(false);
        let mut style = crate::theme::Theme::Primer.style();
        let before = style.text_styles.clone();
        apply(&mut style, false);
        assert_eq!(style.text_styles.len(), before.len());
        assert_eq!(style.spacing.interact_size.y, 26.0);
        assert_eq!(style.spacing.item_spacing.x, 5.0);
        assert!(style.animation_time > 0.0 && style.animation_time <= 0.14);
        assert_eq!(style.visuals.panel_fill, crate::theme::surface());
        assert_eq!(style.visuals.window_fill, crate::theme::surface());
        assert_eq!(
            style.visuals.selection.bg_fill,
            mix(crate::theme::surface(), crate::theme::accent(), 0.25)
        );
    }
}
