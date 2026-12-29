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

/// One additional beauty-channel pass written beside the beauty sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Aov {
    /// The graded beauty image.
    Beauty,
    /// The light the volume emits.
    Emission,
    /// Density field as a greyscale image.
    Density,
    /// Temperature field as a greyscale image.
    Temperature,
    /// Flow velocity as red, green and blue.
    Velocity,
    /// Screen-biased motion vector as red and green.
    MotionVector,
    /// Distance to the first dense sample.
    Depth,
    /// Density gradient normal, mapped to 0..1.
    Normal,
    /// Shadow transmittance, one is fully lit.
    Shadow,
    /// Light scattered by the smoke, with no emission.
    Scattering,
    /// Fuel field as a greyscale image.
    Fuel,
    /// Pressure field of the projection solve.
    Pressure,
    /// Six-point lighting terms as red, green and blue pairs.
    SixPoint,
}

impl Aov {
    /// Every AOV, in write order. The first ten are the v0.46.0 render AOV set.
    pub const ALL: [Self; 13] = [
        Self::Beauty,
        Self::Emission,
        Self::Density,
        Self::Temperature,
        Self::Velocity,
        Self::MotionVector,
        Self::Depth,
        Self::Normal,
        Self::Shadow,
        Self::Scattering,
        Self::Fuel,
        Self::Pressure,
        Self::SixPoint,
    ];

    /// Stable name used on the command line, in the manifest and in file names.
    pub fn name(self) -> &'static str {
        match self {
            Self::Beauty => "beauty",
            Self::Emission => "emission",
            Self::Density => "density",
            Self::Temperature => "temperature",
            Self::Velocity => "velocity",
            Self::MotionVector => "motion-vector",
            Self::Depth => "depth",
            Self::Normal => "normal",
            Self::Shadow => "shadow",
            Self::Scattering => "scattering",
            Self::Fuel => "fuel",
            Self::Pressure => "pressure",
            Self::SixPoint => "six-point",
        }
    }

    /// Layer name in a multi-layer EXR, using underscores.
    pub fn layer_name(self) -> &'static str {
        match self {
            Self::MotionVector => "motion_vector",
            Self::SixPoint => "six_point",
            other => other.name(),
        }
    }

    /// Name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Beauty => "Beauty",
            Self::Emission => "Emission",
            Self::Density => "Density",
            Self::Temperature => "Temperature",
            Self::Velocity => "Velocity (RGB)",
            Self::MotionVector => "Motion Vector",
            Self::Depth => "Depth",
            Self::Normal => "Normal",
            Self::Shadow => "Shadow",
            Self::Scattering => "Scattering",
            Self::Fuel => "Fuel",
            Self::Pressure => "Pressure",
            Self::SixPoint => "Six Point terms",
        }
    }

    /// One line about the channels of the image.
    pub fn note(self) -> &'static str {
        match self {
            Self::Beauty => "graded beauty: R, G, B colour and A coverage",
            Self::Emission => "emitted light: R, G, B colour and A coverage",
            Self::Density => "density field, one channel copied to RGB",
            Self::Temperature => "temperature field, one channel copied to RGB",
            Self::Velocity => "flow velocity: red is X, green is Y, blue is Z",
            Self::MotionVector => "motion vector: red is X, green is Y, blue is depth",
            Self::Depth => "distance to the first dense sample: R (near is dark)",
            Self::Normal => "density gradient normal: X red, Y green, Z blue, each 0 to 1",
            Self::Shadow => "shadow transmittance: R, white is lit and black is shadowed",
            Self::Scattering => "scattered light with no emission: R, G, B colour",
            Self::Fuel => "fuel field, one channel copied to RGB",
            Self::Pressure => "pressure field of the projection solve",
            Self::SixPoint => {
                "six point lighting terms: red top/bottom, green left/right, blue back/front"
            }
        }
    }

    /// Parses [`Aov::name`]. Underscore aliases are accepted.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "beauty" => Some(Self::Beauty),
            "emission" => Some(Self::Emission),
            "density" => Some(Self::Density),
            "temperature" => Some(Self::Temperature),
            "velocity" => Some(Self::Velocity),
            "motion-vector" | "motion_vector" | "motionvector" => Some(Self::MotionVector),
            "depth" => Some(Self::Depth),
            "normal" => Some(Self::Normal),
            "shadow" => Some(Self::Shadow),
            "scattering" => Some(Self::Scattering),
            "fuel" => Some(Self::Fuel),
            "pressure" => Some(Self::Pressure),
            "six-point" | "six_point" => Some(Self::SixPoint),
            _ => None,
        }
    }
}

