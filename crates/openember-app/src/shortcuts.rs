//! One keyboard map for the whole app, with the EmberGen bindings.
//!
//! Every command in [`Command`] has a default key, and [`KeyMap`] keeps the
//! binding of each one, so a rebound key is used by every part of the app that
//! asks this map. The map is saved with the app settings: one line a rebound
//! command, written as key text, for example `undo = Ctrl+Z`.
//!
//! The viewport mouse controls live in `camera::view_controls`, and the
//! Shortcuts window is [`window`].

use std::collections::BTreeMap;

use egui::Key;

/// One thing a key can ask the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    // Timeline
    PlayPause,
    Reset,
    NextFrame,
    PrevKey,
    NextKey,
    AddKey,
    Loop,
    FramesSeconds,
    ScrubStart,
    ScrubEnd,
    CurveEditor,
    // Viewport views
    Unlit,
    SimulationView,
    BoundingBox,
    Grid,
    Wireframe,
    Aov,
    ShapesView,
    ParticlesView,
    Backplates,
    Manipulators,
    MoveTool,
    RotateTool,
    ScaleTool,
    QualityLow,
    QualityMedium,
    QualityHigh,
    // Camera
    FrameShape,
    FrameAll,
    Front,
    Right,
    Top,
    OrbitUp,
    OrbitDown,
    OrbitLeft,
    OrbitRight,
    PanUp,
    PanDown,
    PanLeft,
    PanRight,
    ZoomIn,
    ZoomOut,
    Roll,
    // Node graph and node details
    FitGraph,
    SearchGraph,
    AddNode,
    GroupNodes,
    ShowTree,
    SearchDetails,
    KeyFilter,
    PinParameter,
    RandomSeeds,
    CreateNote,
    // Palettes
    OpenCommands,
    OpenParameters,
    OpenProjects,
    // Project files
    NewProject,
    OpenProject,
    OpenRecent,
    SaveProject,
    SaveProjectAs,
    ExportProject,
    // Edit and app
    Undo,
    Redo,
    RedoAlt,
    Delete,
    DeleteBack,
    HotkeyHelp,
    Quit,
    // Profiling
    Profiler,
}

/// A group of commands, in the order the Shortcuts window lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Transport and the timeline.
    Timeline,
    /// What the viewport shows.
    Viewport,
    /// The camera.
    Camera,
    /// The node graph and the node details.
    Graph,
    /// The project file.
    Project,
    /// Editing and the app.
    Edit,
}

impl Section {
    /// The sections in display order.
    pub const ALL: [Section; 6] = [
        Self::Timeline,
        Self::Viewport,
        Self::Camera,
        Self::Graph,
        Self::Project,
        Self::Edit,
    ];

    /// The heading of the section.
    pub fn label(self) -> &'static str {
        match self {
            Self::Timeline => "Timeline",
            Self::Viewport => "Viewport",
            Self::Camera => "Camera",
            Self::Graph => "Node graph",
            Self::Project => "Project",
            Self::Edit => "Edit",
        }
    }
}

impl Command {
    /// Every command, in list order.
    pub const ALL: [Command; 70] = [
        Self::PlayPause,
        Self::Reset,
        Self::NextFrame,
        Self::PrevKey,
        Self::NextKey,
        Self::AddKey,
        Self::Loop,
        Self::FramesSeconds,
        Self::ScrubStart,
        Self::ScrubEnd,
        Self::CurveEditor,
        Self::Unlit,
        Self::SimulationView,
        Self::BoundingBox,
        Self::Grid,
        Self::Wireframe,
        Self::Aov,
        Self::ShapesView,
        Self::ParticlesView,
        Self::Backplates,
        Self::Manipulators,
        Self::MoveTool,
        Self::RotateTool,
        Self::ScaleTool,
        Self::QualityLow,
        Self::QualityMedium,
        Self::QualityHigh,
        Self::FrameShape,
        Self::FrameAll,
        Self::Front,
        Self::Right,
        Self::Top,
        Self::OrbitUp,
        Self::OrbitDown,
        Self::OrbitLeft,
        Self::OrbitRight,
        Self::PanUp,
        Self::PanDown,
        Self::PanLeft,
        Self::PanRight,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Roll,
        Self::FitGraph,
        Self::SearchGraph,
        Self::AddNode,
        Self::GroupNodes,
        Self::ShowTree,
        Self::SearchDetails,
        Self::KeyFilter,
        Self::PinParameter,
        Self::RandomSeeds,
        Self::CreateNote,
        Self::OpenCommands,
        Self::OpenParameters,
        Self::OpenProjects,
        Self::NewProject,
        Self::OpenProject,
        Self::OpenRecent,
        Self::SaveProject,
        Self::SaveProjectAs,
        Self::ExportProject,
        Self::Undo,
        Self::Redo,
        Self::RedoAlt,
        Self::Delete,
        Self::DeleteBack,
        Self::HotkeyHelp,
        Self::Quit,
        Self::Profiler,
    ];

