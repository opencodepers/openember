//! The library window's state: presets, filters, favourites and thumbnails.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use egui::{ColorImage, TextureHandle, TextureOptions};
use openember_library::{Filter, Library, PresetInfo, Settings};

use crate::library_thumbs::{Thumb, Worker};
use crate::save_preset::SaveDialog;

/// Everything the library window keeps between frames.
pub struct LibraryState {
    /// True while the window is shown.
    pub open: bool,
    /// The presets, built in and saved.
    pub library: Library,
    /// Favourites, use counts and recents.
    pub settings: Settings,
    /// Folder that holds saved presets.
    pub folder: PathBuf,
    /// Search, tag, size, kind and sort choices.
    pub filter: Filter,
    /// Every tag in the library, for the chips.
    pub tags: Vec<String>,
    /// Thumbnails by cache key.
    pub thumbs: HashMap<String, TextureHandle>,
    /// Cache key of each preset id.
    pub keys: HashMap<String, String>,
    /// Keys already sent to the worker.
    pub requested: HashSet<String>,
    /// The render thread, started on first use.
    pub worker: Option<Worker>,
    /// Id of the preset that is open now.
    pub open_preset: Option<String>,
    /// The save-as-preset dialog.
    pub save: SaveDialog,
    /// A short note under the toolbar.
    pub message: Option<String>,
}

impl Default for LibraryState {
    fn default() -> Self {
        let folder = openember_library::presets_folder();
        let settings = Settings::load(&openember_library::settings_path());
        let library = Library::load(&folder, &settings);
        let tags = library.all_tags();
        Self {
            open: std::env::var("OPENEMBER_LIBRARY").is_ok(),
            library,
            settings,
            folder,
            filter: Filter {
                // A capture can open the library on one search.
                query: std::env::var("OPENEMBER_LIBRARY_SEARCH").unwrap_or_default(),
                ..Filter::default()
            },
            tags,
            thumbs: HashMap::new(),
            keys: HashMap::new(),
            requested: HashSet::new(),
            worker: None,
            open_preset: None,
            save: SaveDialog::default(),
            message: None,
        }
    }
}

impl LibraryState {
    /// The presets that pass the current filter, in the chosen order.
    pub fn presets(&self) -> Vec<PresetInfo> {
        self.library.filtered(&self.filter)
    }

    /// Folder that holds the shipped sample scenes. The tests read it.
    #[cfg(test)]
    pub fn samples_folder() -> PathBuf {
        crate::mesh_root::repo_root().join("assets/samples")
    }

    /// Reads the folder again, after a save or an outside change.
    pub fn reload(&mut self) {
        self.library = Library::load(&self.folder, &self.settings);
        self.tags = self.library.all_tags();
        self.keys.clear();
        self.requested.clear();
    }

    /// Writes the settings file, ignoring a failure but saying so.
    pub fn save_settings(&mut self) {
        if let Err(error) = self.settings.save(&openember_library::settings_path()) {
            self.message = Some(format!("cannot save settings: {error}"));
        }
    }

    /// The document of a preset, ready to open.
    pub fn document(&self, id: &str) -> Result<openember_graph::Document, String> {
        self.library.document(id)
    }

    /// The thumbnail of a preset, when it is ready.
    pub fn texture(&self, id: &str) -> Option<&TextureHandle> {
        self.keys.get(id).and_then(|key| self.thumbs.get(key))
    }

    /// Marks a preset as open and remembers it in the recents.
    pub fn mark_open(&mut self, id: &str) {
        self.open_preset = Some(id.to_string());
        self.settings.bump_use(id);
        if let Some(preset) = self.library.presets.iter().find(|preset| preset.id == id) {
            let path = preset
                .path
                .clone()
                .unwrap_or_else(|| self.folder.join(format!("{}.oeg", preset.id)));
            self.settings.touch_recent(&path, &preset.title);
        }
        self.save_settings();
    }

    /// Flips the star of a preset and saves it.
    pub fn toggle_favourite(&mut self, id: &str) {
        self.settings.toggle_favourite(id);
        self.save_settings();
        self.reload();
    }

    /// Takes finished thumbnails from the worker and makes textures of them.
    pub fn poll(&mut self, context: &egui::Context) {
        let Some(worker) = &self.worker else {
            return;
        };
        let finished = worker.poll();
        for Thumb {
            key,
            width,
            height,
            rgba,
        } in finished
        {
            let image =
                ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
            let texture = context.load_texture(&key, image, TextureOptions::LINEAR);
            self.thumbs.insert(key, texture);
        }
    }

    /// Loads cached thumbnails and asks the worker for the rest, in catalogue
    /// order, so the grid fills from the top left. The worker starts only when
    /// there is something to render, and one device serves the whole batch.
    pub fn prepare(&mut self, context: &egui::Context) {
        let ids: Vec<String> = self.presets().into_iter().map(|preset| preset.id).collect();
        let mut jobs: Vec<(String, openember_graph::Document)> = Vec::new();
        for id in ids {
            if self.keys.contains_key(&id) {
                continue;
            }
            let Ok(document) = self.library.document(&id) else {
                continue;
            };
            let key = openember_library::thumbnail_key(&document);
            self.keys.insert(id.clone(), key.clone());
            if self.thumbs.contains_key(&key) || self.requested.contains(&key) {
                continue;
            }
            let path = openember_library::thumbnail_path(&key);
            if let Some((rgba, width, height)) = crate::library_thumbs::read_cached(&path) {
                let image =
                    ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
                let texture = context.load_texture(&key, image, TextureOptions::LINEAR);
                self.thumbs.insert(key, texture);
                continue;
            }
            self.requested.insert(key.clone());
            jobs.push((key, document));
        }
        if jobs.is_empty() {
            return;
        }
        if self.worker.is_none() {
            self.worker = Some(Worker::spawn());
        }
        if let Some(worker) = &self.worker {
            for (key, document) in jobs {
                worker.queue(key, document);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_folder_holds_every_shipped_scene() {
        let folder = LibraryState::samples_folder();
        assert!(folder.is_dir(), "{} is missing", folder.display());
        for sample in &openember_graph::presets::SAMPLE_SCENES {
            let path = folder.join(sample.file);
            assert!(path.is_file(), "{} is missing", path.display());
            let project = openember_graph::Project::load(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", sample.file));
            assert_eq!(
                project.document.name,
                sample.file.trim_end_matches(".ember")
            );
        }
    }
}
