//! The project file: one `.ember` file with everything the app knows.
//!
//! A project holds the document (nodes, links, notes, the timeline with its
//! keys, the variations and the camera), the render choices (the current pass
//! and the output chosen for each pass, plus the viewport), the export
//! settings and the undo/redo history. The file names the format and the
//! version that wrote it, so a file from a newer build says so in one line
//! instead of failing with a parse error.
//!
//! An older file, even one written before this format with the bare document
//! in it, still loads: every missing field takes its default (the history of
//! a v4 file is empty).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Document, Graph, GraphError, Timeline, variations::Variation};

/// What the file says it is.
pub const PROJECT_FORMAT: &str = "ember-project";

/// The format version this build writes.
///
/// Version 6 adds the ordered simulation domains; an older file loads with
/// one `Main` domain copied from its Simulation node and is upgraded silently.
pub const PROJECT_VERSION: u32 = 6;

/// The extension of a project file.
pub const PROJECT_EXTENSION: &str = "ember";

/// Most undo and redo graphs a project file keeps. The Preferences window
/// bounds `undo_depth` at the same number.
pub const HISTORY_LIMIT: usize = 500;

/// The undo and redo stacks of the graph, oldest entry first.
///
/// Each entry is one graph before an edit (undo) or after one (redo). The
/// canvas moves a graph from one stack to the other on Ctrl+Z and Ctrl+Y, so
/// saving and reopening a project puts Ctrl+Z back where it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectHistory {
    /// Graphs before each edit; the last entry is the next undo step.
    pub undo: Vec<Graph>,
    /// Graphs after an undone edit; the last entry is the next redo step.
    pub redo: Vec<Graph>,
}

impl ProjectHistory {
    /// Keeps the newest `limit` entries of each stack and drops the oldest.
    pub fn trimmed(&self, limit: usize) -> Self {
        let limit = limit.clamp(1, HISTORY_LIMIT);
        fn keep(steps: &[Graph], limit: usize) -> Vec<Graph> {
            steps[steps.len().saturating_sub(limit)..].to_vec()
        }
        Self {
            undo: keep(&self.undo, limit),
            redo: keep(&self.redo, limit),
        }
    }

    /// True when there is no undo or redo step to write.
    pub fn is_empty(&self) -> bool {
        self.undo.is_empty() && self.redo.is_empty()
    }
}

/// Everything the app keeps for one scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    /// `ember-project`, so a bare document is told apart.
    pub format: String,
    /// Format version of the file.
    pub version: u32,
    /// The build that wrote the file, for example `0.6.0`.
    pub saved_by: String,
    /// Nodes, links, notes, the timeline, the variations and the camera.
    pub document: Document,
    /// The render tab: the pass, the output of each pass and the viewport.
    pub render: ProjectRender,
    /// The export window.
    pub export: ProjectExport,
    /// The key bindings of this project: command id to key text. An empty
    /// map keeps the user's current keymap, so older files never clear it.
    pub keymap: BTreeMap<String, String>,
    /// The editor preferences of this project.
    pub preferences: Preferences,
    /// The undo and redo stacks, capped by `preferences.undo_depth`.
    pub history: ProjectHistory,
}

/// The unit the timeline clock shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineUnit {
    /// Whole frames, as EmberGen opens.
    #[default]
    Frames,
    /// Seconds, from the frame rate.
    Seconds,
}

impl TimelineUnit {
    /// Both choices, in menu order.
    pub const ALL: [Self; 2] = [Self::Frames, Self::Seconds];

    /// The word shown in the Preferences window.
    pub fn label(self) -> &'static str {
        match self {
            Self::Frames => "Frames",
            Self::Seconds => "Seconds",
        }
    }
}

/// How much the viewport render resolution drops while the user is orbiting
/// the camera or scrubbing the timeline. This changes only the cached viewport
/// image; the simulation grid keeps its picked size and keeps stepping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InteractiveScale {
    /// Keep the full viewport render resolution during interaction.
    Off,
    /// Render the viewport at half width and height while interacting.
    #[default]
    Half,
    /// Render the viewport at quarter width and height while interacting.
    Quarter,
}