    /// The Octicon shown beside the command in the palettes.
    pub fn icon(self) -> &'static str {
        match self {
            Self::PlayPause => "play",
            Self::Reset | Self::Loop | Self::RotateTool | Self::Roll => "sync",
            Self::NextFrame | Self::ScrubEnd => "chevron-right",
            Self::PrevKey | Self::ScrubStart => "arrow-left",
            Self::NextKey => "arrow-right",
            Self::AddKey | Self::PinParameter => "diamond",
            Self::FramesSeconds | Self::OpenRecent | Self::Profiler => "clock",
            Self::CurveEditor | Self::Wireframe => "graph",
            Self::Unlit => "sun",
            Self::SimulationView => "flame",
            Self::BoundingBox | Self::Front | Self::Right | Self::Top => "square",
            Self::Grid => "square-fill",
            Self::Aov | Self::QualityLow | Self::QualityMedium | Self::QualityHigh => "circle",
            Self::ShapesView => "circle",
            Self::ParticlesView => "dot-fill",
            Self::Backplates => "image",
            Self::Manipulators => "grabber",
            Self::MoveTool => "arrow-right",
            Self::ScaleTool | Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
            Self::FrameShape => "eye",
            Self::FrameAll | Self::FitGraph => "screen-full",
            Self::OrbitUp => "arrow-up",
            Self::OrbitDown => "arrow-down",
            Self::OrbitLeft | Self::PanLeft => "arrow-left",
            Self::OrbitRight | Self::PanRight => "arrow-right",
            Self::PanUp => "arrow-up",
            Self::PanDown => "arrow-down",
            Self::SearchGraph | Self::SearchDetails | Self::OpenCommands => "search",
            Self::AddNode => "plus",
            Self::GroupNodes => "apps",
            Self::ShowTree => "list-unordered",
            Self::KeyFilter => "key",
            Self::RandomSeeds => "sync",
            Self::CreateNote => "pencil",
            Self::OpenParameters => "sliders",
            Self::OpenProjects => "bookmark",
            Self::NewProject | Self::OpenProject | Self::SaveProjectAs => "file",
            Self::SaveProject => "download",
            Self::ExportProject => "upload",
            Self::Undo => "undo",
            Self::Redo | Self::RedoAlt => "redo",
            Self::Delete | Self::DeleteBack => "trash",
            Self::HotkeyHelp => "question",
            Self::Quit => "x",
        }
    }

    /// The name the command is saved under. It never changes.
    pub fn id(self) -> &'static str {
        match self {
            Self::PlayPause => "play_pause",
            Self::Reset => "reset",
            Self::NextFrame => "next_frame",
            Self::PrevKey => "prev_key",
            Self::NextKey => "next_key",
            Self::AddKey => "add_key",
            Self::Loop => "loop",
            Self::FramesSeconds => "frames_seconds",
            Self::ScrubStart => "scrub_start",
            Self::ScrubEnd => "scrub_end",
            Self::CurveEditor => "curve_editor",
            Self::Unlit => "unlit",
            Self::SimulationView => "simulation_view",
            Self::BoundingBox => "bounding_box",
            Self::Grid => "grid",
            Self::Wireframe => "wireframe",
            Self::Aov => "aov",
            Self::ShapesView => "shapes",
            Self::ParticlesView => "particles",
            Self::Backplates => "backplates",
            Self::Manipulators => "manipulators",
            Self::MoveTool => "move_tool",
            Self::RotateTool => "rotate_tool",
            Self::ScaleTool => "scale_tool",
            Self::QualityLow => "quality_low",
            Self::QualityMedium => "quality_medium",
            Self::QualityHigh => "quality_high",
            Self::FrameShape => "frame_shape",
            Self::FrameAll => "frame_all",
            Self::Front => "front_view",
            Self::Right => "right_view",
            Self::Top => "top_view",
            Self::OrbitUp => "orbit_up",
            Self::OrbitDown => "orbit_down",
            Self::OrbitLeft => "orbit_left",
            Self::OrbitRight => "orbit_right",
            Self::PanUp => "pan_up",
            Self::PanDown => "pan_down",
            Self::PanLeft => "pan_left",
            Self::PanRight => "pan_right",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::Roll => "roll",
            Self::FitGraph => "fit_graph",
            Self::SearchGraph => "search_graph",
            Self::AddNode => "add_node",
            Self::GroupNodes => "group_nodes",
            Self::ShowTree => "show_tree",
            Self::SearchDetails => "search_details",
            Self::KeyFilter => "key_filter",
            Self::PinParameter => "pin_parameter",
            Self::RandomSeeds => "random_seeds",
            Self::CreateNote => "create_note",
            Self::OpenCommands => "command_palette",
            Self::OpenParameters => "parameter_palette",
            Self::OpenProjects => "project_palette",
            Self::NewProject => "new_project",
            Self::OpenProject => "open_project",
            Self::OpenRecent => "open_recent",
            Self::SaveProject => "save_project",
            Self::SaveProjectAs => "save_project_as",
            Self::ExportProject => "export_project",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::RedoAlt => "redo_alt",
            Self::Delete => "delete",
            Self::DeleteBack => "delete_back",
            Self::HotkeyHelp => "hotkey_help",
            Self::Quit => "quit",
            Self::Profiler => "profiler",
        }
    }

    /// The command name in the Shortcuts window, in EmberGen's wording.
    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play / Pause",
            Self::Reset => "Reset",
            Self::NextFrame => "Next frame",
            Self::PrevKey => "Previous key",
            Self::NextKey => "Next key",
            Self::AddKey => "Add keyframe",
            Self::Loop => "Toggle loop",
            Self::FramesSeconds => "Frames / seconds",
            Self::ScrubStart => "Scrub to start",
            Self::ScrubEnd => "Scrub to end",
            Self::CurveEditor => "Toggle curve editor",
            Self::Unlit => "Unlit",
            Self::SimulationView => "Simulation",
            Self::BoundingBox => "Bounds",
            Self::Grid => "Grid",
            Self::Wireframe => "Wireframe",
            Self::Aov => "AOV pass",
            Self::ShapesView => "Shapes",
            Self::ParticlesView => "Particles",
            Self::Backplates => "Backplates",
            Self::Manipulators => "Manipulators",
            Self::MoveTool => "Move",
            Self::RotateTool => "Rotate",
            Self::ScaleTool => "Scale",
            Self::QualityLow => "Low quality",
            Self::QualityMedium => "Medium quality",
            Self::QualityHigh => "High quality",
            Self::FrameShape => "Focus active shape",
            Self::FrameAll => "Frame all",
            Self::Front => "Front view",
            Self::Right => "Right view",
            Self::Top => "Top view",
            Self::OrbitUp => "Orbit up",
            Self::OrbitDown => "Orbit down",
            Self::OrbitLeft => "Orbit left",
            Self::OrbitRight => "Orbit right",
            Self::PanUp => "Pan up",
            Self::PanDown => "Pan down",
            Self::PanLeft => "Pan left",
            Self::PanRight => "Pan right",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::Roll => "Roll",
            Self::FitGraph => "Frame / fit node graph",
            Self::SearchGraph => "Search the node graph",
            Self::AddNode => "Add node",
            Self::GroupNodes => "Group nodes",
            Self::ShowTree => "Toggle the node tree",
            Self::SearchDetails => "Search the node details",
            Self::KeyFilter => "Keyed rows only",
            Self::PinParameter => "Pin / unpin the selected parameter",
            Self::RandomSeeds => "Randomize seeds",
            Self::CreateNote => "Create note",
            Self::OpenCommands => "Command palette",
            Self::OpenParameters => "Parameter palette",
            Self::OpenProjects => "Project palette",
            Self::NewProject => "New project",
            Self::OpenProject => "Open project",
            Self::OpenRecent => "Open recent",
            Self::SaveProject => "Save project",
            Self::SaveProjectAs => "Save project as",
            Self::ExportProject => "Export project",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::RedoAlt => "Redo (second key)",
            Self::Delete => "Delete",
            Self::DeleteBack => "Delete (Backspace)",
            Self::HotkeyHelp => "Hotkey help",
            Self::Quit => "Quit",
            Self::Profiler => "Performance profiler",
        }
    }

    /// One line on what the command does, for the palette search and the row
    /// under the name.
    pub fn purpose(self) -> &'static str {
        match self {
            Self::PlayPause => "play or pause the simulation timeline",
            Self::Reset => "jump back to frame zero",
            Self::NextFrame => "step the simulation one frame",
            Self::PrevKey => "jump to the previous keyframe",
            Self::NextKey => "jump to the next keyframe",
            Self::AddKey => "key the selected parameter on the current frame",
            Self::Loop => "loop the playback range",
            Self::FramesSeconds => "switch the timeline between frames and seconds",
            Self::ScrubStart => "jump the playhead to the first frame",
            Self::ScrubEnd => "jump the playhead to the last frame",
            Self::CurveEditor => "open or close the curve editor",
            Self::Unlit => "draw the volume without lighting",
            Self::SimulationView => "show the simulated density",
            Self::BoundingBox => "show the bounds of the simulation",
            Self::Grid => "show the floor grid under the volume",
            Self::Wireframe => "show the voxel mask wireframe",
            Self::Aov => "cycle the viewport render pass",
            Self::ShapesView => "show the shape outlines",
            Self::ParticlesView => "show the particle puffs in the viewport",
            Self::Backplates => "show the backplate images",
            Self::Manipulators => "show the transform gizmos",
            Self::MoveTool => "switch to the move tool",
            Self::RotateTool => "switch to the rotate tool",
            Self::ScaleTool => "switch to the scale tool",
            Self::QualityLow => "render at low quality",
            Self::QualityMedium => "render at medium quality",
            Self::QualityHigh => "render at high quality",
            Self::FrameShape => "focus the active shape in the camera",
            Self::FrameAll => "frame the whole simulation box",
            Self::Front => "look at the scene from the front",
            Self::Right => "look at the scene from the right",
            Self::Top => "look at the scene from the top",
            Self::OrbitUp => "orbit the camera up",
            Self::OrbitDown => "orbit the camera down",
            Self::OrbitLeft => "orbit the camera left",
            Self::OrbitRight => "orbit the camera right",
            Self::PanUp => "pan the camera up",
            Self::PanDown => "pan the camera down",
            Self::PanLeft => "pan the camera left",
            Self::PanRight => "pan the camera right",
            Self::ZoomIn => "zoom the camera in",
            Self::ZoomOut => "zoom the camera out",
            Self::Roll => "roll the camera",
            Self::FitGraph => "fit the node graph to the panel",
            Self::SearchGraph => "put the cursor in the node graph search",
            Self::AddNode => "open the add-node menu in the graph",
            Self::GroupNodes => "select linked nodes and frame them",
            Self::ShowTree => "show or hide the node tree",
            Self::SearchDetails => "put the cursor in the node details search",
            Self::KeyFilter => "show only the keyed rows in the node details",
            Self::PinParameter => "pin or unpin the selected Node Details row",
            Self::RandomSeeds => "randomize the seeds of every node",
            Self::CreateNote => "add a note to the node graph",
            Self::OpenCommands => "search and run any command",
            Self::OpenParameters => "search a parameter on any node",
            Self::OpenProjects => "search and open a preset",
            Self::NewProject => "start a new project",
            Self::OpenProject => "open a .ember project or .json scene",
            Self::OpenRecent => "open the Project manager with recent files",
            Self::SaveProject => "save the project, with every setting in it",
            Self::SaveProjectAs => "save the project to another file",
            Self::ExportProject => "open the export window for this project",
            Self::Undo => "undo the last graph change",
            Self::Redo | Self::RedoAlt => "redo the last graph change",
            Self::Delete | Self::DeleteBack => "delete the selected nodes",
            Self::HotkeyHelp => "show this hotkey list",
            Self::Quit => "close OpenEmber",
            Self::Profiler => "toggle the Performance panel and start or stop a capture",
        }
    }

    /// The section the command is listed under.
    pub fn section(self) -> Section {
        match self {
            Self::PlayPause
            | Self::Reset
            | Self::NextFrame
            | Self::PrevKey
            | Self::NextKey
            | Self::AddKey
            | Self::Loop
            | Self::FramesSeconds
            | Self::ScrubStart
            | Self::ScrubEnd
            | Self::CurveEditor => Section::Timeline,
            Self::Unlit
            | Self::SimulationView
            | Self::BoundingBox
            | Self::Grid
            | Self::Wireframe
            | Self::Aov
            | Self::ShapesView
            | Self::ParticlesView
            | Self::Backplates
            | Self::Manipulators
            | Self::MoveTool
            | Self::RotateTool
            | Self::ScaleTool
            | Self::QualityLow
            | Self::QualityMedium
            | Self::QualityHigh => Section::Viewport,
            Self::FrameShape
            | Self::FrameAll
            | Self::Front
            | Self::Right
            | Self::Top
            | Self::OrbitUp
            | Self::OrbitDown
            | Self::OrbitLeft
            | Self::OrbitRight
            | Self::PanUp
            | Self::PanDown
            | Self::PanLeft
            | Self::PanRight
            | Self::ZoomIn
            | Self::ZoomOut
            | Self::Roll => Section::Camera,
            Self::FitGraph
            | Self::SearchGraph
            | Self::AddNode
            | Self::GroupNodes
            | Self::ShowTree
            | Self::SearchDetails
            | Self::KeyFilter
            | Self::PinParameter
            | Self::RandomSeeds
            | Self::CreateNote => Section::Graph,
            Self::OpenCommands | Self::OpenParameters | Self::OpenProjects => Section::Graph,
            Self::NewProject
            | Self::OpenProject
            | Self::OpenRecent
            | Self::SaveProject
            | Self::SaveProjectAs
            | Self::ExportProject => Section::Project,
            Self::Undo
            | Self::Redo
            | Self::RedoAlt
            | Self::Delete
            | Self::DeleteBack
            | Self::HotkeyHelp
            | Self::Quit
            | Self::Profiler => Section::Edit,
        }
    }

    /// The EmberGen key of the command.
    pub fn default_binding(self) -> Binding {
        let plain = |key| Binding {
            key,
            ctrl: false,
            shift: false,
            alt: false,
        };
        let ctrl = |key| Binding {
            ctrl: true,
            ..plain(key)
        };
        let shift = |key| Binding {
            shift: true,
            ..plain(key)
        };
        let ctrl_shift = |key| Binding {
            ctrl: true,
            shift: true,
            ..plain(key)
        };
        match self {
            Self::PlayPause => plain(Key::Space),
            Self::Reset => plain(Key::R),
            Self::NextFrame => plain(Key::Z),
            Self::PrevKey => plain(Key::ArrowLeft),
            Self::NextKey => plain(Key::ArrowRight),
            Self::AddKey => plain(Key::K),
            Self::Loop => plain(Key::L),
            Self::FramesSeconds => shift(Key::F),
            Self::ScrubStart => plain(Key::Home),
            Self::ScrubEnd => plain(Key::End),
            Self::CurveEditor => plain(Key::Backtick),
            Self::Unlit => plain(Key::U),
            Self::SimulationView => plain(Key::M),
            Self::BoundingBox => plain(Key::B),
            // EmberGen documents no key for the grid, wireframe or AOV cycle;
            // these three are clear and do not collide with its keys.
            Self::Grid => plain(Key::G),
            Self::Wireframe => plain(Key::W),
            Self::Aov => plain(Key::A),
            Self::ShapesView => plain(Key::H),
            Self::ParticlesView => plain(Key::P),
            Self::Backplates => shift(Key::B),
            Self::Manipulators => shift(Key::Q),
            // egui reads the number row and the numpad as the same key, so the
            // three transform tools take Shift and the numpad block keeps 1 to
            // 9 for the camera, as EmberGen does.
            Self::MoveTool => shift(Key::Num8),
            Self::RotateTool => shift(Key::Num9),
            Self::ScaleTool => shift(Key::Num0),
            Self::QualityLow => ctrl(Key::Num1),
            Self::QualityMedium => ctrl(Key::Num2),
            Self::QualityHigh => ctrl(Key::Num3),
            Self::FrameShape => plain(Key::T),
            Self::FrameAll => shift(Key::T),
            Self::Front => plain(Key::Num1),
            Self::Right => plain(Key::Num3),
            Self::Top => plain(Key::Num7),
            Self::OrbitUp => plain(Key::Num8),
            Self::OrbitDown => plain(Key::Num2),
            Self::OrbitLeft => plain(Key::Num4),
            Self::OrbitRight => plain(Key::Num6),
            // Ctrl+1 to Ctrl+3 pick the render quality, which EmberGen puts on
            // the numpad. The numpad cannot be told from the number row here,
            // so pan takes Ctrl+Shift instead, next to the other camera keys.
            Self::PanUp => ctrl_shift(Key::Num8),
            Self::PanDown => ctrl_shift(Key::Num2),
            Self::PanLeft => ctrl_shift(Key::Num4),
            Self::PanRight => ctrl_shift(Key::Num6),
            Self::ZoomIn => plain(Key::Plus),
            Self::ZoomOut => plain(Key::Minus),
            Self::Roll => plain(Key::Num9),
            // EmberGen frames the selection in the node graph with F, and
            // keeps the search boxes on Ctrl+F, as every other tool does.
            Self::FitGraph => plain(Key::F),
            Self::SearchGraph => ctrl(Key::F),
            Self::AddNode => shift(Key::A),
            Self::GroupNodes => ctrl(Key::G),
            Self::ShowTree => ctrl(Key::B),
            Self::SearchDetails => Binding {
                key: Key::F,
                ctrl: true,
                shift: true,
                alt: false,
            },
            Self::KeyFilter => ctrl(Key::K),
            // Ctrl+Shift+K is free in v0.39.0 and earlier; it pins or unpins
            // the last Node Details row clicked.
            Self::PinParameter => ctrl_shift(Key::K),
            // EmberGen saves a project with Ctrl+S, so the random seeds moved
            // to Ctrl+Shift+R, next to Redo.
            Self::RandomSeeds => Binding {
                key: Key::R,
                ctrl: true,
                shift: true,
                alt: false,
            },
            Self::CreateNote => ctrl(Key::H),
            // The three palettes use the EmberGen keys.
            Self::OpenCommands => ctrl(Key::Enter),
            Self::OpenParameters => ctrl(Key::P),
            Self::OpenProjects => Binding {
                key: Key::P,
                ctrl: true,
                shift: true,
                alt: false,
            },
            // The project keys, as EmberGen binds them. Export has no key in
            // the EmberGen docs, so it takes Ctrl+E.
            Self::NewProject => ctrl(Key::N),
            Self::OpenProject => ctrl(Key::O),
            Self::OpenRecent => ctrl_shift(Key::O),
            Self::SaveProject => ctrl(Key::S),
            Self::SaveProjectAs => ctrl_shift(Key::S),
            Self::ExportProject => ctrl(Key::E),
            Self::Undo => ctrl(Key::Z),
            Self::Redo => ctrl(Key::Y),
            Self::RedoAlt => Binding {
                key: Key::Z,
                ctrl: true,
                shift: true,
                alt: false,
            },
            Self::Delete => plain(Key::Delete),
            Self::DeleteBack => plain(Key::Backspace),
            Self::HotkeyHelp => ctrl(Key::Slash),
            Self::Quit => ctrl(Key::Q),
            // J is free in v0.38.0 and earlier; it opens the Performance
            // panel and starts a capture, and the same key closes both.
            Self::Profiler => plain(Key::J),
        }
    }
}

