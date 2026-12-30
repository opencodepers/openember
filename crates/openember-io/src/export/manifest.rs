//! The manifest of one run: every setting, every file and a checksum.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{ExportFailure, ExportSettings, Format};
use crate::export::naming;

/// The offset used for the file checksum, as in FNV-1a.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The prime used for the file checksum, as in FNV-1a.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// One file of the run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManifestFile {
    /// Path relative to the run folder.
    pub path: String,
    /// Frame number, when the file is one frame.
    pub frame: Option<u32>,
    /// Size in bytes.
    pub bytes: u64,
    /// FNV-1a 64 of the file bytes, as 16 hex characters.
    pub checksum: String,
}

/// One AOV sequence written beside the beauty pass.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManifestAov {
    /// Stable AOV name, for example `density`.
    pub name: String,
    /// Number of frames written for this AOV.
    pub frames: u32,
    /// Paths relative to the run folder, in frame order.
    pub paths: Vec<String>,
}

/// The manifest written at the end of a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// Scene name.
    pub name: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frame step.
    pub step: u32,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Render pass.
    pub pass: String,
    /// Quality.
    pub quality: String,
    /// Frames per second.
    pub fps: u32,
    /// Format name.
    pub format: String,
    /// File pattern.
    pub pattern: String,
    /// Flipbook columns.
    pub columns: u32,
    /// Flipbook rows.
    pub rows: u32,
    /// True when the camera was fitted to the subject.
    #[serde(default)]
    pub fit_subject: bool,
    /// Frames the run asked for.
    pub frames: u32,
    /// Files the run wrote.
    pub file_count: usize,
    /// True when the run was stopped early.
    pub cancelled: bool,
    /// True when an animation run skipped its MP4 because ffmpeg is missing.
    #[serde(default)]
    pub mp4_skipped: bool,
    /// EXR bits a channel (16 or 32); 0 for formats without EXR depth.
    #[serde(default)]
    pub bit_depth: u32,
    /// Frames skipped because an earlier run already wrote them.
    #[serde(default)]
    pub resumed: u32,
    /// Identity of the scene and render inputs: the desktop scene-document
    /// hash, or the web bridge identity. Checked on resume so a changed scene
    /// with the same settings cannot reuse old frames.
    #[serde(default)]
    pub source_identity: String,
    /// Every file, in write order.
    pub files: Vec<ManifestFile>,
    /// AOV sequences written beside the beauty pass. Empty when none were asked.
    #[serde(default)]
    pub aovs: Vec<ManifestAov>,
}

impl Manifest {
    /// A manifest from the settings and the files that were written.
    pub fn new(
        settings: &ExportSettings,
        files: &[ManifestFile],
        cancelled: bool,
        mp4_skipped: bool,
    ) -> Self {
        Self {
            name: settings.name.clone(),
            start: settings.start,
            end: settings.end,
            step: settings.step,
            width: settings.width,
            height: settings.height,
            pass: settings.pass.clone(),
            quality: settings.quality.clone(),
            fps: settings.fps,
            format: settings.format.name().to_string(),
            pattern: settings.pattern.clone(),
            columns: settings.columns,
            rows: settings.rows,
            fit_subject: settings.fit_subject,
            frames: settings.frames(),
            file_count: files.len(),
            cancelled,
            mp4_skipped,
            bit_depth: match settings.format {
                Format::Exr => settings.bit_depth,
                Format::ExrLayers => 32,
                _ => 0,
            },
            resumed: 0,
            source_identity: String::new(),
            files: files.to_vec(),
            aovs: Vec::new(),
        }
    }
}

/// Writes the manifest as pretty JSON.
pub fn write(path: &Path, manifest: &Manifest) -> Result<(), ExportFailure> {
    let text = serde_json::to_string_pretty(manifest)
        .map_err(|error| ExportFailure::Settings(error.to_string()))?;
    std::fs::write(path, text).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads a manifest back. The app and the tests use this.
pub fn read(path: &Path) -> Result<Manifest, ExportFailure> {
    let text = std::fs::read_to_string(path).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|error| ExportFailure::Settings(error.to_string()))
}

/// Describes one written file.
pub fn describe(
    path: &Path,
    numbers: &[u32],
    settings: &ExportSettings,
) -> Result<ManifestFile, ExportFailure> {
    let bytes = std::fs::read(path).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().into_owned())
        .unwrap_or_default();
    let frame = numbers.iter().copied().find(|frame| {
        naming::file_name(&settings.pattern, &settings.name, *frame, &extension) == file_name
            || settings.resolved_aovs().into_iter().any(|aov| {
                naming::aov_file_name(&settings.pattern, &settings.name, aov.name(), *frame)
                    == file_name
            })
    });
    Ok(ManifestFile {
        path: relative(path, &settings.run_folder()),
        frame,
        bytes: bytes.len() as u64,
        checksum: checksum(&bytes),
    })
}

/// FNV-1a 64 of the bytes, as 16 hex characters.
pub fn checksum(bytes: &[u8]) -> String {
    let mut hash = FNV_OFFSET;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{hash:016x}")
}

/// The path of a file inside its run folder.
fn relative(path: &Path, folder: &Path) -> String {
    path.strip_prefix(folder)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// The extension one format writes.
pub fn extension_of(format: Format) -> &'static str {
    match format {
        Format::Png | Format::Flipbook | Format::Animation => "png",
        Format::Exr | Format::ExrLayers => "exr",
        Format::Vdb => "vdb",
        Format::Gif => "gif",
        Format::Mp4 => "mp4",
    }
}

/// Folder that holds one run, for a caller that only has the settings.
pub fn folder_of(settings: &ExportSettings) -> PathBuf {
    settings.run_folder()
}