impl InteractiveScale {
    /// Every choice, in menu order.
    pub const ALL: [Self; 3] = [Self::Off, Self::Half, Self::Quarter];

    /// The word shown in the Preferences window.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Half => "Half",
            Self::Quarter => "Quarter",
        }
    }

    /// The linear render scale the viewport uses while interacting.
    pub fn scale(self) -> f32 {
        match self {
            Self::Off => 1.0,
            Self::Half => 0.5,
            Self::Quarter => 0.25,
        }
    }

    /// The name used in a capture hook and in saved settings.
    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Half => "half",
            Self::Quarter => "quarter",
        }
    }

    /// The choice named by `id`, if any.
    pub fn from_id(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|item| item.id() == text)
    }

    /// One line that says what the choice does, shown under the row.
    pub fn caption(self) -> &'static str {
        match self {
            Self::Off => "The viewport renders at full resolution all the time.",
            Self::Half => {
                "While orbiting or scrubbing, the viewport renders at half width and height, then returns to full resolution when the interaction stops."
            }
            Self::Quarter => {
                "While orbiting or scrubbing, the viewport renders at quarter width and height, then returns to full resolution when the interaction stops."
            }
        }
    }
}

/// The editor preferences. Each row is saved in the user settings file and
/// in a project file; the defaults are EmberGen's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Unit shown by the timeline clock.
    pub timeline_unit: TimelineUnit,
    /// Frames per second the timeline simulates at.
    pub frame_rate: u32,
    /// Minutes between recovery autosaves. Zero turns autosave off.
    pub autosave_interval: u32,
    /// Folder recovery autosave files are written into.
    pub autosave_folder: String,
    /// Folder the project open and save dialogs start in.
    pub default_project_folder: String,
    /// Number of graph edits that can be undone.
    pub undo_depth: u32,
    /// Interface scale, from 0.75 to 2.0.
    pub ui_scale: f32,
    /// Viewport render resolution while the camera or timeline is moving.
    pub interactive_scale: InteractiveScale,
    /// True while the Node Graph minimap is drawn in the corner.
    pub show_minimap: bool,
}

impl Preferences {
    /// Smallest interface scale.
    pub const UI_SCALE_MIN: f32 = 0.75;
    /// Largest interface scale.
    pub const UI_SCALE_MAX: f32 = 2.0;
    /// Default recovery autosave interval, in minutes.
    pub const AUTOSAVE_MINUTES: u32 = 5;
    /// Default undo depth.
    pub const UNDO_DEPTH: u32 = 100;

    /// Keeps every row in its safe range, so a hand-edited file can never
    /// put the interface off screen or spin autosave at zero minutes.
    pub fn normalized(&self) -> Self {
        let frame_rate = if self.frame_rate == 0 {
            60
        } else {
            self.frame_rate.min(240)
        };
        let undo_depth = if self.undo_depth == 0 {
            1
        } else {
            self.undo_depth.min(500)
        };
        let ui_scale = if self.ui_scale.is_finite() {
            self.ui_scale.clamp(Self::UI_SCALE_MIN, Self::UI_SCALE_MAX)
        } else {
            1.0
        };
        Self {
            timeline_unit: self.timeline_unit,
            frame_rate,
            autosave_interval: self.autosave_interval.min(240),
            autosave_folder: self.autosave_folder.trim().to_string(),
            default_project_folder: self.default_project_folder.trim().to_string(),
            undo_depth,
            ui_scale,
            interactive_scale: self.interactive_scale,
            show_minimap: self.show_minimap,
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            timeline_unit: TimelineUnit::Frames,
            frame_rate: 60,
            autosave_interval: Self::AUTOSAVE_MINUTES,
            autosave_folder: "autosave".to_string(),
            default_project_folder: "projects".to_string(),
            undo_depth: Self::UNDO_DEPTH,
            ui_scale: 1.0,
            interactive_scale: InteractiveScale::Half,
            show_minimap: true,
        }
    }
}