/// Expands `--aov` arguments into stable AOV names in write order. `all` stands
/// for every AOV; repeats are removed and the first asking position is kept.
pub fn expand_aovs(names: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for raw in names {
        for part in raw
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            if part.eq_ignore_ascii_case("all") {
                for aov in Aov::ALL {
                    if !out.iter().any(|name| name == aov.name()) {
                        out.push(aov.name().to_string());
                    }
                }
                continue;
            }
            let aov = Aov::from_name(part).ok_or_else(|| {
                format!(
                    "unknown AOV {part:?}; use density, temperature, fuel, velocity, pressure, six-point or all"
                )
            })?;
            if !out.iter().any(|name| name == aov.name()) {
                out.push(aov.name().to_string());
            }
        }
    }
    Ok(out)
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
    /// Additional AOVs written beside the beauty pass, by stable name.
    pub aovs: Vec<String>,
    /// OpenVDB write compression: none, zip or blosc.
    pub vdb_compression: crate::VdbCompression,
    /// Scalar background value of a written OpenVDB grid.
    pub vdb_background: f32,
    /// Simulation fields written as grids in one OpenVDB file, one grid per
    /// field: density, temperature, fuel and velocity. Every field is written
    /// by default; a VDB run refuses an empty list.
    pub vdb_fields: Vec<crate::VdbField>,
    /// Metres per VDB unit stored in the grid transform. Default 1.0 (metres);
    /// use 0.01 when a program reads VDB units as centimetres.
    pub vdb_unit_scale: f32,
    /// Up axis of written VDB files. Default Y up; Z up swaps Y and Z.
    pub vdb_up_axis: crate::VdbUpAxis,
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
            aovs: Vec::new(),
            vdb_compression: crate::VdbCompression::None,
            vdb_background: 0.0,
            vdb_fields: crate::VdbField::ALL.to_vec(),
            vdb_unit_scale: 1.0,
            vdb_up_axis: crate::VdbUpAxis::Y,
        }
    }
}

impl ExportSettings {
    /// The AOVs this run writes, expanded and in write order. Unknown names
    /// are reported by [`ExportSettings::validate`].
    pub fn resolved_aovs(&self) -> Vec<Aov> {
        let mut out = Vec::new();
        for raw in &self.aovs {
            if raw.eq_ignore_ascii_case("all") {
                for aov in Aov::ALL {
                    if !out.contains(&aov) {
                        out.push(aov);
                    }
                }
            } else if let Some(aov) = Aov::from_name(raw)
                && !out.contains(&aov)
            {
                out.push(aov);
            }
        }
        out
    }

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
        for raw in &self.aovs {
            if !raw.eq_ignore_ascii_case("all") && Aov::from_name(raw).is_none() {
                return Err(ExportFailure::Settings(format!(
                    "unknown AOV {raw:?}; use density, temperature, fuel, velocity, pressure, six-point or all"
                )));
            }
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
        if self.format == Format::Vdb && self.vdb_fields.is_empty() {
            return Err(ExportFailure::Settings(
                "select at least one VDB field: density, temperature, fuel or velocity".into(),
            ));
        }
        if self.format == Format::Vdb {
            for field in &self.vdb_fields {
                if !crate::VdbField::ALL.contains(field) {
                    return Err(ExportFailure::Settings(format!(
                        "unknown VDB field {:?}",
                        field.name()
                    )));
                }
            }
            if !self.vdb_unit_scale.is_finite() || self.vdb_unit_scale <= 0.0 {
                return Err(ExportFailure::Settings(format!(
                    "the VDB unit scale {} must be a positive number of metres per VDB unit",
                    self.vdb_unit_scale
                )));
            }
        }
        Ok(())
    }

    /// The run folder. A VDB run writes its files directly into the chosen
    /// destination folder; other formats use a run folder named after the run.
    pub fn run_folder(&self) -> PathBuf {
        if self.format == Format::Vdb {
            self.folder.clone()
        } else {
            self.folder.join(&self.name)
        }
    }
}
