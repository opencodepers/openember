//! Loading, saving and applying documents from the menu and the library.

use openember_graph::presets::graph_preset;
use openember_graph::{Document, force_scale, mask_fields};
use openember_io::{Scene, SceneRender, load_preset, save_scene, write_vdb};
use openember_render::LookSettings;
use openember_ui::{RenderKnobs, ScenePreset};

use crate::app::{MenuAction, State};
use crate::graph_scene;
use crate::helpers::{apply_compiled, preset_name, resolution_for};

impl State {
    pub(crate) fn handle_menu(&mut self, action: MenuAction) -> Result<String, String> {
        match action {
            MenuAction::SaveScene(path) => {
                let scene = Scene::new(
                    preset_name(self.ui.preset),
                    &self.ui.sim,
                    SceneRender {
                        exposure: self.ui.render.exposure,
                        smoke_sigma: self.ui.render.smoke_sigma,
                        emission: self.ui.render.emission,
                        fire_threshold: self.ui.render.fire_threshold,
                        zoom: self.ui.zoom,
                    },
                );
                save_scene(&path, &scene).map_err(|error| error.to_string())?;
                Ok(format!("saved {}", path.display()))
            }
            MenuAction::OpenScene(path) => self.open_any_path(&path),
            MenuAction::SaveProject(path) => {
                let line = self.save_project(&path)?;
                self.recents.touch(&path, &self.document.name, "project");
                self.save_recents();
                Ok(line)
            }
            MenuAction::OpenProject(path) => self.open_any_path(&path),
            MenuAction::NewProject => self.new_project(),
            MenuAction::OpenManager => {
                self.project_manager.open = true;
                Ok("project manager".to_string())
            }
            MenuAction::HotkeyHelp => {
                self.hotkeys.open = true;
                Ok("hotkeys".to_string())
            }
            MenuAction::ExportVdb(path) => {
                let volume = self
                    .solver
                    .read_volume()
                    .map_err(|error| error.to_string())?;
                write_vdb(&path, &self.grid, &volume).map_err(|error| error.to_string())?;
                let size = std::fs::metadata(&path)
                    .map(|meta| meta.len())
                    .unwrap_or_default();
                Ok(format!("{} bytes -> {}", size, path.display()))
            }
            MenuAction::SavePreset => {
                self.library.save.open_for(&self.document.name);
                Ok("save as preset".to_string())
            }
            // The plume preset ships as a graph, so it is compiled, not read
            // from the scene file. Both paths give the same numbers.
            MenuAction::LoadPreset("plume") => self.apply_graph(),
            MenuAction::LoadGraphPreset(name) => self.apply_graph_preset_edit(name),
            MenuAction::LoadPreset(name) => {
                let scene = load_preset(name).map_err(|error| error.to_string())?;
                self.apply_scene(scene)?;
                Ok(format!("loaded preset {name}"))
            }
            MenuAction::Undo => {
                let changed = self.canvas.undo(&mut self.document);
                self.graph_dirty |= changed;
                Ok(if changed { "undo" } else { "nothing to undo" }.to_string())
            }
            MenuAction::Redo => {
                let changed = self.canvas.redo(&mut self.document);
                self.graph_dirty |= changed;
                Ok(if changed { "redo" } else { "nothing to redo" }.to_string())
            }
        }
    }

    /// Loads the document's graph into the live panel and the solver grid.
    pub(crate) fn apply_graph(&mut self) -> Result<String, String> {
        self.graph_emitters.clear();
        self.graph_forces.clear();
        self.graph_masks.clear();
        self.graph_colliders.clear();
        apply_compiled(&self.document, &mut self.ui).map_err(|error| error.to_string())?;
        self.ui.preset = ScenePreset::Plume;
        self.ui.scene_label = Some(self.document.name.clone());
        let compiled =
            crate::mesh_root::compile(&mut self.document, self.document_path.as_deref())?;
        let mut look = crate::look_map::look_from(&compiled.render);
        crate::scene_map::apply(&self.document.graph, &mut look);
        crate::colour_map::apply_document(&self.document.graph, &mut look);
        self.ui.look = look;
        // The panel rows read the look a project brings with it.
        self.ui.extras = openember_ui::RenderExtras::of(&self.ui.look);
        if crate::import_files::has_camera_import(&self.document) {
            let camera = self.document.camera;
            self.ui.yaw = camera.yaw;
            self.ui.pitch = camera.pitch;
            self.ui.zoom = camera.zoom;
        }
        self.graph_masks = compiled.masks.clone();
        self.graph_mask_grids = mask_fields(self.ui.resolution.grid(), &compiled.masks);
        self.graph_force_scale = force_scale(&compiled.masks);
        let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
        self.graph_colliders = graph_scene::load_colliders(
            self.ui.resolution.grid(),
            &compiled.colliders,
            Some(&mesh_root),
        )
        .map_err(|error| error.to_string())?;
        self.resize_grid().map_err(|error| error.to_string())?;
        let compiled =
            crate::mesh_root::compile(&mut self.document, self.document_path.as_deref())?;
        Ok(format!(
            "compiled graph {}: {} nodes, {} links, {} emitter(s)",
            self.document.name,
            self.document.graph.nodes().len(),
            self.document.graph.links().len(),
            compiled.emitters.len()
        ))
    }

    /// Loads one of the shape presets, which run their emitters from the graph.
    pub(crate) fn apply_graph_preset(&mut self, name: &str) -> Result<String, String> {
        let document = graph_preset(name).ok_or_else(|| format!("unknown graph preset {name}"))?;
        self.open_document(document)
    }