/// The render choices: which pass is shown, what each pass writes, and where
/// the viewport camera stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectRender {
    /// The pass the viewport shows.
    pub pass: String,
    /// Pass name to output name, for the four EmberGen outputs.
    pub pass_kinds: BTreeMap<String, String>,
    /// Camera yaw in radians.
    pub yaw: f32,
    /// Camera pitch in radians.
    pub pitch: f32,
    /// Camera zoom.
    pub zoom: f32,
}

impl Default for ProjectRender {
    fn default() -> Self {
        Self {
            pass: "beauty".to_string(),
            pass_kinds: BTreeMap::new(),
            yaw: 0.7,
            pitch: 0.35,
            zoom: 1.0,
        }
    }
}

/// The export window, as plain fields so this crate needs no exporter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectExport {
    /// Scene name.
    pub name: String,
    /// Folder the run writes into.
    pub folder: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frames between two written frames.
    pub step: u32,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Render pass name.
    pub pass: String,
    /// Quality name.
    pub quality: String,
    /// Frames per second.
    pub fps: u32,
    /// Format name, for example `png` or `exr-layers`.
    pub format: String,
    /// File name pattern.
    pub pattern: String,
    /// Flipbook columns.
    pub columns: u32,
    /// Flipbook rows.
    pub rows: u32,
    /// True to fit the camera to the subject.
    pub fit_subject: bool,
    /// Bits a channel of an EXR file.
    pub bit_depth: u32,
    /// OpenVDB write compression: none, zip or blosc.
    #[serde(default = "default_vdb_compression")]
    pub vdb_compression: String,
    /// Scalar background value of a written OpenVDB grid.
    #[serde(default)]
    pub vdb_background: f32,
    /// OpenVDB grids written per frame, by stable name: density, temperature,
    /// fuel, age, velocity. Older files without this row write all scalar
    /// fields including age and velocity.
    #[serde(default = "default_vdb_fields")]
    pub vdb_fields: Vec<String>,
    /// Metres per VDB unit stored in the grid transform; 1.0 is metres.
    #[serde(default = "default_vdb_unit_scale")]
    pub vdb_unit_scale: f32,
    /// VDB up axis: `y` (default) or `z`.
    #[serde(default = "default_vdb_up_axis")]
    pub vdb_up_axis: String,
    /// AOV sequences written beside the beauty pass, by stable name.
    #[serde(default)]
    pub aovs: Vec<String>,
}

/// Older project files have no VDB compression row; none keeps their files.
fn default_vdb_compression() -> String {
    "none".to_string()
}

/// The fields an older project file writes when it has no field list.
fn default_vdb_fields() -> Vec<String> {
    vec![
        "density".to_string(),
        "temperature".to_string(),
        "fuel".to_string(),
        "age".to_string(),
        "velocity".to_string(),
    ]
}

/// Older project files have no VDB unit scale row; 1.0 keeps their files.
fn default_vdb_unit_scale() -> f32 {
    1.0
}

/// Older project files have no VDB up axis row; Y up keeps their files.
fn default_vdb_up_axis() -> String {
    "y".to_string()
}

impl Default for ProjectExport {
    fn default() -> Self {
        Self {
            name: "plume".to_string(),
            folder: "assets/exports".to_string(),
            start: 0,
            end: 7,
            step: 1,
            width: 512,
            height: 288,
            pass: "beauty".to_string(),
            quality: "high".to_string(),
            fps: 60,
            format: "png".to_string(),
            pattern: "{name}_{frame:04}.{ext}".to_string(),
            columns: 4,
            rows: 4,
            fit_subject: false,
            bit_depth: 32,
            vdb_compression: default_vdb_compression(),
            vdb_background: 0.0,
            vdb_fields: default_vdb_fields(),
            vdb_unit_scale: default_vdb_unit_scale(),
            vdb_up_axis: default_vdb_up_axis(),
            aovs: Vec::new(),
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format: PROJECT_FORMAT.to_string(),
            version: PROJECT_VERSION,
            saved_by: env!("CARGO_PKG_VERSION").to_string(),
            document: Document::default(),
            render: ProjectRender::default(),
            export: ProjectExport::default(),
            keymap: BTreeMap::new(),
            preferences: Preferences::default(),
            history: ProjectHistory::default(),
        }
    }
}

