//! What a run writes: format, frame range, size, names and folder.

use std::path::PathBuf;

use super::frames::ExportFailure;
use super::naming;

/// What a run writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    /// One 8-bit PNG per frame.
    #[default]
    Png,
    /// One linear 32-bit float EXR per frame, with no tone map.
    Exr,
    /// One EXR per frame with every pass as its own layer.
    ExrLayers,
    /// One OpenVDB file per frame, from the density and temperature grids.
    Vdb,
    /// One PNG atlas of every frame, plus a JSON sidecar.
    Flipbook,
    /// One looping animated GIF of every frame, plus a JSON sidecar.
    Gif,
    /// One H.264 file per run, written through `ffmpeg`.
    Mp4,
    /// One PNG per frame plus one H.264 file through `ffmpeg`. Without
    /// `ffmpeg` the PNG sequence is still written and the MP4 is skipped.
    Animation,
}

impl Format {
    /// Stable name used in the manifest.
    pub fn name(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Exr => "exr",
            Self::ExrLayers => "exr-layers",
            Self::Vdb => "vdb",
            Self::Flipbook => "flipbook",
            Self::Gif => "gif",
            Self::Mp4 => "mp4",
            Self::Animation => "animation",
        }
    }

    /// Name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG sequence",
            Self::Exr => "EXR sequence",
            Self::ExrLayers => "EXR with all passes",
            Self::Vdb => "VDB sequence",
            Self::Flipbook => "Flipbook",
            Self::Gif => "Animated GIF",
            Self::Mp4 => "MP4 (needs ffmpeg)",
            Self::Animation => "PNG sequence + MP4",
        }
    }

    /// Parses [`Format::name`].
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.name() == name)
    }

    /// Every format, in menu order.
    pub const ALL: [Self; 8] = [
        Self::Png,
        Self::Exr,
        Self::ExrLayers,
        Self::Vdb,
        Self::Flipbook,
        Self::Gif,
        Self::Mp4,
        Self::Animation,
    ];

    /// True when the format writes an EXR file.
    pub fn writes_exr(self) -> bool {
        matches!(self, Self::Exr | Self::ExrLayers)
    }

    /// True when the format writes one file for the whole run.
    pub fn joins_frames(self) -> bool {
        matches!(self, Self::Flipbook | Self::Gif | Self::Mp4)
    }
}

/// Every setting of one run.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportSettings {
    /// Scene name, used by the `{name}` token.
    pub name: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frames to skip between two written frames. At least one.
    pub step: u32,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Render pass name, recorded in the manifest.
    pub pass: String,
    /// Quality name, recorded in the manifest.
    pub quality: String,
    /// Frames per second of the simulated scene.
    pub fps: u32,
    /// What to write.
    pub format: Format,
    /// File name pattern with `{name}`, `{frame}`, `{frame:04}` and `{ext}`.
    pub pattern: String,
    /// Parent folder of the run folder.
    pub folder: PathBuf,
    /// Flipbook columns.
    pub columns: u32,
    /// Flipbook rows.
    pub rows: u32,
    /// Fit the camera to the subject instead of the whole volume.
    pub fit_subject: bool,
    /// Bits per channel of an EXR file: 16 or 32.
    pub bit_depth: u32,
    /// Names of the extra grids this run writes as their own VDB files. Empty
    /// by default, so a run writes the main grid alone unless asked.
    pub extra_grids: Vec<String>,
    /// The EmberGen output chosen for each pass name, for example
    /// `velocity` to `motion-vector`. A pass that is not here keeps the kind
    /// its name gives it, so a velocity pass still writes motion vectors.
    pub pass_kinds: std::collections::BTreeMap<String, String>,
    /// OpenVDB write compression: none, zip or blosc.
    pub vdb_compression: crate::VdbCompression,
    /// Scalar background value of a written OpenVDB grid.
    pub vdb_background: f32,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            name: "plume".to_string(),
            start: 0,
            end: 7,
            step: 1,
            width: 512,
            height: 512,
            pass: "beauty".to_string(),
            quality: "high".to_string(),
            fps: 60,
            format: Format::Png,
            pattern: naming::DEFAULT_PATTERN.to_string(),
            folder: PathBuf::from("exports"),
            columns: 4,
            rows: 4,
            fit_subject: false,
            bit_depth: 32,
            pass_kinds: std::collections::BTreeMap::new(),
            extra_grids: Vec::new(),
            vdb_compression: crate::VdbCompression::None,
            vdb_background: 0.0,
        }
    }
}

impl ExportSettings {
    /// Numbers of the frames this run writes.
    pub fn frame_numbers(&self) -> Vec<u32> {
        if self.end < self.start {
            return Vec::new();
        }
        (self.start..=self.end)
            .step_by(self.step.max(1) as usize)
            .collect()
    }

    /// How many frames this run writes.
    pub fn frames(&self) -> u32 {
        self.frame_numbers().len() as u32
    }

    /// Checks the settings before anything is written.
    pub fn validate(&self) -> Result<(), ExportFailure> {
        if self.pattern.trim().is_empty() {
            return Err(ExportFailure::Settings("the file pattern is empty".into()));
        }
        if self.end < self.start {
            return Err(ExportFailure::Settings(format!(
                "the end frame {} is before the start frame {}",
                self.end, self.start
            )));
        }
        if self.width == 0 || self.height == 0 {
            return Err(ExportFailure::Settings(
                "the image size has a zero side".into(),
            ));
        }
        if self.step == 0 {
            return Err(ExportFailure::Settings("the frame step is zero".into()));
        }
        if self.format.joins_frames() && self.fps == 0 {
            return Err(ExportFailure::Settings(
                "a frame rate of zero is not valid for this format".into(),
            ));
        }
        if self.format.writes_exr() && !matches!(self.bit_depth, 16 | 32) {
            return Err(ExportFailure::Settings(
                "an EXR file is either 16 or 32 bits a channel".into(),
            ));
        }
        if self.format == Format::Flipbook && (self.columns == 0 || self.rows == 0) {
            return Err(ExportFailure::Settings(
                "a flipbook needs at least one column and one row".into(),
            ));
        }
        if self.format == Format::Flipbook && self.columns * self.rows < self.frames() {
            return Err(ExportFailure::Settings(format!(
                "{} frames do not fit a {}x{} flipbook",
                self.frames(),
                self.columns,
                self.rows
            )));
        }
        Ok(())
    }

    /// The run folder: the output folder plus the scene name.
    pub fn run_folder(&self) -> PathBuf {
        self.folder.join(&self.name)
    }
}
