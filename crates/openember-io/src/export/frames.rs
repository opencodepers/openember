//! Frames, the source that renders them, and the run report.

use std::path::PathBuf;
use std::time::Duration;

use openember_core::{Grid, Volume};
use thiserror::Error;

use crate::ExportError;

/// A failure of one export run.
#[derive(Debug, Error)]
pub enum ExportFailure {
    /// A file could not be written or read.
    #[error(transparent)]
    Io(#[from] ExportError),
    /// The settings do not form a valid run.
    #[error("export settings are not valid: {0}")]
    Settings(String),
    /// A tool the run needs is not installed. The text is the message.
    #[error("{0}")]
    Missing(String),
    /// The frame source could not produce a frame.
    #[error("the frame source failed: {0}")]
    Frames(String),
    /// A step could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// Destination file.
        path: PathBuf,
        /// Operating system error.
        #[source]
        source: std::io::Error,
    },
}

/// One extra AOV image of a rendered frame, as display-referred RGBA bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AovImage {
    /// Stable AOV name, for example `density` or `six-point`.
    pub name: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA, 8 bits per channel.
    pub rgba8: Vec<u8>,
}

/// One rendered frame.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Display-referred RGBA, 8 bits per channel.
    pub rgba8: Vec<u8>,
    /// Linear RGBA floats, used by the EXR writer.
    pub rgba32: Option<Vec<f32>>,
    /// One layer per pass, used by the multi-layer EXR writer.
    pub layers: Option<Vec<super::exr::Layer>>,
    /// Density, temperature and velocity, used by the VDB writer.
    pub volume: Option<Volume>,
    /// Fuel per cell, used by the VDB writer when the fuel grid is selected.
    /// `None` writes a zero fuel grid when fuel is selected.
    pub fuel: Option<Vec<f32>>,
    /// Smoke age in seconds per cell, used by the VDB writer when the age
    /// grid is selected. `None` writes a zero age grid when age is selected.
    pub age: Option<Vec<f32>>,
    /// Grid of [`Frame::volume`].
    pub grid: Option<Grid>,
    /// The volume of every extra grid of the node, for the VDB writer.
    pub extras: Vec<ExtraVolume>,
    /// Additional AOV images of this frame, one per requested AOV.
    pub aovs: Vec<AovImage>,
}

/// One extra grid's volume, beside the main one.
#[derive(Clone, Debug)]
pub struct ExtraVolume {
    /// Name of the grid, from its role: `density`, `velocity` and so on.
    pub name: String,
    /// Its grid, with its own voxel size.
    pub grid: Grid,
    /// Its density, temperature and velocity.
    pub volume: Volume,
}

/// Something that can render frame `index`.
pub trait FrameSource {
    /// Renders one frame by its frame number.
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure>;

    /// Identity of the scene and render inputs of this source. Stored in the
    /// manifest and checked on resume so a changed scene with the same export
    /// settings cannot reuse old frames. Empty means the source has no
    /// identity and resume keeps the settings-only check.
    fn source_identity(&self) -> String {
        String::new()
    }
}

/// How far a run has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    /// Frames this run writes.
    pub total: u32,
    /// Frames written so far.
    pub done: u32,
    /// Frame number of the frame just written.
    pub current: u32,
    /// Time since the run started.
    pub elapsed: Duration,
    /// Guess at the time left, once one frame is written.
    pub remaining: Option<Duration>,
}

/// What a finished run wrote.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Folder that holds the files.
    pub folder: PathBuf,
    /// Every file written, in order.
    pub files: Vec<PathBuf>,
    /// The manifest.
    pub manifest: PathBuf,
    /// True when the caller stopped the run early.
    pub cancelled: bool,
    /// Wall clock time of the run.
    pub elapsed: Duration,
    /// Bytes on disk for every file the run wrote.
    pub bytes: u64,
    /// True when an animation run skipped its MP4 because ffmpeg is missing.
    pub mp4_skipped: bool,
    /// Frames skipped because an earlier run already wrote them.
    pub resumed: u32,
}

impl Progress {
    /// Share of the run that is done, 0 to 1.
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.done as f32 / self.total as f32).clamp(0.0, 1.0)
    }
}
