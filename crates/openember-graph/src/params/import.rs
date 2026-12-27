//! Nodes that read a file: a mesh, a volume grid and a camera.

use serde::{Deserialize, Serialize};

use super::{ChannelMask, shape::MeshShape};

/// How an imported OBJ frame sequence advances during playback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshPlayback {
    /// Wrap back to frame 0 after the last frame.
    #[default]
    Loop,
    /// Hold the last frame when the sequence ends.
    Once,
    /// Run forwards, then backwards, over and over.
    PingPong,
}

impl MeshPlayback {
    /// Word used in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::Loop => "loop",
            Self::Once => "once",
            Self::PingPong => "ping-pong",
        }
    }

    /// Every choice, in menu order.
    pub const ALL: [Self; 3] = [Self::Loop, Self::Once, Self::PingPong];
}

/// Animation, playback, rendering and mask rows shared by the two mesh
/// import nodes. They are flattened into the node JSON, so every key sits at
/// the top level (`animation_frames`, `playback_rate`, ...).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshFlowParams {
    /// Number of OBJ frames in the sequence; 0 or 1 is a static mesh.
    pub animation_frames: u32,
    /// Index of the first file in the sequence.
    pub first_frame: u32,
    /// Digits in the frame number (`pulse_0000.obj` uses 4).
    pub frame_padding: u32,
    /// Frames per second of the sequence before `playback_rate`.
    pub animation_fps: f32,
    /// True advances the sequence with the scene time.
    pub playback_enabled: bool,
    /// Speed of the sequence; 2 plays twice as fast, negative plays backwards.
    pub playback_rate: f32,
    /// What happens at the last frame.
    pub playback_mode: MeshPlayback,
    /// Seconds before playback starts.
    pub playback_offset: f32,
    /// Scene time used while the timeline is paused, in seconds.
    pub preview_time: f32,
    /// Channels the mesh may write; on an emitter, density and temperature
    /// gate the injected fuel and heat.
    pub mask: ChannelMask,
    /// True lets `mask.velocity` gate the velocity components a mesh emitter
    /// injects. Off keeps the old path where the axes are saved but not read.
    pub mask_velocity: bool,
    /// Draw the mesh in the viewport.
    pub show_in_viewport: bool,
    /// Fill the triangles with lambert shading.
    pub shaded: bool,
    /// Draw the triangle edges over the fill.
    pub wireframe: bool,
    /// Fill colour of the mesh, 0 to 1 per channel.
    pub mesh_color: [f32; 3],
    /// Fill opacity, 0 to 1.
    pub opacity: f32,
    /// Scene time supplied by playback; not saved.
    #[serde(skip)]
    pub runtime_time: Option<f32>,
    /// Frames read on the last load, 0 until then. Not saved.
    #[serde(skip)]
    pub frames_loaded: u32,
    /// Sequence index shown on the last load. Not saved.
    #[serde(skip)]
    pub current_frame: u32,
}

impl Default for MeshFlowParams {
    fn default() -> Self {
        Self {
            animation_frames: 0,
            first_frame: 0,
            frame_padding: 4,
            animation_fps: 24.0,
            playback_enabled: true,
            playback_rate: 1.0,
            playback_mode: MeshPlayback::Loop,
            playback_offset: 0.0,
            preview_time: 0.0,
            mask: ChannelMask::all(),
            mask_velocity: true,
            show_in_viewport: true,
            shaded: true,
            wireframe: true,
            mesh_color: [0.95, 0.47, 0.16],
            opacity: 0.32,
            runtime_time: None,
            frames_loaded: 0,
            current_frame: 0,
        }
    }
}

impl MeshFlowParams {
    /// Scene time for the mesh frame: playback when running, else preview.
    pub fn time(&self) -> f32 {
        self.runtime_time.unwrap_or(self.preview_time)
    }

    /// True when the node reads a frame sequence.
    pub fn animated(&self) -> bool {
        self.animation_frames > 1
    }

    /// Sequence index at scene time `time`.
    pub fn frame_at(&self, time: f32) -> u32 {
        let frames = self.animation_frames;
        if frames <= 1 || !self.playback_enabled {
            return 0;
        }
        let fps = if self.animation_fps.is_finite() && self.animation_fps > 0.0 {
            self.animation_fps
        } else {
            24.0
        };
        let rate = if self.playback_rate.is_finite() {
            self.playback_rate
        } else {
            1.0
        };
        let seconds = (time - self.playback_offset).max(0.0);
        let step = (seconds * fps * rate.abs()).floor();
        let raw = if step < 0.0 { 0 } else { step as u32 };
        match self.playback_mode {
            MeshPlayback::Loop => raw % frames,
            MeshPlayback::Once => raw.min(frames - 1),
            MeshPlayback::PingPong => {
                let period = (frames - 1) * 2;
                let phase = raw % period;
                if phase < frames {
                    phase
                } else {
                    period - phase
                }
            }
        }
    }

    /// Sequence index at the current scene time.
    pub fn frame_index(&self) -> u32 {
        self.frame_at(self.time())
    }

