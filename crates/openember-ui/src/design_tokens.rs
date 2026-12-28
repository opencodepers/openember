//! OpenEmber three-tier design tokens — GENERATED FILE, DO NOT EDIT.
//!
//! Source: @adobe/spectrum-tokens 15.9.1 (Apache-2.0) via design/spectrum-tokens/src/*.json.
//! Run: node design/gen-tokens.mjs
//!
//! Tier 1 core scales, Tier 2 semantic roles (dark and light, plus the two
//! density modes), Tier 3 component-scoped values, and motion. No value in
//! this file is typed by hand.

use egui::Color32;

/// The Spectrum 2 token package these values come from.
pub const TOKEN_VERSION: &str = "15.9.1";

pub mod tier1 {
    #[allow(unused_imports)]
    use egui::Color32;
    #[derive(Clone, Copy)]
    pub struct Space(pub f32);
    #[derive(Clone, Copy)]
    pub struct Radius(pub u8);
    #[derive(Clone, Copy)]
    pub struct FontSize(pub f32);
    pub const SPACE_50: Space = Space(2.0);
    pub const SPACE_75: Space = Space(4.0);
    pub const SPACE_85: Space = Space(6.0);
    pub const SPACE_100: Space = Space(8.0);
    pub const SPACE_200: Space = Space(12.0);
    pub const SPACE_300: Space = Space(16.0);
    pub const SPACE_350: Space = Space(20.0);
    pub const SPACE_400: Space = Space(24.0);
    pub const SPACE_500: Space = Space(32.0);
    pub const SPACE_600: Space = Space(40.0);
    pub const RADIUS_SM: Radius = Radius(4);
    pub const RADIUS_MD: Radius = Radius(5);
    pub const RADIUS_LG: Radius = Radius(6);
    pub const RADIUS_XL: Radius = Radius(7);
    pub const RADIUS_PILL: Radius = Radius(4);
    pub const FONT_50: FontSize = FontSize(11.0);
    pub const FONT_75: FontSize = FontSize(12.0);
    pub const FONT_100: FontSize = FontSize(14.0);
    pub const FONT_200: FontSize = FontSize(16.0);
    pub const FONT_300: FontSize = FontSize(18.0);
    pub const FONT_400: FontSize = FontSize(20.0);
    pub const FONT_500: FontSize = FontSize(22.0);
    pub const LINE_TIGHT: FontSize = FontSize(1.3);
    pub const LINE_BODY: FontSize = FontSize(1.5);
    pub const Z_BASE: i16 = 0;
    pub const Z_CANVAS: i16 = 1;
    pub const Z_OVERLAY: i16 = 10;
    pub const Z_POPOVER: i16 = 20;
    pub const Z_DIALOG: i16 = 30;
    pub const Z_TOAST: i16 = 40;
    pub const MOTION_INSTANT_MS: f32 = 130.0;
    pub const MOTION_FAST_MS: f32 = 150.0;
    pub const MOTION_SLOW_MS: f32 = 200.0;
    pub const MOTION_SLOWER_MS: f32 = 300.0;
    pub const EASE_STANDARD: &str = "cubic-bezier(0.45, 0, 0.4, 1)";
    pub const EASE_ENTER: &str = "cubic-bezier(0, 0, 0.4, 1)";
    pub const EASE_EXIT: &str = "cubic-bezier(0.5, 0, 1, 1)";
    /// Neutral and status ramps, dark scheme.
    pub mod ramp_dark {
        use egui::Color32;
        pub const GRAY_900: Color32 = Color32::from_rgb(242, 242, 242);
        pub const BLUE_900: Color32 = Color32::from_rgb(86, 129, 255);
        pub const RED_900: Color32 = Color32::from_rgb(252, 67, 46);
        pub const ORANGE_900: Color32 = Color32::from_rgb(224, 100, 0);
        pub const YELLOW_900: Color32 = Color32::from_rgb(186, 124, 0);
        pub const GREEN_900: Color32 = Color32::from_rgb(9, 157, 89);
        pub const CELERY_900: Color32 = Color32::from_rgb(78, 154, 23);
        pub const SEAFOAM_900: Color32 = Color32::from_rgb(10, 154, 128);
        pub const CYAN_900: Color32 = Color32::from_rgb(24, 142, 220);
        pub const INDIGO_900: Color32 = Color32::from_rgb(128, 119, 254);
        pub const PURPLE_900: Color32 = Color32::from_rgb(173, 105, 233);
        pub const FUCHSIA_900: Color32 = Color32::from_rgb(213, 73, 235);
        pub const MAGENTA_900: Color32 = Color32::from_rgb(255, 51, 119);
        pub const CHARTREUSE_900: Color32 = Color32::from_rgb(122, 147, 0);
    }
    /// Neutral and status ramps, light scheme.
    pub mod ramp_light {
        use egui::Color32;
        pub const GRAY_900: Color32 = Color32::from_rgb(19, 19, 19);
        pub const BLUE_900: Color32 = Color32::from_rgb(59, 99, 251);
        pub const RED_900: Color32 = Color32::from_rgb(215, 50, 32);
        pub const ORANGE_900: Color32 = Color32::from_rgb(194, 78, 0);
        pub const YELLOW_900: Color32 = Color32::from_rgb(158, 102, 0);
        pub const GREEN_900: Color32 = Color32::from_rgb(5, 131, 78);
        pub const CELERY_900: Color32 = Color32::from_rgb(64, 129, 17);
        pub const SEAFOAM_900: Color32 = Color32::from_rgb(7, 129, 109);
        pub const CYAN_900: Color32 = Color32::from_rgb(11, 120, 179);
        pub const INDIGO_900: Color32 = Color32::from_rgb(113, 85, 250);
        pub const PURPLE_900: Color32 = Color32::from_rgb(154, 71, 226);
        pub const FUCHSIA_900: Color32 = Color32::from_rgb(181, 57, 200);
        pub const MAGENTA_900: Color32 = Color32::from_rgb(217, 35, 97);
        pub const CHARTREUSE_900: Color32 = Color32::from_rgb(102, 122, 0);
    }
}