    /// Loads a graph preset as an undoable edit, so Ctrl+Z goes back to the
    /// document that was open before the preset.
    pub(crate) fn apply_graph_preset_edit(&mut self, name: &str) -> Result<String, String> {
        let document = graph_preset(name).ok_or_else(|| format!("unknown graph preset {name}"))?;
        let before = self.document.clone();
        let line = self.open_document(document)?;
        self.canvas.push_document(before, &self.document);
        Ok(line)
    }

    /// Loads a whole document: compiled values, masks, colliders and a fresh grid.
    pub(crate) fn open_document(&mut self, document: Document) -> Result<String, String> {
        let mut document = document;
        let compiled = crate::mesh_root::compile(&mut document, None)?;
        let base = ScenePreset::Plume.render();
        self.ui.sim = compiled.params;
        self.ui.render = RenderKnobs {
            exposure: compiled.render.exposure,
            emission: compiled.render.emission_strength,
            fire_threshold: compiled.render.blackbody_ramp_position,
            iso_threshold: compiled.render.iso_threshold,
            render_resolution: compiled.render.render_resolution,
            ..base
        };
        if let Some(resolution) = resolution_for(compiled.resolution) {
            self.ui.resolution = resolution;
        }
        self.ui.preset = ScenePreset::Plume;
        let camera = document.camera;
        self.ui.zoom = camera.zoom;
        self.ui.yaw = camera.yaw;
        self.ui.pitch = camera.pitch;
        self.ui.focal_length = camera.focal_length;
        self.ui.aperture = camera.aperture;
        let mut look = crate::look_map::look_from(&compiled.render);
        crate::scene_map::apply(&self.document.graph, &mut look);
        crate::colour_map::apply_document(&self.document.graph, &mut look);
        self.ui.look = look;
        // The panel rows read the look a project brings with it.
        self.ui.extras = openember_ui::RenderExtras::of(&self.ui.look);
        self.graph_masks = compiled.masks.clone();
        self.graph_mask_grids = mask_fields(self.ui.resolution.grid(), &compiled.masks);
        self.graph_force_scale = force_scale(&compiled.masks);
        self.graph_colliders =
            graph_scene::load_colliders(self.ui.resolution.grid(), &compiled.colliders, None)
                .map_err(|error| error.to_string())?;
        self.document = document;
        // The start card is for a window with nothing opened yet.
        self.start_state = false;
        self.row_overrides = crate::node_details::from_document(&self.document.overrides);
        self.tracker.set_states(&self.row_overrides);
        self.tracker.restore_pinned(&self.document.pinned_values);
        // A new document starts with an empty undo history; `open_project`
        // restores the saved history after this call.
        self.canvas.clear_history();
        self.canvas.edited = false;
        self.graph_emitters = compiled.emitters;
        self.graph_forces = compiled.forces;
        self.ui.scene_label = Some(self.document.name.clone());
        self.resize_grid().map_err(|error| error.to_string())?;
        self.apply_preferences();
        Ok(format!(
            "loaded {}: {} emitter(s), {} force(s)",
            self.document.name,
            self.graph_emitters.len(),
            self.graph_forces.len()
        ))
    }

    /// Opens a library preset by id and marks it as the open one. Loading a
    /// preset is one undo step back to the document that was open before it.
    pub(crate) fn open_library_preset(&mut self, id: &str) -> Result<String, String> {
        let document = self.library.document(id)?;
        let before = self.document.clone();
        self.open_document(document)?;
        self.canvas.push_document(before, &self.document);
        self.library.mark_open(id);
        Ok(format!("opened {}", self.document.name))
    }

    /// Opens a renamed copy of a library preset as one undo step.
    pub(crate) fn duplicate_library_preset(&mut self, id: &str) -> Result<String, String> {
        let mut document = self.library.document(id)?;
        let title = self.library.library.duplicate_title(&document.name);
        document.name = title.clone();
        let before = self.document.clone();
        self.open_document(document)?;
        self.canvas.push_document(before, &self.document);
        Ok(format!("opened copy {title}"))
    }

    /// Opens a scene file from the recents.
    pub(crate) fn open_scene_path(&mut self, path: &std::path::Path) -> Result<String, String> {
        self.open_any_path(path)
    }

    pub(crate) fn apply_scene(&mut self, scene: Scene) -> Result<(), String> {
        self.graph_emitters.clear();
        self.graph_forces.clear();
        self.graph_masks.clear();
        self.graph_mask_grids.clear();
        self.graph_colliders.clear();
        self.start_state = false;
        self.ui.scene_label = None;
        self.ui.look = LookSettings::legacy();
        self.ui.sim = scene.sim.to_params();
        self.ui.render = RenderKnobs {
            exposure: scene.render.exposure,
            white_point: 6.0,
            bloom: 0.12,
            bloom_threshold: 1.0,
            smoke_sigma: scene.render.smoke_sigma,
            emission: scene.render.emission,
            fire_threshold: scene.render.fire_threshold,
            iso_threshold: 0.35,
            detail: 1.0,
            render_resolution: 256,
        };
        self.ui.zoom = scene.render.zoom;
        self.ui.yaw = 0.0;
        self.ui.pitch = 0.0;
        self.ui.roll = 0.0;
        self.ui.preset = match scene.preset.as_str() {
            "explosion" => ScenePreset::Explosion,
            "candle" => ScenePreset::Candle,
            "chimney" => ScenePreset::Chimney,
            _ => ScenePreset::Plume,
        };
        self.resize_grid().map_err(|error| error.to_string())?;
        self.applied_preset = self.ui.preset;
        Ok(())
    }
}
