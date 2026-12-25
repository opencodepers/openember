//! Nodes that read a file: a mesh, a volume grid and a camera.

use serde::{Deserialize, Serialize};

use super::shape::MeshShape;

/// A mesh file used as a solid or as an emitter surface.
///
/// The mesh is read from the working folder, and its triangle count and bounds
/// are filled in when it loads; those two are not saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshImportParams {
    /// The mesh and its placement, the same block the Shape node uses.
    pub mesh: MeshShape,
    /// Triangle count of the file, 0 until it loads. Not saved.
    #[serde(skip)]
    pub triangles: u32,
    /// Low corner of the file's bounds. Not saved.
    #[serde(skip)]
    pub bounds_min: [f32; 3],
    /// High corner of the file's bounds. Not saved.
    #[serde(skip)]
    pub bounds_max: [f32; 3],
    /// Why the file could not be read, when it could not. Not saved.
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for MeshImportParams {
    fn default() -> Self {
        Self {
            mesh: MeshShape::collide("assets/meshes/chalice.obj", [0.0; 3], 1.0),
            triangles: 0,
            bounds_min: [0.0; 3],
            bounds_max: [0.0; 3],
            error: None,
        }
    }
}

impl MeshImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        let role = self.mesh.mode.label();
        if !self.mesh.path.trim().is_empty() {
            if self.triangles > 0 {
                format!("{role} · {} triangles", self.triangles)
            } else {
                format!("{role} · {}", self.mesh.path)
            }
        } else {
            "no file yet".to_string()
        }
    }

    /// Size of the file's bounds along each axis.
    pub fn extent(&self) -> [f32; 3] {
        let mut out = [0.0; 3];
        for ((o, max), min) in out
            .iter_mut()
            .zip(self.bounds_max.iter())
            .zip(self.bounds_min.iter())
        {
            *o = (max - min).abs();
        }
        out
    }

    /// Clears what a failed or missing file left behind.
    pub fn clear_loaded(&mut self) {
        self.triangles = 0;
        self.bounds_min = [0.0; 3];
        self.bounds_max = [0.0; 3];
    }
}

/// One import node: an OBJ mesh and a VDB volume, each read from a file.
///
/// The mesh stands in the viewport as a shape and can feed an emitter or a
/// collider. The volume is a density source: its cells are written into the
/// box before the first step. A missing or broken file puts one plain line in
/// `mesh_error` or in the volume's `error`, and the rest of the scene runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportParams {
    /// The mesh file and its placement.
    pub mesh: MeshShape,
    /// The volume file and how much of it goes into the box.
    pub volume: VdbImportParams,
    /// True when the mesh is used.
    pub use_mesh: bool,
    /// True when the volume is used.
    pub use_volume: bool,
    /// Triangle count of the mesh, 0 until it loads. Not saved.
    #[serde(skip)]
    pub triangles: u32,
    /// Low corner of the mesh's bounds. Not saved.
    #[serde(skip)]
    pub bounds_min: [f32; 3],
    /// High corner of the mesh's bounds. Not saved.
    #[serde(skip)]
    pub bounds_max: [f32; 3],
    /// Why the mesh could not be read, when it could not. Not saved.
    #[serde(skip)]
    pub mesh_error: Option<String>,
    /// True for one frame after a click on Reload. Not saved.
    #[serde(skip)]
    pub reload: bool,
}

impl Default for ImportParams {
    fn default() -> Self {
        Self {
            mesh: MeshShape::emit("assets/meshes/sphere.obj", 2000, [0.0; 3], 1.0),
            volume: VdbImportParams::default(),
            use_mesh: true,
            use_volume: false,
            triangles: 0,
            bounds_min: [0.0; 3],
            bounds_max: [0.0; 3],
            mesh_error: None,
            reload: false,
        }
    }
}

impl ImportParams {
    /// True when the node has a mesh file to read.
    pub fn mesh_active(&self) -> bool {
        self.use_mesh && !self.mesh.path.trim().is_empty()
    }

    /// True when the node has a volume file to read.
    pub fn volume_active(&self) -> bool {
        self.use_volume && self.volume.active()
    }

    /// True when either file failed to load.
    pub fn error(&self) -> Option<&str> {
        self.mesh_error.as_deref().or(self.volume.error.as_deref())
    }

