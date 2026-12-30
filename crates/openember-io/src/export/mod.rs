//! Headless sequence export: frames in, files out, with progress and cancel.
//!
//! The exporter knows nothing about a window or a solver. A caller implements
//! [`FrameSource`] and the same loop then serves the app and the tests.
//!
//! A caller does three things: fill in [`ExportSettings`], implement
//! [`FrameSource`] and call [`export`]. The same call serves the app and a test.
//!
//! A run writes `folder/<name>/`, one file per frame from the pattern, and a
//! `manifest.json` with every setting, every file and a checksum per file. A
//! cancel stops the loop before the next frame and keeps the files already
//! written.

pub mod exr;
pub mod flipbook;
pub mod frames;
pub mod gif;
pub mod manifest;
pub mod mp4;
pub mod naming;
pub mod particle;
pub mod run;
pub mod settings;
mod writer;

pub use frames::{AovImage, ExportFailure, ExtraVolume, Frame, FrameSource, Outcome, Progress};
pub use run::export;
pub use settings::{Aov, ExportSettings, Format, expand_aovs};
