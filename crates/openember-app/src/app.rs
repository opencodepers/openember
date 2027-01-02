use std::path::PathBuf;
use std::sync::Arc;

use crate::solver::AppSolver;
use openember_core::{Grid, SimParams};
use openember_gpu::Gpu;
use openember_graph::{CompiledForce, CompiledMask, Document, EmitterSource, MaskGrid};
use openember_render::{LookSettings, VolumeRenderer};
use openember_ui::{RenderKnobs, Resolution, ScenePreset, UiOutput, UiState};

use crate::graph_canvas;
use crate::graph_scene;
use crate::library_card::CardAction;
use crate::library_state::LibraryState;
use thiserror::Error;
use winit::window::Window;

pub(crate) const INITIAL_WIDTH: f64 = 1280.0;
pub(crate) const INITIAL_HEIGHT: f64 = 720.0;
pub(crate) const MIN_WIDTH: f64 = 900.0;
pub(crate) const MIN_HEIGHT: f64 = 600.0;

/// A failure that stops the app.
#[derive(Debug, Error)]
pub enum AppError {
    /// The event loop could not start, for example with no display.
    #[error("cannot create the event loop: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),
    /// The window could not be created.
    #[error("cannot create the window: {0}")]
    Window(#[from] winit::error::OsError),
    /// The GPU could not be brought up.
    #[error(transparent)]
    Gpu(#[from] openember_gpu::GpuError),
    /// The volume renderer could not be built or used.
    #[error(transparent)]
    Render(#[from] openember_render::RenderError),
    /// The simulation rejected a step.
    #[error("simulation step failed: {0}")]
    Simulation(String),
    /// The surface reported an unexpected failure.
    #[error("cannot acquire the next frame: {0}")]
    Surface(String),
    /// The node graph of the loaded document failed.
    #[error("graph: {0}")]
    Graph(String),
}

/// Starts the event loop. Returns an error that the caller prints once.
pub(crate) struct State {
    /// True only for the dev workbench capture: the whole window is the
    /// primitive specimen page, no product panel is drawn.
    pub(crate) workbench: bool,
    /// The window, when the app runs normally. A capture has none.
    pub(crate) window: Option<Arc<Window>>,
    /// The window surface, when there is a window.
    pub(crate) gpu: Option<Gpu>,
    /// The device and queue every frame draws with.
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    /// Format of the target the frame paints into.
    pub(crate) format: wgpu::TextureFormat,
    /// Pixels of the target.
    pub(crate) size: [u32; 2],
    /// Adapter name shown in the UI.
    pub(crate) adapter_name: String,
    /// True when the simulation runs on the CPU reference solver because no
    /// suitable GPU adapter was found or the CPU mode was forced.
    pub(crate) cpu_mode: bool,
    /// The honest sentence the CPU notice banner shows; None when GPU mode.
    pub(crate) cpu_notice: Option<String>,
    pub(crate) egui_ctx: egui::Context,
    pub(crate) egui_winit: Option<egui_winit::State>,
    pub(crate) egui_renderer: egui_wgpu::Renderer,
    pub(crate) renderer: VolumeRenderer,
    pub(crate) solver: AppSolver,
    /// The solver of a second Simulation node, when the graph has one.
    pub(crate) second: Option<AppSolver>,
    /// The extra grids of the Simulation node and their solvers.
    pub(crate) grids: crate::multigrid::ExtraGrids,
    /// The dynamic simulation domains and their solvers, when more than one
    /// domain or a custom domain is active.
    pub(crate) domains: openember_core::DomainRuntime,
    /// The composited or picked domain volume the viewport draws.
    pub(crate) domain_volume: Option<openember_core::Volume>,
    /// The composited or picked domain pressure for data passes, when the
    /// domain runtime runs.
    pub(crate) domain_pressure: Option<Vec<f32>>,
    /// The composited or picked domain smoke age the viewport draws, when the
    /// domain runtime runs.
    pub(crate) domain_age: Option<Vec<f32>>,
    /// Forces, masks and colliders wired to the second Simulation node.
    pub(crate) second_physics: Option<crate::second_solver::SecondPhysics>,
    pub(crate) grid: Grid,
    pub(crate) ui: UiState,
    pub(crate) menu: MenuState,
    pub(crate) applied_resolution: Resolution,
    pub(crate) applied_preset: ScenePreset,
    pub(crate) last_key: Option<RenderKey>,
    pub(crate) document: Document,
    /// The scene file the document came from, when it came from one. A
    /// relative mesh path resolves against its folder.
    pub(crate) document_path: Option<PathBuf>,
    /// Emitters of the loaded graph preset. Empty means the classic preset
    /// path, which injects with the device burner instead.
    pub(crate) graph_emitters: Vec<EmitterSource>,
    /// Forces of the loaded graph preset, applied at every substep.
    pub(crate) graph_forces: Vec<CompiledForce>,
    /// Volume masks of the loaded graph preset, upstream first.
    pub(crate) graph_masks: Vec<CompiledMask>,
    /// Voxelised colliders of the loaded graph preset.
    pub(crate) graph_colliders: Vec<graph_scene::SolidField>,
    /// Per-cell masks of the loaded graph preset.
    pub(crate) graph_mask_grids: Vec<MaskGrid>,
    /// Product of the force-channel masks.
    pub(crate) graph_force_scale: f32,
    /// The UI theme chosen at startup.
    pub(crate) theme: openember_ui::theme::Theme,
    /// The node picked in the graph panel.
    pub(crate) selected_node: Option<openember_graph::NodeId>,
    /// The editable graph canvas.
    pub(crate) canvas: graph_canvas::Canvas,
    /// Which view the central area shows.
    pub(crate) mode: ViewMode,
    /// True when the canvas changed the document since the last compile.
    pub(crate) graph_dirty: bool,
    /// True while the canvas still has to frame the graph once.
    pub(crate) canvas_needs_fit: bool,
    /// Output pass of the viewport.
    pub(crate) pass: openember_render::Pass,
    /// The export inspector.
    pub(crate) export: crate::export_panel::ExportPanel,
    /// The export variations window.
    pub(crate) variations: crate::variations_panel::VariationsPanel,
    /// The Project manager window.
    pub(crate) project_manager: crate::project_manager::ProjectManager,
    /// The recent projects and presets, kept beside the settings file.
    pub(crate) recents: openember_library::Recents,
    /// The start card is up: the window has not opened a project yet.
    pub(crate) start_state: bool,
    /// Timeline bar state.
    pub(crate) timeline_ui: crate::timeline_bar::TimelineUi,
    /// Rolling step and frame timings.
    pub(crate) timing: crate::timing::Timing,
    /// The frame figures the stats overlay shows.
    pub(crate) stats: crate::stats::Stats,
    /// The adaptive quality rule.
    pub(crate) adaptive: crate::stats::Adaptive,
    /// True while the stats overlay is on.
    pub(crate) show_stats: bool,
    /// True while the Statistics window is open.
    pub(crate) statistics_open: bool,
    /// The frame profiler: ring buffer, active capture and budget.
    pub(crate) profiler: openember_core::Profiler,
    /// True while the Performance panel is open.
    pub(crate) profiler_panel_open: bool,
    /// Last status line the Performance panel wrote.
    pub(crate) profiler_note: String,
    /// The Performance panel's Benchmark tab: last report and worker state.
    pub(crate) bench: crate::bench_state::BenchState,
    /// UI layout and tessellation time of the last egui frame.
    pub(crate) last_ui_ms: f32,
    /// The profile record the current frame is assembling.
    pub(crate) pending_profile: Option<openember_core::FrameRecord>,
    pub(crate) render_settings_open: bool,
    /// Capture-only scroll offset for the Render Settings panel, so the
    /// gradient editor shot shows the ramps without scrolling by hand.
    pub(crate) render_settings_scroll: Option<f32>,
    /// The render queue window and its job file.
    pub(crate) queue_ui: crate::queue_panel::QueueUi,
    /// One key map for the whole app, with the EmberGen bindings.
    pub(crate) keys: crate::shortcuts::KeyMap,
    /// The Keybindings window.
    pub(crate) shortcuts: crate::shortcuts::ShortcutsUi,
    /// The small Ctrl+/ hotkey help dialog.
    pub(crate) hotkeys: crate::shortcuts::HelpUi,
    /// The Preferences window.
    pub(crate) preferences_ui: crate::preferences::PreferencesUi,
    /// When the last recovery autosave ran; the Preferences row sets the
    /// interval.
    pub(crate) autosave_clock: std::time::Instant,
    /// Where the pointer is, for a headless shot that shows a hover tip.
    pub(crate) hover: Option<egui::Pos2>,
    /// True when the view menu is drawn open, for a headless shot.
    pub(crate) view_menu_open: bool,
    /// Text of the node graph search box.
    pub(crate) graph_search: String,
    /// True while the node tree shows.
    pub(crate) graph_tree_open: bool,
    /// The tree's folded sections, filter and scroll offset.
    pub(crate) graph_tree: crate::graph_toolbar::TreeState,
    /// The line under the graph tools: what the last button did.
    pub(crate) graph_message: String,
    /// Text of the node details search box.
    pub(crate) details_search: String,
    /// Which rows the Node Details key filter keeps.
    pub(crate) details_key_filter: openember_ui::details::KeyFilter,
    /// Opens the details reset / randomize menu for one headless frame.
    pub(crate) details_menu_force: bool,
    /// The override state of every row, by row label.
    pub(crate) row_overrides: crate::node_details::States,
    /// The last Node Details row clicked, for the pin hotkey.
    pub(crate) selected_row: Option<String>,
    /// The graph canvas as it was drawn last, for the keys that need it.
    pub(crate) graph_area: egui::Rect,
    /// True for one frame, to put the cursor in the graph search box.
    pub(crate) graph_search_focus: bool,
    /// True for one frame, to put the cursor in the details search box.
    pub(crate) details_search_focus: bool,
    /// The command, parameter and project palettes.
    pub(crate) palette: crate::palette::Palette,
    /// The override states with the untracked value of every row.
    pub(crate) tracker: crate::node_details::Tracker,
    /// The grid quality the artist picked, before the adaptive rule.
    pub(crate) picked_resolution: Resolution,
    /// Sprites drawn on the last frame.
    pub(crate) particle_count: usize,
    /// The preset library window.
    pub(crate) library: LibraryState,
    /// The panel splits of the window.
    pub(crate) layout: crate::layout::Layout,
    /// The tab of the node info panel.
    pub(crate) info_tab: InfoTab,
    /// The tab of the viewport.
    pub(crate) viewport_tab: ViewportTab,
    /// The Preview tab's live density, temperature and velocity tiles.
    pub(crate) preview: crate::preview_channels::PreviewState,
    /// The rect the graph canvas had when it was last framed.
    pub(crate) graph_rect: Option<egui::Rect>,
    /// The frame scrub that is being solved over several frames, when one is
    /// in flight. None means no scrub is pending.
    pub(crate) seek_job: Option<crate::stepping::SeekJob>,
    /// The viewport stays in interactive quality until this instant after the
    /// last camera or timeline input.
    pub(crate) interaction_until: Option<std::time::Instant>,
    /// True for one frame after the viewport's Turntable button was pressed.
    pub(crate) turntable_requested: bool,
}

/// The tabs of the node info panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoTab {
    /// The rows of the selected node and of the scene.
    #[default]
    Properties,
    /// The measured frame figures.
    Stats,
}

impl InfoTab {
    /// Every tab, in the order of the row.
    pub const ALL: [Self; 2] = [Self::Properties, Self::Stats];

    /// The name on the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Properties => "Properties",
            Self::Stats => "Stats",
        }
    }
}