    /// File path of one sequence index.
    ///
    /// A `{frame}` token in the path is replaced with the padded frame number.
    /// Without it, `_0000` is inserted before the extension.
    pub fn frame_path(&self, base: &str, index: u32) -> String {
        if !self.animated() || base.trim().is_empty() {
            return base.to_string();
        }
        let number = self.first_frame.saturating_add(index);
        let width = self.frame_padding.clamp(1, 8) as usize;
        let padded = format!("{number:0width$}");
        if base.contains("{frame}") {
            return base.replace("{frame}", &padded);
        }
        let (folder, name) = match base.rfind('/') {
            Some(at) => (&base[..=at], &base[at + 1..]),
            None => ("", base),
        };
        match name.rfind('.') {
            Some(dot) => format!("{folder}{}_{padded}{}", &name[..dot], &name[dot..]),
            None => format!("{folder}{name}_{padded}"),
        }
    }

    /// The mesh block with its path set to the current frame.
    pub fn effective_mesh(&self, base: &MeshShape) -> MeshShape {
        let mut mesh = base.clone();
        mesh.path = self.frame_path(&base.path, self.frame_index());
        mesh
    }

    /// One line about the frame and playback.
    pub fn frame_summary(&self) -> String {
        if self.animated() {
            format!(
                "frame {} of {} at {:.2} s",
                self.frame_index() + 1,
                self.animation_frames,
                self.time()
            )
        } else {
            "static mesh".to_string()
        }
    }

    /// Clears the load counters before a file is read again.
    pub fn clear_loaded(&mut self) {
        self.frames_loaded = 0;
        self.current_frame = 0;
    }
}

/// A mesh file used as a solid or as an emitter surface.
///
/// The mesh is read from the working folder, and its triangle count and bounds
/// are filled in when it loads; those two are not saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshImportParams {
    /// The mesh and its placement, the same block the Shape node uses.
    pub mesh: MeshShape,
    /// Animation, playback, rendering and mask rows.
    #[serde(flatten)]
    pub flow: MeshFlowParams,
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
            flow: MeshFlowParams::default(),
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
            let mut text = if self.triangles > 0 {
                format!("{role} · {} triangles", self.triangles)
            } else {
                format!("{role} · {}", self.mesh.path)
            };
            if self.flow.animated() {
                text.push_str(&format!(
                    " · frame {}/{}",
                    self.flow.frame_index() + 1,
                    self.flow.animation_frames
                ));
            }
            text
        } else {
            "no file yet".to_string()
        }
    }

    /// The mesh block with the path of the current animation frame.
    pub fn effective_mesh(&self) -> MeshShape {
        self.flow.effective_mesh(&self.mesh)
    }

    /// The mesh block with the path of sequence `index`.
    pub fn mesh_at_frame(&self, index: u32) -> MeshShape {
        let mut mesh = self.mesh.clone();
        mesh.path = self.flow.frame_path(&self.mesh.path, index);
        mesh
    }

    /// Channels the mesh may write, applied to its emission values.
    pub fn masked_mesh(&self) -> MeshShape {
        let mut mesh = self.effective_mesh();
        if !self.flow.mask.density {
            mesh.density = 0.0;
        }
        if !self.flow.mask.temperature {
            mesh.temperature = 0.0;
        }
        if self.flow.mask_velocity {
            for axis in 0..3 {
                mesh.velocity_mask[axis] = f32::from(u8::from(self.flow.mask.velocity[axis]));
            }
        }
        mesh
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
        self.flow.clear_loaded();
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
    /// Animation, playback, rendering and mask rows for the mesh.
    #[serde(flatten)]
    pub flow: MeshFlowParams,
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
            flow: MeshFlowParams::default(),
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
        self.flow.clear_loaded();
    }

    /// The mesh block with the path of the current animation frame.
    pub fn effective_mesh(&self) -> MeshShape {
        self.flow.effective_mesh(&self.mesh)
    }

    /// The mesh block with the path of sequence `index`.
    pub fn mesh_at_frame(&self, index: u32) -> MeshShape {
        let mut mesh = self.mesh.clone();
        mesh.path = self.flow.frame_path(&self.mesh.path, index);
        mesh
    }

    /// Channels the mesh may write, applied to its emission values.
    pub fn masked_mesh(&self) -> MeshShape {
        let mut mesh = self.effective_mesh();
        if !self.flow.mask.density {
            mesh.density = 0.0;
        }
        if !self.flow.mask.temperature {
            mesh.temperature = 0.0;
        }
        if self.flow.mask_velocity {
            for axis in 0..3 {
                mesh.velocity_mask[axis] = f32::from(u8::from(self.flow.mask.velocity[axis]));
            }
        }
        mesh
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

/// Which simulation field an imported VDB scalar grid feeds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VdbSource {
    /// The file's density grid seeds smoke density.
    #[default]
    Density,
    /// The file's temperature grid seeds temperature.
    Temperature,
}

impl VdbSource {
    /// Every source, in menu order.
    pub const ALL: [Self; 2] = [Self::Density, Self::Temperature];

    /// Stable name used in JSON, the CLI and MCP.
    pub fn name(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Temperature => "temperature",
        }
    }

    /// Name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Density => "Density",
            Self::Temperature => "Temperature",
        }
    }

    /// Grid this source reads from the VDB file.
    pub fn grid_name(self) -> &'static str {
        self.name()
    }

    /// Parses [`VdbSource::name`].
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|source| source.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// A volume grid read from a file, placed in the box as a starting volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VdbImportParams {
    /// The grid file, relative to the working folder.
    pub path: String,
    /// Which simulation field the imported scalar grid feeds: density or
    /// temperature. Older projects without this row read density.
    pub source: VdbSource,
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
            source: VdbSource::Density,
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
                "{}×{}×{} · {} source · scale {:.2}",
                self.size[0],
                self.size[1],
                self.size[2],
                self.source.name(),
                self.scale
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
