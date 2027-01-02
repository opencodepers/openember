//! The project file: one `.ember` file for everything the window knows.
//!
//! [`openember_graph::Project`] holds the format; this module moves the live
//! state into it and back. The document carries the nodes, links, notes, the
//! timeline, the variations and the camera; this side adds the pass choice,
//! the output of each pass, the viewport and the export window.

use std::path::{Path, PathBuf};

use openember_graph::{Project, ProjectExport, ProjectHistory, ProjectRender};
use openember_io::export::{ExportSettings, Format};
use openember_render::Pass;

use crate::app::State;
use crate::pass_kind::{self, PassKind};

impl State {
    /// The project the window would save, ready to write.
    pub(crate) fn project(&self) -> Project {
        let preferences = self.library.settings.preferences.normalized();
        let (undo, redo) = self.canvas.history();
        let mut document = self.document.clone();
        document.overrides = crate::node_details::to_document(&self.row_overrides);
        document.pinned_values = self.tracker.pinned_values();
        Project {
            document,
            render: ProjectRender {
                pass: self.pass.name().to_string(),
                pass_kinds: pass_kind::export_map(&self.library.settings.view),
                yaw: self.ui.yaw,
                pitch: self.ui.pitch,
                zoom: self.ui.zoom,
            },
            export: export_to_file(self.export.settings()),
            keymap: self.keys.to_map(),
            history: ProjectHistory { undo, redo }.trimmed(preferences.undo_depth as usize),
            preferences,
            ..Project::default()
        }
    }

    /// Writes the project to `path`, with the `.ember` extension put on.
    /// Returns one line for the status bar.
    pub(crate) fn save_project(&mut self, path: &Path) -> Result<String, String> {
        let path = openember_graph::project::with_project_extension(path);
        let project = self.project();
        project.save(&path).map_err(|error| error.to_string())?;
        let bytes = std::fs::metadata(&path)
            .map(|meta| meta.len())
            .unwrap_or_default();
        self.document_path = Some(path.clone());
        self.menu.set_project(path.display().to_string());
        self.ui.scene_label = Some(self.document.name.clone());
        Ok(format!("saved {} ({bytes} bytes)", path.display()))
    }

    /// Reads a project and puts every part of it back in the window.
    pub(crate) fn open_project(&mut self, path: PathBuf) -> Result<String, String> {
        let project = Project::load(&path).map_err(|error| error.to_string())?;
        self.open_document(project.document.clone())?;
        for (name, kind) in &project.render.pass_kinds {
            if let Some(kind) = PassKind::from_name(kind) {
                pass_kind::set_kind(&mut self.library.settings.view, name, kind);
            }
        }
        self.pass = Pass::from_name(&project.render.pass).unwrap_or_default();
        self.ui.yaw = project.render.yaw;
        self.ui.pitch = project.render.pitch;
        self.ui.zoom = project.render.zoom;
        self.export.set_settings(export_from_file(&project.export));
        // A project keeps its own keymap and preferences, so two users can
        // keep different maps. An older project has no keymap entries and
        // keeps the current map; its preferences take the EmberGen defaults.
        if !project.keymap.is_empty() {
            self.keys = crate::shortcuts::KeyMap::from_settings(&project.keymap);
            self.library.settings.keys = self.keys.to_settings();
        }
        self.library.settings.preferences = project.preferences.normalized();
        self.library.save_settings();
        self.apply_preferences();
        // The history comes back after the preferences set the undo depth.
        // `open_document` cleared the old history, so nothing leaks across
        // projects.
        self.canvas.set_history_for(
            &self.document,
            project.history.undo.clone(),
            project.history.redo.clone(),
        );
        self.document_path = Some(path.clone());
        self.menu.set_project(path.display().to_string());
        let variations = self.document.variations.len();
        Ok(format!(
            "opened {} ({} variation(s))",
            path.display(),
            variations
        ))
    }