/// The tabs across the top of the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportTab {
    /// The scene as it is simulated.
    #[default]
    Scene,
    /// The render view.
    Render,
    /// The camera node's settings.
    Camera,
    /// The render at export size.
    Preview,
    /// The export view.
    Export,
}

impl ViewportTab {
    /// Every tab, in the order of the row.
    pub const ALL: [Self; 5] = [
        Self::Scene,
        Self::Render,
        Self::Camera,
        Self::Preview,
        Self::Export,
    ];

    /// The name on the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Render => "Render",
            Self::Camera => "Camera",
            Self::Preview => "Preview",
            Self::Export => "Export",
        }
    }

    /// True for the tabs that draw a small panel over the view.
    pub fn panel(self) -> bool {
        matches!(self, Self::Camera | Self::Preview)
    }
}

/// The device a frame paints with, with or without a window.
pub(crate) struct Parts {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) format: wgpu::TextureFormat,
    pub(crate) size: [u32; 2],
    pub(crate) adapter_name: String,
    /// True when the startup must use the CPU reference solver.
    pub(crate) cpu_mode: bool,
    /// The honest sentence the CPU notice banner shows; None when GPU mode.
    pub(crate) cpu_notice: Option<String>,
    /// Frame the headless startup must reach before the first picture.
    pub(crate) frame: Option<u64>,
}

