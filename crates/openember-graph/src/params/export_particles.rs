//! Export: Particles: writes the particle stream to disk.

use serde::{Deserialize, Serialize};

/// File format of a particle export.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleFileFormat {
    /// One JSON document.
    #[default]
    Json,
    /// Comma separated values.
    Csv,
}

impl ParticleFileFormat {
    /// Word used in the UI and the file extension.
    pub fn name(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Csv => "csv",
        }
    }

    /// Every format in menu order.
    pub const ALL: [Self; 2] = [Self::Json, Self::Csv];
}

/// What the particle stream carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleStreamType {
    /// Position, size and life per particle.
    #[default]
    Points,
    /// Position, velocity, size and life per particle.
    Full,
}

impl ParticleStreamType {
    /// Word used in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Points => "points",
            Self::Full => "full",
        }
    }

    /// Every stream type in menu order.
    pub const ALL: [Self; 2] = [Self::Points, Self::Full];
}

/// An Export: Particles node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportParticlesParams {
    /// Set runs the export.
    pub active: bool,
    /// Base path and file name of the export.
    pub filename: String,
    /// File format.
    pub format: ParticleFileFormat,
    /// First and last frames particles spawn.
    pub spawn_range: [u32; 2],
    /// Frames between exported frames.
    pub frame_step: u32,
    /// First and last frame of the export.
    pub frame_range: [u32; 2],
    /// Write one file for every exported frame.
    pub one_file_per_frame: bool,
    /// Write the spawn frame of every particle.
    pub spawn_per_frame: bool,
    /// What the stream carries.
    pub stream_type: ParticleStreamType,
}

impl Default for ExportParticlesParams {
    fn default() -> Self {
        Self {
            active: true,
            filename: "particles".to_string(),
            format: ParticleFileFormat::Json,
            spawn_range: [0, 60],
            frame_step: 1,
            frame_range: [0, 10],
            one_file_per_frame: true,
            spawn_per_frame: false,
            stream_type: ParticleStreamType::Full,
        }
    }
}

impl ExportParticlesParams {
    /// The frames this node writes, in order.
    pub fn frames(&self) -> Vec<u32> {
        let [start, end] = self.frame_range;
        let step = self.frame_step.max(1);
        let mut out = Vec::new();
        let mut frame = start.min(end);
        let last = start.max(end);
        while frame <= last {
            out.push(frame);
            match frame.checked_add(step) {
                Some(next) => frame = next,
                // The step passes u32::MAX: this frame is the last one.
                None => break,
            }
        }
        out
    }

    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "{} · {} frame(s) · {}",
            self.filename,
            self.frames().len(),
            self.format.name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::ExportParticlesParams;

    #[test]
    fn a_range_that_ends_at_u32_max_terminates() {
        let params = ExportParticlesParams {
            frame_range: [u32::MAX - 1, u32::MAX],
            frame_step: 2,
            ..ExportParticlesParams::default()
        };
        let frames = params.frames();
        assert_eq!(frames, vec![u32::MAX - 1]);
        let last = ExportParticlesParams {
            frame_range: [u32::MAX, u32::MAX],
            ..ExportParticlesParams::default()
        };
        assert_eq!(last.frames(), vec![u32::MAX]);
    }
}
