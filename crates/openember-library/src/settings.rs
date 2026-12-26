//! The small settings file: favourites, use counts and recent files.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub use openember_graph::{Preferences, TimelineUnit};
use serde::{Deserialize, Serialize};

/// One recently opened scene.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentFile {
    /// Path on disk.
    pub path: PathBuf,
    /// Title shown in the list.
    pub title: String,
}

/// What the app remembers between runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Ids of the presets with a star.
    pub favourites: Vec<String>,
    /// How many times each preset was opened.
    pub uses: BTreeMap<String, u32>,
    /// The last opened scenes, newest first.
    pub recent: Vec<RecentFile>,
    /// Rebound shortcuts: command id to its key text, for example `undo` to
    /// `Ctrl+Z`. A command that is not here keeps its default key.
    pub keys: BTreeMap<String, String>,
    /// The panel splits of the window.
    pub splits: Splits,
    /// What the Scene view shows.
    pub view: ViewSettings,
    /// The editor preferences: timeline unit and rate, autosave, folders,
    /// undo depth and interface scale.
    pub preferences: Preferences,
    /// Command ids run from the palettes, newest first.
    pub recent_commands: Vec<String>,
}

/// The Scene view options: the toggles of its menu, the transform tool and the
/// render quality. The menu writes them and the renderer and the overlays read
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSettings {
    /// True when the density field is drawn.
    pub simulation: bool,
    /// True when the volume is drawn without lighting.
    pub unlit: bool,
    /// True when the simulation bounds are drawn as a wire cube.
    pub bounds: bool,
    /// True when the emitter shapes are drawn as wire shapes.
    pub shapes: bool,
    /// True when the particle puffs are drawn in the viewport.
    pub particles: bool,
    /// True when a camera backplate is drawn.
    pub backplates: bool,
    /// True when only the voxels that hold something are drawn.
    pub masking: bool,
    /// True when the transform handles are drawn.
    pub manipulators: bool,
    /// The transform tool: 0 move, 1 rotate, 2 scale.
    pub tool: u8,
    /// True when a dot marks every shape and force node.
    pub entity_icons: bool,
    /// True when the three axis dots are drawn in the corner.
    pub camera_gizmo: bool,
    /// True when the floor grid is drawn under the volume.
    pub grid: bool,
    /// Render quality: 0 low, 1 medium, 2 high.
    pub quality: u8,
    /// The EmberGen output picked for each render pass, indexed by the pass id:
    /// 0 combined, 1 motion vector, 2 six point, 3 data. `u8::MAX` means no
    /// choice yet, so the pass keeps its own default. The Render tab writes it,
    /// the viewport corner and the exporter read it.
    #[serde(default = "unset_pass_kinds", deserialize_with = "pass_kinds_from_seq")]
    pub pass_kinds: [u8; 11],
}

/// One slot per pass with no choice yet, also for a settings file written
/// before the Render tab had its dropdowns.
fn unset_pass_kinds() -> [u8; 11] {
    [u8::MAX; 11]
}

/// Reads an older settings file whose pass list is shorter, padding the rest
/// with no choice so every old file still loads.
fn pass_kinds_from_seq<'de, D>(deserializer: D) -> Result<[u8; 11], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values = Vec::<u8>::deserialize(deserializer)?;
    let mut out = [u8::MAX; 11];
    for (slot, value) in out.iter_mut().zip(values) {
        *slot = value;
    }
    Ok(out)
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            simulation: true,
            unlit: false,
            bounds: false,
            shapes: true,
            particles: true,
            backplates: false,
            masking: false,
            manipulators: true,
            tool: 0,
            entity_icons: true,
            camera_gizmo: true,
            grid: false,
            quality: 2,
            pass_kinds: unset_pass_kinds(),
        }
    }
}

/// The panel splits: how much of the window the panels take.
///
/// The two shares are fractions between 0 and 1. The timeline is a height in
/// logical points. A saved value out of range is clamped when the window reads
/// it, so a bad file never hides a panel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Splits {
    /// Share of the body width the node graph column takes.
    pub graph: f32,
    /// Share of the graph column height the node graph takes, the rest being
    /// the node info.
    pub top: f32,
    /// Height of the timeline editor in logical points.
    pub timeline: f32,
}

impl Default for Splits {
    fn default() -> Self {
        Self {
            graph: 0.36,
            top: 0.60,
            timeline: 220.0,
        }
    }
}