/// What a headless capture shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ShotView {
    /// The 3D viewport with its panels and the timeline.
    #[default]
    Viewport,
    /// The node graph at 100% zoom.
    Graph,
    /// The preset library window.
    Library,
    /// The Shortcuts window, open on its list.
    Shortcuts,
    /// The Keybindings window with a conflict listed in red.
    Keybindings,
    /// The Preferences window with every row.
    Preferences,
    /// The Preferences window on the interactive performance rows, with the
    /// quarter render scale picked so both the choice and its caption show.
    Interactive,
    /// The viewport with the pointer over a button that has a key.
    Tip,
    /// The Scene tab with its view menu open.
    Menu,
    /// The Scene tab with the bounds, the shapes and the camera gizmo on.
    Overlays,
    /// Scene materials and camera tools: Concrete ground, shadow catcher,
    /// loaded sky HDR and the rotation gizmo.
    Materials,
    /// The node graph with the node tree and the minimap.
    Tree,
    /// The node details with a filter typed and two override states set.
    Filters,
    /// The command palette with a search typed.
    Commands,
    /// The parameter palette with a search typed.
    Parameters,
    /// The project palette with a search typed.
    Projects,
    /// The Import node picked, with its rows in the node details.
    Import,
    /// The Particles node picked.
    Particles,
    /// The Oscillator node picked.
    Oscillator,
    /// The v0.40.0 node graph with an oscillator and a modulator wired.
    ModulatorGraph,
    /// The v0.40.0 Node Details with all four override states.
    Overrides,
    /// The Render tab with its per-pass dropdowns.
    Render,
    /// The 0.37.0 Render Settings panel over a lit smoke preset.
    RenderSettings,
    /// The v0.46.0 Render tab at the top, with render settings and lighting.
    RenderTab,
    /// The v0.46.0 Render tab scrolled to scattering, colour mapping and ramps.
    RenderRamps,
    /// The v0.46.0 export window with the AOV set as EXR layers.
    AovExport,
    /// The same lit smoke scene with the panel closed.
    LitRender,
    /// The export variations window with the seeded plan and preview list.
    Variations,
    /// The Simulation node Solver tab with presets and tuning rows.
    Solver,
    /// The Project manager window with recent projects and presets.
    Manager,
    /// The library with a saved preset, whose card names its folder.
    PresetCard,
    /// The timeline key list beside the curves, with keys on one parameter.
    KeyList,
    /// The timeline panel alone, with camera, simulation and render tracks.
    Timeline,
    /// The dev-only design system workbench: every primitive in every state.
    Workbench,
    /// The grid list of the Simulation node, with a half and a quarter grid.
    Grids,
    /// The grid size list, with the large sizes and the memory each needs.
    Sizes,
    /// The details tab scrolled to the shadows rows of the render settings.
    Shadows,
    /// The details tab scrolled to the emission ramp, with the ramp on.
    Ramp,
    /// The details tab scrolled to the Shading node tabs of 0.13.0: Advanced,
    /// AO, Flames and Smoke.
    Shading,
    /// A still with the Scene grade turned: vibrance, saturation, brightness
    /// and a vignette.
    Grade,
    /// The Export window on VDB, with the extra grids of the node listed.
    Export,
    /// The v0.49.0 Export window on VDB with field checkboxes and frame range.
    VdbExport,
    /// The v0.49.0 VDB Import node with its density/temperature source control.
    VdbImport,
    /// The v0.49.0 imported VDB volume shown in the viewport.
    VdbViewport,
    VdbSequence,
    VdbRemap,
    VdbComposite,
    /// The Simulation details projection rows: the three presets, the
    /// relaxation and the sub-grid turbulence.
    Quality,
    /// The 0.15.0 node set example: Spot light into the scene and Color:
    /// Selector into the shading colour.
    NodeSet,
    /// The 0.16.0 example: Shapes: Burst and Spot light together, with the
    /// Node Details tabs open.
    BurstSpot,
    /// The 0.17.0 Particle Emitter with its Shading tab open and filled.
    NodeTabs,
    /// The 0.18.0 Fuel tab open with the Six Point pass in the viewport.
    Fuel,
    /// The 0.29.0 Particle Emitter Freeze section with the unfreeze rows.
    Freeze,
    /// The 0.29.0 Particle Emitter Rendering section with Lighting and Cast Shadows.
    CastShadows,
    /// The v0.47.0 Particle Emitter Freeze tab with the speed thresholds.
    ParticleThresholds,
    /// The v0.47.0 Particle Emitter Rendering tab with Lighting, Sprite shadows
    /// and the shadow strength row.
    SpriteShadows,
    /// The v0.47.0 OBJ mesh collider wire shape in the viewport with its rows.
    MeshCollider,
    /// The 0.28.0 Preview tab with its live density, temperature and velocity
    /// channel tiles.
    Preview,
    /// The 0.30.0 Volume Shade node on its AO tab, with the rows set.
    Shade,
    /// The 0.30.0 Camera node on its Backplate tab, with the rows set.
    CameraBackplate,
    /// The 0.30.0 Emitter node on its Pressure tab, with the rows set.
    EmitterPressure,
    /// The 0.30.0 Emitter node on its Visuals tab, with the rows set.
    EmitterVisuals,
    /// The 0.31.0 Mesh Import node on its Playback tab with an animated mesh.
    MeshAnimation,
    /// The 0.31.0 Mesh Import node on its Rendering tab, shaded in the viewport.
    MeshRendering,
    /// The 0.31.0 Wind force on its General tab with the arrow in the viewport.
    ForceWind,
    /// The 0.31.0 Vortex force on its General tab with the ring in the viewport.
    ForceVortex,
    /// The 0.31.0 Drag force on its General tab with its box in the viewport.
    ForceDrag,
    /// The 0.31.0 Collider Physics tab with the remaining rows.
    ColliderRows,
    /// The 0.32.0 split Volume Processing Blur node with its Post Process rows.
    VolumeBlur,
    /// The 0.32.0 split Volume Processing Remap node with its Post Modulation rows.
    VolumeRemap,
    /// The 0.32.0 split Volume Processing Transform node on its Slicing Mask tab.
    VolumeTransform,
    /// The 0.32.0 split Volume Processing Blend node with its Blend rows.
    VolumeBlend,
    /// The 0.32.0 Mesh Import Mask tab with the velocity gate on.
    MeshMaskVelocity,
    /// The 0.33.0 Statistics window with live step time, grid and threads.
    Statistics,
    /// The 0.34.0 render queue window with finished, failed and queued jobs.
    Queue,
    /// The 0.34.0 render queue window with a real job running at progress.
    QueueRunning,
    /// The 0.34.0 render queue window with no jobs.
    QueueEmpty,
    /// The 0.39.0 Performance panel with a live capture, sparklines and
    /// steady-state aggregates.
    Profiler,
    /// The v0.51.0 Performance panel on its Benchmark tab, empty state.
    BenchEmpty,
    /// The v0.51.0 Performance panel on its Benchmark tab, last report.
    BenchReport,
    /// The v0.51.0 Performance panel on its Benchmark tab, running state.
    BenchRunning,
    /// The v0.43.0 Render tab with the Motion Vector pass chosen.
    PassMotion,
    /// The v0.43.0 Render tab with the Six Point pass chosen.
    PassSix,
    /// The v0.43.0 Render Settings panel with both ramp gradient editors on.
    Gradient,
    /// The v0.45.0 Domains tab with two domains on different solver settings.
    SolverDomain,
    /// The v0.45.0 two-domain scene running with the Solver tab open.
    SolverRunning,
    /// The v0.44.0 two-domain scene in the Simulation view.
    Domains,
    /// The same two domains drawn as bounding boxes only.
    DomainBoxes,
    /// The v0.44.0 single-domain picker view.
    DomainSingle,
    /// The v0.44.0 Domains list open in Node Details.
    DomainList,
    /// The v0.44.0 composite with the domain order changed.
    DomainOrder,
    /// The v0.53 Simulation tab with the CFL and max substeps controls.
    AdaptiveSubsteps,
    /// The v0.53 Turbulence Force inspector with strength, frequency, time
    /// scale, octaves and seed.
    TurbulenceForce,
    /// The v0.53 Emitter Emission tab with both ramp previews.
    EmitterCurves,
    /// The v0.53 curve editor showing an emitter's density and temperature curves.
    EmitterCurveEditor,
    /// The v0.54 Turbulence force with a cylinder falloff shape, its bounds
    /// and the noise domain guide in the viewport.
    ForceFalloffShape,
    /// The v0.54 collider gizmo with its move and axis resize handles and the
    /// outliner Colliders tree open.
    ColliderHandles,
    /// The v0.54 curve editor with the preset row, copy/paste and
    /// mirror/reverse controls.
    EmitterCurveTools,
}

