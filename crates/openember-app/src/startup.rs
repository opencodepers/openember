//! Building the state: the window, the device and the first scene.

use std::path::PathBuf;
use std::sync::Arc;

use crate::solver::AppSolver;
use openember_gpu::Gpu;
use openember_graph::presets::plume_document;
use openember_render::VolumeRenderer;
use openember_ui::{Resolution, UiState};

use crate::app::{
    AppError, INITIAL_HEIGHT, INITIAL_WIDTH, MIN_HEIGHT, MIN_WIDTH, MenuState, Parts, ShotView,
    State, ViewMode,
};
use crate::graph_canvas;
use crate::helpers::apply_compiled;
use crate::library_state::LibraryState;
use crate::preset_source;
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

impl State {
    /// Builds the state with no window, for a headless capture.
    pub(crate) fn new_headless(parts: Parts, view: ShotView) -> Result<Self, AppError> {
        let mut app = Self::assemble(parts)?;
        match view {
            ShotView::Viewport => {}
            ShotView::Workbench => {
                app.workbench = true;
                let compact = std::env::var("OPENEMBER_WORKBENCH").is_ok_and(|v| v == "compact");
                openember_ui::primitives::set_compact(compact);
            }
            ShotView::Graph => {
                app.mode = ViewMode::Graph;
                // A preset named by the capture hook wins over the showcase.
                if std::env::var("OPENEMBER_PRESET").is_err()
                    && let Err(error) = app.open_library_preset("vortex_plume")
                {
                    app.menu.message = Some(error);
                }
                app.canvas_needs_fit = true;
            }
            ShotView::Library => app.library.open = true,
            ShotView::Shortcuts => {
                app.shortcuts.open = true;
                app.shortcuts.query = "".to_string();
            }
            ShotView::Keybindings => {
                // The picture starts from the EmberGen defaults, then makes one
                // conflict in memory so the red rows and both action names show.
                app.keys = crate::shortcuts::KeyMap::default();
                app.keys.set(
                    crate::shortcuts::Command::MoveTool,
                    crate::shortcuts::Command::PlayPause.default_binding(),
                );
                app.shortcuts.open = true;
                app.shortcuts.query = "".to_string();
                app.shortcuts.conflicts_only = true;
                app.shortcuts.capture = None;
            }
            ShotView::Preferences => {
                app.library.settings.preferences = openember_graph::Preferences::default();
                app.apply_preferences();
                app.preferences_ui.open = true;
            }
            ShotView::Interactive => {
                app.library.settings.preferences = openember_graph::Preferences::default();
                app.library.settings.preferences.interactive_scale =
                    openember_graph::InteractiveScale::Quarter;
                app.apply_preferences();
                app.preferences_ui.open = true;
            }
            ShotView::Tree => {
                if std::env::var("OPENEMBER_PRESET").is_err()
                    && let Err(error) = app.open_library_preset("vortex_plume")
                {
                    app.menu.message = Some(error);
                }
                app.graph_tree_open = true;
                app.library.settings.preferences.show_minimap = true;
                app.layout = crate::layout::Layout::default();
                app.layout.graph_share = 0.46;
                app.layout.top_share = 0.76;
                app.layout.timeline = 150.0;
                if let Some(id) = app
                    .document
                    .graph
                    .nodes()
                    .iter()
                    .find(|node| matches!(node.kind, openember_graph::NodeKind::Simulation(_)))
                    .map(|node| node.id)
                {
                    app.canvas.selection = vec![id];
                    app.selected_node = Some(id);
                }
                app.canvas_needs_fit = true;
            }
            ShotView::Filters => {
                if std::env::var("OPENEMBER_PRESET").is_err()
                    && let Err(error) = app.open_library_preset("vortex_plume")
                {
                    app.menu.message = Some(error);
                }
                // An emitter node is picked, so the rows under the filter are its
                // own, and two of them carry an override state.
                if let Some(node) = app
                    .document
                    .graph
                    .nodes()
                    .iter()
                    .find(|node| matches!(node.kind, openember_graph::NodeKind::Emitter(_)))
                {
                    let id = node.id;
                    app.canvas.selection = vec![id];
                    app.selected_node = Some(id);
                }
                app.details_search = "e".to_string();
                app.details_key_filter = openember_ui::details::KeyFilter::All;
                app.details_menu_force = true;
                app.row_overrides.insert(
                    "Temperature".to_string(),
                    crate::node_details::Override::Pinned,
                );
                app.row_overrides.insert(
                    "Blend weight".to_string(),
                    crate::node_details::Override::Modulated,
                );
                app.selected_row = Some("Temperature".to_string());
                app.mode = ViewMode::Graph;
                app.graph_tree_open = false;
                app.layout = crate::layout::Layout::default();
                app.layout.maximized = Some(crate::layout::Pane::NodeInfo);
            }
            ShotView::Commands => {
                app.palette.open(crate::palette::Kind::Command);
                app.palette.query = "camera".to_string();
                app.palette.picked = 1;
                app.library.settings.recent_commands =
                    vec!["front".to_string(), "frame_all".to_string()];
            }
            ShotView::Parameters => {
                if std::env::var("OPENEMBER_PRESET").is_err()
                    && let Err(error) = app.open_library_preset("vortex_plume")
                {
                    app.menu.message = Some(error);
                }
                if let Some(id) = app
                    .document
                    .graph
                    .nodes()
                    .iter()
                    .find(|node| matches!(node.kind, openember_graph::NodeKind::Emitter(_)))
                    .map(|node| node.id)
                {
                    app.canvas.selection = vec![id];
                    app.selected_node = Some(id);
                }
                app.palette.open(crate::palette::Kind::Parameter);
                app.palette.query = "rate".to_string();
            }
            ShotView::Projects => {
                app.palette.open(crate::palette::Kind::Project);
                app.palette.query = "smoke".to_string();
            }
            ShotView::Menu => {
                app.viewport_tab = crate::app::ViewportTab::Scene;
                app.view_menu_open = true;
            }
            ShotView::Overlays => {
                app.viewport_tab = crate::app::ViewportTab::Scene;
                let view = &mut app.library.settings.view;
                view.bounds = true;
                view.shapes = true;
                view.camera_gizmo = true;
            }
            ShotView::Materials => {
                app.shot_materials();
                let compact = std::env::var("OPENEMBER_WORKBENCH").is_ok_and(|v| v == "compact");
                openember_ui::primitives::set_compact(compact);
            }
            ShotView::Import => {
                app.shot_node("import_fire", "volume", |kind| {
                    matches!(kind, openember_graph::NodeKind::Import(_))
                });
            }
            ShotView::Particles => {
                app.shot_particles();
            }
            ShotView::Freeze => app.shot_particle_tab(2),
            ShotView::CastShadows => app.shot_particle_tab(8),
            ShotView::ParticleThresholds => app.shot_particle_thresholds(),
            ShotView::SpriteShadows => app.shot_sprite_shadows(),
            ShotView::MeshCollider => app.shot_mesh_collider(),
            ShotView::Shade => app.shot_shade(),
            ShotView::CameraBackplate => app.shot_camera_backplate(),
            ShotView::EmitterPressure => app.shot_emitter_tab(3),
            ShotView::EmitterVisuals => app.shot_emitter_tab(5),
            ShotView::MeshAnimation => app.shot_mesh_import(3),
            ShotView::MeshRendering => app.shot_mesh_import(5),
            ShotView::ForceWind => app.shot_force(openember_graph::ForceKind::Wind),
            ShotView::ForceVortex => app.shot_force(openember_graph::ForceKind::Vortex),
            ShotView::ForceDrag => app.shot_force(openember_graph::ForceKind::Drag),
            ShotView::ColliderRows => app.shot_collider_rows(),
            ShotView::VolumeBlur => app.shot_volume_processing("blur"),
            ShotView::VolumeRemap => app.shot_volume_processing("remap"),
            ShotView::VolumeTransform => app.shot_volume_processing("transform"),
            ShotView::VolumeBlend => app.shot_volume_processing("blend"),
            ShotView::MeshMaskVelocity => app.shot_mesh_mask_velocity(),
            ShotView::Statistics => {
                app.statistics_open = true;
                app.show_stats = false;
            }
            ShotView::Profiler => {
                app.profiler_panel_open = true;
                app.profiler.start_capture();
                app.profiler_note = "Capture started".to_string();
                app.show_stats = false;
            }
            ShotView::BenchEmpty => app.shot_bench(0),
            ShotView::BenchReport => app.shot_bench(1),
            ShotView::BenchRunning => app.shot_bench(2),
            ShotView::Queue => {
                app.shot_queue(false, false);
            }
            ShotView::QueueRunning => {
                app.shot_queue(true, false);
            }
            ShotView::QueueEmpty => {
                app.shot_queue(false, true);
            }
            ShotView::Oscillator => {
                app.shot_node("oscillator_breath", "oscillator", |kind| {
                    matches!(
                        kind,
                        openember_graph::NodeKind::Oscillator(_)
                            | openember_graph::NodeKind::Modulator(_)
                    )
                });
            }
            ShotView::ModulatorGraph => {
                app.mode = ViewMode::Graph;
                if std::env::var("OPENEMBER_PRESET").is_err() {
                    let _ = app.open_library_preset("oscillator_breath");
                }
                // Wire the modulator into the emitter so both the oscillator and
                // the modulator show a link into the graph.
                let modulator = app.document.graph.nodes().iter().find_map(|node| {
                    matches!(node.kind, openember_graph::NodeKind::Modulator(_)).then_some(node.id)
                });
                let emitter = app.document.graph.nodes().iter().find_map(|node| {
                    matches!(node.kind, openember_graph::NodeKind::Emitter(_)).then_some(node.id)
                });
                if let (Some(modulator), Some(emitter)) = (modulator, emitter) {
                    let _ = app.document.graph.add_link(
                        openember_graph::PinRef::new(
                            modulator,
                            openember_graph::Pin::output(openember_graph::PinKind::Modulator),
                        ),
                        openember_graph::PinRef::new(
                            emitter,
                            openember_graph::Pin::input(openember_graph::PinKind::Modulator),
                        ),
                    );
                }
                // A roomy two-row layout so the cards and the two wires read
                // at the 1440x900 shot size.
                let ids: Vec<(openember_graph::NodeId, &'static str)> = app
                    .document
                    .graph
                    .nodes()
                    .iter()
                    .map(|node| {
                        let slot = match &node.kind {
                            openember_graph::NodeKind::Shape(_) => "shape",
                            openember_graph::NodeKind::Emitter(_) => "emitter",
                            openember_graph::NodeKind::Simulation(_) => "simulation",
                            openember_graph::NodeKind::Render(_) => "render",
                            openember_graph::NodeKind::Oscillator(_) => "oscillator",
                            openember_graph::NodeKind::Force(_) => "force",
                            openember_graph::NodeKind::Modulator(_) => "modulator",
                            _ => "other",
                        };
                        (node.id, slot)
                    })
                    .collect();
                for (id, slot) in ids {
                    let at = match slot {
                        "shape" => [0.0, 0.0],
                        "emitter" => [260.0, 0.0],
                        "simulation" => [520.0, 0.0],
                        "render" => [780.0, 0.0],
                        "oscillator" => [0.0, 180.0],
                        "force" => [260.0, 180.0],
                        "modulator" => [520.0, 180.0],
                        _ => [780.0, 180.0],
                    };
                    app.document.graph.set_position(id, at);
                }
                let force_id = app.document.graph.nodes().iter().find_map(|node| {
                    matches!(node.kind, openember_graph::NodeKind::Force(_)).then_some(node.id)
                });
                if let Some(id) = app.document.graph.nodes().iter().find_map(|node| {
                    matches!(node.kind, openember_graph::NodeKind::Oscillator(_)).then_some(node.id)
                }) {
                    if let Some(force) = force_id
                        && let Some(node) = app.document.graph.node_mut(id)
                        && let openember_graph::NodeKind::Oscillator(params) = &mut node.kind
                    {
                        params.target = Some(openember_graph::ParamTarget::new(force, "strength"));
                    }
                    app.canvas.selection = vec![id];
                    app.selected_node = Some(id);
                }
                app.ui.node_tab = 1;
                app.graph_tree_open = false;
                app.layout.graph_share = 0.52;
                app.layout.top_share = 0.45;
                app.layout.timeline = 150.0;
                app.canvas_needs_fit = true;
            }
            ShotView::Overrides => {
                if std::env::var("OPENEMBER_PRESET").is_err() {
                    let _ = app.open_library_preset("vortex_plume");
                }
                if let Some(id) = app.document.graph.nodes().iter().find_map(|node| {
                    matches!(node.kind, openember_graph::NodeKind::Emitter(_)).then_some(node.id)
                }) {
                    app.canvas.selection = vec![id];
                    app.selected_node = Some(id);
                }
                app.ui.node_tab = 2;
                app.details_search.clear();
                app.details_key_filter = openember_ui::details::KeyFilter::All;
                app.row_overrides.clear();
                app.row_overrides
                    .insert("Fuel".to_string(), crate::node_details::Override::Timeline);
                app.row_overrides.insert(
                    "Temperature".to_string(),
                    crate::node_details::Override::Pinned,
                );
                app.row_overrides.insert(
                    "Blend weight".to_string(),
                    crate::node_details::Override::Modulated,
                );
                app.selected_row = Some("Fuel".to_string());
                app.mode = ViewMode::Graph;
                app.graph_tree_open = false;
                app.layout = crate::layout::Layout::default();
                app.layout.maximized = Some(crate::layout::Pane::NodeInfo);
            }
            ShotView::Preview => {
                app.viewport_tab = crate::app::ViewportTab::Preview;
                app.ui.playing = false;
            }
            ShotView::RenderSettings => app.shot_render_settings(true),
            ShotView::RenderTab => app.shot_v046_render(0.0),
            ShotView::RenderRamps => app.shot_v046_render(1230.0),
            ShotView::AovExport => app.shot_v046_aov_export(),
            ShotView::LitRender => app.shot_render_settings(false),
            ShotView::Render => {
                app.viewport_tab = crate::app::ViewportTab::Render;
                let view = &mut app.library.settings.view;
                crate::pass_kind::set_kind(view, "beauty", crate::pass_kind::PassKind::Combined);
                crate::pass_kind::set_kind(
                    view,
                    "velocity",
                    crate::pass_kind::PassKind::MotionVector,
                );
                crate::pass_kind::set_kind(view, "density", crate::pass_kind::PassKind::Data);
            }
            ShotView::Manager => {
                app.start_state = false;
                app.shot_manager_recents();
                app.project_manager
                    .shot_state("", "2 projects · 1 scene · rendered thumbnails");
            }
            ShotView::PresetCard => {
                app.shot_saved_preset();
            }
            ShotView::KeyList => {
                app.shot_key_list();
            }
            ShotView::Timeline => {
                app.shot_timeline();
            }
            ShotView::Grids => app.shot_grids(),
            ShotView::Sizes => app.shot_sizes(),
            ShotView::Export => app.shot_export(),
            ShotView::VdbExport => app.shot_vdb_export(),
            ShotView::VdbImport => app.shot_vdb_import(openember_graph::VdbSource::Density, false),
            ShotView::VdbViewport => app.shot_vdb_import(openember_graph::VdbSource::Density, true),
            ShotView::VdbSequence => app.shot_vdb_polish(0),
            ShotView::VdbRemap => app.shot_vdb_polish(1),
            ShotView::VdbComposite => app.shot_vdb_polish(2),
            ShotView::Quality => app.shot_quality(),
            ShotView::Shadows => app.shot_shadows(),
            ShotView::Ramp => app.shot_ramp(),
            ShotView::Shading => app.shot_shading(),
            ShotView::Grade => app.shot_grade(),
            ShotView::NodeSet => app.shot_node_set(),
            ShotView::BurstSpot => app.shot_burst_spot(),
            ShotView::NodeTabs => app.shot_node_tabs(),
            ShotView::Fuel => app.shot_fuel(),
            ShotView::PassMotion => app.shot_pass(crate::pass_kind::PassKind::MotionVector),
            ShotView::PassSix => app.shot_pass(crate::pass_kind::PassKind::SixPoint),
            ShotView::Gradient => app.shot_gradient(),
            ShotView::Domains => app.shot_domains(0),
            ShotView::DomainSingle => app.shot_domains(1),
            ShotView::DomainList => app.shot_domains(2),
            ShotView::DomainOrder => app.shot_domains(3),
            ShotView::DomainBoxes => app.shot_domains(4),
            ShotView::AdaptiveSubsteps => app.shot_adaptive_substeps(),
            ShotView::TurbulenceForce => app.shot_turbulence_force(),
            ShotView::EmitterCurves => app.shot_emitter_curves(),
            ShotView::EmitterCurveEditor => app.shot_emitter_curve_editor(),
            ShotView::ForceFalloffShape => app.shot_force_falloff_shape(),
            ShotView::ColliderHandles => app.shot_collider_handles(),
            ShotView::EmitterCurveTools => app.shot_emitter_curve_tools(),
            ShotView::Variations => {
                if std::env::var("OPENEMBER_PRESET").is_err() {
                    let _ = app.open_library_preset("vortex_plume");
                }
                app.document.variation_plan = openember_graph::VariationPlan::default();
                app.variations.open = true;
            }
            ShotView::Solver => {
                app.shot_solver();
            }
            ShotView::SolverDomain => {
                app.shot_solver_domain();
            }
            ShotView::SolverRunning => {
                app.shot_solver_running();
            }
            ShotView::Tip => {
                // The pointer sits on the Play button of the timeline, whose
                // tip names Space. The tip shows at once, and the coordinates
                // suit the 1440x900 shot.
                app.hover = Some(egui::pos2(224.0, 854.0));
                for theme in [egui::Theme::Dark, egui::Theme::Light] {
                    app.egui_ctx.style_mut_of(theme, |style| {
                        style.interaction.tooltip_delay = 0.0;
                    });
                }
            }
        }
        Ok(app)
    }

    /// Fills the recent list of the manager shot with real files: two presets
    /// in their folders, two projects on disk and one path that has gone.
    fn shot_manager_recents(&mut self) {
        let root = openember_library::presets_folder();
        self.library.reload();
        let document = self.document.clone();
        let document_for = |id: &str| {
            self.library
                .document(id)
                .unwrap_or_else(|_| self.document.clone())
        };
        let check_doc = document_for("candle");
        let study_doc = document_for("vortex_plume");
        let scene_doc = document_for("plume");
        let mut saved = Vec::new();
        for (folder, title, line, tag) in [
            (
                "fire",
                "Ember column",
                "a slow flame in a column of smoke",
                "fire",
            ),
            ("smoke", "Cool smoke", "cold smoke that drifts", "smoke"),
        ] {
            // A second run finds the file already there, which is fine.
            let _ = openember_library::save_preset_in(
                &root,
                folder,
                &document,
                title,
                line,
                &[tag.to_string()],
            );
            let path = root
                .join(folder)
                .join(format!("{}.ember", openember_library::slug(title)));
            if path.exists() {
                saved.push((path, title.to_string()));
            }
        }
        self.library.reload();
        let folder = std::env::temp_dir().join("openember-shots");
        let _ = std::fs::create_dir_all(&folder);
        let mut files = Vec::new();
        for (name, doc) in [("ember check", &check_doc), ("plume study", &study_doc)] {
            let path = openember_graph::project::with_project_extension(&folder.join(name));
            if openember_graph::Project::new(doc.clone())
                .save(&path)
                .is_ok()
            {
                files.push((path, name.to_string()));
            }
        }
        let scene_path = folder.join("candle-scene.json");
        if openember_graph::Project::new(scene_doc.clone())
            .save(&scene_path)
            .is_ok()
        {
            files.push((scene_path, "candle-scene".to_string()));
        }
        // Newest first: the last touch sits at the top of the grid.
        self.recents = openember_library::Recents::default();
        self.recents.touch(
            std::path::Path::new("projects/gone.ember"),
            "gone project",
            "project",
        );
        for (path, title) in &files {
            let kind = if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
                "scene"
            } else {
                "project"
            };
            self.recents.touch(path, title, kind);
        }
        for (path, title) in &saved {
            self.recents.touch(path, title, "preset");
        }
    }