/// One key with the modifiers it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The key itself.
    pub key: Key,
    /// Ctrl, or Command on a Mac.
    pub ctrl: bool,
    /// Shift.
    pub shift: bool,
    /// Alt.
    pub alt: bool,
}

impl Binding {
    /// The binding as text, for example `Ctrl+Shift+Z`.
    pub fn label(self) -> String {
        let mut text = String::new();
        if self.ctrl {
            text.push_str("Ctrl+");
        }
        if self.shift {
            text.push_str("Shift+");
        }
        if self.alt {
            text.push_str("Alt+");
        }
        text.push_str(key_label(self.key));
        text
    }
}

/// Every key the settings file can name, with its text.
const NAMED_KEYS: &[(Key, &str)] = &[
    (Key::Space, "Space"),
    (Key::Enter, "Enter"),
    (Key::Tab, "Tab"),
    (Key::Escape, "Escape"),
    (Key::Backspace, "Backspace"),
    (Key::Delete, "Delete"),
    (Key::Insert, "Insert"),
    (Key::Home, "Home"),
    (Key::End, "End"),
    (Key::PageUp, "PageUp"),
    (Key::PageDown, "PageDown"),
    (Key::ArrowUp, "Up"),
    (Key::ArrowDown, "Down"),
    (Key::ArrowLeft, "Left"),
    (Key::ArrowRight, "Right"),
    (Key::Num0, "0"),
    (Key::Num1, "1"),
    (Key::Num2, "2"),
    (Key::Num3, "3"),
    (Key::Num4, "4"),
    (Key::Num5, "5"),
    (Key::Num6, "6"),
    (Key::Num7, "7"),
    (Key::Num8, "8"),
    (Key::Num9, "9"),
    (Key::Plus, "+"),
    (Key::Minus, "-"),
    (Key::Equals, "="),
    (Key::Period, "."),
    (Key::Comma, ","),
    (Key::Slash, "/"),
    (Key::Backslash, "\\"),
    (Key::Colon, ":"),
    (Key::Semicolon, ";"),
    (Key::Quote, "'"),
    (Key::OpenBracket, "["),
    (Key::CloseBracket, "]"),
    (Key::Backtick, "`"),
    (Key::A, "A"),
    (Key::B, "B"),
    (Key::C, "C"),
    (Key::D, "D"),
    (Key::E, "E"),
    (Key::F, "F"),
    (Key::G, "G"),
    (Key::H, "H"),
    (Key::I, "I"),
    (Key::J, "J"),
    (Key::K, "K"),
    (Key::L, "L"),
    (Key::M, "M"),
    (Key::N, "N"),
    (Key::O, "O"),
    (Key::P, "P"),
    (Key::Q, "Q"),
    (Key::R, "R"),
    (Key::S, "S"),
    (Key::T, "T"),
    (Key::U, "U"),
    (Key::V, "V"),
    (Key::W, "W"),
    (Key::X, "X"),
    (Key::Y, "Y"),
    (Key::Z, "Z"),
    (Key::F1, "F1"),
    (Key::F2, "F2"),
    (Key::F3, "F3"),
    (Key::F4, "F4"),
    (Key::F5, "F5"),
    (Key::F6, "F6"),
    (Key::F7, "F7"),
    (Key::F8, "F8"),
    (Key::F9, "F9"),
    (Key::F10, "F10"),
    (Key::F11, "F11"),
    (Key::F12, "F12"),
];