/// What one drawn frame asked the app to do.
#[derive(Default)]
pub(crate) struct DrawOut {
    pub(crate) ui_output: UiOutput,
    pub(crate) timeline_actions: Vec<crate::timeline_bar::Action>,
    pub(crate) library_actions: Vec<CardAction>,
    pub(crate) pass_changed: bool,
    /// True when the right panel edited the graph this frame.
    pub(crate) graph_changed: bool,
    /// True when a key was rebound or reset, so the settings file needs it.
    pub(crate) keys_changed: bool,
    /// True when a preference changed or Reset was clicked.
    pub(crate) preferences_changed: bool,
    /// The row a palette picked this frame.
    pub(crate) palette_action: Option<crate::palette::Action>,
    /// What the Project manager asked for this frame.
    pub(crate) manager_action: Option<crate::project_manager::Action>,
    /// True when the curve editor changed the timeline this frame.
    pub(crate) curve_changed: bool,
}

/// What the central area shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    /// The 3D volume.
    #[default]
    Viewport,
    /// The editable node graph.
    Graph,
}

/// Everything that invalidates the accumulated history.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct RenderKey {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    focal_length: f32,
    aperture: f32,
    target: [f32; 3],
    sim: SimParams,
    render: RenderKnobs,
    look: LookSettings,
    frame: u64,
    grid: Grid,
}