impl Project {
    /// A project around one document, with the defaults for the rest.
    pub fn new(document: Document) -> Self {
        Self {
            document,
            ..Self::default()
        }
    }

    /// The project the app opens on with no file: a plume, ready to play.
    pub fn new_empty(name: &str) -> Self {
        let mut document = crate::presets::plume_document();
        document.name = name.to_string();
        Self::new(document)
    }

    /// The timeline of the project, for a caller that only wants the keys.
    pub fn timeline(&self) -> &Timeline {
        &self.document.timeline
    }

    /// The variations of the project, with their seeds and settings.
    pub fn variations(&self) -> &[Variation] {
        &self.document.variations
    }

    /// True when the file was written by a newer build than this one.
    pub fn is_newer(&self) -> bool {
        self.version > PROJECT_VERSION
    }

    /// Pretty JSON, with a final newline.
    ///
    /// The history is trimmed to the undo depth the file carries, so a large
    /// history can never write a file larger than that setting allows.
    pub fn to_json(&self) -> Result<String, GraphError> {
        let limit = self.preferences.normalized().undo_depth as usize;
        let bounded;
        let write = if self.history.undo.len() > limit || self.history.redo.len() > limit {
            bounded = Self {
                history: self.history.trimmed(limit),
                ..self.clone()
            };
            &bounded
        } else {
            self
        };
        let mut text = serde_json::to_string_pretty(write)?;
        text.push('\n');
        Ok(text)
    }

    /// Reads a project.
    ///
    /// A file of this format goes through the version check. A bare document,
    /// which is what the older `.oeg` save wrote, becomes a project with the
    /// defaults of everything the old format did not have.
    pub fn parse_json(text: &str) -> Result<Self, GraphError> {
        let value: serde_json::Value = serde_json::from_str(text)?;
        let format = value
            .get("format")
            .and_then(|entry| entry.as_str())
            .unwrap_or_default();
        if format != PROJECT_FORMAT {
            // An older file: the document alone.
            let document = Document::parse_json(text)?;
            return Ok(Self::new(document));
        }
        let mut project: Self = serde_json::from_value(value)?;
        if project.version > PROJECT_VERSION {
            return Err(GraphError::Version {
                found: project.version,
            });
        }
        // The document inside keeps its own version rule, and an older one is
        // upgraded there, so the next save is current.
        let document = std::mem::take(&mut project.document);
        project.document = Document::parse_json(&document.to_json()?)?;
        // A hand-edited file or one from a build with a larger depth still
        // loads: the newest steps that fit the preference are kept.
        let prefs = project.preferences.normalized();
        project.history = project.history.trimmed(prefs.undo_depth as usize);
        project.preferences = prefs;
        project.format = PROJECT_FORMAT.to_string();
        project.version = PROJECT_VERSION;
        Ok(project)
    }

    /// Writes the project to `path`, making the parent folder first.
    pub fn save(&self, path: &Path) -> Result<(), GraphError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).map_err(|source| GraphError::Write {
                path: path.display().to_string(),
                source,
            })?;
        }
        fs::write(path, self.to_json()?).map_err(|source| GraphError::Write {
            path: path.display().to_string(),
            source,
        })
    }

    /// Reads the project at `path`.
    pub fn load(path: &Path) -> Result<Self, GraphError> {
        let text = fs::read_to_string(path).map_err(|source| GraphError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::parse_json(&text)
    }
}