    /// Size of the mesh's bounds along each axis.
    pub fn extent(&self) -> [f32; 3] {
        let mut out = [0.0; 3];
        for ((o, max), min) in out
            .iter_mut()
            .zip(self.bounds_max.iter())
            .zip(self.bounds_min.iter())
        {
            *o = (max - min).abs();
        }
        out
    }

    /// Clears what a failed or missing file left behind.
    pub fn clear_loaded(&mut self) {
        self.triangles = 0;
        self.bounds_min = [0.0; 3];
        self.bounds_max = [0.0; 3];
    }

    /// One line for the node chip.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.mesh_active() {
            if self.triangles > 0 {
                parts.push(format!("mesh {} triangles", self.triangles));
            } else {
                parts.push(format!("mesh {}", self.mesh.path));
            }
        }
        if self.volume_active() {
            if self.volume.size[0] > 0 {
                parts.push(format!(
                    "volume {}×{}×{}",
                    self.volume.size[0], self.volume.size[1], self.volume.size[2]
                ));
            } else {
                parts.push(format!("volume {}", self.volume.path));
            }
        }
        if parts.is_empty() {
            "no file yet".to_string()
        } else {
            parts.join(" · ")
        }
    }
}

/// A volume grid read from a file, placed in the box as a starting volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VdbImportParams {
    /// The grid file, relative to the working folder.
    pub path: String,
    /// How much of the file's grid is written into the box.
    pub scale: f32,
    /// Density below this is left out, so a thin floor of noise stays out.
    pub threshold: f32,
    /// Where the grid is placed, in metres from the centre of the box.
    pub offset: [f32; 3],
    /// Cells along the longest side of the file, 0 until it loads. Not saved.
    #[serde(skip)]
    pub size: [u32; 3],
    /// Smallest density in the file, once loaded. Not saved.
    #[serde(skip)]
    pub minimum: f32,
    /// Largest density in the file, once loaded. Not saved.
    #[serde(skip)]
    pub maximum: f32,
    /// Why the file could not be read, when it could not. Not saved.
    pub error: Option<String>,
}

impl Default for VdbImportParams {
    fn default() -> Self {
        Self {
            path: String::new(),
            scale: 1.0,
            threshold: 0.0,
            offset: [0.0; 3],
            size: [0; 3],
            minimum: 0.0,
            maximum: 0.0,
            error: None,
        }
    }
}

impl VdbImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if self.path.trim().is_empty() {
            "no file yet".to_string()
        } else if self.size[0] > 0 {
            format!(
                "{}×{}×{} · scale {:.2}",
                self.size[0], self.size[1], self.size[2], self.scale
            )
        } else {
            self.path.clone()
        }
    }

    /// True when the node should read a file.
    pub fn active(&self) -> bool {
        !self.path.trim().is_empty()
    }

    /// How many cells of the file pass the threshold.
    pub fn passes(&self, density: f32) -> bool {
        density >= self.threshold
    }
}

/// What a MIDI channel drives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MidiTarget {
    /// The channel drives nothing.
    #[default]
    Off,
    /// Emitter fuel.
    Fuel,
    /// Emitter rate multiplier.
    Rate,
    /// Emitter temperature.
    Temperature,
    /// Sim buoyancy.
    Buoyancy,
    /// Wind strength.
    Wind,
    /// Blur radius.
    BlurRadius,
    /// Light intensity.
    LightIntensity,
}

impl MidiTarget {
    /// Word used in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Fuel => "fuel",
            Self::Rate => "rate",
            Self::Temperature => "temperature",
            Self::Buoyancy => "buoyancy",
            Self::Wind => "wind",
            Self::BlurRadius => "blur radius",
            Self::LightIntensity => "light intensity",
        }
    }

    /// Every choice, in menu order.
    pub const ALL: [MidiTarget; 8] = [
        Self::Off,
        Self::Fuel,
        Self::Rate,
        Self::Temperature,
        Self::Buoyancy,
        Self::Wind,
        Self::BlurRadius,
        Self::LightIntensity,
    ];
}