impl RenderKey {
    pub(crate) fn new(ui: &UiState, grid: Grid) -> Self {
        Self {
            yaw: ui.yaw,
            pitch: ui.pitch,
            zoom: ui.zoom,
            focal_length: ui.focal_length,
            aperture: ui.aperture,
            target: [0.0; 3],
            sim: ui.sim,
            render: ui.render,
            look: ui.look,
            frame: ui.frame,
            grid,
        }
    }

    /// Adds the document pan target to the key so panning clears history.
    pub(crate) fn with_target(mut self, target: [f32; 3]) -> Self {
        self.target = target;
        self
    }
}

pub(crate) fn needs_reset(previous: Option<&RenderKey>, current: &RenderKey) -> bool {
    previous != Some(current)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogKind {
    SaveScene,
    OpenScene,
    ExportVdb,
    /// Save the project, with the `.ember` extension put on.
    SaveProject,
    /// Open a project file.
    OpenProject,
}

impl DialogKind {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::SaveScene => "Save scene",
            Self::OpenScene => "Open scene",
            Self::ExportVdb => "Export VDB",
            Self::SaveProject => "Save project",
            Self::OpenProject => "Open project",
        }
    }

    fn default_path(self) -> &'static str {
        match self {
            Self::SaveScene => "scenes/scene.json",
            Self::OpenScene => "scenes/scene.json",
            Self::ExportVdb => "exports/plume.vdb",
            Self::SaveProject => "projects/untitled.ember",
            Self::OpenProject => "projects/untitled.ember",
        }
    }

    pub(crate) fn action(self, path: PathBuf) -> MenuAction {
        match self {
            Self::SaveScene => MenuAction::SaveScene(path),
            Self::OpenScene => MenuAction::OpenScene(path),
            Self::ExportVdb => MenuAction::ExportVdb(path),
            Self::SaveProject => MenuAction::SaveProject(path),
            Self::OpenProject => MenuAction::OpenProject(path),
        }
    }
}