    /// Opens a `.ember` project, a `.json` project or a legacy `.json` scene.
    /// Detection is by what the file holds, not by its name alone. The file is
    /// put into the recent list with its own kind.
    pub(crate) fn open_any_path(&mut self, path: &std::path::Path) -> Result<String, String> {
        let kind = if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            "scene"
        } else {
            "project"
        };
        let title = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("untitled")
            .to_string();
        let result = match self.open_project(path.to_path_buf()) {
            Ok(line) => Ok(line),
            Err(project_error) => match openember_io::load_scene(path) {
                Ok(scene) => {
                    self.document_path = Some(path.to_path_buf());
                    self.ui.scene_label = Some(scene.preset.clone());
                    self.document.name = title.clone();
                    self.apply_scene(scene)?;
                    self.canvas.clear_history();
                    Ok(format!("opened {}", path.display()))
                }
                Err(scene_error) => Err(format!("{project_error}; {scene_error}")),
            },
        };
        if result.is_ok() {
            self.recents.touch(path, &title, kind);
            self.save_recents();
        }
        result
    }

    /// Writes the recent list beside the settings file.
    pub(crate) fn save_recents(&mut self) {
        if let Err(error) = self.recents.save(&openember_library::recents_path()) {
            self.menu.message = Some(format!("cannot save the recent list: {error}"));
        }
    }

    /// Does what the Project manager window asked for.
    pub(crate) fn apply_manager_action(&mut self, action: crate::project_manager::Action) {
        use crate::project_manager::Action;
        let folder = self
            .library
            .settings
            .preferences
            .default_project_folder
            .clone();
        let result = match action {
            Action::OpenProject(path) => self.open_any_path(&path),
            Action::OpenDialog => {
                self.menu
                    .open_in(crate::app::DialogKind::OpenProject, &folder);
                Ok("open project".to_string())
            }
            Action::NewProject => self.new_project(),
            Action::Save => match self.document_path.clone() {
                Some(path) => match self.save_project(&path) {
                    Ok(line) => {
                        self.touch_document(&path);
                        Ok(line)
                    }
                    Err(error) => Err(error),
                },
                None => {
                    self.menu
                        .open_in(crate::app::DialogKind::SaveProject, &folder);
                    Ok("save project".to_string())
                }
            },
            Action::SaveAs => {
                self.menu
                    .open_in(crate::app::DialogKind::SaveProject, &folder);
                Ok("save project as".to_string())
            }
            Action::Rename { path, title } => match openember_library::rename_file(&path, &title) {
                Ok(new_path) => {
                    if self.document_path.as_deref() == Some(path.as_path()) {
                        self.document_path = Some(new_path.clone());
                        self.document.name = title.trim().to_string();
                        self.ui.scene_label = Some(self.document.name.clone());
                    }
                    let kind = self.recents_kind(&new_path);
                    self.recents.remove(&path);
                    self.recents.touch(&new_path, title.trim(), kind);
                    self.save_recents();
                    Ok(format!("renamed to {}", new_path.display()))
                }
                Err(error) => Err(error),
            },
            Action::Duplicate(path) => match openember_library::duplicate_file(&path) {
                Ok((copy, title)) => {
                    let kind = self.recents_kind(&copy);
                    self.recents.touch(&copy, &title, kind);
                    self.save_recents();
                    Ok(format!("duplicated to {}", copy.display()))
                }
                Err(error) => Err(error),
            },
            Action::Delete(path) => match openember_library::delete_file(&path) {
                Ok(()) => {
                    self.recents.remove(&path);
                    self.save_recents();
                    if self.document_path.as_deref() == Some(path.as_path()) {
                        self.document_path = None;
                        self.ui.scene_label = None;
                    }
                    Ok(format!("deleted {}", path.display()))
                }
                Err(error) => Err(error),
            },
            Action::RemoveRecent(path) => {
                let removed = self.recents.remove(&path);
                self.save_recents();
                Ok(if removed {
                    format!("removed {} from the recent list", path.display())
                } else {
                    "nothing to remove".to_string()
                })
            }
        };
        self.menu.message = Some(match result {
            Ok(line) => line,
            Err(error) => error,
        });
    }

    /// `scene` for a `.json` file, `project` for a `.ember` file.
    fn recents_kind(&self, path: &std::path::Path) -> &'static str {
        if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            "scene"
        } else {
            "project"
        }
    }

    /// Puts the saved document at the top of the recent list.
    fn touch_document(&mut self, path: &std::path::Path) {
        let kind = self.recents_kind(path);
        self.recents.touch(path, &self.document.name, kind);
        self.save_recents();
    }

    /// Starts a new project from the plume, with no file behind it.
    pub(crate) fn new_project(&mut self) -> Result<String, String> {
        self.open_document(openember_graph::presets::plume_document())?;
        self.document.name = "untitled".to_string();
        self.ui.scene_label = Some(self.document.name.clone());
        self.document_path = None;
        self.menu.set_project("untitled");
        Ok("new project".to_string())
    }
}

