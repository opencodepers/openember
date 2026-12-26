//! The library: the shipped catalogue plus the preset folder.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use openember_graph::Project;
use openember_graph::document::Document;
use openember_graph::presets;

use crate::meta::{Filter, PresetInfo};
use crate::save::duplicate_title;
use crate::search::{matches, sort};
use crate::settings::Settings;

/// The shipped catalogue plus the preset folder.
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// Every preset, in no particular order.
    pub presets: Vec<PresetInfo>,
    /// The folder user presets are read from.
    pub folder: PathBuf,
}

/// The extension of a preset file this build writes.
const PRESET_EXTENSION: &str = openember_graph::PROJECT_EXTENSION;

/// The extension of a preset file the older build wrote.
const OLD_PRESET_EXTENSION: &str = "oeg";

impl Library {
    /// Reads the catalogue and every preset file under `folder`.
    pub fn load(folder: &Path, settings: &Settings) -> Self {
        let mut presets: Vec<PresetInfo> = presets::catalogue()
            .iter()
            .map(|meta| PresetInfo {
                id: meta.name.to_string(),
                title: meta.title.to_string(),
                description: meta.description.to_string(),
                tags: meta.tags.iter().map(|tag| tag.to_string()).collect(),
                resolution: meta.resolution,
                frames: meta.frames,
                builtin: true,
                example: false,
                path: None,
                folder: String::new(),
                favourite: settings.is_favourite(meta.name),
                uses: settings.uses_of(meta.name),
                modified: 0,
            })
            .collect();
        presets.extend(read_folder(folder, settings));
        read_shipped_examples(settings, &mut presets);
        Self {
            presets,
            folder: folder.to_path_buf(),
        }
    }

    /// The presets that pass the filter, in the chosen order.
    pub fn filtered(&self, filter: &Filter) -> Vec<PresetInfo> {
        let mut list: Vec<PresetInfo> = self
            .presets
            .iter()
            .filter(|preset| matches(preset, filter))
            .cloned()
            .collect();
        sort(&mut list, filter.sort);
        list
    }

    /// The document of one preset.
    pub fn document(&self, id: &str) -> Result<Document, String> {
        let saved = self
            .presets
            .iter()
            .find(|preset| preset.id == id)
            .and_then(|preset| preset.path.clone());
        if let Some(path) = saved {
            let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
            // A preset file is a project file now, and the older `.oeg` file
            // was the bare document. One call reads both.
            return Project::parse_json(&text)
                .map(|project| project.document)
                .map_err(|error| error.to_string());
        }
        presets::graph_preset(id).ok_or_else(|| format!("unknown preset {id}"))
    }

    /// Finds one preset by id, title or file stem, ignoring case. The CLI and
    /// MCP use this so `preset load` names the same card the library shows.
    pub fn find_by_name(&self, name: &str) -> Option<&PresetInfo> {
        let wanted = name.trim();
        if wanted.is_empty() {
            return None;
        }
        let lower = wanted.to_lowercase();
        let slug = crate::save::slug(wanted);
        self.presets
            .iter()
            .find(|preset| preset.id.eq_ignore_ascii_case(wanted))
            .or_else(|| {
                self.presets
                    .iter()
                    .find(|preset| preset.title.eq_ignore_ascii_case(wanted))
            })
            .or_else(|| {
                self.presets.iter().find(|preset| {
                    let stem = preset.id.rsplit(':').next().unwrap_or(&preset.id);
                    stem.eq_ignore_ascii_case(&lower)
                        || stem.eq_ignore_ascii_case(&slug)
                        || crate::save::slug(&preset.title) == slug
                })
            })
    }

    /// The document of a preset named by id, title or file stem.
    pub fn document_by_name(&self, name: &str) -> Result<(PresetInfo, Document), String> {
        let preset = self
            .find_by_name(name)
            .ok_or_else(|| format!("unknown preset {name}"))?;
        let document = self.document(&preset.id)?;
        Ok((preset.clone(), document))
    }

    /// Every tag in the library, sorted, without repeats.
    pub fn all_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self
            .presets
            .iter()
            .flat_map(|preset| preset.tags.iter().cloned())
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }

    /// Every solver size in the library, sorted.
    pub fn all_sizes(&self) -> Vec<u32> {
        let mut sizes: Vec<u32> = self
            .presets
            .iter()
            .map(|preset| preset.resolution)
            .collect();
        sizes.sort_unstable();
        sizes.dedup();
        sizes
    }

    /// A title that no preset uses yet, for a copy.
    pub fn duplicate_title(&self, title: &str) -> String {
        let titles: Vec<String> = self
            .presets
            .iter()
            .map(|preset| preset.title.clone())
            .collect();
        duplicate_title(title, &titles)
    }

    /// True when a preset with this title is already in the library.
    pub fn has_title(&self, title: &str) -> bool {
        self.presets
            .iter()
            .any(|preset| preset.title.eq_ignore_ascii_case(title))
    }
}

/// Reads every preset file under a folder, and under its sub-folders. A
/// broken file is skipped, so one bad save never hides the rest.
fn read_folder(folder: &Path, settings: &Settings) -> Vec<PresetInfo> {
    let mut found = Vec::new();
    read_into(folder, folder, 0, settings, &mut found);
    found
}

/// True for a preset file: `.ember` now, `.oeg` from the older build.
fn is_preset_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some(PRESET_EXTENSION) | Some(OLD_PRESET_EXTENSION)
    )
}