/// The name of a key in a tip or in the settings file.
pub fn key_label(key: Key) -> &'static str {
    NAMED_KEYS
        .iter()
        .find(|(named, _)| *named == key)
        .map(|(_, text)| *text)
        .unwrap_or("Key")
}

/// A key from the text in the settings file.
fn key_from_label(text: &str) -> Option<Key> {
    NAMED_KEYS
        .iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(text))
        .map(|(key, _)| *key)
}

/// Text like `Ctrl+Shift+Z` to a binding.
pub fn parse_binding(text: &str) -> Option<Binding> {
    let mut binding = Binding {
        key: Key::Space,
        ctrl: false,
        shift: false,
        alt: false,
    };
    let mut rest = text.trim();
    loop {
        if let Some((head, tail)) = rest.split_once('+') {
            if tail.is_empty() {
                // A trailing `+` is the plus key itself.
                binding.key = Key::Plus;
                return Some(binding);
            }
            match head.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "cmd" | "command" => binding.ctrl = true,
                "shift" => binding.shift = true,
                "alt" | "option" => binding.alt = true,
                _ => return None,
            }
            rest = tail;
            continue;
        }
        binding.key = key_from_label(rest)?;
        return Some(binding);
    }
}

/// One row of the map: a command and the key it answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// What the key does.
    pub command: Command,
    /// The key itself.
    pub binding: Binding,
}

/// The key of every command, with the EmberGen defaults until someone rebinds
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyMap {
    rows: Vec<Row>,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            rows: Command::ALL
                .iter()
                .map(|command| Row {
                    command: *command,
                    binding: command.default_binding(),
                })
                .collect(),
        }
    }
}

impl KeyMap {
    /// Every row, in command order. The tests read it; the window draws the
    /// commands in their own order.
    #[cfg(test)]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The key a command answers to.
    pub fn binding(&self, command: Command) -> Option<Binding> {
        self.rows
            .iter()
            .find(|row| row.command == command)
            .map(|row| row.binding)
    }

    /// The command a binding runs, if any.
    #[cfg(test)]
    pub fn command_for(&self, binding: Binding) -> Option<Command> {
        self.rows
            .iter()
            .find(|row| row.binding == binding)
            .map(|row| row.command)
    }

    /// Gives a command a new key. A key that another command already holds
    /// creates a conflict instead of swapping: both rows turn red in the
    /// Keybindings window with both action names, so the user can pick.
    pub fn set(&mut self, command: Command, binding: Binding) {
        let Some(index) = self.rows.iter().position(|row| row.command == command) else {
            return;
        };
        self.rows[index].binding = binding;
    }

    /// Every pair of commands that answer to the same key, in list order.
    pub fn conflicts(&self) -> Vec<(Command, Command, Binding)> {
        let mut pairs = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            for other in &self.rows[index + 1..] {
                if row.binding == other.binding {
                    pairs.push((row.command, other.command, row.binding));
                }
            }
        }
        pairs
    }

    /// The other commands that share this command's key.
    pub fn conflict_partners(&self, command: Command) -> Vec<Command> {
        let Some(binding) = self.binding(command) else {
            return Vec::new();
        };
        self.rows
            .iter()
            .filter(|row| row.command != command && row.binding == binding)
            .map(|row| row.command)
            .collect()
    }

    /// True when another command shares this command's key.
    pub fn has_conflict(&self, command: Command) -> bool {
        !self.conflict_partners(command).is_empty()
    }

    /// Puts one command back on its EmberGen key.
    pub fn reset(&mut self, command: Command) {
        self.set(command, command.default_binding());
    }

    /// Puts every command back on its EmberGen key.
    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    /// True when the map is the EmberGen default.
    #[cfg(test)]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The commands whose key was pressed this frame.
    pub fn pressed(&self, ctx: &egui::Context) -> Vec<Command> {
        let mut commands = Vec::new();
        ctx.input(|input| {
            let ctrl = input.modifiers.ctrl || input.modifiers.command;
            let shift = input.modifiers.shift;
            let alt = input.modifiers.alt;
            for row in &self.rows {
                if (row.binding.ctrl == ctrl
                    && row.binding.shift == shift
                    && row.binding.alt == alt)
                    && input.key_pressed(row.binding.key)
                {
                    commands.push(row.command);
                }
            }
        });
        commands
    }

    /// The lines the settings file keeps: command id to key text. Only the
    /// commands that differ from the EmberGen default are written.
    pub fn to_settings(&self) -> BTreeMap<String, String> {
        self.rows
            .iter()
            .filter(|row| row.binding != row.command.default_binding())
            .map(|row| (row.command.id().to_string(), row.binding.label()))
            .collect()
    }

    /// The full map a project file keeps: every command id to its key text.
    pub fn to_map(&self) -> BTreeMap<String, String> {
        self.rows
            .iter()
            .map(|row| (row.command.id().to_string(), row.binding.label()))
            .collect()
    }

    /// Reads the saved lines over the defaults. An unknown command or a key
    /// this build cannot name keeps the default.
    pub fn from_settings(saved: &BTreeMap<String, String>) -> Self {
        let mut map = Self::default();
        for (id, text) in saved {
            let Some(command) = Command::ALL
                .iter()
                .find(|command| command.id() == id)
                .copied()
            else {
                continue;
            };
            if let Some(binding) = parse_binding(text) {
                map.set(command, binding);
            }
        }
        map
    }
}

/// The hover text of a button: what it does and the key that does it too.
pub fn tip(keys: &KeyMap, command: Command, action: &str) -> String {
    match keys.binding(command) {
        Some(binding) => format!("{action}  ({})", binding.label()),
        None => action.to_string(),
    }
}

/// Red used for a conflicting row and its summary line.
const CONFLICT_RED: egui::Color32 = egui::Color32::from_rgb(240, 82, 82);

/// The short list the Ctrl+/ help dialog shows, in reading order. The keys and
/// the action names come from the same command table as the whole app.
pub const QUICK_HELP: &[Command] = &[
    Command::NewProject,
    Command::OpenProject,
    Command::OpenRecent,
    Command::SaveProject,
    Command::SaveProjectAs,
    Command::Undo,
    Command::Redo,
    Command::RedoAlt,
    Command::OpenProjects,
    Command::HotkeyHelp,
];