/// The export window as the plain fields of the file.
pub(crate) fn export_to_file(settings: &ExportSettings) -> ProjectExport {
    ProjectExport {
        name: settings.name.clone(),
        folder: settings.folder.display().to_string(),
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
        bit_depth: settings.bit_depth,
        vdb_compression: settings.vdb_compression.name().to_string(),
        vdb_background: settings.vdb_background,
        vdb_fields: settings
            .vdb_fields
            .iter()
            .map(|field| field.name().to_string())
            .collect(),
        vdb_unit_scale: settings.vdb_unit_scale,
        vdb_up_axis: settings.vdb_up_axis.name().to_string(),
        aovs: settings.aovs.clone(),
    }
}

/// The export window settings from the fields of a file.
pub(crate) fn export_from_file(file: &ProjectExport) -> ExportSettings {
    ExportSettings {
        name: file.name.clone(),
        start: file.start,
        end: file.end,
        step: file.step.max(1),
        width: file.width.max(1),
        height: file.height.max(1),
        pass: file.pass.clone(),
        quality: file.quality.clone(),
        fps: file.fps.max(1),
        format: Format::from_name(&file.format).unwrap_or_default(),
        pattern: file.pattern.clone(),
        folder: PathBuf::from(&file.folder),
        columns: file.columns.max(1),
        rows: file.rows.max(1),
        fit_subject: file.fit_subject,
        bit_depth: file.bit_depth,
        vdb_compression: openember_io::VdbCompression::from_name(&file.vdb_compression)
            .unwrap_or_default(),
        vdb_background: file.vdb_background,
        vdb_fields: openember_io::canonical_fields(
            &file
                .vdb_fields
                .iter()
                .filter_map(|name| openember_io::VdbField::from_name(name))
                .collect::<Vec<_>>(),
        ),
        vdb_unit_scale: file.vdb_unit_scale,
        vdb_up_axis: openember_io::VdbUpAxis::from_name(&file.vdb_up_axis).unwrap_or_default(),
        aovs: file.aovs.clone(),
        pass_kinds: std::collections::BTreeMap::new(),
        // The ticked extra grids belong to the run, not to the file.
        extra_grids: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_library::settings::ViewSettings;

    #[test]
    fn the_export_window_round_trips_through_the_file() {
        let mut settings = ExportSettings {
            name: "ember_check".to_string(),
            folder: "assets/exports".into(),
            start: 3,
            end: 19,
            step: 2,
            width: 320,
            height: 180,
            pass: "velocity".to_string(),
            quality: "low".to_string(),
            fps: 48,
            format: Format::ExrLayers,
            pattern: "{name}.{frame}.{ext}".to_string(),
            columns: 5,
            rows: 2,
            fit_subject: true,
            bit_depth: 16,
            vdb_compression: openember_io::VdbCompression::Zip,
            vdb_background: 0.5,
            aovs: vec!["density".to_string(), "six-point".to_string()],
            ..Default::default()
        };
        // The output of each pass is the render part of the file, so the export
        // window carries only its own fields.
        settings
            .pass_kinds
            .insert("velocity".to_string(), "motion-vector".to_string());
        let file = export_to_file(&settings);
        let mut back = export_from_file(&file);
        assert_eq!(back.pass_kinds, Default::default());
        back.pass_kinds = settings.pass_kinds.clone();
        assert_eq!(back, settings);
        assert_eq!(back.format, Format::ExrLayers);
        assert_eq!(back.vdb_compression, openember_io::VdbCompression::Zip);
        assert!((back.vdb_background - 0.5).abs() < 1.0e-6);
        assert_eq!(back.aovs, ["density", "six-point"]);
        assert_eq!(back.frames(), 9, "frames 3, 5, 7, 9, 11, 13, 15, 17, 19");
    }

    #[test]
    fn vdb_fields_round_trip_and_old_projects_default_to_all_five() {
        let mut settings = ExportSettings {
            format: Format::Vdb,
            folder: "out".into(),
            vdb_fields: vec![
                openember_io::VdbField::Density,
                openember_io::VdbField::Fuel,
            ],
            vdb_unit_scale: 0.01,
            vdb_up_axis: openember_io::VdbUpAxis::Z,
            ..Default::default()
        };
        let file = export_to_file(&settings);
        assert_eq!(file.vdb_fields, ["density", "fuel"]);
        assert_eq!(file.vdb_unit_scale, 0.01);
        assert_eq!(file.vdb_up_axis, "z");
        assert_eq!(export_from_file(&file).vdb_fields, settings.vdb_fields);
        assert_eq!(export_from_file(&file).vdb_unit_scale, 0.01);
        assert_eq!(
            export_from_file(&file).vdb_up_axis,
            openember_io::VdbUpAxis::Z
        );

        // A project saved before v0.49 has no vdb_fields row: all five grids.
        let old = ProjectExport::default();
        let mut json = serde_json::to_value(&old).expect("project export JSON");
        json.as_object_mut().unwrap().remove("vdb_fields");
        json.as_object_mut().unwrap().remove("vdb_unit_scale");
        json.as_object_mut().unwrap().remove("vdb_up_axis");
        let parsed: ProjectExport = serde_json::from_value(json).expect("old file");
        assert_eq!(
            parsed.vdb_fields,
            ["density", "temperature", "fuel", "age", "velocity"]
        );
        assert_eq!(parsed.vdb_unit_scale, 1.0);
        assert_eq!(parsed.vdb_up_axis, "y");
        // An empty field list stays empty and is refused by validation.
        settings.vdb_fields.clear();
        let empty = export_from_file(&export_to_file(&settings));
        assert!(empty.vdb_fields.is_empty());
        assert!(empty.validate().is_err());
    }

    #[test]
    fn an_unknown_format_falls_back_to_the_default() {
        let file = ProjectExport {
            format: "not-a-format".to_string(),
            ..Default::default()
        };
        assert_eq!(export_from_file(&file).format, Format::default());
    }

    #[test]
    fn the_pass_kinds_of_the_view_are_what_the_file_keeps() {
        let mut view = ViewSettings::default();
        pass_kind::set_kind(&mut view, "velocity", PassKind::MotionVector);
        pass_kind::set_kind(&mut view, "density", PassKind::Data);
        let kinds = pass_kind::export_map(&view);
        assert_eq!(
            kinds.get("velocity").map(String::as_str),
            Some("motion-vector")
        );
        assert_eq!(kinds.get("density").map(String::as_str), Some("data"));
        let count = kinds.len();
        let project = Project {
            render: ProjectRender {
                pass_kinds: kinds,
                ..ProjectRender::default()
            },
            ..Project::default()
        };
        let text = project.to_json().expect("json");
        let back = Project::parse_json(&text).expect("read back");
        assert_eq!(back.render.pass_kinds, project.render.pass_kinds);
        // Every pass is named, so the file keeps the whole map.
        assert_eq!(back.render.pass_kinds.len(), count);
        assert!(count >= 2);
    }

    #[test]
    fn every_pass_kind_choice_survives_save_load_and_reopen() {
        let mut view = ViewSettings::default();
        let choices = [
            ("beauty", PassKind::Data),
            ("velocity", PassKind::SixPoint),
            ("density", PassKind::MotionVector),
            ("pressure", PassKind::Combined),
        ];
        for (name, kind) in choices {
            pass_kind::set_kind(&mut view, name, kind);
        }
        let project = Project {
            render: ProjectRender {
                pass_kinds: pass_kind::export_map(&view),
                ..ProjectRender::default()
            },
            ..Project::default()
        };
        let path = std::env::temp_dir().join(format!(
            "openember-pass-kinds-{}-{}.ember",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        project.save(&path).expect("saves");
        let back = Project::load(&path).expect("loads");
        let _ = std::fs::remove_file(&path);
        // Reopen puts each saved choice into a fresh view.
        let mut reopened = ViewSettings::default();
        for (name, kind) in &back.render.pass_kinds {
            if let Some(kind) = PassKind::from_name(kind) {
                pass_kind::set_kind(&mut reopened, name, kind);
            }
        }
        for (name, kind) in choices {
            assert_eq!(
                pass_kind::kind_for(&reopened, name),
                kind,
                "{name} choice after save, load and reopen"
            );
        }
    }
}
