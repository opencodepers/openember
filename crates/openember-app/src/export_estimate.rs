//! What an export will cost, worked out before it runs.
//!
//! The numbers are rough on purpose: a PNG of smoke compresses far better than
//! a noisy one, and a VDB grows with the grid. They are here so an artist can
//! tell 200 MB from 20 GB before leaving the app for an hour. Every figure is
//! called "about" in the panel, and the time is a guess until a real export or
//! a real frame has been measured.

use openember_io::export::{ExportSettings, Format};

/// Square sizes offered in the resolution list.
pub const SIZE_PRESETS: [u32; 4] = [256, 512, 1024, 2048];

/// Share of a raw RGBA frame that a compressed PNG keeps.
const PNG_SHARE: f32 = 0.35;
/// Bytes per pixel of a 32-bit EXR, four channels.
const EXR_BYTES: f32 = 16.0;
/// Layers written by the all-passes EXR, density, temperature, velocity and
/// pressure plus the beauty pass.
const EXR_LAYERS: f32 = 5.0;
/// Share of a raw grid a VDB keeps, three floats a cell, compressed.
const VDB_SHARE: f32 = 3.0 * 4.0 * 0.35;
/// Bytes a GIF spends on one frame at 512 square, per pixel.
const GIF_PER_PIXEL: f32 = 0.25;
/// Bytes an MP4 spends on one frame at 512 square, per pixel.
const MP4_PER_PIXEL: f32 = 0.035;
/// Seconds one frame takes when nothing has been measured yet.
const UNMEASURED_FRAME_SECONDS: f32 = 0.35;

/// A guess at the cost of one run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate {
    /// Bytes one frame is likely to take.
    pub bytes_per_frame: u64,
    /// Bytes for the whole run.
    pub total_bytes: u64,
    /// Seconds the run is likely to take.
    pub seconds: f32,
    /// True when no frame has been measured yet, so the time is a plain guess.
    pub guessed: bool,
}

/// Sets both sides of the image from a square preset.
pub fn set_resolution(settings: &mut ExportSettings, size: u32) {
    settings.width = size;
    settings.height = size;
}

/// The estimate for `settings`. `sim_size` is the solver's grid, which sizes a
/// VDB. `frame_seconds` is the last measured cost of one frame, if there is one.
pub fn estimate(settings: &ExportSettings, sim_size: u32, frame_seconds: Option<f32>) -> Estimate {
    let frames = u64::from(settings.frames().max(1));
    let per_frame = bytes_per_frame(settings, sim_size);
    let measured = frame_seconds.filter(|seconds| *seconds > 0.0);
    let each = measured.unwrap_or(UNMEASURED_FRAME_SECONDS);
    Estimate {
        bytes_per_frame: per_frame,
        total_bytes: per_frame * frames,
        seconds: each * frames as f32,
        guessed: measured.is_none(),
    }
}

/// Rough bytes one frame takes in the chosen format.
pub fn bytes_per_frame(settings: &ExportSettings, sim_size: u32) -> u64 {
    let pixels = f32::from(settings.width.max(1) as u16) * f32::from(settings.height.max(1) as u16);
    let bytes = match settings.format {
        Format::Png => pixels * 4.0 * PNG_SHARE,
        Format::Exr => pixels * EXR_BYTES * if settings.bit_depth == 16 { 0.5 } else { 1.0 },
        Format::ExrLayers => {
            pixels * EXR_BYTES * EXR_LAYERS * if settings.bit_depth == 16 { 0.5 } else { 1.0 }
        }
        Format::Vdb => {
            let cells = f32::from(sim_size.max(2) as u16).powi(3);
            cells * VDB_SHARE
        }
        Format::Flipbook => {
            let tiles =
                f32::from(settings.columns.max(1) as u16) * f32::from(settings.rows.max(1) as u16);
            pixels * 4.0 * PNG_SHARE * tiles
        }
        Format::Gif => pixels * GIF_PER_PIXEL,
        Format::Mp4 => pixels * MP4_PER_PIXEL,
        Format::Animation => pixels * (4.0 * PNG_SHARE + MP4_PER_PIXEL),
    };
    bytes.max(1.0) as u64
}