/// How many recent files are kept.
pub const RECENT_LIMIT: usize = 8;

/// The app data folder: `$XDG_DATA_HOME/openember` or `~/.local/share/openember`.
pub fn data_folder() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("openember");
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home).join(".local/share/openember")
}

/// The folder user presets are saved into.
pub fn presets_folder() -> PathBuf {
    data_folder().join("presets")
}

/// The settings file.
pub fn settings_path() -> PathBuf {
    data_folder().join("settings.json")
}

impl Settings {
    /// Reads the settings file, or gives the defaults when it is missing or
    /// unreadable. A broken file never stops the app.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the settings file, making its folder first.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        fs::write(path, text).map_err(|error| error.to_string())
    }

    /// Adds or removes a star.
    pub fn toggle_favourite(&mut self, id: &str) {
        if let Some(index) = self.favourites.iter().position(|entry| entry == id) {
            self.favourites.remove(index);
        } else {
            self.favourites.push(id.to_string());
        }
    }

    /// True when the preset has a star.
    pub fn is_favourite(&self, id: &str) -> bool {
        self.favourites.iter().any(|entry| entry == id)
    }

    /// Counts one more open of a preset.
    pub fn bump_use(&mut self, id: &str) {
        *self.uses.entry(id.to_string()).or_insert(0) += 1;
    }

    /// How many times a preset was opened.
    pub fn uses_of(&self, id: &str) -> u32 {
        self.uses.get(id).copied().unwrap_or(0)
    }

    /// Puts a command at the top of the recent command list, without repeats,
    /// and keeps the last eight.
    pub fn touch_command(&mut self, id: &str) {
        self.recent_commands.retain(|entry| entry != id);
        self.recent_commands.insert(0, id.to_string());
        self.recent_commands.truncate(8);
    }

    /// Puts a file at the top of the recent list, without repeats, and keeps
    /// the last [`RECENT_LIMIT`].
    pub fn touch_recent(&mut self, path: &Path, title: &str) {
        self.recent.retain(|entry| entry.path != path);
        self.recent.insert(
            0,
            RecentFile {
                path: path.to_path_buf(),
                title: title.to_string(),
            },
        );
        self.recent.truncate(RECENT_LIMIT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settings_file_without_the_pass_kinds_keeps_every_pass_default() {
        let settings: Settings =
            serde_json::from_str(r#"{"view":{"quality":1}}"#).expect("a settings file");
        assert_eq!(settings.view.quality, 1);
        assert_eq!(
            settings.view.pass_kinds,
            [u8::MAX; 11],
            "an older file holds no pass choice yet"
        );
        // The other rows still read from the file.
        assert!(
            settings.view.simulation,
            "the rest of the view keeps its defaults"
        );
    }

    #[test]
    fn preferences_round_trip_through_the_settings_file() {
        let mut settings = Settings::default();
        assert_eq!(settings.preferences, Preferences::default());
        settings.preferences.timeline_unit = TimelineUnit::Seconds;
        settings.preferences.frame_rate = 30;
        settings.preferences.autosave_interval = 12;
        settings.preferences.autosave_folder = "recovery".to_string();
        settings.preferences.default_project_folder = "shots".to_string();
        settings.preferences.undo_depth = 250;
        settings.preferences.ui_scale = 1.25;
        let path = std::env::temp_dir().join(format!(
            "openember-prefs-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).expect("write the settings file");
        let back = Settings::load(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.preferences, settings.preferences);
    }

    #[test]
    fn an_old_settings_file_without_preferences_keeps_the_defaults() {
        let settings: Settings =
            serde_json::from_str(r#"{"view":{"quality":1}}"#).expect("old file");
        assert_eq!(settings.preferences, Preferences::default());
        assert!(!settings.view.grid, "the floor grid starts off");
    }

    #[test]
    fn the_pass_kinds_of_a_settings_file_round_trip() {
        let mut settings = Settings::default();
        settings.view.pass_kinds[3] = 1;
        let text = serde_json::to_string(&settings).expect("write the settings");
        let back: Settings = serde_json::from_str(&text).expect("read them back");
        assert_eq!(
            back.view.pass_kinds[3], 1,
            "the motion vector choice survives"
        );
        assert_eq!(back.view.pass_kinds[0], u8::MAX, "the others stay unset");
    }
}