pub mod tier2 {
    use egui::Color32;
    /// Tier 2 semantic colour roles, dark scheme.
    pub mod dark {
        use egui::Color32;
        pub const SURFACE_BASE: Color32 = Color32::from_rgb(17, 17, 17);
        pub const SURFACE_LAYER: Color32 = Color32::from_rgb(27, 27, 27);
        pub const SURFACE_RAISED: Color32 = Color32::from_rgb(34, 34, 34);
        pub const SURFACE_OVERLAY: Color32 = Color32::from_rgb(34, 34, 34);
        pub const SURFACE_SUNKEN: Color32 = Color32::from_rgb(44, 44, 44);
        pub const SURFACE_HOVER: Color32 = Color32::from_rgb(57, 57, 57);
        pub const INK_DEFAULT: Color32 = Color32::from_rgb(219, 219, 219);
        pub const INK_MUTED: Color32 = Color32::from_rgb(175, 175, 175);
        pub const INK_SUBTLE: Color32 = Color32::from_rgb(138, 138, 138);
        pub const INK_ON_ACCENT: Color32 = Color32::from_rgb(255, 255, 255);
        pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(57, 57, 57);
        pub const BORDER_MUTED: Color32 = Color32::from_rgb(50, 50, 50);
        pub const BORDER_EMPHASIS: Color32 = Color32::from_rgb(68, 68, 68);
        pub const FOCUS_RING: Color32 = Color32::from_rgb(64, 105, 253);
        pub const ACCENT: Color32 = Color32::from_rgb(64, 105, 253);
        pub const ACCENT_HOVER: Color32 = Color32::from_rgb(52, 91, 248);
        pub const ACCENT_DOWN: Color32 = Color32::from_rgb(52, 91, 248);
        pub const ACCENT_INK: Color32 = Color32::from_rgb(86, 129, 255);
        pub const ACCENT_SUBTLE: Color32 = Color32::from_rgb(12, 33, 117);
        pub const STATUS_NEGATIVE: Color32 = Color32::from_rgb(252, 67, 46);
        pub const STATUS_NEGATIVE_BG: Color32 = Color32::from_rgb(87, 17, 7);
        pub const STATUS_NOTICE: Color32 = Color32::from_rgb(224, 100, 0);
        pub const STATUS_NOTICE_BG: Color32 = Color32::from_rgb(80, 27, 0);
        pub const STATUS_POSITIVE: Color32 = Color32::from_rgb(9, 157, 89);
        pub const STATUS_POSITIVE_BG: Color32 = Color32::from_rgb(0, 51, 38);
        pub const STATUS_INFO: Color32 = Color32::from_rgb(86, 129, 255);
        pub const STATUS_INFO_BG: Color32 = Color32::from_rgb(12, 33, 117);
        pub const DISABLED_INK: Color32 = Color32::from_rgb(68, 68, 68);
        pub const DISABLED_BG: Color32 = Color32::from_rgb(44, 44, 44);
        pub const DISABLED_BORDER: Color32 = Color32::from_rgb(57, 57, 57);
    }
    /// Tier 2 semantic colour roles, light scheme.
    pub mod light {
        use egui::Color32;
        pub const SURFACE_BASE: Color32 = Color32::from_rgb(255, 255, 255);
        pub const SURFACE_LAYER: Color32 = Color32::from_rgb(248, 248, 248);
        pub const SURFACE_RAISED: Color32 = Color32::from_rgb(255, 255, 255);
        pub const SURFACE_OVERLAY: Color32 = Color32::from_rgb(255, 255, 255);
        pub const SURFACE_SUNKEN: Color32 = Color32::from_rgb(233, 233, 233);
        pub const SURFACE_HOVER: Color32 = Color32::from_rgb(233, 233, 233);
        pub const INK_DEFAULT: Color32 = Color32::from_rgb(41, 41, 41);
        pub const INK_MUTED: Color32 = Color32::from_rgb(80, 80, 80);
        pub const INK_SUBTLE: Color32 = Color32::from_rgb(143, 143, 143);
        pub const INK_ON_ACCENT: Color32 = Color32::from_rgb(255, 255, 255);
        pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(218, 218, 218);
        pub const BORDER_MUTED: Color32 = Color32::from_rgb(225, 225, 225);
        pub const BORDER_EMPHASIS: Color32 = Color32::from_rgb(198, 198, 198);
        pub const FOCUS_RING: Color32 = Color32::from_rgb(75, 117, 255);
        pub const ACCENT: Color32 = Color32::from_rgb(59, 99, 251);
        pub const ACCENT_HOVER: Color32 = Color32::from_rgb(39, 77, 234);
        pub const ACCENT_DOWN: Color32 = Color32::from_rgb(39, 77, 234);
        pub const ACCENT_INK: Color32 = Color32::from_rgb(59, 99, 251);
        pub const ACCENT_SUBTLE: Color32 = Color32::from_rgb(229, 240, 254);
        pub const STATUS_NEGATIVE: Color32 = Color32::from_rgb(240, 56, 35);
        pub const STATUS_NEGATIVE_BG: Color32 = Color32::from_rgb(255, 235, 232);
        pub const STATUS_NOTICE: Color32 = Color32::from_rgb(212, 91, 0);
        pub const STATUS_NOTICE_BG: Color32 = Color32::from_rgb(255, 236, 207);
        pub const STATUS_POSITIVE: Color32 = Color32::from_rgb(7, 147, 85);
        pub const STATUS_POSITIVE_BG: Color32 = Color32::from_rgb(215, 247, 225);
        pub const STATUS_INFO: Color32 = Color32::from_rgb(75, 117, 255);
        pub const STATUS_INFO_BG: Color32 = Color32::from_rgb(229, 240, 254);
        pub const DISABLED_INK: Color32 = Color32::from_rgb(198, 198, 198);
        pub const DISABLED_BG: Color32 = Color32::from_rgb(233, 233, 233);
        pub const DISABLED_BORDER: Color32 = Color32::from_rgb(218, 218, 218);
    }
    /// Focus ring: 2 px wide, 2 px offset.
    pub mod ring {
        pub const FOCUS_RING_WIDTH: f32 = 2.0;
        pub const FOCUS_RING_OFFSET: f32 = 2.0;
    }
    /// Density modes: comfortable and compact.
    pub mod density {
        pub mod comfortable {
            pub const DENSITY_CONTROL_H: f32 = 32.0;
            pub const DENSITY_FIELD_H: f32 = 28.0;
            pub const DENSITY_ROW_H: f32 = 28.0;
            pub const DENSITY_GAP: f32 = 8.0;
            pub const DENSITY_PANEL_PAD: f32 = 12.0;
            pub const DENSITY_SECTION_GAP: f32 = 16.0;
            pub const DENSITY_TOOLBAR_H: f32 = 36.0;
        }
        pub mod compact {
            pub const DENSITY_CONTROL_H: f32 = 24.0;
            pub const DENSITY_FIELD_H: f32 = 22.0;
            pub const DENSITY_ROW_H: f32 = 22.0;
            pub const DENSITY_GAP: f32 = 4.0;
            pub const DENSITY_PANEL_PAD: f32 = 8.0;
            pub const DENSITY_SECTION_GAP: f32 = 8.0;
            pub const DENSITY_TOOLBAR_H: f32 = 28.0;
        }
    }
}