/// What the small hotkey help dialog keeps between frames.
#[derive(Default)]
pub struct HelpUi {
    /// True while the dialog is shown.
    pub open: bool,
}

/// Draws the small Ctrl+/ hotkey help dialog. Every row is an Octicon and two
/// text labels: the action and its key. No typed glyphs are used.
pub fn help_window(ctx: &egui::Context, state: &mut HelpUi, keys: &KeyMap) {
    if !state.open {
        return;
    }
    let mut open = state.open;
    let mut close = false;
    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(openember_ui::theme::surface())
        .stroke(egui::Stroke::new(1.0, openember_ui::theme::line()));
    egui::Window::new("Hotkeys")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .fixed_size([420.0, 0.0])
        .default_pos([510.0, 240.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                openember_ui::icons::icon(ui, "key", 16.0, openember_ui::theme::accent());
                ui.label(
                    egui::RichText::new("EmberGen hotkeys")
                        .size(openember_ui::theme::FONT_LABEL)
                        .color(openember_ui::theme::text())
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if openember_ui::icons::icon_button(
                        ui,
                        "x",
                        12.0,
                        openember_ui::theme::muted(),
                        "Close the hotkey help",
                    )
                    .clicked()
                    {
                        close = true;
                    }
                });
            });
            ui.separator();
            egui::Grid::new("hotkey_help_rows")
                .num_columns(2)
                .spacing([18.0, 6.0])
                .show(ui, |ui| {
                    for command in QUICK_HELP {
                        ui.horizontal(|ui| {
                            openember_ui::icons::icon(
                                ui,
                                "chevron-right",
                                10.0,
                                openember_ui::theme::muted(),
                            );
                            ui.label(
                                egui::RichText::new(command.label())
                                    .size(openember_ui::theme::FONT_SMALL)
                                    .color(openember_ui::theme::text()),
                            );
                        });
                        let binding = keys
                            .binding(*command)
                            .map(|binding| binding.label())
                            .unwrap_or_default();
                        ui.label(
                            egui::RichText::new(binding)
                                .size(openember_ui::theme::FONT_SMALL)
                                .color(openember_ui::theme::accent())
                                .strong(),
                        );
                        ui.end_row();
                    }
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("The full list is in Edit > Keybindings.")
                    .size(openember_ui::theme::FONT_SMALL)
                    .color(openember_ui::theme::muted()),
            );
        });
    state.open = open && !close;
}

/// What the Keybindings window keeps between frames.
#[derive(Default)]
pub struct ShortcutsUi {
    /// True while the window is shown.
    pub open: bool,
    /// The search text.
    pub query: String,
    /// The command waiting for a new key.
    pub capture: Option<Command>,
    /// True to list only commands whose key is shared.
    pub conflicts_only: bool,
}

/// Draws the Keybindings window. Returns true when a key changed.
pub fn window(ctx: &egui::Context, state: &mut ShortcutsUi, keys: &mut KeyMap) -> bool {
    let mut changed = false;
    let mut open = state.open;
    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(openember_ui::theme::surface())
        .stroke(egui::Stroke::new(1.0, openember_ui::theme::line()));
    egui::Window::new("Keybindings")
        .open(&mut open)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .default_pos([30.0, 90.0])
        .default_size([720.0, 430.0])
        .min_width(680.0)
        .resizable(true)
        .show(ctx, |ui| {
            let conflicts = keys.conflicts();
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.query)
                        .hint_text("search actions or keys")
                        .desired_width(260.0),
                );
                let label = if conflicts.is_empty() {
                    "Conflicts only".to_string()
                } else {
                    format!("Conflicts only ({})", conflicts.len())
                };
                if ui
                    .selectable_label(state.conflicts_only, label)
                    .on_hover_text("show only actions whose key is shared by another action")
                    .clicked()
                {
                    state.conflicts_only = !state.conflicts_only;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Reset all to defaults").clicked() {
                        keys.reset_all();
                        state.capture = None;
                        changed = true;
                    }
                });
            });
            if conflicts.is_empty() {
                ui.label(
                    egui::RichText::new("No conflicts")
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::muted()),
                );
            } else {
                for (a, b, binding) in &conflicts {
                    ui.label(
                        egui::RichText::new(format!(
                            "Conflict: {} and {} both use {}",
                            a.label(),
                            b.label(),
                            binding.label()
                        ))
                        .strong()
                        .color(CONFLICT_RED),
                    );
                }
            }
            if state.capture.is_some() {
                ui.label(
                    egui::RichText::new(
                        "Press a key for the action, or Escape to cancel. A used key makes a conflict.",
                    )
                    .color(openember_ui::theme::accent()),
                );
            }
            ui.separator();
            let query = state.query.to_lowercase();
            let list_height = (ui.available_height() - 8.0).max(120.0);
            let mut shown = 0usize;
            egui::ScrollArea::vertical()
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for section in Section::ALL {
                        let rows: Vec<Command> = Command::ALL
                            .iter()
                            .copied()
                            .filter(|command| command.section() == section)
                            .filter(|command| {
                                !state.conflicts_only || keys.has_conflict(*command)
                            })
                            .filter(|command| {
                                query.is_empty()
                                    || command.label().to_lowercase().contains(&query)
                                    || command.purpose().to_lowercase().contains(&query)
                                    || keys.binding(*command).is_some_and(|binding| {
                                        binding.label().to_lowercase().contains(&query)
                                    })
                            })
                            .collect();
                        if rows.is_empty() {
                            continue;
                        }
                        shown += rows.len();
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(section.label().to_uppercase())
                                .size(openember_ui::theme::FONT_LABEL)
                                .strong()
                                .color(openember_ui::theme::muted()),
                        );
                        for command in rows {
                            ui.horizontal(|ui| {
                                let conflicted = keys.has_conflict(command);
                                let ink = if conflicted {
                                    CONFLICT_RED
                                } else {
                                    openember_ui::theme::text()
                                };
                                // A fixed column, so every key sits in line.
                                let (label_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(260.0, 20.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().text(
                                    label_rect.left_center(),
                                    egui::Align2::LEFT_CENTER,
                                    command.label(),
                                    egui::TextStyle::Body.resolve(ui.style()),
                                    ink,
                                );
                                let text = if state.capture == Some(command) {
                                    "press a key…".to_string()
                                } else {
                                    keys.binding(command)
                                        .map(|binding| binding.label())
                                        .unwrap_or_else(|| "unset".to_string())
                                };
                                let key_text = if conflicted {
                                    egui::RichText::new(text).color(CONFLICT_RED)
                                } else {
                                    egui::RichText::new(text)
                                };
                                let key_button = ui
                                    .add_sized([150.0, 20.0], egui::Button::new(key_text))
                                    .on_hover_text("click, then press the new key");
                                if key_button.clicked() {
                                    state.capture = Some(command);
                                }
                                if let Some(partners) = conflicted
                                    .then_some(keys.conflict_partners(command))
                                    .filter(|partners| !partners.is_empty())
                                {
                                    let names: Vec<&str> =
                                        partners.iter().map(|other| other.label()).collect();
                                    key_button.on_hover_text(format!(
                                        "conflict with {}",
                                        names.join(", ")
                                    ));
                                }
                                if ui
                                    .add_sized([52.0, 20.0], egui::Button::new("Reset"))
                                    .on_hover_text("put this action back on its EmberGen key")
                                    .clicked()
                                {
                                    keys.reset(command);
                                    state.capture = None;
                                    changed = true;
                                }
                            });
                        }
                    }
                    if shown == 0 {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("No actions match this filter.")
                                .color(openember_ui::theme::muted()),
                        );
                    }
                });
        });
    state.open = open;
    if let Some(command) = state.capture {
        if ctx.input(|input| input.key_pressed(Key::Escape)) {
            state.capture = None;
        } else if let Some(binding) = captured_binding(ctx) {
            keys.set(command, binding);
            state.capture = None;
            changed = true;
        }
    }
    changed
}

/// The key the user pressed while the window waits for one.
fn captured_binding(ctx: &egui::Context) -> Option<Binding> {
    let mut found = None;
    ctx.input(|input| {
        for event in &input.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                found = Some(Binding {
                    key: *key,
                    ctrl: modifiers.ctrl || modifiers.command,
                    shift: modifiers.shift,
                    alt: modifiers.alt,
                });
            }
        }
    });
    found
}