/// The path as text, with the `.ember` extension put on when it has no
/// extension of the app's own.
pub fn with_project_extension(path: &Path) -> std::path::PathBuf {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some(PROJECT_EXTENSION) | Some(crate::document::DOCUMENT_EXTENSION) => path.to_path_buf(),
        _ => path.with_extension(PROJECT_EXTENSION),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    /// A project with something in every part of the file.
    fn filled() -> Project {
        let mut document = presets::plume_document();
        document.name = "ember-check".to_string();
        document.timeline.set_key("sim.buoyancy", 0, 1.25);
        document.timeline.set_key("sim.buoyancy", 30, 3.5);
        document.add_variation(11);
        document.add_variation(23);
        document.description = "a test scene".to_string();
        document.tags = vec!["fire".to_string(), "test".to_string()];
        document.camera.yaw = 1.1;
        document.camera.pitch = 0.2;
        document.camera.zoom = 1.4;
        let mut project = Project::new(document);
        project.render.pass = "velocity".to_string();
        project
            .render
            .pass_kinds
            .insert("velocity".to_string(), "motion-vector".to_string());
        project
            .render
            .pass_kinds
            .insert("density".to_string(), "data".to_string());
        project.render.yaw = 1.1;
        project.render.pitch = 0.2;
        project.render.zoom = 1.4;
        project.export.name = "check".to_string();
        project.export.format = "exr-layers".to_string();
        project.export.width = 320;
        project.export.height = 180;
        project.export.start = 4;
        project.export.end = 12;
        project.export.folder = "exports".to_string();
        project
            .keymap
            .insert("play_pause".to_string(), "Ctrl+Space".to_string());
        project.preferences.timeline_unit = TimelineUnit::Seconds;
        project.preferences.frame_rate = 30;
        project.preferences.autosave_interval = 12;
        project.preferences.autosave_folder = "recovery".to_string();
        project.preferences.default_project_folder = "shots".to_string();
        project.preferences.undo_depth = 250;
        project.preferences.ui_scale = 1.25;
        let mut older = presets::plume_document().graph;
        let sim = older.nodes()[0].id;
        older.set_position(sim, [10.0, 20.0]);
        let mut newer = older.clone();
        newer.set_position(sim, [30.0, 40.0]);
        project.history.undo = vec![older.clone(), newer.clone()];
        project.history.redo = vec![newer];
        project
    }

    #[test]
    fn a_project_round_trips_through_one_file() {
        let project = filled();
        let text = project.to_json().expect("json");
        assert!(text.contains("\"format\": \"ember-project\""));
        let back = Project::parse_json(&text).expect("read back");
        assert_eq!(back, project, "every part of the project survives");
        assert_eq!(back.saved_by, env!("CARGO_PKG_VERSION"));
        assert_eq!(back.version, PROJECT_VERSION);
        assert_eq!(back.document.variations.len(), 2);
        assert_eq!(back.timeline(), project.timeline());
        assert_eq!(
            back.render.pass_kinds.get("velocity").map(String::as_str),
            Some("motion-vector")
        );
        assert_eq!(back.export.format, "exr-layers");
        assert_eq!(
            back.keymap.get("play_pause").map(String::as_str),
            Some("Ctrl+Space")
        );
        assert_eq!(back.preferences, project.preferences);
        assert_eq!(back.history, project.history);
        assert_eq!(back.history.undo.len(), 2);
        assert_eq!(back.history.redo.len(), 1);
        assert!(!back.is_newer());
    }

    #[test]
    fn the_history_keeps_the_newest_steps_up_to_the_undo_depth() {
        let mut project = filled();
        project.preferences.undo_depth = 3;
        let base = presets::plume_document().graph;
        let sim = base.nodes()[0].id;
        project.history.undo = (0..6)
            .map(|step| {
                let mut graph = base.clone();
                graph.set_position(sim, [step as f32 * 10.0, 0.0]);
                graph
            })
            .collect();
        project.history.redo = (0..5)
            .map(|step| {
                let mut graph = base.clone();
                graph.set_position(sim, [step as f32 * 5.0, 100.0]);
                graph
            })
            .collect();
        let text = project.to_json().expect("json");
        let back = Project::parse_json(&text).expect("read back");
        assert_eq!(back.history.undo.len(), 3);
        assert_eq!(back.history.redo.len(), 3);
        // The oldest steps go first; the newest step stays on top.
        assert_eq!(
            back.history.undo[2].node(sim).unwrap().position,
            Some([50.0, 0.0])
        );
        assert_eq!(
            back.history.redo[2].node(sim).unwrap().position,
            Some([20.0, 100.0])
        );
    }

    #[test]
    fn a_version_4_file_loads_with_an_empty_history() {
        let text = format!(
            "{{\"format\":\"{PROJECT_FORMAT}\",\"version\":4,\"document\":{{\"name\":\"old\"}}}}"
        );
        let project = Project::parse_json(&text).expect("a v4 file loads");
        assert_eq!(project.version, PROJECT_VERSION);
        assert!(project.history.is_empty());
    }

    #[test]
    fn the_history_round_trips_through_disk() {
        let project = filled();
        let dir = std::env::temp_dir().join(format!("openember-history-{}", std::process::id()));
        let path = with_project_extension(&dir.join("history"));
        project.save(&path).expect("save");
        let back = Project::load(&path).expect("load");
        assert_eq!(back.history, project.history);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_project_survives_a_trip_through_disk() {
        let dir = std::env::temp_dir().join(format!("openember-project-{}", std::process::id()));
        let path = with_project_extension(&dir.join("check"));
        assert_eq!(path.extension().and_then(|ext| ext.to_str()), Some("ember"));
        let project = filled();
        project.save(&path).expect("save");
        let back = Project::load(&path).expect("load");
        assert_eq!(back, project);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The oldest save in the wild: a small document with only a few fields.
    #[test]
    fn an_old_small_file_loads_with_defaults() {
        let old = r#"{
  "version": 1,
  "name": "old candle",
  "graph": {
    "nodes": [],
    "links": []
  }
}"#;
        let project = Project::parse_json(old).expect("an old file loads");
        assert_eq!(project.document.name, "old candle");
        assert_eq!(project.format, PROJECT_FORMAT);
        assert_eq!(project.version, PROJECT_VERSION);
        assert_eq!(project.render, ProjectRender::default());
        assert_eq!(project.export, ProjectExport::default());
        assert!(project.keymap.is_empty());
        assert_eq!(project.preferences, Preferences::default());
        assert!(project.document.variations.is_empty());
        assert_eq!(project.document.timeline, Timeline::default());
    }

    #[test]
    fn a_file_from_a_newer_build_says_so_in_one_line() {
        let text = format!(
            "{{\"format\":\"{PROJECT_FORMAT}\",\"version\":99,\"document\":{{\"name\":\"future\"}}}}"
        );
        let error = Project::parse_json(&text).expect_err("a newer file is not read");
        let line = error.to_string();
        assert!(
            line.contains("99") && line.to_lowercase().contains("version"),
            "one plain line: {line}"
        );
    }

    #[test]
    fn a_bare_document_is_told_apart_from_a_project() {
        let document = presets::jet_engine_document();
        let text = document.to_json().expect("json");
        let project = Project::parse_json(&text).expect("read");
        assert_eq!(project.document, Document::parse_json(&text).expect("read"));
        assert_eq!(project.render.pass, "beauty");
    }

    #[test]
    fn a_path_without_an_extension_gets_the_project_one() {
        assert_eq!(
            with_project_extension(Path::new("scenes/fire")),
            Path::new("scenes/fire.ember")
        );
        assert_eq!(
            with_project_extension(Path::new("scenes/fire.ember")),
            Path::new("scenes/fire.ember")
        );
        assert_eq!(
            with_project_extension(Path::new("scenes/fire.oeg")),
            Path::new("scenes/fire.oeg")
        );
    }
}