pub mod tier3 {
    /// Component values. Lengths are px; names follow the component part.
    pub mod button {
        pub const HEIGHT: f32 = super::super::tier2::density::comfortable::DENSITY_CONTROL_H;
        pub const PAD_X: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_MD.0 as f32;
        pub const ICON_SIZE: f32 = super::super::tier1::FONT_100.0 as f32;
    }
    pub mod icon_button {
        pub const SIZE: f32 = super::super::tier2::density::comfortable::DENSITY_CONTROL_H;
        pub const ICON_SIZE: f32 = super::super::tier1::FONT_100.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_MD.0 as f32;
    }
    pub mod tabs {
        pub const HEIGHT: f32 = super::super::tier2::density::comfortable::DENSITY_TOOLBAR_H;
        pub const ITEM_PAD_X: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_50.0 as f32;
        pub const INDICATOR: f32 = 2.0;
    }
    pub mod segmented {
        pub const HEIGHT: f32 = super::super::tier2::density::comfortable::DENSITY_FIELD_H;
        pub const ITEM_PAD_X: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_50.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_MD.0 as f32;
    }
    pub mod field {
        pub const HEIGHT: f32 = super::super::tier2::density::comfortable::DENSITY_FIELD_H;
        pub const LABEL_COL: f32 = 120.0;
        pub const VALUE_COL: f32 = 84.0;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const PAD_X: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_SM.0 as f32;
    }
    pub mod slider {
        pub const TRACK_H: f32 = 4.0;
        pub const HANDLE: f32 = 14.0;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
    }
    pub mod toolbar {
        pub const HEIGHT: f32 = super::super::tier2::density::comfortable::DENSITY_TOOLBAR_H;
        pub const PAD_X: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const ROW_GAP: f32 = super::super::tier1::SPACE_50.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_MD.0 as f32;
    }
    pub mod panel {
        pub const HEADER_H: f32 = 28.0;
        pub const PAD: f32 = super::super::tier2::density::comfortable::DENSITY_PANEL_PAD;
        pub const SECTION_GAP: f32 = super::super::tier2::density::comfortable::DENSITY_SECTION_GAP;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_LG.0 as f32;
    }
    pub mod badge {
        pub const HEIGHT: f32 = 20.0;
        pub const PAD_X: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_75.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_SM.0 as f32;
    }
    pub mod node_card {
        pub const WIDTH: f32 = 240.0;
        pub const HEADER_H: f32 = 28.0;
        pub const ROW_H: f32 = 20.0;
        pub const BODY_LINES: f32 = 2.0;
        pub const PAD_X: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const PAD_Y: f32 = super::super::tier1::SPACE_75.0 as f32;
        pub const PORT_R: f32 = 5.0;
        pub const CHIP_H: f32 = 18.0;
        pub const GAP: f32 = super::super::tier1::SPACE_75.0 as f32;
        pub const MIN_ZOOM: f32 = 0.55;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_LG.0 as f32;
    }
    pub mod timeline {
        pub const ROW_H: f32 = super::super::tier2::density::comfortable::DENSITY_CONTROL_H;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const LABEL_GAP: f32 = super::super::tier1::SPACE_75.0 as f32;
        pub const HANDLE_W: f32 = 56.0;
    }
    pub mod dialog {
        pub const PAD: f32 = super::super::tier1::SPACE_300.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_XL.0 as f32;
        pub const FOOTER_H: f32 = 44.0;
    }
    pub mod toast {
        pub const PAD: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const GAP: f32 = super::super::tier1::SPACE_100.0 as f32;
        pub const RADIUS: f32 = super::super::tier1::RADIUS_MD.0 as f32;
    }
    pub mod statusbar {
        pub const HEIGHT: f32 = 24.0;
        pub const GAP: f32 = super::super::tier1::SPACE_200.0 as f32;
        pub const PAD_X: f32 = super::super::tier1::SPACE_200.0 as f32;
    }
}

/// Counts of the tokens this file carries (for the workbench and checks).
pub const COUNT_TIER1: usize = 65;
pub const COUNT_TIER2: usize = 64;
pub const COUNT_TIER3: usize = 63;
pub const COUNT_TOTAL: usize = COUNT_TIER1 + COUNT_TIER2 + COUNT_TIER3;