impl crate::app::State {
    /// Runs the commands of the keys pressed this frame. Every key of the app
    /// comes through here, so a rebound key works everywhere at once.
    pub(crate) fn handle_shortcuts(&mut self) {
        if self.shortcuts.capture.is_some() || self.egui_ctx.egui_wants_keyboard_input() {
            return;
        }
        // A delete that waits for an answer takes the keys, not the canvas.
        if self.project_manager.confirming() || self.project_manager.renaming() {
            return;
        }
        let commands = self.keys.pressed(&self.egui_ctx);
        for command in commands {
            self.run_shortcut(command);
        }
    }

    /// Writes the key map into the settings file.
    pub(crate) fn save_keys(&mut self) {
        self.library.settings.keys = self.keys.to_settings();
        self.library.save_settings();
    }

    pub(crate) fn run_shortcut(&mut self, command: Command) {
        match command {
            Command::Profiler => {
                self.profiler_panel_open = !self.profiler_panel_open;
                if self.profiler_panel_open {
                    self.profiler.start_capture();
                    self.profiler_note = "Capture started".to_string();
                } else {
                    self.profiler.stop_capture();
                    self.profiler_note = "Capture stopped".to_string();
                }
            }
            Command::PlayPause => {
                self.ui.playing = !self.ui.playing;
                if self.ui.playing {
                    self.cancel_seek();
                }
            }
            Command::Reset => self.seek(0),
            Command::NextFrame => {
                self.cancel_seek();
                if let Err(error) = self.step_once() {
                    self.menu.message = Some(error.to_string());
                }
            }
            Command::PrevKey => self.jump_key(false),
            Command::NextKey => self.jump_key(true),
            Command::AddKey => self.add_key_at_playhead(),
            Command::Loop => self.document.timeline.looping = !self.document.timeline.looping,
            Command::FramesSeconds => {
                self.timeline_ui.show_seconds = !self.timeline_ui.show_seconds;
                self.library.settings.preferences.timeline_unit = if self.timeline_ui.show_seconds {
                    openember_library::TimelineUnit::Seconds
                } else {
                    openember_library::TimelineUnit::Frames
                };
                self.library.save_settings();
            }
            Command::ScrubStart => self.seek(self.document.timeline.start),
            Command::ScrubEnd => self.seek(self.document.timeline.end),
            Command::CurveEditor => {
                self.timeline_ui.curve_open = !self.timeline_ui.curve_open;
            }
            Command::Undo => {
                let changed = self.canvas.undo(&mut self.document);
                self.canvas.status = if changed {
                    "undo".into()
                } else {
                    "nothing to undo".into()
                };
                self.canvas.edited |= changed;
                self.graph_dirty |= changed;
                if changed {
                    self.apply_keys();
                    self.mark_interacting();
                }
            }
            Command::Redo | Command::RedoAlt => {
                let changed = self.canvas.redo(&mut self.document);
                self.canvas.status = if changed {
                    "redo".into()
                } else {
                    "nothing to redo".into()
                };
                self.canvas.edited |= changed;
                self.graph_dirty |= changed;
                if changed {
                    self.apply_keys();
                    self.mark_interacting();
                }
            }
            Command::Delete | Command::DeleteBack => {
                if self.mode == crate::app::ViewMode::Graph {
                    crate::graph_canvas::keys::delete_selection(
                        &mut self.canvas,
                        &mut self.document,
                    );
                    self.graph_dirty |= self.canvas.edited;
                } else {
                    self.menu.message = Some("delete works on the node graph".into());
                }
            }
            Command::FitGraph => {
                self.mode = crate::app::ViewMode::Graph;
                if self.canvas.selection.is_empty() {
                    self.canvas_needs_fit = true;
                    self.canvas.status = "fit to view".into();
                } else {
                    crate::graph_toolbar::focus(&mut self.canvas, &self.document, self.graph_area);
                }
            }
            Command::SearchGraph => {
                self.mode = crate::app::ViewMode::Graph;
                self.graph_search_focus = true;
            }
            Command::AddNode => {
                self.mode = crate::app::ViewMode::Graph;
                let area = if self.graph_area.width() > 8.0 {
                    self.graph_area
                } else {
                    egui::Rect::from_min_size(egui::pos2(240.0, 120.0), egui::vec2(420.0, 320.0))
                };
                let screen = self.canvas.pointer_screen.unwrap_or_else(|| area.center());
                let at = self.canvas.view.graph(area, screen);
                self.canvas.menu = Some(crate::graph_canvas::menu::AddMenu::new(at, screen));
            }
            Command::GroupNodes => {
                self.mode = crate::app::ViewMode::Graph;
                let mut selected: std::collections::BTreeSet<openember_graph::NodeId> =
                    self.canvas.selection.iter().copied().collect();
                if selected.is_empty() {
                    selected.extend(self.document.graph.nodes().iter().map(|node| node.id));
                } else {
                    let mut todo: Vec<openember_graph::NodeId> = selected.iter().copied().collect();
                    while let Some(id) = todo.pop() {
                        for link in self.document.graph.links() {
                            let other = if link.from.node == id {
                                Some(link.to.node)
                            } else if link.to.node == id {
                                Some(link.from.node)
                            } else {
                                None
                            };
                            if let Some(other) = other
                                && selected.insert(other)
                            {
                                todo.push(other);
                            }
                        }
                    }
                }
                let count = selected.len();
                self.canvas.selection = selected.into_iter().collect();
                crate::graph_toolbar::focus(&mut self.canvas, &self.document, self.graph_area);
                self.canvas.status = format!("grouped {count} connected node(s)");
            }
            Command::ShowTree => {
                self.graph_tree_open = !self.graph_tree_open;
                let state = if self.graph_tree_open { "on" } else { "off" };
                self.canvas.status = format!("node tree {state}");
            }
            Command::SearchDetails => self.details_search_focus = true,
            Command::KeyFilter => {
                self.details_key_filter =
                    if self.details_key_filter == openember_ui::details::KeyFilter::All {
                        openember_ui::details::KeyFilter::Animated
                    } else {
                        openember_ui::details::KeyFilter::All
                    };
            }
            Command::PinParameter => {
                if let Some(label) = self.selected_row.clone() {
                    let current = crate::node_details::state(&self.row_overrides, &label);
                    let next = if current == crate::node_details::Override::Pinned {
                        crate::node_details::Override::None
                    } else {
                        crate::node_details::Override::Pinned
                    };
                    crate::node_details::set_state(&mut self.row_overrides, &label, next);
                    self.menu.message = Some(format!("{}: {}", label, next.label()));
                } else {
                    self.menu.message = Some("click a Node Details row first".to_string());
                }
            }
            Command::RandomSeeds => {
                let values = crate::graph_toolbar::random_values();
                let changed = crate::graph_tree::randomise_seeds(&mut self.document.graph, &values);
                self.canvas.snapshot(&self.document);
                self.graph_dirty |= changed > 0;
                self.canvas.edited |= changed > 0;
                self.canvas.status = format!("{changed} seed(s) changed");
            }
            Command::CreateNote => {
                self.mode = crate::app::ViewMode::Graph;
                let area = if self.graph_area.width() > 8.0 {
                    self.graph_area
                } else {
                    egui::Rect::from_min_size(egui::pos2(240.0, 120.0), egui::vec2(420.0, 320.0))
                };
                let screen = self.canvas.pointer_screen.unwrap_or_else(|| area.center());
                let at = self.canvas.view.graph(area, screen);
                self.canvas.snapshot(&self.document);
                let index = self.document.graph.add_note([at.x, at.y], "Note");
                self.canvas.edited = true;
                self.graph_dirty = true;
                self.canvas.status = format!("added note {}", index + 1);
            }
            Command::OpenCommands => self.palette.open(crate::palette::Kind::Command),
            Command::OpenParameters => self.palette.open(crate::palette::Kind::Parameter),
            Command::OpenProjects => self.palette.open(crate::palette::Kind::Project),
            Command::OpenRecent => {
                self.project_manager.open = true;
                self.menu.message = Some("project manager".into());
            }
            Command::HotkeyHelp => {
                self.hotkeys.open = !self.hotkeys.open;
            }
            Command::NewProject => match self.new_project() {
                Ok(line) => self.menu.message = Some(line),
                Err(error) => self.menu.message = Some(error),
            },
            Command::SaveProject => match self.document_path.clone() {
                Some(path) => match self.save_project(&path) {
                    Ok(line) => {
                        self.recents.touch(&path, &self.document.name, "project");
                        self.save_recents();
                        self.menu.message = Some(line);
                    }
                    Err(error) => self.menu.message = Some(error),
                },
                // No file behind the project yet: the dialog asks for one.
                None => {
                    let folder = self
                        .library
                        .settings
                        .preferences
                        .default_project_folder
                        .clone();
                    self.menu
                        .open_in(crate::app::DialogKind::SaveProject, &folder);
                }
            },
            Command::SaveProjectAs => {
                let folder = self
                    .library
                    .settings
                    .preferences
                    .default_project_folder
                    .clone();
                self.menu
                    .open_in(crate::app::DialogKind::SaveProject, &folder);
            }
            Command::OpenProject => {
                let folder = self
                    .library
                    .settings
                    .preferences
                    .default_project_folder
                    .clone();
                self.menu
                    .open_in(crate::app::DialogKind::OpenProject, &folder);
            }
            Command::ExportProject => {
                self.export.open = true;
                self.menu.message = Some("export".into());
            }
            Command::Quit => self
                .egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Close),
            Command::FrameShape => {
                self.ui.zoom = crate::camera::frame_zoom(self.grid, 16.0 / 9.0);
            }
            Command::FrameAll => {
                let (yaw, pitch, zoom) = crate::camera::view(
                    crate::camera::ViewButton::FrameVolume,
                    self.grid,
                    16.0 / 9.0,
                );
                self.ui.yaw = yaw;
                self.ui.pitch = pitch;
                self.ui.zoom = zoom;
                self.document.camera.target = [0.0, 0.0, 0.0];
                self.menu.message = Some("framed all".into());
            }
            Command::Aov => {
                let options = openember_render::Pass::ALL;
                let at = options
                    .iter()
                    .position(|pass| *pass == self.pass)
                    .unwrap_or(0);
                self.pass = options[(at + 1) % options.len()];
                self.document.graph.set_render_pass(self.pass.name());
                self.ui.look.pass = self.pass.id();
                self.menu.message = Some(format!("AOV pass {}", self.pass.name()));
            }
            Command::Front | Command::Right | Command::Top => {
                let button = match command {
                    Command::Front => crate::camera::ViewButton::Front,
                    Command::Right => crate::camera::ViewButton::Right,
                    _ => crate::camera::ViewButton::Top,
                };
                let (yaw, pitch, zoom) = crate::camera::view(button, self.grid, 16.0 / 9.0);
                self.ui.yaw = yaw;
                self.ui.pitch = pitch;
                self.ui.zoom = zoom;
            }
            Command::OrbitUp => self.ui.pitch = (self.ui.pitch + 0.08).clamp(-1.2, 1.2),
            Command::OrbitDown => self.ui.pitch = (self.ui.pitch - 0.08).clamp(-1.2, 1.2),
            Command::OrbitLeft => self.ui.yaw -= 0.08,
            Command::OrbitRight => self.ui.yaw += 0.08,
            Command::PanUp => self.pan_step(0.0, 40.0),
            Command::PanDown => self.pan_step(0.0, -40.0),
            Command::PanLeft => self.pan_step(-40.0, 0.0),
            Command::PanRight => self.pan_step(40.0, 0.0),
            Command::ZoomIn => self.zoom_by(0.9),
            Command::ZoomOut => self.zoom_by(1.1),
            Command::Roll => {
                self.ui.roll = crate::camera::next_roll(self.ui.roll);
                self.menu.message = Some(format!("camera roll {:.0}°", self.ui.roll.to_degrees()));
            }
            Command::Unlit
            | Command::SimulationView
            | Command::BoundingBox
            | Command::Grid
            | Command::Wireframe
            | Command::ShapesView
            | Command::ParticlesView
            | Command::Backplates
            | Command::Manipulators
            | Command::MoveTool
            | Command::RotateTool
            | Command::ScaleTool
            | Command::QualityLow
            | Command::QualityMedium
            | Command::QualityHigh => {
                let view = &mut self.library.settings.view;
                if crate::scene_view::apply(view, command) {
                    self.menu.message = Some(match command {
                        Command::SimulationView => state_line("simulation", view.simulation),
                        Command::Unlit => state_line("unlit view", view.unlit),
                        Command::BoundingBox => state_line("bounds", view.bounds),
                        Command::Grid => state_line("grid", view.grid),
                        Command::Wireframe => state_line("wireframe", view.masking),
                        Command::ShapesView => state_line("shapes", view.shapes),
                        Command::ParticlesView => state_line("particles", view.particles),
                        Command::Manipulators => state_line("manipulators", view.manipulators),
                        Command::Backplates => state_line("backplates", view.backplates),
                        _ => command.label().to_string(),
                    });
                    self.save_view();
                } else {
                    self.menu.message = Some("there is no backplate to draw yet".into());
                }
            }
        }
    }

    /// Writes the Scene view options into the settings file.
    pub(crate) fn save_view(&mut self) {
        self.library.save_settings();
    }

    /// Moves the camera target by a step of the numpad pan keys.
    fn pan_step(&mut self, dx: f32, dy: f32) {
        let extent = self.grid.cell_size * self.grid.size[0] as f32;
        self.document.camera.target = crate::camera::pan_target(
            self.document.camera.target,
            egui::vec2(dx, dy),
            self.ui.yaw,
            extent,
        );
    }

    /// Moves to the key before or after the playhead, or one frame when the
    /// timeline has no key on that side.
    pub(crate) fn jump_key(&mut self, forward: bool) {
        let mut frames: Vec<u32> = self
            .document
            .timeline
            .keys
            .iter()
            .map(|key| key.frame)
            .collect();
        frames.sort_unstable();
        frames.dedup();
        let here = self.ui.frame as u32;
        let target = if forward {
            frames.into_iter().find(|frame| *frame > here)
        } else {
            frames.into_iter().rev().find(|frame| *frame < here)
        };
        match target {
            Some(frame) => self.seek(frame),
            None => {
                let step = if forward { 1 } else { -1 };
                self.seek(here.saturating_add_signed(step));
            }
        }
    }
}

