//! Shared manifest and resume plan for the particle-stream export.
//!
//! The desktop Export: Particles node and the web particle range exporter both
//! write the same `<name>.<frame>.<ext>` files and the same
//! `<name>.manifest.json` beside them. Keeping the manifest type here (and
//! building the web manifest through the WASM bridge) means the two writers
//! cannot drift.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::manifest::checksum;

/// Manifest schema version written by this module.
pub const PARTICLE_MANIFEST_VERSION: u32 = 1;

/// One particle file recorded in the manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParticleManifestFile {
    /// File name relative to the folder that holds the manifest.
    pub path: String,
    /// Frame number, or none for a single combined file.
    pub frame: Option<u32>,
    /// Size in bytes.
    pub bytes: u64,
    /// FNV-1a 64 of the file bytes, as 16 lowercase hex characters.
    pub checksum: String,
}

/// The settings a particle export run is identified by. A previous manifest
/// with any different field is stale and its files are not reused.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleSettings {
    /// Base file name, without a directory.
    pub name: String,
    /// `json` or `csv`.
    pub format: String,
    /// `points` or `full`.
    pub stream: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frame step, at least one.
    pub step: u32,
    /// True when each frame gets its own file.
    pub one_file_per_frame: bool,
    /// True when rows carry the frame a particle spawned on.
    pub spawn_per_frame: bool,
    /// Identity of the scene/inputs that produced the rows.
    pub source_identity: String,
}

impl ParticleSettings {
    /// Every frame this run writes, in order.
    pub fn frame_list(&self) -> Vec<u32> {
        frame_list(self.start, self.end, self.step)
    }

    /// File names for every frame, in order.
    pub fn file_names(&self) -> Vec<String> {
        if self.one_file_per_frame {
            self.frame_list()
                .into_iter()
                .map(|frame| particle_file_name(&self.name, frame, &self.format, true))
                .collect()
        } else {
            vec![particle_file_name(&self.name, 0, &self.format, false)]
        }
    }
}

/// The particle manifest written at the end of a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParticleManifest {
    /// Schema version, always [`PARTICLE_MANIFEST_VERSION`].
    pub format_version: u32,
    /// Fixed marker so another manifest type is never read as a particle run.
    pub kind: String,
    /// Base file name.
    pub name: String,
    /// `json` or `csv`.
    pub format: String,
    /// `points` or `full`.
    pub stream: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frame step.
    pub step: u32,
    /// True when each frame gets its own file.
    pub one_file_per_frame: bool,
    /// True when rows carry the frame a particle spawned on.
    pub spawn_per_frame: bool,
    /// Identity of the scene/inputs.
    pub source_identity: String,
    /// Every frame requested, in order.
    pub frames: Vec<u32>,
    /// Number of files in `files`.
    pub file_count: usize,
    /// True when the run stopped before the last frame.
    pub cancelled: bool,
    /// Files reused from a matching earlier manifest.
    pub resumed: u32,
    /// Every file, in write order.
    pub files: Vec<ParticleManifestFile>,
}

impl ParticleManifest {
    /// Builds a manifest from settings and the file records.
    pub fn new(
        settings: &ParticleSettings,
        files: Vec<ParticleManifestFile>,
        cancelled: bool,
        resumed: u32,
    ) -> Self {
        Self {
            format_version: PARTICLE_MANIFEST_VERSION,
            kind: "particles".to_string(),
            name: settings.name.clone(),
            format: settings.format.clone(),
            stream: settings.stream.clone(),
            start: settings.start,
            end: settings.end,
            step: settings.step.max(1),
            one_file_per_frame: settings.one_file_per_frame,
            spawn_per_frame: settings.spawn_per_frame,
            source_identity: settings.source_identity.clone(),
            frames: settings.frame_list(),
            file_count: files.len(),
            cancelled,
            resumed,
            files,
        }
    }

    /// True when this manifest describes the same run settings.
    pub fn matches(&self, settings: &ParticleSettings) -> bool {
        self.format_version == PARTICLE_MANIFEST_VERSION
            && self.kind == "particles"
            && self.name == settings.name
            && self.format == settings.format
            && self.stream == settings.stream
            && self.start == settings.start
            && self.end == settings.end
            && self.step == settings.step.max(1)
            && self.one_file_per_frame == settings.one_file_per_frame
            && self.spawn_per_frame == settings.spawn_per_frame
            && self.source_identity == settings.source_identity
    }

    /// Files that can be reused: this manifest matches, and the file on disk
    /// still has the recorded length and FNV-1a checksum.
    pub fn reusable_files(
        &self,
        settings: &ParticleSettings,
        folder: &Path,
    ) -> HashMap<String, ParticleManifestFile> {
        let mut out = HashMap::new();
        if !self.matches(settings) {
            return out;
        }
        let expected = settings.file_names();
        let expected: HashSet<&str> = expected.iter().map(String::as_str).collect();
        for file in &self.files {
            if !expected.contains(file.path.as_str()) {
                continue;
            }
            let Ok(bytes) = std::fs::read(folder.join(&file.path)) else {
                continue;
            };
            if bytes.len() as u64 == file.bytes && checksum(&bytes) == file.checksum {
                out.insert(file.path.clone(), file.clone());
            }
        }
        out
    }
}

/// Frames between `start` and `end` at `step`, in order. A reversed range is
/// walked from its lower value and a step of zero acts as one, matching
/// `ExportParticlesParams::frames`.
pub fn frame_list(start: u32, end: u32, step: u32) -> Vec<u32> {
    let step = step.max(1);
    let mut out = Vec::new();
    let mut frame = start.min(end);
    let last = start.max(end);
    while frame <= last {
        out.push(frame);
        match frame.checked_add(step) {
            Some(next) => frame = next,
            None => break,
        }
    }
    out
}

/// File name of one particle file. A one-file-per-frame run writes
/// `<name>.<frame>.<ext>`; a combined run writes `<name>.<ext>`.
pub fn particle_file_name(name: &str, frame: u32, ext: &str, one_file_per_frame: bool) -> String {
    if one_file_per_frame {
        format!("{name}.{frame}.{ext}")
    } else {
        format!("{name}.{ext}")
    }
}

/// Manifest path beside the export files: `<name>.manifest.json`.
pub fn manifest_path(base: &Path) -> PathBuf {
    PathBuf::from(format!("{}.manifest.json", base.display()))
}

/// Pretty JSON text of a manifest, the exact bytes both writers save.
pub fn to_json(manifest: &ParticleManifest) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(manifest)
}

/// Parses a manifest from JSON text.
pub fn from_json(text: &str) -> Result<ParticleManifest, serde_json::Error> {
    serde_json::from_str(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_list_matches_the_export_range() {
        assert_eq!(frame_list(2, 6, 2), vec![2, 4, 6]);
        assert_eq!(frame_list(6, 2, 2), vec![2, 4, 6]);
        assert_eq!(frame_list(3, 3, 0), vec![3]);
        assert_eq!(frame_list(u32::MAX - 1, u32::MAX, 2), vec![u32::MAX - 1]);
    }

    #[test]
    fn file_names_follow_the_shared_pattern() {
        assert_eq!(particle_file_name("burst", 4, "json", true), "burst.4.json");
        assert_eq!(particle_file_name("burst", 0, "csv", false), "burst.csv");
        assert_eq!(
            manifest_path(Path::new("/tmp/x/burst")),
            PathBuf::from("/tmp/x/burst.manifest.json")
        );
    }
}