pub(crate) enum MenuAction {
    SaveScene(PathBuf),
    OpenScene(PathBuf),
    ExportVdb(PathBuf),
    /// Save the whole project to this file.
    SaveProject(PathBuf),
    /// Open this project file.
    OpenProject(PathBuf),
    /// Start a new project from the plume.
    NewProject,
    /// Open the Project manager window.
    OpenManager,
    /// Show the small hotkey help dialog.
    HotkeyHelp,
    SavePreset,
    LoadPreset(&'static str),
    LoadGraphPreset(&'static str),
    Undo,
    Redo,
}

pub(crate) struct MenuState {
    pub(crate) path: String,
    pub(crate) dialog: Option<DialogKind>,
    pub(crate) pending: Option<MenuAction>,
    pub(crate) message: Option<String>,
    /// Clear problem with the path shown in the dialog; it keeps the window
    /// open until the folder exists or the user cancels.
    pub(crate) dialog_error: Option<String>,
    /// Current project key (its document path, or "untitled" before a save).
    pub(crate) project_key: String,
    /// Last accepted folder per project key (v0.75.0 item 2e).
    pub(crate) last_folders: std::collections::HashMap<String, String>,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            path: DialogKind::SaveScene.default_path().to_owned(),
            dialog: None,
            pending: None,
            message: None,
            dialog_error: None,
            project_key: "untitled".to_owned(),
            last_folders: std::collections::HashMap::new(),
        }
    }
}