/// Bytes in a short form: "12.4 MB", "1.2 GB".
pub fn size_text(bytes: u64) -> String {
    let bytes = bytes as f32;
    if bytes >= 1.0e9 {
        format!("{:.1} GB", bytes / 1.0e9)
    } else if bytes >= 1.0e6 {
        format!("{:.1} MB", bytes / 1.0e6)
    } else if bytes >= 1.0e3 {
        format!("{:.1} kB", bytes / 1.0e3)
    } else {
        format!("{} B", bytes as u64)
    }
}

/// A length in seconds as minutes and seconds.
pub fn time_text(seconds: f32) -> String {
    if seconds < 60.0 {
        format!("{seconds:.0} s")
    } else {
        let minutes = (seconds / 60.0).floor();
        format!("{}m {:02.0}s", minutes, seconds - minutes * 60.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(format: Format) -> ExportSettings {
        ExportSettings {
            format,
            start: 0,
            end: 9,
            width: 512,
            height: 512,
            ..ExportSettings::default()
        }
    }

    #[test]
    fn a_size_preset_sets_both_sides() {
        let mut settings = settings(Format::Png);
        set_resolution(&mut settings, 1024);
        assert_eq!((settings.width, settings.height), (1024, 1024));
        for size in SIZE_PRESETS {
            set_resolution(&mut settings, size);
            assert_eq!(settings.width, size);
            assert_eq!(settings.height, size);
        }
    }

    #[test]
    fn the_total_is_the_frame_size_times_the_frames() {
        let settings = settings(Format::Png);
        let estimate = estimate(&settings, 128, Some(0.2));
        let frames = u64::from(settings.frames());
        assert_eq!(frames, 10);
        assert_eq!(estimate.total_bytes, estimate.bytes_per_frame * frames);
        assert!((estimate.seconds - 2.0).abs() < 1.0e-3);
        assert!(!estimate.guessed, "a measured frame is not a guess");
    }

    #[test]
    fn the_time_is_a_guess_before_a_measurement() {
        let settings = settings(Format::Png);
        let guess = estimate(&settings, 128, None);
        assert!(guess.guessed);
        let known = estimate(&settings, 128, Some(0.5));
        assert!(!known.guessed);
        assert!(
            known.seconds > guess.seconds,
            "a slow frame warns of a long run"
        );
        // A zero or negative measurement counts as none.
        assert!(estimate(&settings, 128, Some(0.0)).guessed);
    }

    #[test]
    fn a_sixteen_bit_file_is_half_the_estimate() {
        let wide = settings(Format::Exr);
        let mut narrow = wide.clone();
        narrow.bit_depth = 16;
        let wide_bytes = bytes_per_frame(&wide, 128);
        let narrow_bytes = bytes_per_frame(&narrow, 128);
        assert!((narrow_bytes as f32 / wide_bytes as f32 - 0.5).abs() < 0.01);
        // The depth only means something for an EXR.
        let mut png = settings(Format::Png);
        let before = bytes_per_frame(&png, 128);
        png.bit_depth = 16;
        assert_eq!(bytes_per_frame(&png, 128), before);
    }

    #[test]
    fn a_flipbook_grows_with_its_tiles() {
        let one = ExportSettings {
            columns: 1,
            rows: 1,
            ..settings(Format::Flipbook)
        };
        let four = ExportSettings {
            columns: 2,
            rows: 2,
            ..settings(Format::Flipbook)
        };
        assert!(bytes_per_frame(&four, 128) > bytes_per_frame(&one, 128) * 3);
    }

    #[test]
    fn a_vdb_follows_the_grid_not_the_image() {
        let mut settings = settings(Format::Vdb);
        let small = bytes_per_frame(&settings, 64);
        let large = bytes_per_frame(&settings, 128);
        assert!(
            large > small * 6,
            "eight times the cells, about eight times the bytes"
        );
        settings.width = 2048;
        settings.height = 2048;
        assert_eq!(
            bytes_per_frame(&settings, 128),
            large,
            "the image size is no guide"
        );
    }
}