/// The menu line of a switch, with the state it now has.
fn state_line(what: &str, on: bool) -> String {
    format!("{what} {}", if on { "on" } else { "off" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_binding_that_points_back_at_it() {
        let keys = KeyMap::default();
        for command in Command::ALL {
            let binding = keys
                .binding(command)
                .unwrap_or_else(|| panic!("{} has no key", command.label()));
            assert_eq!(
                keys.command_for(binding),
                Some(command),
                "{} at {}",
                command.label(),
                binding.label()
            );
        }
    }

    #[test]
    fn no_two_commands_share_a_binding() {
        let keys = KeyMap::default();
        let mut seen: BTreeMap<String, Command> = BTreeMap::new();
        for row in keys.rows() {
            let text = row.binding.label();
            if let Some(other) = seen.insert(text.clone(), row.command) {
                panic!(
                    "{} and {} both answer to {text}",
                    other.label(),
                    row.command.label()
                );
            }
        }
        assert_eq!(seen.len(), Command::ALL.len());
    }

    #[test]
    fn the_project_keys_are_the_embergen_ones() {
        let keys = KeyMap::default();
        let text = |command: Command| {
            keys.binding(command)
                .map(|binding| binding.label())
                .unwrap_or_default()
        };
        assert_eq!(text(Command::SaveProject), "Ctrl+S");
        assert_eq!(text(Command::SaveProjectAs), "Ctrl+Shift+S");
        assert_eq!(text(Command::OpenProject), "Ctrl+O");
        assert_eq!(text(Command::NewProject), "Ctrl+N");
        assert_eq!(text(Command::OpenProjects), "Ctrl+Shift+P");
        assert_eq!(text(Command::ExportProject), "Ctrl+E");
        assert_eq!(text(Command::GroupNodes), "Ctrl+G");
        // Random seeds gave Ctrl+Shift+S up to Save project as.
        assert_eq!(text(Command::RandomSeeds), "Ctrl+Shift+R");
        for command in [
            Command::NewProject,
            Command::OpenProject,
            Command::SaveProject,
            Command::SaveProjectAs,
            Command::ExportProject,
        ] {
            assert_eq!(command.section(), Section::Project, "{}", command.label());
        }
        // The Shortcuts window lists the section.
        assert!(Section::ALL.contains(&Section::Project));
    }

    #[test]
    fn every_binding_is_written_and_read_back_as_text() {
        let keys = KeyMap::default();
        for row in keys.rows() {
            let text = row.binding.label();
            let back = parse_binding(&text).unwrap_or_else(|| panic!("cannot read {text}"));
            assert_eq!(back, row.binding, "{text}");
        }
    }

    #[test]
    fn the_map_survives_a_save_and_a_load() {
        let mut keys = KeyMap::default();
        keys.set(
            Command::PlayPause,
            parse_binding("Ctrl+Space").expect("a key"),
        );
        keys.set(
            Command::Front,
            Binding {
                key: Key::F2,
                ctrl: false,
                shift: false,
                alt: false,
            },
        );
        let saved = keys.to_settings();
        let back = KeyMap::from_settings(&saved);
        assert_eq!(keys, back, "the rebound map comes back as it went out");
        assert_eq!(
            back.binding(Command::PlayPause),
            parse_binding("Ctrl+Space"),
            "the play key is the rebound one"
        );
        assert_eq!(
            back.binding(Command::Front).map(|binding| binding.label()),
            Some("F2".to_string())
        );

        // A file that names a command this build does not know, and a key it
        // cannot read, keeps the defaults.
        let mut odd = BTreeMap::new();
        odd.insert("does_not_exist".to_string(), "Ctrl+Alt+X".to_string());
        odd.insert(Command::Undo.id().to_string(), "NonsenseKey".to_string());
        assert_eq!(KeyMap::from_settings(&odd), KeyMap::default());
        // A file written before the key map existed has no key lines at all.
        let mut old = openember_library::Settings::default();
        old.keys.clear();
        assert_eq!(KeyMap::from_settings(&old.keys), KeyMap::default());
    }

    #[test]
    fn the_key_map_survives_the_settings_file() {
        let mut keys = KeyMap::default();
        keys.set(Command::Quit, parse_binding("Ctrl+Alt+Q").expect("a key"));
        keys.set(Command::Top, parse_binding("Ctrl+7").expect("a key"));
        let settings = openember_library::Settings {
            keys: keys.to_settings(),
            ..Default::default()
        };
        let path = std::env::temp_dir().join(format!(
            "openember-keys-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).expect("the settings file is written");
        let back = openember_library::Settings::load(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            KeyMap::from_settings(&back.keys),
            keys,
            "the rebound keys come back from the file"
        );
    }

    #[test]
    fn a_rebound_key_creates_a_named_conflict() {
        let mut keys = KeyMap::default();
        keys.set(Command::MoveTool, Command::PlayPause.default_binding());
        assert_eq!(
            keys.binding(Command::MoveTool),
            Some(Command::PlayPause.default_binding())
        );
        assert_eq!(
            keys.binding(Command::PlayPause),
            Some(Command::PlayPause.default_binding()),
            "the first command keeps its key; both now share Space"
        );
        let conflicts = keys.conflicts();
        assert_eq!(conflicts.len(), 1);
        let (a, b, binding) = conflicts[0];
        assert_eq!(a, Command::PlayPause);
        assert_eq!(b, Command::MoveTool);
        assert_eq!(binding.label(), "Space");
        assert_eq!(
            keys.conflict_partners(Command::PlayPause),
            vec![Command::MoveTool]
        );
        assert_eq!(
            keys.conflict_partners(Command::MoveTool),
            vec![Command::PlayPause]
        );
        assert!(keys.has_conflict(Command::MoveTool));
        // The conflict survives the settings text, so the next run shows it.
        let back = KeyMap::from_settings(&keys.to_settings());
        assert_eq!(back.conflicts().len(), 1);
        // Reset all brings the EmberGen map back with no conflict.
        keys.reset_all();
        assert_eq!(keys, KeyMap::default());
        assert!(keys.conflicts().is_empty());
    }

    #[test]
    fn the_full_project_map_round_trips_and_keeps_conflicts() {
        let mut keys = KeyMap::default();
        keys.set(Command::Loop, Command::PlayPause.default_binding());
        let map = keys.to_map();
        assert_eq!(map.len(), Command::ALL.len());
        let back = KeyMap::from_settings(&map);
        assert_eq!(back, keys);
        assert_eq!(back.conflicts().len(), 1);
    }

    #[test]
    fn the_embergen_keys_are_the_defaults() {
        let keys = KeyMap::default();
        for (command, text) in [
            (Command::PlayPause, "Space"),
            (Command::Reset, "R"),
            (Command::NextFrame, "Z"),
            (Command::PrevKey, "Left"),
            (Command::NextKey, "Right"),
            (Command::Loop, "L"),
            (Command::FramesSeconds, "Shift+F"),
            (Command::ScrubStart, "Home"),
            (Command::ScrubEnd, "End"),
            (Command::CurveEditor, "`"),
            (Command::Unlit, "U"),
            (Command::SimulationView, "M"),
            (Command::BoundingBox, "B"),
            (Command::Grid, "G"),
            (Command::Wireframe, "W"),
            (Command::Aov, "A"),
            (Command::ShapesView, "H"),
            (Command::ParticlesView, "P"),
            (Command::Backplates, "Shift+B"),
            (Command::Manipulators, "Shift+Q"),
            (Command::FrameShape, "T"),
            (Command::FrameAll, "Shift+T"),
            (Command::Front, "1"),
            (Command::Right, "3"),
            (Command::Top, "7"),
            (Command::OrbitUp, "8"),
            (Command::OrbitDown, "2"),
            (Command::OrbitLeft, "4"),
            (Command::OrbitRight, "6"),
            (Command::PanUp, "Ctrl+Shift+8"),
            (Command::FitGraph, "F"),
            (Command::SearchGraph, "Ctrl+F"),
            (Command::AddNode, "Shift+A"),
            (Command::GroupNodes, "Ctrl+G"),
            (Command::ZoomIn, "+"),
            (Command::ZoomOut, "-"),
            (Command::Roll, "9"),
            (Command::OpenRecent, "Ctrl+Shift+O"),
            (Command::HotkeyHelp, "Ctrl+/"),
            (Command::Undo, "Ctrl+Z"),
            (Command::Redo, "Ctrl+Y"),
            (Command::RedoAlt, "Ctrl+Shift+Z"),
            (Command::Delete, "Delete"),
            (Command::DeleteBack, "Backspace"),
            (Command::Quit, "Ctrl+Q"),
        ] {
            assert_eq!(
                keys.binding(command).map(|binding| binding.label()),
                Some(text.to_string()),
                "{}",
                command.label()
            );
        }
    }

    #[test]
    fn resetting_one_command_leaves_the_others_alone() {
        let mut keys = KeyMap::default();
        keys.set(Command::Loop, parse_binding("Ctrl+L").expect("a key"));
        keys.reset(Command::Loop);
        assert_eq!(keys, KeyMap::default());
        assert!(keys.is_default());
    }

    #[test]
    fn a_tip_names_the_key() {
        let keys = KeyMap::default();
        assert_eq!(
            tip(&keys, Command::PlayPause, "play the timeline"),
            "play the timeline  (Space)"
        );
    }

    fn press(key: Key, ctrl: bool, shift: bool) -> Vec<Command> {
        let ctx = egui::Context::default();
        let modifiers = egui::Modifiers {
            ctrl,
            shift,
            alt: false,
            mac_cmd: false,
            command: false,
        };
        let input = egui::RawInput {
            events: vec![
                egui::Event::ModifiersChanged(modifiers),
                egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat: false,
                    modifiers,
                },
            ],
            ..Default::default()
        };
        let mut full = ctx.run_ui(input, |_ui| {});
        full.textures_delta.clear();
        KeyMap::default().pressed(&ctx)
    }

    #[test]
    fn the_embergen_hotkeys_dispatch_to_their_commands() {
        for (key, ctrl, shift, expected) in [
            (Key::S, true, false, Command::SaveProject),
            (Key::S, true, true, Command::SaveProjectAs),
            (Key::O, true, false, Command::OpenProject),
            (Key::O, true, true, Command::OpenRecent),
            (Key::N, true, false, Command::NewProject),
            (Key::Z, true, false, Command::Undo),
            (Key::Y, true, false, Command::Redo),
            (Key::Z, true, true, Command::RedoAlt),
            (Key::Slash, true, false, Command::HotkeyHelp),
        ] {
            let commands = press(key, ctrl, shift);
            assert!(
                commands.contains(&expected),
                "{expected:?} was not dispatched by its key: {commands:?}"
            );
        }
    }

    #[test]
    fn the_quick_help_dialog_lists_the_project_and_edit_hotkeys() {
        for command in [
            Command::SaveProject,
            Command::SaveProjectAs,
            Command::OpenProject,
            Command::OpenRecent,
            Command::NewProject,
            Command::Undo,
            Command::Redo,
            Command::RedoAlt,
            Command::HotkeyHelp,
        ] {
            assert!(
                QUICK_HELP.contains(&command),
                "{} is missing from the help dialog",
                command.label()
            );
        }
    }
}