impl MenuState {
    /// Names the project whose folders are remembered. A saved or opened
    /// project uses its document path; a new project uses "untitled".
    pub(crate) fn set_project(&mut self, key: impl Into<String>) {
        let key = key.into();
        if !key.trim().is_empty() {
            self.project_key = key;
        }
    }

    /// Full path shown in the in-app dialog for the current path text.
    pub(crate) fn full_path(&self) -> Option<std::path::PathBuf> {
        let raw = self.path.trim();
        if raw.is_empty() {
            return None;
        }
        let path = std::path::PathBuf::from(raw);
        Some(std::path::absolute(&path).unwrap_or(path))
    }

    /// Folder that holds the current path, as an absolute path.
    pub(crate) fn folder_path(&self) -> Option<std::path::PathBuf> {
        let path = self.full_path()?;
        let folder = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        Some(std::path::absolute(&folder).unwrap_or(folder))
    }

    pub(crate) fn open(&mut self, kind: DialogKind) {
        self.open_in(kind, "projects");
    }

    /// Opens a dialog with its starting path inside `folder`. A project that
    /// already saved or opened a folder starts in that remembered folder. The
    /// project open and save rows use the Default project folder preference.
    pub(crate) fn open_in(&mut self, kind: DialogKind, folder: &str) {
        self.dialog = Some(kind);
        self.dialog_error = None;
        let remembered = self
            .last_folders
            .get(&self.project_key)
            .filter(|text| !text.trim().is_empty())
            .map(std::path::PathBuf::from);
        let (base, name) = match kind {
            DialogKind::SaveProject | DialogKind::OpenProject => (
                crate::preferences::resolved_folder(folder, std::path::PathBuf::from("projects")),
                "untitled.ember".to_owned(),
            ),
            _ => {
                let default = std::path::PathBuf::from(kind.default_path());
                let base = default
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_default();
                let name = default
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("untitled")
                    .to_owned();
                (base, name)
            }
        };
        let base = remembered.unwrap_or(base);
        self.path = base.join(name).display().to_string();
    }

    /// Checks the path, remembers its folder for this project and queues the
    /// action. A missing folder keeps the dialog open with a clear message.
    pub(crate) fn submit(&mut self) -> bool {
        let Some(kind) = self.dialog else {
            return false;
        };
        let raw = self.path.trim();
        if raw.is_empty() {
            self.dialog_error = Some("Enter a file path.".to_owned());
            return false;
        }
        let Some(full) = self.full_path() else {
            self.dialog_error = Some("Enter a file path.".to_owned());
            return false;
        };
        let Some(folder) = self.folder_path() else {
            self.dialog_error = Some("Enter a file path.".to_owned());
            return false;
        };
        if !folder.is_dir() {
            self.dialog_error = Some(format!(
                "Folder does not exist: {}. Choose an existing folder.",
                folder.display()
            ));
            return false;
        }
        self.last_folders
            .insert(self.project_key.clone(), folder.display().to_string());
        self.dialog_error = None;
        self.pending = Some(kind.action(full));
        self.dialog = None;
        true
    }
}