/// One channel driving one value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelRoute {
    /// MIDI channel, 0 to 15. A drum track is usually 9.
    pub channel: u8,
    /// The value this channel drives.
    pub target: MidiTarget,
    /// How much one unit of velocity adds.
    pub gain: f32,
    /// What the value is when the channel is silent.
    pub offset: f32,
}

impl Default for ChannelRoute {
    fn default() -> Self {
        Self {
            channel: 0,
            target: MidiTarget::Off,
            gain: 1.0,
            offset: 0.0,
        }
    }
}

/// A MIDI file, and what each of its channels drives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiImportParams {
    /// The file, relative to the working folder. `.mid` or a `.json` note list.
    pub path: String,
    /// One routing per channel that drives something.
    pub routes: Vec<ChannelRoute>,
    /// Beats per minute, once the file loads. Not saved.
    #[serde(skip)]
    pub tempo: f32,
    /// Track names, once the file loads. Not saved.
    #[serde(skip)]
    pub tracks: Vec<String>,
    /// Every note, in time order. Not saved.
    #[serde(skip)]
    pub notes: Vec<crate::midi::Note>,
    /// Why the file could not be read, when it could not. Not saved.
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for MidiImportParams {
    fn default() -> Self {
        Self {
            path: String::new(),
            routes: vec![ChannelRoute {
                channel: 9,
                target: MidiTarget::Fuel,
                gain: 3.0,
                offset: 0.2,
            }],
            tempo: 0.0,
            tracks: Vec::new(),
            notes: Vec::new(),
            error: None,
        }
    }
}

impl MidiImportParams {
    /// True when the node should read a file.
    pub fn active(&self) -> bool {
        !self.path.trim().is_empty()
    }

    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.active() {
            return "no file yet".to_string();
        }
        if self.error.is_some() {
            return self.path.clone();
        }
        format!(
            "{} bpm · {} notes · {} track(s)",
            self.tempo.round(),
            self.notes.len(),
            self.tracks.len()
        )
    }

    /// The routing for one channel, when it drives something.
    pub fn route(&self, channel: u8) -> Option<ChannelRoute> {
        self.routes
            .iter()
            .copied()
            .find(|route| route.channel == channel && route.target != MidiTarget::Off)
    }

    /// The value a channel writes at a frame, with its gain and offset.
    pub fn value_at(&self, channel: u8, frame: u32, fps: u32) -> Option<f32> {
        let route = self.route(channel)?;
        let velocity = self.file_velocity(channel, frame, fps);
        Some(route.offset + velocity * route.gain)
    }

    /// The strongest note on a channel at a frame, 0 between notes.
    pub fn file_velocity(&self, channel: u8, frame: u32, fps: u32) -> f32 {
        let fps = fps.max(1) as f32;
        let seconds = frame as f32 / fps;
        self.notes
            .iter()
            .filter(|note| note.channel == channel)
            .filter(|note| seconds + 1.0e-4 >= note.time && seconds < note.time + note.length)
            .fold(0.0f32, |best, note| best.max(note.velocity))
    }
}

/// A camera read from a small JSON file, so a shot from another tool matches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraImportParams {
    /// The JSON file, relative to the working folder.
    pub path: String,
    /// False keeps the viewport's own framing even when a file is loaded.
    pub enabled: bool,
    /// What the file held, once it loads. Not saved.
    #[serde(skip)]
    pub position: [f32; 3],
    /// The point the camera looks at. Not saved.
    #[serde(skip)]
    pub target: [f32; 3],
    /// Field of view across the frame, in degrees. Not saved.
    #[serde(skip)]
    pub field_of_view: f32,
    /// Why the file could not be read, when it could not. Not saved.
    pub error: Option<String>,
}

impl Default for CameraImportParams {
    fn default() -> Self {
        Self {
            path: String::new(),
            enabled: true,
            position: [2.0, 1.0, 2.0],
            target: [0.0; 3],
            field_of_view: 45.0,
            error: None,
        }
    }
}

impl CameraImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if self.path.trim().is_empty() {
            "no file yet".to_string()
        } else {
            format!("{:.0}° from {}", self.field_of_view, self.path)
        }
    }

    /// True when the node should read a file.
    pub fn active(&self) -> bool {
        self.enabled && !self.path.trim().is_empty()
    }
}