    /// Saves one preset into a sub-folder of the presets folder and shows it,
    /// so a picture can prove that a card names its folder.
    fn shot_saved_preset(&mut self) {
        let root = openember_library::presets_folder();
        let document = self.document.clone();
        let title = "Ember column";
        // A second run finds the file already there, which is fine.
        let _ = openember_library::save_preset_in(
            &root,
            "fire",
            &document,
            title,
            "a slow flame in a column of smoke",
            &["fire".to_string()],
        );
        let path = root
            .join("fire")
            .join(format!("{}.ember", openember_library::slug(title)));
        if path.exists() {
            self.library.reload();
            self.library.open = true;
            self.library.filter.query = "ember column".to_string();
            self.library.mark_open(&openember_library::slug(title));
        }
    }

    /// Picks the Simulation node and gives it a half and a quarter grid, so the
    /// details tab shows the grid list with its memory, for a shot.
    /// The Simulation node Solver tab: projection presets, iterations,
    /// MacCormack advection and sub-grid turbulence strength.
    fn shot_solver(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        let Some(id) = self.selected_node else {
            return;
        };
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            // Quality as the starting point, then a custom count that stays,
            // MacCormack advection and three octaves of sub-grid curl noise.
            params.set_projection_preset(openember_core::ProjectionPreset::High);
            params.set_pressure_iterations(48);
            params.set_advection_scheme(openember_graph::DomainAdvection::MacCormack);
            params.subgrid_strength = 0.5;
            params.subgrid_scale = 2.5;
            params.subgrid_octaves = 3;
            let sim = params.to_sim_params();
            self.ui.sim = sim;
        }
        self.ui.node_tab = 3;
        self.details_search.clear();
        self.details_key_filter = openember_ui::details::KeyFilter::All;
        // The Solver tab is the subject: maximize Node Info, like the
        // overrides shot, so the full panel reads at 1440x900.
        self.mode = ViewMode::Graph;
        self.graph_tree_open = false;
        self.layout = crate::layout::Layout::default();
        self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
    }

    fn shot_grids(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        let Some(id) = self.selected_node else {
            return;
        };
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            let mut settings = params.grids;
            settings.set_divisor(openember_core::GridRole::Density, 2);
            settings.set_divisor(openember_core::GridRole::Temperature, 4);
            settings.set_divisor(openember_core::GridRole::CustomA, 2);
            params.grids = settings;
        }
        // The grid list leads the tab: give the Node Info column the height the
        // six rows and their total need.
        self.library.settings.splits.graph = 0.24;
        self.library.settings.splits.top = 0.44;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.rebuild_grids();
    }

    /// Picks the Simulation node and sets the projection to High, with a
    /// sub-grid turbulence on, so the details tab shows both rows, for a shot.
    fn shot_quality(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        let Some(id) = self.selected_node else {
            return;
        };
        let mut sim = self
            .document
            .graph
            .simulation()
            .map(|node| match &node.kind {
                openember_graph::NodeKind::Simulation(params) => params.to_sim_params(),
                _ => openember_core::SimParams::default(),
            });
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            params.set_projection_preset(openember_core::ProjectionPreset::High);
            params.subgrid_strength = 0.6;
            params.subgrid_scale = 6.0;
            sim = Some(params.to_sim_params());
        }
        if let Some(sim) = sim {
            self.ui.sim = sim;
        }
        // The projection rows sit below the grid rows in the details tab, so
        // the details take almost the whole column and the rows sit in the
        // picture.
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.06;
        // Below the grid rows and the size list, so the tab starts scrolled
        // down to where the projection and sub-grid rows are.
        self.ui.details_scroll = 1430.0;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Picks the Simulation node and scrolls the details tab to the shadows
    /// rows of the render settings, for a shot.
    fn shot_shadows(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.06;
        // The scattering and emission ramp rows sit below the shadows group.
        self.ui.details_scroll = 2610.0;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Turns the emission ramp on with a violet ramp, so the still shows the
    /// ramp and the details tab shows its stops, for a shot.
    fn shot_ramp(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.ui.extras.emission_ramp_on = true;
        self.ui.extras.emission_source = 0;
        self.ui.extras.emission_ramp = [
            [0.05, 0.0, 0.30, 0.0],
            [0.85, 0.10, 0.95, 0.35],
            [0.35, 0.55, 1.00, 0.70],
            [0.95, 0.98, 1.00, 1.0],
        ];
        self.ui.extras.apply(&mut self.ui.look);
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.06;
        // The emission ramp rows sit below the scattering rows.
        self.ui.details_scroll = 2245.0;
        self.library.settings.splits.timeline = 150.0;
        self.library.settings.splits.graph = 0.36;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Picks the Simulation node and scrolls the details tab to the Shading
    /// node groups of 0.13.0: Advanced, AO, Flames and Smoke.
    fn shot_shading(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.30;
        // The Shading tabs sit at the end of the panel; a scroll past the end
        // stays at the tab row and the rows of the picked tab. The Render node
        // is picked so the grid rows of the Simulation node do not lead it.
        self.ui.shading_tab = openember_ui::ShadingTab::Smoke;
        self.ui.details_scroll = 3685.0;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Shows the Fuel tab of the Shading panel and the Six Point pass in the
    /// viewport, with the Render tab's pass list open.
    fn shot_fuel(&mut self) {
        self.shot_node("vortex_plume", "", |_| false);
        // Clear the node selection so the scene Shading panel, with its Fuel
        // tab, fills the Node Info panel beside the node inspector.
        self.canvas.selection.clear();
        self.selected_node = None;
        self.ui.shading_tab = openember_ui::ShadingTab::Fuel;
        self.ui.details_scroll = 3720.0;
        self.viewport_tab = crate::app::ViewportTab::Render;
        self.pass = openember_render::Pass::SixPoint;
        crate::pass_kind::set_kind(
            &mut self.library.settings.view,
            "beauty",
            crate::pass_kind::PassKind::SixPoint,
        );
        self.library.settings.splits.graph = 0.34;
        self.library.settings.splits.top = 0.28;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// The v0.43.0 pass dropdown shot: the Render tab open with one pass kind
    /// chosen, and the viewport showing that kind's real image.
    fn shot_pass(&mut self, kind: crate::pass_kind::PassKind) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        self.viewport_tab = crate::app::ViewportTab::Render;
        let view = &mut self.library.settings.view;
        if kind == crate::pass_kind::PassKind::MotionVector {
            crate::pass_kind::set_kind(view, "beauty", crate::pass_kind::PassKind::Combined);
            crate::pass_kind::set_kind(view, "velocity", kind);
            crate::pass_kind::set_kind(view, "density", crate::pass_kind::PassKind::Data);
            self.pass = openember_render::Pass::Velocity;
        } else {
            crate::pass_kind::set_kind(view, "beauty", kind);
            crate::pass_kind::set_kind(view, "velocity", crate::pass_kind::PassKind::MotionVector);
            crate::pass_kind::set_kind(view, "density", crate::pass_kind::PassKind::Data);
            self.pass = openember_render::Pass::SixPoint;
        }
        self.ui.playing = false;
    }

    /// The v0.43.0 gradient editor shot: the Render Settings panel with both
    /// ramps on and the emission ramp set to a bright, readable gradient.
    fn shot_gradient(&mut self) {
        self.shot_render_settings(true);
        let render_id = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::Render(_)))
            .map(|node| node.id);
        if let Some(render_id) = render_id
            && let Some(node) = self.document.graph.node_mut(render_id)
            && let openember_graph::NodeKind::Render(params) = &mut node.kind
        {
            params.emission_ramp_on = true;
            params.emission_source = "temperature".to_string();
            params.emission_ramp = [
                [0.06, 0.02, 0.32, 0.0],
                [0.90, 0.16, 0.62, 0.34],
                [1.0, 0.55, 0.18, 0.68],
                [1.0, 0.96, 0.86, 1.0],
            ];
            params.density_ramp_on = true;
            params.density_ramp = [
                [0.08, 0.10, 0.16, 0.0],
                [0.20, 0.46, 0.66, 0.35],
                [0.72, 0.82, 0.86, 0.70],
                [1.0, 0.99, 0.96, 1.0],
            ];
            params.scatter_color = [0.92, 0.96, 1.0];
            params.scatter_anisotropy = 0.35;
        }
        if let Some(render_id) = render_id
            && let Some(openember_graph::NodeKind::Render(params)) =
                self.document.graph.node(render_id).map(|node| &node.kind)
        {
            let render = params.clone();
            crate::render_sync::sync_emission_ramp_to_shade(&mut self.document, &render);
            let mut look = crate::look_map::look_from(&render);
            crate::scene_map::apply(&self.document.graph, &mut look);
            crate::look_map::apply_render_settings(&mut look, &render);
            self.ui.look = look;
        }
        self.render_settings_open = true;
        self.render_settings_scroll = Some(240.0);
        self.ui.playing = false;
    }

    /// Opens the 0.16.0 Burst + Spot light example with the Node Details tabs
    /// open, and selects the Spot light to show its Light and Shading tabs.
    fn shot_burst_spot(&mut self) {
        if let Err(error) =
            self.open_scene_path(std::path::Path::new("assets/examples/burst_spot.ember"))
        {
            self.menu.message = Some(error);
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::Burst(_)))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.ui.shading_tab = openember_ui::ShadingTab::Lighting;
        self.ui.node_tab = 0;
        self.library.settings.splits.graph = 0.46;
        self.library.settings.splits.top = 0.50;
        self.library.settings.splits.timeline = 150.0;
        self.ui.details_scroll = 0.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Opens the 0.20.0 particle example, picks the Particle Emitter and shows
    /// the ten EmberGen tabs with the Emission rows open.
    fn shot_node_tabs(&mut self) {
        if let Err(error) =
            self.open_scene_path(std::path::Path::new("assets/examples/particles.ember"))
        {
            self.menu.message = Some(error);
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::ParticleEmitter(_)))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.details_search = String::new();
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.28;
        self.library.settings.splits.top = 0.24;
        self.library.settings.splits.timeline = 130.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// The v0.47.0 speed thresholds on the Freeze tab, with a puff cloud that
    /// shows some particles held and some moving.
    fn shot_particle_thresholds(&mut self) {
        self.shot_particle_tab(2);
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::ParticleEmitter(params) = &mut node.kind
        {
            params.freeze_threshold = 0.8;
            params.unfreeze_threshold = 2.4;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 2;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.20;
        self.library.settings.splits.timeline = 130.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// The v0.47.0 sprite lighting and shadows rows on the Rendering tab.
    fn shot_sprite_shadows(&mut self) {
        self.shot_particle_tab(8);
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::ParticleEmitter(params) = &mut node.kind
        {
            params.lit = true;
            params.shadows = true;
            params.shadow_strength = 0.65;
            params.brightness = 1.4;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 8;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.20;
        self.library.settings.splits.timeline = 130.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// The v0.47.0 OBJ mesh collider: an open funnel wire shape beside the
    /// particle cloud, with the Mesh collider rows picked.
    fn shot_mesh_collider(&mut self) {
        self.shot_particles();
        let Some(sim) = self
            .document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match node.kind {
                openember_graph::NodeKind::Simulation(_) => Some(node.id),
                _ => None,
            })
        else {
            return;
        };
        let collider = self
            .document
            .graph
            .add_node(openember_graph::NodeKind::Collider(
                openember_graph::ColliderParams {
                    kind: openember_graph::ColliderKind::Mesh,
                    mesh: Some("../meshes/funnel.obj".to_string()),
                    mesh_scale: 1.2,
                    position: [-0.1, -0.4, 0.0],
                    rotation: [0.0, 20.0, 0.0],
                    bounce: 0.6,
                    friction: 0.35,
                    preview: true,
                    colour: [0.95, 0.47, 0.16],
                    ..openember_graph::ColliderParams::default()
                },
            ));
        if let Ok(id) = collider {
            let _ = self.document.graph.add_link(
                openember_graph::PinRef::new(
                    id,
                    openember_graph::Pin::output(openember_graph::PinKind::Collider),
                ),
                openember_graph::PinRef::new(
                    sim,
                    openember_graph::Pin::input(openember_graph::PinKind::Collider),
                ),
            );
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.26;
        self.library.settings.splits.top = 0.42;
        self.library.settings.splits.timeline = 130.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// Opens the 0.20.0 particle example and leaves the viewport large, so the
    /// picture shows the soft round sprites with their colour and size over life.
    /// Picks a Particle Emitter tab for a shot of the 0.29.0 rows.
    fn shot_particle_tab(&mut self, tab: usize) {
        self.shot_particles();
        self.ui.node_tab = tab;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.20;
        self.library.settings.splits.timeline = 130.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    fn shot_particles(&mut self) {
        if let Err(error) =
            self.open_scene_path(std::path::Path::new("assets/examples/particles.ember"))
        {
            self.menu.message = Some(error);
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::ParticleEmitter(_)))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.details_search = String::new();
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.22;
        self.library.settings.splits.top = 0.68;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Opens the saved 0.15.0 node set example and picks the Spot light, so
    /// the picture shows the Spot light and Color: Selector wired into the
    /// Render node, with the Lighting tab and the spot rows in view.
    fn shot_node_set(&mut self) {
        if let Err(error) =
            self.open_scene_path(std::path::Path::new("assets/examples/spot_selector.ember"))
        {
            self.menu.message = Some(error);
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::SpotLight(_)))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.ui.shading_tab = openember_ui::ShadingTab::Lighting;
        self.ui.node_tab = 0;
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.32;
        self.library.settings.splits.timeline = 150.0;
        // Scroll to the Shading tabs, with Lighting picked. The spot rows of
        // the picked node sit below the scene groups in the same panel.
        self.ui.details_scroll = 3685.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Turns the Scene grade rows on: vibrance, saturation, brightness and a
    /// vignette, for a still that shows a changed look.
    fn shot_grade(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.ui.extras.vibrance = 0.6;
        self.ui.extras.saturation = 1.35;
        self.ui.extras.brightness = 1.1;
        self.ui.extras.vignette_intensity = 0.9;
        self.ui.extras.vignette_width = 0.5;
        self.ui.extras.dithering = 0.5;
        self.ui.extras.apply(&mut self.ui.look);
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.06;
        self.ui.details_scroll = 2650.0;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Picks the Volume Shade node of dusk_plume and sets the AO rows, for a
    /// 0.30.0 shot of the full Volume Shade parameter set.
    fn shot_shade(&mut self) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::VolumeShade(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::VolumeShade(params) = &mut node.kind
        {
            params.ao_active = 1;
            params.ao_intensity = 0.45;
            params.ao_radius = 1.2;
            params.ao_direct_scale = 0.6;
            params.ao_direct_max = 0.8;
            params.ao_emissive_scale = 0.5;
            params.ao_emissive_max = 0.7;
        }
        self.ui.node_tab = 2;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.08;
        self.library.settings.splits.timeline = 110.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Picks the Camera node of dusk_plume and sets its Transform and
    /// Backplate rows, for a 0.30.0 shot.
    fn shot_camera_backplate(&mut self) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Camera(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Camera(params) = &mut node.kind
        {
            params.backplate = true;
            params.backplate_top = [0.10, 0.14, 0.28];
            params.backplate_bottom = [0.55, 0.32, 0.20];
            params.backplate_gradient = true;
        }
        self.ui.node_tab = 4;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.08;
        self.library.settings.splits.timeline = 110.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Picks the Emitter node of dusk_plume and opens its Pressure or Visuals
    /// tab with the 0.30.0 rows set, for a shot.
    /// Opens the Mesh Import example, points it at the animated pulse sequence
    /// and picks a tab, for a 0.31.0 shot.
    fn shot_mesh_import(&mut self, tab: usize) {
        self.shot_example("assets/examples/nodes/mesh_import.ember", |kind| {
            matches!(kind, openember_graph::NodeKind::MeshImport(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::MeshImport(params) = &mut node.kind
        {
            params.mesh.path = "assets/meshes/anim/pulse.obj".to_string();
            params.mesh.mode = openember_graph::MeshMode::Collide;
            params.mesh.scale = 2.0;
            params.flow.animation_frames = 4;
            params.flow.frame_padding = 4;
            params.flow.animation_fps = 24.0;
            params.flow.preview_time = 0.125;
            params.flow.playback_rate = 1.5;
            params.flow.mesh_color = [0.36, 0.68, 0.98];
            params.flow.opacity = 0.42;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = tab;
        self.ui.details_scroll = 0.0;
    }

    /// Opens the Force example, sets one of the OpenEmber-only kinds and picks
    /// its General tab, so the rows and the viewport hint are both shown.
    fn shot_force(&mut self, kind: openember_graph::ForceKind) {
        self.shot_example("assets/examples/nodes/force.ember", |node| {
            matches!(node, openember_graph::NodeKind::Force(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Force(params) = &mut node.kind
        {
            params.kind = kind;
            params.mode = openember_graph::ForceMode::Both;
            params.strength = 2.4;
            params.size = [2.2, 2.2, 2.2];
            params.falloff = 0.65;
            params.position = [0.0, 0.1, 0.0];
            match kind {
                openember_graph::ForceKind::Wind => {
                    params.direction = [1.0, 0.2, 0.0];
                    params.rotation = [0.0, 0.0, 10.0];
                }
                openember_graph::ForceKind::Vortex => {
                    params.axis = [0.0, 1.0, 0.0];
                    params.radius = 0.9;
                    params.pull = 0.35;
                }
                _ => {
                    params.strength = 3.2;
                    params.mask = openember_graph::ChannelMask::velocity_only();
                }
            }
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
    }

    /// The v0.53 Simulation tab with CFL and max substeps in view.
    fn shot_adaptive_substeps(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        let Some(id) = self.selected_node else {
            return;
        };
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            params.adaptive_substeps = true;
            params.cfl = 0.35;
            params.max_substeps = 6;
            params.substeps = 2;
            let sim = params.to_sim_params();
            self.ui.sim = sim;
        }
        self.ui.node_tab = 1;
        self.details_search.clear();
        self.details_key_filter = openember_ui::details::KeyFilter::All;
        self.mode = ViewMode::Graph;
        self.graph_tree_open = false;
        self.layout = crate::layout::Layout::default();
        self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
    }

    /// The v0.53 Turbulence Force node with its curl-noise controls.
    fn shot_turbulence_force(&mut self) {
        self.shot_example("assets/examples/nodes/force.ember", |node| {
            matches!(node, openember_graph::NodeKind::Force(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Force(params) = &mut node.kind
        {
            params.kind = openember_graph::ForceKind::Turbulence;
            params.mode = openember_graph::ForceMode::Both;
            params.strength = 3.2;
            params.frequency = 0.5;
            params.time_scale = 1.5;
            params.animated = true;
            params.octaves = 3;
            params.seed = 42;
            params.size = [2.2, 2.2, 2.2];
            params.falloff = 0.65;
            params.position = [0.0, 0.1, 0.0];
            params.mask = openember_graph::ChannelMask::velocity_only();
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
    }

    /// The v0.53 Emitter Emission tab with both ramps enabled.
    fn shot_emitter_curves(&mut self) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Emitter(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Emitter(params) = &mut node.kind
        {
            params.density_curve = openember_graph::EmissionCurve {
                enabled: true,
                points: vec![
                    openember_graph::EmissionPoint::new(0.0, 0.2),
                    openember_graph::EmissionPoint::new(0.35, 0.9),
                    openember_graph::EmissionPoint::new(0.7, 0.6),
                    openember_graph::EmissionPoint::new(1.0, 0.0),
                ],
            };
            params.temperature_curve = openember_graph::EmissionCurve {
                enabled: true,
                points: vec![
                    openember_graph::EmissionPoint::new(0.0, 0.3),
                    openember_graph::EmissionPoint::new(0.2, 1.0),
                    openember_graph::EmissionPoint::new(0.6, 0.8),
                    openember_graph::EmissionPoint::new(1.0, 0.1),
                ],
            };
            params.show_shape = true;
        }
        self.ui.node_tab = 2;
        self.ui.details_scroll = 0.0;
        self.mode = ViewMode::Graph;
        self.layout = crate::layout::Layout::default();
        self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
    }

    /// The v0.53 curve editor on the selected emitter's emission curves.
    fn shot_emitter_curve_editor(&mut self) {
        self.shot_emitter_curves();
        let Some(id) = self.selected_node else {
            return;
        };
        self.timeline_ui.curve_emitter = Some(id.0);
        self.timeline_ui.curve_emitter_mode = true;
        self.timeline_ui.curve_emitter_selected = Some((0, 1));
        self.timeline_ui.curve_open = true;
    }

    /// The v0.54 Turbulence force with a cylinder falloff shape, its bounds
    /// and the noise domain guide drawn in the viewport.
    fn shot_force_falloff_shape(&mut self) {
        self.shot_turbulence_force();
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Force(params) = &mut node.kind
        {
            params.falloff_shape = openember_graph::ForceFalloffShape::Cylinder;
            params.size = [2.6, 2.4, 2.6];
            params.falloff = 0.45;
            params.strength = 3.6;
            params.frequency = 0.7;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        // General rows end at Octaves and Seed; Falloff Shape sits below them.
        self.ui.details_scroll = 235.0;
    }

    /// The v0.54 collider gizmo with its drag handles and the outliner tree.
    fn shot_collider_handles(&mut self) {
        self.shot_collider_rows();
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Collider(params) = &mut node.kind
        {
            params.kind = openember_graph::ColliderKind::Box;
            params.size = [1.8, 1.0, 1.8];
            params.position = [0.0, 0.45, 0.0];
            params.rotation = [0.0, 0.0, 0.0];
            params.preview = true;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.graph_tree_open = true;
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
    }

    /// The v0.54 curve editor with the preset row and curve tool buttons.
    fn shot_emitter_curve_tools(&mut self) {
        self.shot_emitter_curve_editor();
        self.timeline_ui.curve_emitter_clip[1] = Some(openember_graph::EmissionPreset::curve(
            openember_graph::EmissionPreset::Pulse,
        ));
    }

    /// Opens the Collider example on its Physics tab with the remaining rows.
    fn shot_collider_rows(&mut self) {
        self.shot_example("assets/examples/nodes/collider.ember", |kind| {
            matches!(kind, openember_graph::NodeKind::Collider(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Collider(params) = &mut node.kind
        {
            params.bounce = 0.35;
            params.friction = 0.45;
            params.gravity = 0.6;
            params.thickness = 0.06;
            params.one_way = true;
            params.normal = [0.0, 1.0, 0.0];
            params.preview = true;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 2;
        self.ui.details_scroll = 0.0;
    }

    /// Swaps the old volume processing node of an example for one of the
    /// 0.32.0 split nodes, sets its rows and opens its tab, for a shot.
    fn shot_volume_processing(&mut self, which: &str) {
        let path = match which {
            "remap" => "assets/examples/nodes/remap.ember",
            "transform" => "assets/examples/nodes/transform.ember",
            "blend" => "assets/examples/nodes/blend.ember",
            _ => "assets/examples/nodes/blur.ember",
        };
        self.shot_example(path, |kind| match which {
            "remap" => matches!(kind, openember_graph::NodeKind::Remap(_)),
            "transform" => matches!(kind, openember_graph::NodeKind::Transform(_)),
            "blend" => matches!(kind, openember_graph::NodeKind::Blend(_)),
            _ => matches!(kind, openember_graph::NodeKind::Blur(_)),
        });
        let mut tab = 0usize;
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
        {
            match which {
                "blur" => {
                    node.name = "Volume Processing: Blur".to_string();
                    node.kind =
                        openember_graph::NodeKind::VolumeBlur(openember_graph::VolumeBlurParams {
                            post_process: openember_graph::PostProcessMode::None,
                            motion_blur_intensity: 0.75,
                            smoke_style: openember_graph::ChannelStyle::Gaussian,
                            temperature_style: openember_graph::ChannelStyle::Gaussian,
                            sharpen: [0.45, -0.20, 0.30, 0.10, 0.25],
                            dilate: [0.35, 0.20, 0.15, 0.10, 0.05],
                            dilate_softness: 0.25,
                            ..openember_graph::VolumeBlurParams::default()
                        });
                }
                "remap" => {
                    node.name = "Volume Processing: Remap".to_string();
                    node.kind = openember_graph::NodeKind::VolumeRemap(
                        openember_graph::VolumeRemapParams {
                            active: true,
                            source: openember_graph::ModSource::Smoke,
                            noise_scale: 2.0,
                            noise_speed: 0.5,
                            noise_octaves: 4,
                            target: openember_graph::ModTarget::Smoke,
                            operator: openember_graph::ModOperator::Multiply,
                            target_range: [0.2, 1.0],
                            remapping_curve: [0.0, 0.2, 0.8, 1.0],
                            masking_source: openember_graph::ModSource::None,
                            masking_range: [0.05, 0.5],
                            ..openember_graph::VolumeRemapParams::default()
                        },
                    );
                }
                "transform" => {
                    node.name = "Volume Processing: Transform".to_string();
                    node.kind = openember_graph::NodeKind::VolumeTransform(
                        openember_graph::VolumeTransformParams {
                            slice_on: true,
                            slice_offset: 0.18,
                            slice_width: 0.25,
                            slice_ramp: 1.4,
                            slice_axis: openember_graph::SliceAxis::X,
                            ..openember_graph::VolumeTransformParams::default()
                        },
                    );
                    tab = 1;
                }
                "blend" => {
                    node.name = "Volume Processing: Blend".to_string();
                    node.kind = openember_graph::NodeKind::VolumeBlend(
                        openember_graph::VolumeBlendParams {
                            mode: openember_graph::VolumeBlend::Multiply,
                            factor: 0.65,
                            blend_smoke: true,
                            blend_temperature: true,
                            blend_age: false,
                            ..openember_graph::VolumeBlendParams::default()
                        },
                    );
                }
                _ => {}
            }
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = tab;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.32;
        self.library.settings.splits.top = 0.08;
        self.library.settings.splits.timeline = 110.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Opens the mesh import example on its Mask tab with the velocity gate on
    /// and the Y axis unchecked, for a 0.32.0 shot.
    fn shot_mesh_mask_velocity(&mut self) {
        self.shot_mesh_import(7);
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::MeshImport(params) = &mut node.kind
        {
            params.flow.mask_velocity = true;
            params.flow.mask.velocity = [true, false, true];
            params.flow.mask.density = true;
            params.flow.mask.temperature = true;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 7;
        self.ui.details_scroll = 0.0;
    }

    /// Opens one example file and selects its first matching node.
    fn shot_example(&mut self, path: &str, pick: impl Fn(&openember_graph::NodeKind) -> bool) {
        if std::env::var("OPENEMBER_PRESET").is_err() {
            // The node examples are project files (`format: ember-project`),
            // so open the wrapped document rather than a bare scene.
            let result = openember_graph::Project::load(std::path::Path::new(path))
                .map_err(|error| error.to_string())
                .and_then(|project| {
                    self.document_path = Some(std::path::PathBuf::from(path));
                    self.open_document(project.document)
                });
            if let Err(error) = result {
                self.menu.message = Some(error);
            }
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| pick(&node.kind))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.details_search = String::new();
        self.library.settings.splits.graph = 0.34;
        self.library.settings.splits.top = 0.30;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
    }

    fn shot_emitter_tab(&mut self, tab: usize) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Emitter(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Emitter(params) = &mut node.kind
        {
            params.pressure = 2.5;
            params.pressure_falloff = 0.25;
            params.show_shape = true;
            params.visual_scale = 1.5;
            params.visual_color = [0.96, 0.52, 0.16];
        }
        self.ui.node_tab = tab;
        self.ui.details_scroll = 0.0;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.08;
        self.library.settings.splits.timeline = 110.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Opens the Export window on VDB with the extra grids of the node listed,
    /// each off, for a shot.
    /// Prepares the render queue window for a headless capture. The running
    /// shot starts a real job on the worker and waits for its first frames.
    fn shot_queue(&mut self, running: bool, empty: bool) {
        let path = std::env::temp_dir().join(format!(
            "openember-queue-shot-{}-{}.json",
            std::process::id(),
            if running {
                "run"
            } else if empty {
                "empty"
            } else {
                "jobs"
            }
        ));
        let _ = std::fs::remove_file(&path);
        self.queue_ui = crate::queue_panel::QueueUi::at_path(path);
        let scene = std::path::PathBuf::from("assets/samples/campfire-night.ember");
        self.queue_ui.shot_prepare(empty, running, &scene);
        self.queue_ui.open = true;
    }

    fn shot_export(&mut self) {
        self.shot_grids();
        let format = std::env::var("OPENEMBER_EXPORT")
            .ok()
            .and_then(|name| openember_io::export::Format::from_name(&name))
            .unwrap_or(openember_io::export::Format::Vdb);
        self.export.open_on(format);
        if format == openember_io::export::Format::Vdb {
            let mut settings = self.export.settings().clone();
            settings.vdb_compression = openember_io::VdbCompression::Zip;
            settings.vdb_background = 0.25;
            self.export.set_settings(settings);
        }
        // The window sits at the left of the viewport, clear of the details.
        self.library.settings.splits.graph = 0.3;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// The v0.49.0 export window: VDB format, all four field checkboxes ticked,
    /// a frame range and a destination folder.
    fn shot_vdb_export(&mut self) {
        self.shot_export();
        let mut settings = self.export.settings().clone();
        settings.format = openember_io::export::Format::Vdb;
        settings.name = "fireball".to_string();
        settings.folder = std::path::PathBuf::from("out");
        settings.start = 0;
        settings.end = 120;
        settings.vdb_compression = openember_io::VdbCompression::None;
        settings.vdb_background = 0.0;
        settings.vdb_fields = openember_io::VdbField::ALL.to_vec();
        self.export.set_settings(settings);
        self.export.open_on(openember_io::export::Format::Vdb);
        self.library.settings.splits.graph = 0.3;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// The v0.49.0 VDB Import node: a real file read into the node, the
    /// density or temperature source control, and the imported volume seeded
    /// into the live solver. With `viewport_only` the viewport fills the body.
    fn shot_vdb_import(&mut self, source: openember_graph::VdbSource, viewport_only: bool) {
        if let Err(error) = self.open_library_preset("vortex_plume") {
            self.menu.message = Some(error);
        }
        if let Some(id) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::Simulation(_)))
            .map(|node| node.id)
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            params.grid_resolution = 64;
        }
        let file = crate::mesh_root::repo_root().join("samples/vdb/plume_48.vdb");
        let params = openember_graph::VdbImportParams {
            path: file.to_string_lossy().into_owned(),
            source,
            scale: 1.15,
            threshold: 0.001,
            ..Default::default()
        };
        let Ok(id) = self
            .document
            .graph
            .add_node(openember_graph::NodeKind::VdbImport(params))
        else {
            return;
        };
        let root = crate::mesh_root::root_for(self.document_path.as_deref());
        crate::import_files::load_all(&mut self.document, &root);
        self.document.name = "vdb_import".to_string();
        self.canvas.selection = vec![id];
        self.selected_node = Some(id);
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.details_search.clear();
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
        self.ui.playing = false;
        self.library.settings.splits.graph = 0.26;
        self.library.settings.splits.top = 0.28;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        if viewport_only {
            self.layout.maximized = Some(crate::layout::Pane::Viewport);
        }
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// The v0.52.0 Performance panel on its Benchmark tab. View 0 shows the
    /// empty state, view 1 the current report compared with the v0.51.0
    /// baseline (PASS line and Compare with baseline column) and view 2 the
    /// running state with that baseline loaded.
    fn shot_bench(&mut self, view: u8) {
        self.profiler_panel_open = true;
        self.bench.tab = crate::bench_state::BenchTab::Benchmark;
        self.bench.running = false;
        self.bench.message = None;
        let repo = std::fs::canonicalize(crate::mesh_root::repo_root())
            .unwrap_or_else(|_| crate::mesh_root::repo_root());
        let path = repo.join("docs/benchmarks/v0.52.0.json");
        let baseline = repo.join("docs/benchmarks/v0.51.0.json");
        if view == 0 {
            self.bench.clear();
            self.bench.clear_baseline();
            self.bench.report_path = std::path::PathBuf::from("bench-report.json");
            self.bench.baseline_text = "bench-baseline.json".to_owned();
            return;
        }
        self.bench.load_from(&path);
        self.bench.load_baseline_from(&baseline);
        self.bench.report_path = std::path::PathBuf::from("docs/benchmarks/v0.52.0.json");
        self.bench.baseline_text = "docs/benchmarks/v0.51.0.json".to_owned();
        if view == 2 {
            self.bench.running = true;
            self.bench.message = None;
        }
    }

    /// The v0.50.0 VDB Import inspector for a real numbered sequence: frame
    /// range, playback, field mapping onto a named grid, trilinear resampling
    /// and composition with the live simulation volume. View 0 shows the
    /// sequence and mapping rows, view 1 scrolls to the remap and composition
    /// controls, view 2 maximizes the viewport to show the composed volume.
    fn shot_vdb_polish(&mut self, view: u8) {
        if let Err(error) = self.open_library_preset("vortex_plume") {
            self.menu.message = Some(error);
        }
        if let Some(id) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::Simulation(_)))
            .map(|node| node.id)
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            params.grid_resolution = 64;
        }
        let repo = std::fs::canonicalize(crate::mesh_root::repo_root())
            .unwrap_or_else(|_| crate::mesh_root::repo_root());
        let template = repo.join("samples/vdb/sequence/fireball_{frame}.vdb");
        let mut field_map = openember_graph::VdbFieldMap::default();
        // Show a real remap: the fuel field reads the file's temperature grid.
        field_map.set(openember_graph::VdbSource::Fuel, "temperature");
        let params = openember_graph::VdbImportParams {
            path: template.to_string_lossy().into_owned(),
            source: openember_graph::VdbSource::Density,
            field_map,
            resample: openember_graph::VdbResample::Trilinear,
            composite: if view == 0 {
                openember_graph::VdbComposite::Max
            } else {
                openember_graph::VdbComposite::Add
            },
            sequence: true,
            first_frame: 0,
            last_frame: 2,
            frame_padding: 4,
            scale: 0.85,
            threshold: 0.001,
            ..Default::default()
        };
        let Ok(id) = self
            .document
            .graph
            .add_node(openember_graph::NodeKind::VdbImport(params))
        else {
            return;
        };
        let root = crate::mesh_root::root_for(self.document_path.as_deref());
        crate::import_files::load_all(&mut self.document, &root);
        self.document.name = "vdb_sequence".to_string();
        self.canvas.selection = vec![id];
        self.selected_node = Some(id);
        self.ui.frame = if view == 0 { 1 } else { 2 };
        self.ui.elapsed = self.ui.frame as f64 * self.ui.sim.dt as f64;
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.details_search.clear();
        self.ui.node_tab = 0;
        self.ui.details_scroll = if view == 1 { 420.0 } else { 0.0 };
        self.ui.playing = false;
        self.library.settings.splits.graph = 0.26;
        // Leave the inspector tall enough to show the sequence, field mapping,
        // resample and composition rows together in the first two views.
        self.library.settings.splits.top = if view == 0 { 0.10 } else { 0.14 };
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        if view == 2 {
            self.layout.maximized = Some(crate::layout::Pane::Viewport);
        }
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// Opens the grid size list at the top of the Simulation details, for a shot.
    ///
    /// The details column takes most of the height, so the sizes the slab
    /// solver makes real - 512³ and 768³ - sit in the picture with the memory
    /// each one needs.
    fn shot_sizes(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.library.settings.splits.graph = 0.24;
        // `top` is the share of the column the node graph takes, so a small
        // share leaves the details tall enough for the whole size list.
        self.library.settings.splits.top = 0.08;
        // The Domain tab carries the Domains list, settings and the Grids list.
        self.ui.node_tab = 0;
        self.ui.details_scroll = 860.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// Opens the Curves window with a few keys on the picked node, for a shot.
    fn shot_key_list(&mut self) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.timeline_ui.curve_open = true;
        self.timeline_ui.selected = Some("sim.buoyancy".to_string());
        for (frame, value) in [(0u32, 0.4f32), (30, 1.1), (60, 0.7), (90, 1.6)] {
            self.document.timeline.set_key("sim.buoyancy", frame, value);
        }
        self.document.timeline.set_interpolation(
            "sim.buoyancy",
            30,
            openember_graph::Interpolation::Bezier,
        );
        self.document
            .timeline
            .set_handle("sim.buoyancy", 30, true, [11.0, 0.9]);
        self.document
            .timeline
            .set_handle("sim.buoyancy", 30, false, [-9.0, 0.15]);
        // A second and third channel give the curve editor more than one row.
        for (frame, value) in [(0u32, 1.4f32), (30, 2.2), (60, 2.6), (90, 1.8)] {
            self.document
                .timeline
                .set_key("sim.temperature", frame, value);
        }
        self.document.timeline.set_interpolation(
            "sim.temperature",
            30,
            openember_graph::Interpolation::Smooth,
        );
        for (frame, value) in [(0u32, 0.9f32), (45, 1.6), (90, 1.1)] {
            self.document.timeline.set_key("sim.fuel", frame, value);
        }
        self.document.timeline.set_loop_area(Some(15), Some(105));
        self.document.timeline.snap_step = 5;
        self.timeline_ui.curve_selected = Some(("sim.buoyancy".to_string(), 30));
        self.ui.frame = 45;
        self.apply_keys();
        // The window sits above the timeline, over the quiet viewport.
        self.library.settings.splits.timeline = 210.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// Fills the timeline panel with camera, simulation and render tracks, a
    /// turntable orbit, and keys with linear, smooth and step curves.
    fn shot_timeline(&mut self) {
        if std::env::var("OPENEMBER_PRESET").is_err()
            && let Err(error) = self.open_library_preset("vortex_plume")
        {
            self.menu.message = Some(error);
        }
        let timeline = &mut self.document.timeline;
        timeline.start = 0;
        timeline.end = 119;
        timeline.fps = 60;
        timeline.looping = true;
        timeline.set_key("sim.buoyancy", 0, 0.4);
        timeline.set_key("sim.buoyancy", 40, 3.2);
        timeline.set_interpolation("sim.buoyancy", 0, openember_graph::Interpolation::Smooth);
        timeline.set_key("sim.buoyancy", 80, 1.0);
        timeline.set_key("render.exposure", 10, 0.6);
        timeline.set_key("render.exposure", 70, 2.4);
        timeline.set_interpolation("render.exposure", 10, openember_graph::Interpolation::Step);
        timeline.set_key("emitter.fuel", 0, 0.8);
        timeline.set_key("emitter.fuel", 60, 2.4);
        timeline.set_key("camera.fov", 0, 42.0);
        timeline.set_key("camera.fov", 90, 58.0);
        self.add_turntable();
        self.ui.frame = 45;
        // The preset load marks the canvas edited for undo; the capture must
        // keep frame 45 instead of rebuilding the scene on the first frame.
        self.graph_dirty = false;
        self.canvas.edited = false;
        self.ui.playing = false;
        self.timeline_ui.selected = Some("sim.buoyancy".to_string());
        self.timeline_ui.show_seconds = false;
        self.apply_keys();
        self.library.settings.splits.timeline = 380.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.layout.maximized = Some(crate::layout::Pane::Timeline);
    }

    /// Opens a preset and picks the first node of a kind, for a headless shot.
    /// A filter is typed into the node details, so its rows sit at the top of
    /// the panel instead of under the scene groups.
    /// Scene materials and camera tools: the Concrete ground preset, shadow
    /// catcher on, a loaded Radiance sky HDR path and the rotation gizmo.
    fn shot_materials(&mut self) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        if let Some(render_id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(render_id)
            && let openember_graph::NodeKind::Render(params) = &mut node.kind
        {
            params.scene_on = true;
            params.ground_material = openember_graph::GroundMaterial::Concrete;
            params.scene_ground_a = params.ground_material.color_a();
            params.scene_ground_b = params.ground_material.color_b();
            params.scene_checker = params.ground_material.checker();
            params.shadow_catcher = true;
            params.sky_hdr = match std::env::var("OPENEMBER_MATERIALS_STATE").as_deref() {
                Ok("empty") => String::new(),
                Ok("error") => "assets/samples/missing-sky.hdr".to_string(),
                _ => "assets/samples/sky_dusk.hdr".to_string(),
            };
            params.rotation_gizmo = true;
            params.stage_ground = false;
            params.exposure = 1.4;
            params.bloom_strength = 0.2;
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.viewport_tab = crate::app::ViewportTab::Scene;
        self.library.settings.view.bounds = true;
        self.library.settings.view.shapes = true;
        self.library.settings.view.camera_gizmo = true;
        self.library.settings.view.manipulators = true;
        self.library.settings.view.tool = 1; // Rotate
        self.render_settings_open = true;
        self.render_settings_scroll = Some(970.0);
        self.library.settings.splits.graph = 0.28;
        self.library.settings.splits.top = 0.24;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
    }

    /// The 0.37.0 render quality shot: a smoke preset with a Volumetric
    /// Light wired in, and the Render Settings panel open or closed.
    /// The v0.46.0 render shots: the Render node's Render tab with the new
    /// render settings, lighting, scattering, colour mapping and ramps set,
    /// and a Reinhard grade so the live preview shows it.
    fn shot_v046_render(&mut self, scroll: f32) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        if let Some(id) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Render(params) = &mut node.kind
        {
            params.render_resolution = 512;
            params.render_samples = 32;
            params.render_quality = "high".to_string();
            params.tonemap = "reinhard".to_string();
            params.exposure = 1.4;
            params.gamma = 2.2;
            params.light_azimuth = 24.0;
            params.light_elevation = 52.0;
            params.ambient_light = 0.08;
            params.shadow_softness = 0.55;
            params.self_shadow_distance = 1.1;
            params.scatter_albedo = [0.88, 0.8, 0.72];
            params.multiple_scattering = 0.65;
            params.emission_ramp_on = true;
            params.emission_temperature_ramp = vec![
                [0.75, 0.12, 0.03, 0.0, 0.25],
                [1.0, 0.55, 0.14, 0.35, 1.1],
                [1.0, 0.9, 0.7, 0.7, 2.2],
                [0.92, 0.96, 1.0, 1.0, 3.4],
            ];
            params.emission_density_ramp = vec![
                [0.85, 0.9, 1.0, 0.0, 0.6],
                [1.0, 1.0, 1.0, 0.5, 1.2],
                [1.0, 0.96, 0.9, 1.0, 1.6],
            ];
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        self.details_search.clear();
        self.ui.details_scroll = scroll;
        self.ui.playing = false;
        self.mode = ViewMode::Graph;
        self.graph_tree_open = false;
        self.layout = crate::layout::Layout::default();
        self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
    }

    /// The v0.46.0 AOV export shot: the export window on EXR layers with the
    /// ten core AOVs ticked over a Render viewport showing the Shadow pass.
    fn shot_v046_aov_export(&mut self) {
        self.shot_node("dusk_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        self.document.graph.set_export_all_passes(true);
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.export.shot_aov_layers();
        self.viewport_tab = crate::app::ViewportTab::Render;
        self.pass = openember_render::Pass::Shadow;
        let view = &mut self.library.settings.view;
        crate::pass_kind::set_kind(view, "beauty", crate::pass_kind::PassKind::Combined);
        self.ui.playing = false;
        self.mode = ViewMode::Graph;
        self.graph_tree_open = false;
        self.layout = crate::layout::Layout::default();
        self.layout.maximized = Some(crate::layout::Pane::Graph);
    }

    fn shot_render_settings(&mut self, panel: bool) {
        // The panel view uses a smoke preset with no particle dots, so no
        // viewport overlay lands on the panel; the lit view uses the dense
        // dusk plume.
        let preset = if panel { "thin_haze" } else { "dusk_plume" };
        self.shot_node(preset, "", |kind| {
            matches!(kind, openember_graph::NodeKind::Render(_))
        });
        let render_id = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, openember_graph::NodeKind::Render(_)))
            .map(|node| node.id);
        if let Some(render_id) = render_id {
            if !self
                .document
                .graph
                .nodes()
                .iter()
                .any(|node| matches!(node.kind, openember_graph::NodeKind::VolumeLight(_)))
            {
                let params = openember_graph::VolumeLightParams {
                    enabled: true,
                    kind: "directional".to_string(),
                    color: [1.0, 0.58, 0.24],
                    intensity: 10.0,
                    position: [-0.55, 0.35, 0.85],
                    direction: [1.0, -0.4, 0.25],
                    falloff: 2.6,
                    angle: 14.0,
                    shadow_density: 2.4,
                };
                if let Ok(id) = self
                    .document
                    .graph
                    .add_node(openember_graph::NodeKind::VolumeLight(params))
                {
                    let _ = self.document.graph.add_link(
                        openember_graph::PinRef::new(
                            id,
                            openember_graph::Pin::output(openember_graph::PinKind::Scene),
                        ),
                        openember_graph::PinRef::new(
                            render_id,
                            openember_graph::Pin::input(openember_graph::PinKind::Scene),
                        ),
                    );
                    let render_pos = self
                        .document
                        .graph
                        .node(render_id)
                        .and_then(|node| node.position);
                    if let Some([x, y]) = render_pos {
                        self.document.graph.set_position(id, [x - 250.0, y + 80.0]);
                    }
                }
            }
            if let Some(openember_graph::NodeKind::Render(params)) =
                self.document.graph.node(render_id).map(|node| &node.kind)
            {
                let mut look = crate::look_map::look_from(params);
                crate::scene_map::apply(&self.document.graph, &mut look);
                self.ui.look = look;
            }
        }
        self.render_settings_open = panel;
        self.library.settings.splits.graph = 0.31;
        self.library.settings.splits.top = 0.24;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
    }

    /// The v0.44.0 domain captures: a two-domain scene in the Simulation
    /// view with the Domains tab, one domain alone, the Domains list open in
    /// Node Details, or the composite with the list order changed.
    fn shot_domains(&mut self, mode: usize) {
        self.shot_node("vortex_plume", "", |kind| {
            matches!(kind, openember_graph::NodeKind::Simulation(_))
        });
        self.ui.resolution = Resolution::Draft;
        self.picked_resolution = Resolution::Draft;
        let seed = self.ui.sim.turbulence_seed;
        if let Some(node) = self.selected_node
            && let Some(node) = self.document.graph.node_mut(node)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            let mut core = openember_graph::SimDomain::main(24, 2, None).with_name("Core");
            core.bounds_min = [0.16, 0.04, 0.16];
            core.bounds_max = [0.84, 0.96, 0.84];
            core.projection = openember_graph::DomainProjection::Fast;
            core.blend = openember_graph::DomainBlend::Replace;
            core.seed = seed.wrapping_add(11);
            let mut embers = openember_graph::SimDomain::main(16, 1, None).with_name("Embers");
            embers.bounds_min = [0.28, 0.10, 0.28];
            embers.bounds_max = [0.72, 0.86, 0.72];
            embers.projection = openember_graph::DomainProjection::Fast;
            embers.blend = openember_graph::DomainBlend::Add;
            embers.step_scale = 1.2;
            embers.seed = seed.wrapping_add(29);
            params.turbulence = 0.15;
            params.buoyancy = 1.1;
            params.domains = if mode == 3 {
                vec![embers, core]
            } else {
                vec![core, embers]
            };
        }
        if let Err(error) = self.apply_graph() {
            self.menu.message = Some(error);
        }
        self.ui.node_tab = 0;
        self.ui.details_scroll = 0.0;
        self.ui.domain_selected = 0;
        self.ui.playing = false;
        match mode {
            1 => {
                self.ui.domain_view = openember_ui::DomainView::Single(0);
                self.ui.domain_selected = 0;
                self.mode = ViewMode::Viewport;
                self.library.settings.splits.graph = 0.36;
                self.library.settings.splits.top = 0.42;
                self.library.settings.splits.timeline = 120.0;
            }
            2 => {
                self.ui.domain_view = openember_ui::DomainView::Composite;
                self.mode = ViewMode::Graph;
                self.library.settings.splits.graph = 0.34;
                self.library.settings.splits.top = 0.30;
                self.library.settings.splits.timeline = 120.0;
                self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
                self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
            }
            _ => {
                self.ui.domain_view = if mode == 4 {
                    openember_ui::DomainView::Boxes
                } else {
                    openember_ui::DomainView::Composite
                };
                self.mode = ViewMode::Viewport;
                self.library.settings.splits.graph = 0.36;
                self.library.settings.splits.top = 0.42;
                self.library.settings.splits.timeline = 120.0;
            }
        }
        if !matches!(mode, 2) {
            self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        }
        self.canvas_needs_fit = true;
        self.rebuild_grids();
        self.reset_domains();
    }

    /// The v0.45.0 Domains tab with two domains on different presets,
    /// pressure counts, advection schemes and sub-grid octaves.
    fn shot_solver_domain(&mut self) {
        self.shot_domains(2);
        let Some(id) = self.selected_node else {
            return;
        };
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            if let Some(core) = params.domains.get_mut(0) {
                core.set_projection(openember_core::ProjectionPreset::High);
                core.pressure_iterations = 48;
                core.projection_relax = 0.9;
                core.advection = openember_graph::DomainAdvection::MacCormack;
                core.subgrid_strength = 0.5;
                core.subgrid_scale = 2.5;
                core.subgrid_octaves = 3;
            }
            if let Some(embers) = params.domains.get_mut(1) {
                embers.set_projection(openember_core::ProjectionPreset::Normal);
                embers.advection = openember_graph::DomainAdvection::MacCormack;
                embers.subgrid_strength = 0.25;
                embers.subgrid_scale = 3.5;
                embers.subgrid_octaves = 2;
            }
        }
        self.ui.node_tab = 0;
        self.ui.domain_selected = 0;
        self.ui.details_scroll = 0.0;
        self.mode = ViewMode::Graph;
        self.library.settings.splits.graph = 0.30;
        self.library.settings.splits.top = 0.18;
        self.library.settings.splits.timeline = 110.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.layout.maximized = Some(crate::layout::Pane::NodeInfo);
        self.reset_domains();
    }

    /// The v0.45.0 two-domain scene running with MacCormack and three octaves
    /// of sub-grid curl noise, the Solver tab open beside it.
    fn shot_solver_running(&mut self) {
        self.shot_domains(0);
        let Some(id) = self.selected_node else {
            return;
        };
        if let Some(node) = self.document.graph.node_mut(id)
            && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
        {
            params.set_projection_preset(openember_core::ProjectionPreset::High);
            params.set_pressure_iterations(48);
            params.set_advection_scheme(openember_graph::DomainAdvection::MacCormack);
            params.subgrid_strength = 0.5;
            params.subgrid_scale = 2.5;
            params.subgrid_octaves = 3;
            if let Some(core) = params.domains.get_mut(0) {
                core.set_projection(openember_core::ProjectionPreset::High);
                core.pressure_iterations = 48;
                core.projection_relax = 0.9;
                core.advection = openember_graph::DomainAdvection::MacCormack;
                core.subgrid_strength = 0.5;
                core.subgrid_scale = 2.5;
                core.subgrid_octaves = 3;
            }
            if let Some(embers) = params.domains.get_mut(1) {
                embers.set_projection(openember_core::ProjectionPreset::Normal);
                embers.advection = openember_graph::DomainAdvection::MacCormack;
                embers.subgrid_strength = 0.25;
                embers.subgrid_scale = 3.5;
                embers.subgrid_octaves = 2;
            }
            let sim = params.to_sim_params();
            self.ui.sim = sim;
        }
        self.ui.node_tab = 3;
        self.ui.details_scroll = 0.0;
        self.ui.domain_selected = 0;
        self.ui.playing = false;
        self.ui.domain_view = openember_ui::DomainView::Composite;
        self.mode = ViewMode::Viewport;
        self.library.settings.splits.graph = 0.36;
        self.library.settings.splits.top = 0.42;
        self.library.settings.splits.timeline = 120.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
        self.rebuild_grids();
        self.reset_domains();
    }

    fn shot_node(
        &mut self,
        preset: &str,
        filter: &str,
        pick: impl Fn(&openember_graph::NodeKind) -> bool,
    ) {
        if std::env::var("OPENEMBER_PRESET").is_err()
            && let Err(error) = self.open_library_preset(preset)
        {
            self.menu.message = Some(error);
        }
        if let Some(node) = self
            .document
            .graph
            .nodes()
            .iter()
            .find(|node| pick(&node.kind))
        {
            let id = node.id;
            self.canvas.selection = vec![id];
            self.selected_node = Some(id);
        }
        self.details_search = filter.to_string();
        // The node details take more of the column than the graph, so the rows
        // of the node being shown fit in the picture.
        self.library.settings.splits.graph = 0.34;
        self.library.settings.splits.top = 0.30;
        self.library.settings.splits.timeline = 150.0;
        self.layout = crate::layout::Layout::from_settings(&self.library.settings.splits);
        self.canvas_needs_fit = true;
    }

    pub(crate) fn new(event_loop: &ActiveEventLoop) -> Result<Self, AppError> {
        // A screenshot run can ask for a larger window than the default, so
        // the whole workspace fits in one picture.
        let (width, height) = std::env::var("OPENEMBER_WINDOW")
            .ok()
            .and_then(|text| window_size(&text))
            .unwrap_or((INITIAL_WIDTH, INITIAL_HEIGHT));
        let window = Arc::new(
            event_loop.create_window(
                Window::default_attributes()
                    .with_title("OpenEmber")
                    .with_inner_size(LogicalSize::new(width, height))
                    .with_min_inner_size(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT)),
            )?,
        );
        let gpu = Gpu::new(Arc::clone(&window))?;
        let forced_cpu = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
        let cpu_mode = gpu.software || forced_cpu;
        let cpu_notice = cpu_notice_for(gpu.software, forced_cpu);
        let parts = Parts {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            format: gpu.config.format,
            size: [gpu.config.width, gpu.config.height],
            adapter_name: gpu.adapter_info.name.clone(),
            cpu_mode,
            cpu_notice,
            frame: None,
        };
        let mut app = Self::assemble(parts)?;
        // Only the window shows the start card when no project or preset was
        // picked by the capture hooks; an opened project shows its panels.
        app.start_state = std::env::var("OPENEMBER_PROJECT").is_err()
            && std::env::var("OPENEMBER_PRESET").is_err();
        app.egui_winit = Some(egui_winit::State::new(
            app.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        ));
        app.window = Some(window);
        app.gpu = Some(gpu);
        Ok(app)
    }

    /// Builds everything a frame needs except the window, the surface and the
    /// egui input state, so a headless capture runs the same code as the window.
    pub(crate) fn assemble(parts: Parts) -> Result<Self, AppError> {
        let parts_frame = parts.frame;
        let mut ui = UiState::default();
        let picked_resolution = ui.resolution;
        if parts.device.limits().max_texture_dimension_3d < 128 {
            ui.resolution = Resolution::Preview;
        }
        ui.sim = ui.preset.params();
        ui.render = ui.preset.render();
        let document = plume_document();
        apply_compiled(&document, &mut ui)?;
        let grid = ui.resolution.grid();
        let mut solver = AppSolver::new(
            parts.device.clone(),
            parts.queue.clone(),
            grid,
            parts.cpu_mode,
        )
        .map_err(|err| AppError::Simulation(err.to_string()))?;
        let steps = preset_source::seed(&mut solver, grid, ui.preset, &ui.sim, ui.resolution)?;
        // The details list shows the memory this solver measured.
        ui.bytes_per_cell = solver.bytes_per_cell();
        ui.gpu_budget = solver.buffer_limit();
        ui.frame = steps;
        ui.elapsed = steps as f64 * ui.sim.dt as f64;
        let renderer = VolumeRenderer::new(&parts.device, &parts.queue, parts.format)?;
        let egui_ctx = egui::Context::default();
        openember_ui::fonts::install(&egui_ctx);
        let theme = openember_ui::theme::Theme::from_env();
        theme.set_current(&egui_ctx);
        let light = std::env::var("OPENEMBER_LIGHT").is_ok();
        openember_ui::theme::set_light_mode(light);
        egui_ctx.set_theme(if light {
            egui::ThemePreference::Light
        } else {
            egui::ThemePreference::Dark
        });
        let dark_style = theme.style();
        let light_style = openember_ui::theme::light_style();
        egui_ctx.set_style_of(egui::Theme::Dark, dark_style);
        egui_ctx.set_style_of(egui::Theme::Light, light_style);
        let egui_renderer = egui_wgpu::Renderer::new(
            &parts.device,
            parts.format,
            egui_wgpu::RendererOptions::default(),
        );
        let library = LibraryState::default();
        let keys = crate::shortcuts::KeyMap::from_settings(&library.settings.keys);
        let layout = crate::layout::Layout::from_settings(&library.settings.splits);
        let mut app = Self {
            last_key: None,
            window: None,
            gpu: None,
            device: parts.device,
            queue: parts.queue,
            format: parts.format,
            size: parts.size,
            adapter_name: parts.adapter_name,
            cpu_mode: parts.cpu_mode,
            cpu_notice: parts.cpu_notice,
            egui_ctx,
            egui_winit: None,
            egui_renderer,
            renderer,
            solver,
            second: None,
            second_physics: None,
            grid,
            applied_resolution: ui.resolution,
            applied_preset: ui.preset,
            ui,
            menu: MenuState::default(),
            document,
            graph_emitters: Vec::new(),
            graph_forces: Vec::new(),
            graph_masks: Vec::new(),
            graph_colliders: Vec::new(),
            graph_mask_grids: Vec::new(),
            graph_force_scale: 1.0,
            theme,
            selected_node: None,
            canvas: graph_canvas::Canvas::default(),
            mode: ViewMode::Viewport,
            graph_dirty: false,
            canvas_needs_fit: false,
            pass: openember_render::Pass::Beauty,
            export: crate::export_panel::ExportPanel::default(),
            variations: crate::variations_panel::VariationsPanel::default(),
            project_manager: crate::project_manager::ProjectManager::default(),
            recents: openember_library::Recents::load(&openember_library::recents_path()),
            start_state: false,
            grids: crate::multigrid::ExtraGrids::default(),
            domains: openember_core::DomainRuntime::new(),
            domain_volume: None,
            domain_pressure: None,
            domain_age: None,
            document_path: None,
            workbench: false,
            timeline_ui: crate::timeline_bar::TimelineUi::default(),
            turntable_requested: false,
            timing: crate::timing::Timing::default(),
            stats: crate::stats::Stats::default(),
            adaptive: crate::stats::Adaptive::default(),
            show_stats: std::env::var("OPENEMBER_STATS").is_ok(),
            statistics_open: false,
            profiler: openember_core::Profiler::new(),
            profiler_panel_open: false,
            profiler_note: String::new(),
            bench: crate::bench_state::BenchState::new(),
            last_ui_ms: 0.0,
            pending_profile: None,
            render_settings_open: false,
            render_settings_scroll: None,
            queue_ui: crate::queue_panel::QueueUi::new(),
            picked_resolution,
            particle_count: 0,
            library,
            keys,
            shortcuts: crate::shortcuts::ShortcutsUi::default(),
            hotkeys: crate::shortcuts::HelpUi::default(),
            preferences_ui: crate::preferences::PreferencesUi::default(),
            autosave_clock: std::time::Instant::now(),
            hover: None,
            layout,
            info_tab: crate::app::InfoTab::Properties,
            viewport_tab: crate::app::ViewportTab::Scene,
            preview: crate::preview_channels::PreviewState::default(),
            view_menu_open: false,
            graph_search: String::new(),
            graph_tree_open: true,
            graph_tree: crate::graph_toolbar::TreeState::default(),
            graph_message: String::new(),
            details_search: String::new(),
            details_key_filter: openember_ui::details::KeyFilter::All,
            details_menu_force: false,
            row_overrides: crate::node_details::States::new(),
            selected_row: None,
            graph_area: egui::Rect::NOTHING,
            graph_search_focus: false,
            details_search_focus: false,
            palette: crate::palette::Palette::default(),
            tracker: crate::node_details::Tracker::default(),
            graph_rect: None,
            seek_job: None,
            interaction_until: None,
        };
        app.apply_preferences();
        app.bench.load_last();
        if let Some(pass) = crate::viewport_bar::from_env() {
            app.pass = pass;
            app.document.graph.set_render_pass(pass.name());
            app.ui.look.pass = pass.id();
        }
        if std::env::var("OPENEMBER_EXPORT").is_ok() {
            app.export.open = true;
        }
        if graph_canvas::debug::apply(&mut app.canvas, &mut app.document) {
            app.mode = ViewMode::Graph;
            app.canvas_needs_fit = true;
        }
        // A headless capture can open a graph preset straight away.
        if let Ok(name) = std::env::var("OPENEMBER_PRESET") {
            match app.apply_graph_preset(&name) {
                Ok(_) => app.start_state = false,
                Err(error) => eprintln!("openember: cannot load {name}: {error}"),
            }
        }
        // A capture can open any .ember project, so every example can be
        // checked through the same load and render path the window uses.
        if let Ok(path) = std::env::var("OPENEMBER_PROJECT") {
            match app.open_project(PathBuf::from(path)) {
                Ok(_) => app.start_state = false,
                Err(error) => eprintln!("openember: cannot open project: {error}"),
            }
        }
        // A capture can open the export panel on the multi-layer choice, so a
        // still shows what a user gets in one file. It runs after the preset,
        // because loading a preset replaces the document.
        if std::env::var("OPENEMBER_EXPORT_PANEL").is_ok() {
            app.document.graph.set_export_all_passes(true);
            app.export.open_at(&app.document.timeline, &app.document);
        }
        // A capture can pick a quality level. It wins over the preset's own
        // resolution, so one scene can be shot at two levels.
        if let Ok(name) = std::env::var("OPENEMBER_QUALITY")
            && let Some(quality) = openember_graph::Quality::from_name(&name)
        {
            app.ui.resolution =
                Resolution::of_size(quality.resolution()).unwrap_or(app.ui.resolution);
            app.ui.sim.substeps = quality.substeps();
            if let Err(error) = app.resize_grid() {
                eprintln!("openember: cannot resize for {name}: {error}");
            }
        }
        // A capture can run a bigger box, for timings and for stills.
        if let Ok(text) = std::env::var("OPENEMBER_GRID")
            && let Ok(cells) = text.trim().parse::<u32>()
            && let Some(resolution) = Resolution::of_size(cells)
        {
            app.ui.resolution = resolution;
            app.picked_resolution = resolution;
            if let Err(error) = app.resize_grid() {
                eprintln!("openember: cannot resize to {cells}: {error}");
            }
            let (slabs, slab_bytes) = app.solver.inject_plan();
            let size = app.solver.grid().size;
            eprintln!(
                "openember: buffer limit {} MB, grid {}x{}x{} in {} slab(s) of at most {} MB",
                app.solver.buffer_limit() / (1024 * 1024),
                size[0],
                size[1],
                size[2],
                slabs,
                slab_bytes / (1024 * 1024)
            );
            if let Some((widest, name, bytes)) = app.solver.field_slabs() {
                eprintln!(
                    "openember: fields need {widest} slab(s), widest {name} at {} MB a slab",
                    bytes / (1024 * 1024)
                );
            }
        }
        // A capture can sweep a Shape across the box, so one still shows a
        // shape on the move. The keys are the same ones the timeline edits.
        if std::env::var("OPENEMBER_SHAPE_MOVE").is_ok() {
            // Keys from the first frame to frame 60, so a capture at frame 30
            // catches the shape half way across with a trail behind it.
            let (before, after) = (0u32, 60u32);
            app.document.timeline.start = before;
            app.document
                .timeline
                .set_key("shape.position.0", before, -0.34);
            app.document
                .timeline
                .set_key("shape.position.0", after, 0.34);
            for frame in [before, after] {
                app.document.timeline.set_interpolation(
                    "shape.position.0",
                    frame,
                    openember_graph::Interpolation::Smooth,
                );
            }
            let frame = app.ui.frame as f32;
            openember_graph::shape_keys::apply(
                &mut app.document.graph,
                &app.document.timeline,
                frame,
            );
            if let Err(error) = app.apply_graph() {
                eprintln!("openember: cannot reload the moving shape: {error}");
            }
        }
        // A capture can point a Shape at a file that is not there, to show the
        // plain error line without a pointer.
        if std::env::var("OPENEMBER_MESH_MISSING").is_ok() {
            let ids: Vec<_> = app
                .document
                .graph
                .nodes()
                .iter()
                .map(|node| node.id)
                .collect();
            for id in ids {
                let Some(node) = app.document.graph.node_mut(id) else {
                    continue;
                };
                if let openember_graph::NodeKind::Shape(shape) = &mut node.kind {
                    shape.mesh.path = "assets/meshes/does_not_exist.obj".to_string();
                    if let Err(error) = app.apply_graph() {
                        eprintln!("openember: cannot reload the scene: {error}");
                    }
                    break;
                }
            }
        }
        // A capture can set the march steps on the Volume Shade node, so one
        // scene shows the cost at two step counts.
        if let Ok(text) = std::env::var("OPENEMBER_STEPS")
            && let Ok(steps) = text.parse::<u32>()
        {
            let ids: Vec<_> = app
                .document
                .graph
                .nodes()
                .iter()
                .map(|node| node.id)
                .collect();
            for id in ids {
                let Some(node) = app.document.graph.node_mut(id) else {
                    continue;
                };
                if let openember_graph::NodeKind::VolumeShade(shade) = &mut node.kind {
                    shade.steps = steps;
                }
            }
            if let Err(error) = app.apply_graph() {
                eprintln!("openember: cannot reload the shading: {error}");
            }
        }
        // A capture can set the blur on the Blur node, so one scene shows the
        // volume with and without it. Zero turns the blur off.
        if let Ok(text) = std::env::var("OPENEMBER_BLUR")
            && let Ok(radius) = text.parse::<f32>()
        {
            let ids: Vec<_> = app
                .document
                .graph
                .nodes()
                .iter()
                .map(|node| node.id)
                .collect();
            for id in ids {
                let Some(node) = app.document.graph.node_mut(id) else {
                    continue;
                };
                if let openember_graph::NodeKind::Blur(blur) = &mut node.kind {
                    blur.radius = radius.max(0.0);
                    blur.passes = 1;
                }
            }
            if let Err(error) = app.apply_graph() {
                eprintln!("openember: cannot reload the blur: {error}");
            }
        }
        // A capture can turn the march jitter off, so a still shows the bands
        // of a low step count without the noise that hides them.
        if std::env::var("OPENEMBER_JITTER").is_ok_and(|value| value == "0") {
            let ids: Vec<_> = app
                .document
                .graph
                .nodes()
                .iter()
                .map(|node| node.id)
                .collect();
            for id in ids {
                let Some(node) = app.document.graph.node_mut(id) else {
                    continue;
                };
                if let openember_graph::NodeKind::VolumeShade(shade) = &mut node.kind {
                    shade.jitter = false;
                }
            }
            if let Err(error) = app.apply_graph() {
                eprintln!("openember: cannot reload the jitter: {error}");
            }
        }
        // A capture can force the sky's three stops and take the floor away, so
        // the shot shows which stop sits where in the frame.
        if std::env::var("OPENEMBER_SKY_BANDS").is_ok() {
            let ids: Vec<_> = app
                .document
                .graph
                .nodes()
                .iter()
                .map(|node| node.id)
                .collect();
            for id in ids {
                let Some(node) = app.document.graph.node_mut(id) else {
                    continue;
                };
                match &mut node.kind {
                    openember_graph::NodeKind::Skybox(sky) => {
                        sky.top = [1.0, 0.02, 0.02];
                        sky.horizon = [0.95, 0.95, 0.95];
                        sky.bottom = [0.03, 0.05, 1.0];
                        sky.strength = 0.45;
                        sky.noise = 0.0;
                        sky.stars = 0.0;
                    }

                    openember_graph::NodeKind::Ground(ground) => {
                        // Far below the frame, so the sky shows under the
                        // horizon line too.
                        ground.height = -40.0;
                    }
                    _ => {}
                }
            }
            if let Err(error) = app.apply_graph() {
                eprintln!("openember: cannot reload the sky: {error}");
            }
        }
        // A capture can select a node by kind or name (for example `force`).
        if let Ok(want) = std::env::var("OPENEMBER_SELECT") {
            let want = want.to_lowercase();
            if let Some(node) = app
                .document
                .graph
                .nodes()
                .iter()
                .find(|node| {
                    node.kind.label().to_lowercase() == want || node.name.to_lowercase() == want
                })
                .map(|node| node.id)
            {
                app.selected_node = Some(node);
            }
        }
        // A capture can open a node details tab by index (Emission is tab 2 on
        // an Emitter node).
        if let Ok(text) = std::env::var("OPENEMBER_NODE_TAB")
            && let Ok(tab) = text.trim().parse::<usize>()
        {
            app.ui.node_tab = tab;
        }
        // A capture must reach a real solver frame, and only after its preset
        // is loaded, otherwise the preset reset throws the work away.
        if let Some(target) = parts_frame
            && let Ok(target) = u32::try_from(target)
        {
            app.seek(target);
        } else if let Ok(steps) = std::env::var("OPENEMBER_STEPS")
            && let Ok(count) = steps.parse::<u64>()
        {
            for _ in 0..count {
                // `step_once` already counts the frame and the time.
                if app.step_once().is_err() {
                    break;
                }
            }
        }
        // A capture can show keys, a scrub and the curve editor.
        if std::env::var("OPENEMBER_TIMELINE_KEYS").is_ok() {
            let timeline = &mut app.document.timeline;
            timeline.start = 0;
            timeline.end = 119;
            timeline.set_key("sim.buoyancy", 0, 0.4);
            timeline.set_key("sim.buoyancy", 60, 3.2);
            timeline.set_interpolation("sim.buoyancy", 0, openember_graph::Interpolation::Smooth);
            timeline.set_key("render.exposure", 20, 0.6);
            timeline.set_key("render.exposure", 90, 2.4);
            timeline.set_interpolation("render.exposure", 20, openember_graph::Interpolation::Step);
            app.ui.frame = 45;
            app.ui.playing = false;
        }
        if std::env::var("OPENEMBER_TIMELINE_SCRUB").is_ok() {
            app.timeline_ui.scrubbing = Some(87);
        }
        if std::env::var("OPENEMBER_CURVE").is_ok() {
            app.timeline_ui.curve_open = true;
        }
        // A capture can pick a view, a lens and the preview orbit.
        if let Ok(name) = std::env::var("OPENEMBER_VIEW") {
            let button = match name.to_ascii_lowercase().as_str() {
                "front" => Some(crate::camera::ViewButton::Front),
                "back" => Some(crate::camera::ViewButton::Back),
                "left" => Some(crate::camera::ViewButton::Left),
                "right" => Some(crate::camera::ViewButton::Right),
                "top" => Some(crate::camera::ViewButton::Top),
                "perspective" => Some(crate::camera::ViewButton::Perspective),
                "frame" => Some(crate::camera::ViewButton::FrameVolume),
                _ => None,
            };
            if let Some(button) = button {
                let (yaw, pitch, zoom) =
                    crate::camera::view(button, app.ui.resolution.grid(), 16.0 / 9.0);
                app.ui.yaw = yaw;
                app.ui.pitch = pitch;
                app.ui.zoom = zoom;
            }
        }
        if let Ok(focal) = std::env::var("OPENEMBER_FOCAL")
            && let Ok(focal) = focal.parse::<f32>()
        {
            app.ui.focal_length = focal;
        }
        if let Ok(frames) = std::env::var("OPENEMBER_ORBIT")
            && let Ok(frames) = frames.parse::<u64>()
        {
            app.ui.auto_orbit = true;
            app.ui.yaw = crate::camera::orbit_yaw(frames);
        }
        // A capture can hold the seeded frame still.
        if std::env::var("OPENEMBER_PAUSED").is_ok() {
            app.ui.playing = false;
        }
        // A capture can open the Preferences window on the interactive
        // performance rows, and pick one of its choices.
        if std::env::var("OPENEMBER_PREFERENCES").is_ok() {
            app.preferences_ui.open = true;
        }
        if let Ok(text) = std::env::var("OPENEMBER_INTERACTIVE_SCALE")
            && let Some(choice) = openember_graph::InteractiveScale::from_id(&text)
        {
            app.library.settings.preferences.interactive_scale = choice;
        }
        Ok(app)
    }
}

/// Parses `WIDTHxHEIGHT` for `OPENEMBER_WINDOW`, keeping the minimum size.
fn window_size(text: &str) -> Option<(f64, f64)> {
    let (width, height) = text.trim().split_once(['x', 'X'])?;
    let width: f64 = width.trim().parse().ok()?;
    let height: f64 = height.trim().parse().ok()?;
    (width.is_finite() && height.is_finite() && width >= MIN_WIDTH && height >= MIN_HEIGHT)
        .then_some((width, height))
}

/// The sentence the CPU notice banner shows for the reason CPU mode started.
pub(crate) fn cpu_notice_for(software_adapter: bool, forced: bool) -> Option<String> {
    if !software_adapter && !forced {
        return None;
    }
    if forced && !software_adapter {
        Some(
            "Running on the CPU: CPU simulation is forced (OPENEMBER_CPU=1). The GPU adapter is still used to draw the window."
                .to_string(),
        )
    } else {
        Some(
            "Running on the CPU: no compatible GPU adapter was found. Simulation uses the CPU reference solver and rendering uses the software adapter."
                .to_string(),
        )
    }
}