/// Walks one folder, then the folders inside it, up to three levels deep.
fn read_into(
    root: &Path,
    folder: &Path,
    depth: u8,
    settings: &Settings,
    found: &mut Vec<PresetInfo>,
) {
    if depth > 2 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            read_into(root, &path, depth + 1, settings, found);
            continue;
        }
        if !is_preset_file(&path) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut document) = Project::parse_json(&text).map(|project| project.document) else {
            continue;
        };
        // The folder the file sits in, named from the presets folder down.
        let folder_name = path
            .parent()
            .and_then(|parent| parent.strip_prefix(root).ok())
            .map(|relative| relative.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let id = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("preset")
            .to_string();
        let modified = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|age| age.as_secs())
            .unwrap_or(0);
        found.push(PresetInfo {
            id: id.clone(),
            title: document.name.clone(),
            description: document.description.clone(),
            tags: document.tags.clone(),
            resolution: {
                let root = crate::mesh_root::root_for(Some(path.as_path()));
                crate::mesh_root::compile(&mut document, &root)
                    .map(|compiled| compiled.resolution)
                    .unwrap_or(128)
            },
            frames: document.timeline.frame_count(),
            builtin: false,
            example: false,
            path: Some(path),
            folder: folder_name,
            favourite: settings.is_favourite(&id),
            uses: settings.uses_of(&id),
            modified,
        });
    }
}

/// Reads the shipped example files: `assets/samples/*.ember` and everything
/// under `assets/examples/`. The files are the source of truth; their names,
/// descriptions and tags are read from them, with the sample list providing
/// the short line for a sample whose file has no description yet.
fn read_shipped_examples(settings: &Settings, found: &mut Vec<PresetInfo>) {
    let root = crate::mesh_root::repo_root();
    let mut seen = std::collections::HashSet::new();
    for (folder, prefix, label) in [
        (root.join("assets/samples"), "sample", "samples"),
        (root.join("assets/examples"), "example", "examples"),
    ] {
        read_example_tree(
            &folder, &folder, prefix, label, 0, settings, &mut seen, found,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn read_example_tree(
    root: &Path,
    folder: &Path,
    prefix: &str,
    label: &str,
    depth: u8,
    settings: &Settings,
    seen: &mut std::collections::HashSet<String>,
    found: &mut Vec<PresetInfo>,
) {
    if depth > 2 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            read_example_tree(root, &path, prefix, label, depth + 1, settings, seen, found);
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some(PRESET_EXTENSION) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(project) = Project::parse_json(&text) else {
            continue;
        };
        let document = project.document;
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("example");
        let relative_folder = path
            .parent()
            .and_then(|parent| parent.strip_prefix(root).ok())
            .map(|relative| relative.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let mut id = format!("{prefix}:{stem}");
        if !relative_folder.is_empty() {
            id = format!("{prefix}:{relative_folder}/{stem}");
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        let sample = (prefix == "sample")
            .then(|| {
                path.file_name()
                    .and_then(|name| openember_graph::presets::sample(&name.to_string_lossy()))
            })
            .flatten();
        let title = match sample {
            Some(sample) => sample.title.to_string(),
            None => humanise(stem),
        };
        let description = match sample {
            Some(sample) if !sample.description.is_empty() => sample.description.to_string(),
            _ if !document.description.trim().is_empty() => document.description.clone(),
            _ => format!("Shipped example scene: {title}."),
        };
        let mut tags: Vec<String> = document.tags.clone();
        if tags.is_empty() {
            tags.push("example".to_string());
        }
        let resolution = document
            .graph
            .simulation_settings()
            .map(|(cells, _)| cells)
            .unwrap_or(128);
        let modified = std::fs::metadata(&path)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|age| age.as_secs())
            .unwrap_or(0);
        let folder_name = if relative_folder.is_empty() {
            label.to_string()
        } else {
            format!("{label}/{relative_folder}")
        };
        found.push(PresetInfo {
            id: id.clone(),
            title,
            description,
            tags,
            resolution,
            frames: document.timeline.frame_count(),
            builtin: false,
            example: true,
            path: Some(path),
            folder: folder_name,
            favourite: settings.is_favourite(&id),
            uses: settings.uses_of(&id),
            modified,
        });
    }
}

/// `campfire-night` -> `Campfire Night`.
fn humanise(stem: &str) -> String {
    stem.split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod example_tests {
    use super::*;

    #[test]
    fn the_library_lists_every_builtin_and_every_shipped_example() {
        let library = Library::load(
            &std::env::temp_dir().join("openember-no-presets"),
            &Settings::default(),
        );
        let builtin = library
            .presets
            .iter()
            .filter(|preset| preset.builtin)
            .count();
        let examples = library
            .presets
            .iter()
            .filter(|preset| preset.example)
            .count();
        assert_eq!(builtin, presets::CATALOGUE.len());
        assert!(
            examples >= 12,
            "samples and examples are listed: {examples}"
        );
        let sample = library
            .find_by_name("Campfire Night")
            .expect("sample by title");
        assert!(sample.example);
        assert!(sample.path.as_deref().is_some_and(|path| path.is_file()));
        let (_, document) = library
            .document_by_name("Campfire Night")
            .expect("document");
        assert_eq!(document.name, "campfire-night");
        let built = library.find_by_name("candle").expect("builtin by id");
        assert!(built.builtin);
        let filter = Filter {
            source: Some(crate::PresetSource::Example),
            ..Filter::default()
        };
        let examples = library.filtered(&filter);
        assert!(examples.iter().all(|preset| preset.example));
        let filter = Filter {
            source: Some(crate::PresetSource::Builtin),
            query: "candle".to_string(),
            ..Filter::default()
        };
        let hits = library.filtered(&filter);
        assert!(hits.iter().any(|preset| preset.id == "candle"));
    }
}
