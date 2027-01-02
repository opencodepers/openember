//! One command table for the CLI and for agents.
//!
//! Every command, argument, default and flag lives here once. The CLI parses
//! and prints help from this table; it does not repeat any of it.

/// The type of an argument or flag value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    /// A file or directory path.
    Path,
    /// Free text.
    Text,
    /// A whole number.
    UInt,
    /// A `WIDTHxHEIGHT` size.
    Size,
    /// A `START-END` frame range.
    Range,
    /// A shipped preset name.
    Name,
}

/// A positional argument.
#[derive(Debug, Clone, Copy)]
pub struct ArgSpec {
    /// Name shown in help and errors.
    pub name: &'static str,
    /// Value type.
    pub kind: ArgKind,
    /// True when the argument must be present.
    pub required: bool,
    /// True when the argument may repeat (`set` assignments).
    pub variadic: bool,
    /// Default value, or `None` when the argument has no default.
    pub default: Option<&'static str>,
    /// One line for a language model.
    pub help: &'static str,
}

/// A `--flag`. A flag with no `kind` is a boolean switch.
#[derive(Debug, Clone, Copy)]
pub struct FlagSpec {
    /// Name including the leading `--`.
    pub name: &'static str,
    /// Value type, or `None` for a boolean switch.
    pub kind: Option<ArgKind>,
    /// Default value, or `None` when absent means false or unset.
    pub default: Option<&'static str>,
    /// One line for a language model.
    pub help: &'static str,
}

/// One command.
#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    /// Command name, for example `export vdb`.
    pub name: &'static str,
    /// One-line help written for a language model.
    pub summary: &'static str,
    /// Positional arguments in order.
    pub args: &'static [ArgSpec],
    /// Accepted flags.
    pub flags: &'static [FlagSpec],
}

/// A simulation or render field that `params` and `set` know.
#[derive(Debug, Clone, Copy)]
pub struct ParamSpec {
    /// JSON and CLI name.
    pub name: &'static str,
    /// Value type: `f32`, `u32`, `[f32; 3]` or `bool`.
    pub kind: &'static str,
    /// Default value as text.
    pub default: &'static str,
    /// One line for a language model.
    pub help: &'static str,
}

const JSON: FlagSpec = FlagSpec {
    name: "--json",
    kind: None,
    default: None,
    help: "Print one JSON object with a version field; errors go to stdout too.",
};

const RES: FlagSpec = FlagSpec {
    name: "--res",
    kind: Some(ArgKind::UInt),
    default: Some("32"),
    help: "Cubic simulation resolution; above the voxel limit needs --allow-large.",
};

const MATRIX: FlagSpec = FlagSpec {
    name: "--matrix",
    kind: None,
    default: None,
    help: "Run 32, 64 and 128 cubed at 1, 4 and 8 substeps.",
};

const ALLOW_LARGE: FlagSpec = FlagSpec {
    name: "--allow-large",
    kind: None,
    default: None,
    help: "Accept a voxel count above the default limit.",
};

const PROJECTION: FlagSpec = FlagSpec {
    name: "--projection",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Projection quality preset: fast, balanced or quality (accurate is an alias). Writes its pressure iterations and relaxation.",
};
const PRESSURE_ITERATIONS: FlagSpec = FlagSpec {
    name: "--pressure-iterations",
    kind: Some(ArgKind::UInt),
    default: None,
    help: "Pressure solve iteration count, 1 to 128.",
};
const MAC_CORMACK: FlagSpec = FlagSpec {
    name: "--mac-cormack",
    kind: None,
    default: None,
    help: "Turn MacCormack second-order advection on.",
};
const NO_MAC_CORMACK: FlagSpec = FlagSpec {
    name: "--no-mac-cormack",
    kind: None,
    default: None,
    help: "Turn MacCormack second-order advection off.",
};
const SUBGRID_STRENGTH: FlagSpec = FlagSpec {
    name: "--subgrid-strength",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Sub-grid turbulence strength in metres per second squared, 0 to 2.",
};
const SUBGRID_SCALE: FlagSpec = FlagSpec {
    name: "--subgrid-scale",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Sub-grid curl-noise wavelength in cells, 0.1 to 4.",
};
const SUBGRID_OCTAVES: FlagSpec = FlagSpec {
    name: "--subgrid-octaves",
    kind: Some(ArgKind::UInt),
    default: None,
    help: "Sub-grid curl-noise octaves, 1 to 4.",
};
const ADVECTION: FlagSpec = FlagSpec {
    name: "--advection",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Advection scheme: semi-lagrangian or mac-cormack.",
};
const PROJECTION_RELAX: FlagSpec = FlagSpec {
    name: "--projection-relax",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Projection relaxation per Jacobi sweep, 0.1 to 1.0.",
};
const ADAPTIVE_SUBSTEPS: FlagSpec = FlagSpec {
    name: "--adaptive-substeps",
    kind: None,
    default: None,
    help: "Pick each frame's substep count from the adaptive CFL rule.",
};
const NO_ADAPTIVE_SUBSTEPS: FlagSpec = FlagSpec {
    name: "--no-adaptive-substeps",
    kind: None,
    default: None,
    help: "Use the fixed substep count instead of the adaptive CFL rule.",
};
const CFL: FlagSpec = FlagSpec {
    name: "--cfl",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Courant number the adaptive substep count holds, 0.01 to 2.0 (default 0.5).",
};
const MAX_SUBSTEPS: FlagSpec = FlagSpec {
    name: "--max-substeps",
    kind: Some(ArgKind::UInt),
    default: None,
    help: "Most substeps one frame may take when adaptive substepping is on, 1 to 64.",
};
const TURBULENCE_FIELD_STRENGTH: FlagSpec = FlagSpec {
    name: "--turbulence-field-strength",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Built-in turbulence force strength in metres per second squared, 0 to 100.",
};
const TURBULENCE_FIELD_FREQUENCY: FlagSpec = FlagSpec {
    name: "--turbulence-field-frequency",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Built-in turbulence force spatial frequency in cycles per cell, 0.01 to 4.",
};
const TURBULENCE_FIELD_OCTAVES: FlagSpec = FlagSpec {
    name: "--turbulence-field-octaves",
    kind: Some(ArgKind::UInt),
    default: None,
    help: "Built-in turbulence force octaves, 1 to 4.",
};
const TURBULENCE_FIELD_SEED: FlagSpec = FlagSpec {
    name: "--turbulence-field-seed",
    kind: Some(ArgKind::UInt),
    default: None,
    help: "Built-in turbulence force random seed.",
};
const TURBULENCE_FIELD_TIME_SCALE: FlagSpec = FlagSpec {
    name: "--turbulence-field-time-scale",
    kind: Some(ArgKind::Text),
    default: None,
    help: "Built-in turbulence force time scale, 0 to 100 (default 1).",
};

/// Every command the CLI accepts, in help order.
pub const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        name: "doctor",
        summary: "Check the build, presets, GPU adapter, CPU fallback and the voxel limit.",
        args: &[],
        flags: &[JSON],
    },
    CommandSpec {
        name: "new",
        summary: "Write a new scene file with defaults and a named preset.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene JSON file to write.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--preset",
                kind: Some(ArgKind::Name),
                default: Some("plume"),
                help: "Preset name stored in the scene: plume, explosion, candle or chimney.",
            },
        ],
    },
    CommandSpec {
        name: "run",
        summary: "Step a scene for N frames and write numbered PNG frames and a sheet.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene JSON file to run.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--frames",
                kind: Some(ArgKind::UInt),
                default: Some("120"),
                help: "Number of simulation steps and frames to write.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("frames"),
                help: "Directory for frame_0001.png and sheet.png.",
            },
            FlagSpec {
                name: "--size",
                kind: Some(ArgKind::UInt),
                default: Some("192"),
                help: "Square frame size in pixels.",
            },
            RES,
            ALLOW_LARGE,
            PROJECTION,
            PRESSURE_ITERATIONS,
            PROJECTION_RELAX,
            ADVECTION,
            MAC_CORMACK,
            NO_MAC_CORMACK,
            SUBGRID_STRENGTH,
            SUBGRID_SCALE,
            SUBGRID_OCTAVES,
            ADAPTIVE_SUBSTEPS,
            NO_ADAPTIVE_SUBSTEPS,
            CFL,
            MAX_SUBSTEPS,
            TURBULENCE_FIELD_STRENGTH,
            TURBULENCE_FIELD_FREQUENCY,
            TURBULENCE_FIELD_OCTAVES,
            TURBULENCE_FIELD_SEED,
            TURBULENCE_FIELD_TIME_SCALE,
        ],
    },
    CommandSpec {
        name: "step",
        summary: "Advance a scene by N steps and print a compact volume summary.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: false,
            variadic: false,
            default: None,
            help: "Scene JSON file; defaults are used when omitted.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--steps",
                kind: Some(ArgKind::UInt),
                default: Some("1"),
                help: "Number of simulation steps.",
            },
            FlagSpec {
                name: "--print",
                kind: Some(ArgKind::Text),
                default: Some("none"),
                help: "What to print after stepping: volume or none.",
            },
            RES,
            ALLOW_LARGE,
            ADAPTIVE_SUBSTEPS,
            NO_ADAPTIVE_SUBSTEPS,
            CFL,
            MAX_SUBSTEPS,
            TURBULENCE_FIELD_STRENGTH,
            TURBULENCE_FIELD_FREQUENCY,
            TURBULENCE_FIELD_OCTAVES,
            TURBULENCE_FIELD_SEED,
            TURBULENCE_FIELD_TIME_SCALE,
        ],
    },
    CommandSpec {
        name: "set",
        summary: "Set simulation or render fields from key=value pairs and save the scene.",
        args: &[
            ArgSpec {
                name: "scene",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: "Scene JSON file to edit in place.",
            },
            ArgSpec {
                name: "assignments",
                kind: ArgKind::Text,
                required: true,
                variadic: true,
                default: None,
                help: "One or more key=value pairs, for example buoyancy=2.4.",
            },
        ],
        flags: &[JSON],
    },
    CommandSpec {
        name: "export vdb",
        summary: "Simulate a scene and write selected fields as one OpenVDB file per frame, one grid per field.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene JSON file to simulate.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("out"),
                help: "Destination folder such as out/, or a single .vdb file for the last frame.",
            },
            FlagSpec {
                name: "--frames",
                kind: Some(ArgKind::Text),
                default: Some("0..0"),
                help: "Inclusive frame range such as 0..120; one number N means 0..N.",
            },
            FlagSpec {
                name: "--fields",
                kind: Some(ArgKind::Text),
                default: Some("density,temperature,fuel,age,velocity"),
                help: "Comma-separated grids to write: density, temperature, fuel, age, velocity (or all).",
            },
            FlagSpec {
                name: "--compression",
                kind: Some(ArgKind::Text),
                default: Some("none"),
                help: "VDB compression: none, zip or blosc (default none).",
            },
            FlagSpec {
                name: "--unit-scale",
                kind: Some(ArgKind::Text),
                default: Some("1"),
                help: "Metres per VDB unit stored in the grid transform (default 1.0; use 0.01 for Unreal centimetres).",
            },
            FlagSpec {
                name: "--up-axis",
                kind: Some(ArgKind::Text),
                default: Some("y"),
                help: "Up axis of written files: y (default) or z (swaps Y and Z for Z-up programs such as Unreal).",
            },
            RES,
            ALLOW_LARGE,
        ],
    },
    CommandSpec {
        name: "import vdb",
        summary: "Read an OpenVDB file as a source node, or inspect its grids and source range without a project.",
        args: &[ArgSpec {
            name: "file",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "OpenVDB file to import.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--project",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Project file (.ember) to add a VDB Import source node to.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Destination project file; defaults to --project.",
            },
            FlagSpec {
                name: "--unit-scale",
                kind: Some(ArgKind::Text),
                default: Some("1"),
                help: "Metres per VDB unit stored in the file (default 1.0; use 0.01 for a centimetre file).",
            },
            FlagSpec {
                name: "--up-axis",
                kind: Some(ArgKind::Text),
                default: Some("y"),
                help: "Up axis of the file: y (default) or z.",
            },
            FlagSpec {
                name: "--source",
                kind: Some(ArgKind::Text),
                default: Some("density"),
                help: "Field the imported scalar grid seeds: density, temperature or fuel.",
            },
            FlagSpec {
                name: "--sequence",
                kind: None,
                default: None,
                help: "Read the file as a numbered .vdb sequence (see --frames).",
            },
            FlagSpec {
                name: "--frames",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Sequence frame range: start..end, start-end, or one number N (N..N).",
            },
            FlagSpec {
                name: "--remap",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Resample or field mapping: nearest, trilinear, or target=grid pairs such as density=temperature,resample=trilinear.",
            },
            FlagSpec {
                name: "--composite",
                kind: Some(ArgKind::Text),
                default: Some("union"),
                help: "How the import combines with the sim volume: union, add or max.",
            },
            FlagSpec {
                name: "--scale",
                kind: Some(ArgKind::Text),
                default: Some("1"),
                help: "Placement scale of the imported grid (default 1).",
            },
            FlagSpec {
                name: "--threshold",
                kind: Some(ArgKind::Text),
                default: Some("0"),
                help: "Cells under this value stay out (default 0).",
            },
            FlagSpec {
                name: "--offset",
                kind: Some(ArgKind::Text),
                default: Some("0,0,0"),
                help: "Position offset in metres, as x,y,z (default 0,0,0).",
            },
        ],
    },
    CommandSpec {
        name: "vdb",
        summary: "Read density, temperature, fuel, velocity and level-set grids from an OpenVDB file, or write volume JSON to OpenVDB.",
        args: &[
            ArgSpec {
                name: "action",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "read a VDB file, or write a VDB file from a volume JSON file.",
            },
            ArgSpec {
                name: "path",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: "VDB file to read, or volume JSON file to write.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Destination volume JSON for read, or destination VDB file for write.",
            },
            FlagSpec {
                name: "--compression",
                kind: Some(ArgKind::Text),
                default: Some("none"),
                help: "Write compression: none, zip or blosc (default none).",
            },
            FlagSpec {
                name: "--unit-scale",
                kind: Some(ArgKind::Text),
                default: Some("1"),
                help: "Metres per VDB unit used on write or read (default 1.0; use 0.01 for Unreal centimetres).",
            },
            FlagSpec {
                name: "--up-axis",
                kind: Some(ArgKind::Text),
                default: Some("y"),
                help: "Up axis: y (default) or z (swaps Y and Z on write and back on read).",
            },
        ],
    },
    CommandSpec {
        name: "export flipbook",
        summary: "Simulate a scene and write one flipbook atlas, its JSON sidecar and a manifest.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene JSON file to simulate.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--range",
                kind: Some(ArgKind::Range),
                default: Some("1-120"),
                help: "Inclusive frame range, for example 1-120.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("flip"),
                help: "Run folder name; the atlas is <out>/<out>.png.",
            },
            FlagSpec {
                name: "--size",
                kind: Some(ArgKind::UInt),
                default: Some("192"),
                help: "Square frame size in pixels.",
            },
            RES,
            ALLOW_LARGE,
        ],
    },
    CommandSpec {
        name: "export particles",
        summary: "Write the particle stream of an .ember project to JSON or CSV frames; freeze and unfreeze thresholds act on the stream.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project that holds the particle emitters and the Export: Particles node.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Output file name; relative paths are relative to the current folder. Defaults to the Export: Particles node filename.",
            },
            FlagSpec {
                name: "--node",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Name or node id of the Export: Particles node; the first one is used when omitted.",
            },
            FlagSpec {
                name: "--frame",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Export one frame only.",
            },
            FlagSpec {
                name: "--range",
                kind: Some(ArgKind::Range),
                default: None,
                help: "Inclusive frame range, for example 0-10.",
            },
            FlagSpec {
                name: "--format",
                kind: Some(ArgKind::Text),
                default: None,
                help: "File format: json or csv.",
            },
            FlagSpec {
                name: "--stream",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Particle stream type: points or full.",
            },
        ],
    },
    CommandSpec {
        name: "key set",
        summary: "Set one keyframe on an .ember project and save it; a vector path takes x,y,z.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to edit in place.",
            },
            ArgSpec {
                name: "path",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "Parameter path, for example sim.buoyancy, camera.position, camera.target or camera.fov.",
            },
            ArgSpec {
                name: "frame",
                kind: ArgKind::UInt,
                required: true,
                variadic: false,
                default: None,
                help: "Frame for the key.",
            },
            ArgSpec {
                name: "value",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "A number, or x,y,z for a vector path.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--interp",
                kind: Some(ArgKind::Text),
                default: Some("linear"),
                help: "Interpolation to the next key: linear, smooth, bezier or step.",
            },
            FlagSpec {
                name: "--handle-in",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Bezier in-handle as dx,dy in frames and value, relative to the key; 0,0 is automatic.",
            },
            FlagSpec {
                name: "--handle-out",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Bezier out-handle as dx,dy in frames and value, relative to the key; 0,0 is automatic.",
            },
        ],
    },
    CommandSpec {
        name: "key edit",
        summary: "Edit one existing key on an .ember project: its frame, value, interpolation or Bezier handles.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to edit in place.",
            },
            ArgSpec {
                name: "path",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "Parameter path of the key, for example sim.buoyancy or camera.position.0.",
            },
            ArgSpec {
                name: "frame",
                kind: ArgKind::UInt,
                required: true,
                variadic: false,
                default: None,
                help: "Frame the key is on now.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--new-frame",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Move the key to this frame.",
            },
            FlagSpec {
                name: "--value",
                kind: Some(ArgKind::Text),
                default: None,
                help: "New value of the key.",
            },
            FlagSpec {
                name: "--interp",
                kind: Some(ArgKind::Text),
                default: None,
                help: "New interpolation to the next key: linear, smooth, bezier or step.",
            },
            FlagSpec {
                name: "--handle-in",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Bezier in-handle as dx,dy relative to the key; 0,0 is automatic.",
            },
            FlagSpec {
                name: "--handle-out",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Bezier out-handle as dx,dy relative to the key; 0,0 is automatic.",
            },
        ],
    },
    CommandSpec {
        name: "key remove",
        summary: "Remove one keyframe from an .ember project and save it.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to edit in place.",
            },
            ArgSpec {
                name: "path",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "Parameter path of the key, for example sim.buoyancy.",
            },
            ArgSpec {
                name: "frame",
                kind: ArgKind::UInt,
                required: true,
                variadic: false,
                default: None,
                help: "Frame the key is on.",
            },
        ],
        flags: &[JSON],
    },
    CommandSpec {
        name: "key list",
        summary: "List timeline range, loop area, snapping, clock unit and keyframes of an .ember project.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project file to read.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--track",
                kind: Some(ArgKind::Text),
                default: None,
                help: "List only keys on this path, for example camera.position or sim.buoyancy.",
            },
        ],
    },
    CommandSpec {
        name: "timeline show",
        summary: "Show the playback range, loop area, snapping, clock unit and key count of an .ember project.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project file to read.",
        }],
        flags: &[JSON],
    },
    CommandSpec {
        name: "timeline edit",
        summary: "Edit the playback range, loop area, snapping or frames/seconds clock of an .ember project.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project file to edit in place.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--start",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "First frame of the range.",
            },
            FlagSpec {
                name: "--end",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Last frame of the range.",
            },
            FlagSpec {
                name: "--fps",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Frames per second for stepping and the clock.",
            },
            FlagSpec {
                name: "--loop",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Loop playback: on or off.",
            },
            FlagSpec {
                name: "--loop-in",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Loop in mark frame, or off to clear it.",
            },
            FlagSpec {
                name: "--loop-out",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Loop out mark frame, or off to clear it.",
            },
            FlagSpec {
                name: "--snap",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Snap key and loop drags to frames: on or off.",
            },
            FlagSpec {
                name: "--snap-step",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Frame step for snapping, 1 or more.",
            },
            FlagSpec {
                name: "--time-display",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Timeline clock unit: frames or seconds.",
            },
        ],
    },
    CommandSpec {
        name: "render animation",
        summary: "Render an animated job from a JSON file: one PNG per frame plus an MP4 when ffmpeg is available.",
        args: &[ArgSpec {
            name: "job",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Animation job JSON file with project, out, start, end, resolution and fps.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--project",
                kind: Some(ArgKind::Path),
                default: None,
                help: ".ember project override; defaults to the job file's project.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Output parent folder override; files land in <out>/<name>/.",
            },
            FlagSpec {
                name: "--resolution",
                kind: Some(ArgKind::Size),
                default: None,
                help: "Image size WIDTHxHEIGHT override.",
            },
            FlagSpec {
                name: "--fps",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Frame rate override for the MP4 and manifest.",
            },
        ],
    },
    CommandSpec {
        name: "render settings",
        summary: "Read or set the render fields of an .ember project: resolution, samples, quality tier, volumetric light, shadows, scattering, emission ramps, colour mapping, motion blur and bloom.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to read or edit.",
            },
            ArgSpec {
                name: "assignments",
                kind: ArgKind::Text,
                required: false,
                variadic: true,
                default: None,
                help: "Zero or more field=value pairs, for example render_samples=32, tonemap=reinhard, self_shadow_distance=1.2 or emission_temperature_ramp=1,0.5,0.1,0,0.5;1,1,1,1,2.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Save edited settings here instead of in place.",
            },
        ],
    },
    CommandSpec {
        name: "render still",
        summary: "Simulate to one frame and render a PNG still at a chosen size.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene JSON file to simulate and render.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--frame",
                kind: Some(ArgKind::UInt),
                default: Some("1"),
                help: "Simulation step to render.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("still.png"),
                help: "Destination PNG file.",
            },
            FlagSpec {
                name: "--size",
                kind: Some(ArgKind::Size),
                default: Some("1280x720"),
                help: "Image size as WIDTHxHEIGHT.",
            },
            RES,
            ALLOW_LARGE,
        ],
    },
    CommandSpec {
        name: "render",
        summary: "Render frames of an .ember project headlessly from a sequence or a job file.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--project",
                kind: Some(ArgKind::Path),
                default: None,
                help: ".ember project file to load.",
            },
            FlagSpec {
                name: "--frame",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Inclusive frame range such as 0..120, or a comma list of ranges.",
            },
            FlagSpec {
                name: "--sequence",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Sequencer JSON file with frames, resolution, camera keys and output names.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Output folder for the rendered frame files.",
            },
            FlagSpec {
                name: "--format",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Output format: png, exr, exr-layers or vdb (default png). exr-layers writes the beauty pass and every required AOV as named EXR layers.",
            },
            FlagSpec {
                name: "--job",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Job JSON file; other flags override its fields.",
            },
            FlagSpec {
                name: "--resolution",
                kind: Some(ArgKind::Size),
                default: None,
                help: "Image size WIDTHxHEIGHT for png and exr; overrides the render settings and the sequence.",
            },
            FlagSpec {
                name: "--bit-depth",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "EXR bits per channel, 16 or 32 (default 32).",
            },
            FlagSpec {
                name: "--samples",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Accumulated samples per png or exr frame (default 8).",
            },
            FlagSpec {
                name: "--ssaa",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Supersampling factor for PNG stills, 1 to 4; the frame renders at N x size and is box-filtered down. Defaults to the Render node supersample (2).",
            },
            FlagSpec {
                name: "--detail",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Ray-march step scale for stills, 0.25 to 4.0 (default 1.0). Lower is faster and coarser.",
            },
            FlagSpec {
                name: "--res",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Simulation grid size along one axis, 1 to 1024, also the VDB grid (at most 512 for vdb); default is the Render node render_resolution.",
            },
            FlagSpec {
                name: "--name",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Value of {name} in the output file names; default is the job, sequence, project export or document name.",
            },
            FlagSpec {
                name: "--aov",
                kind: Some(ArgKind::Text),
                default: None,
                help: "AOV sequence to write beside the beauty pass, as PNG files or EXR layers: beauty, emission, density, temperature, velocity, motion-vector, depth, normal, shadow, scattering, fuel, pressure, six-point, or all. Repeat the flag to ask for several.",
            },
        ],
    },
    CommandSpec {
        name: "queue add",
        summary: "Add a render job (scene, format, output folder, range, size) to the render queue file.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Scene file: an .ember project or a Scene JSON file.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--format",
                kind: Some(ArgKind::Text),
                default: Some("png"),
                help: "Output format: png (image sequence), flipbook (PNG atlas) or mp4.",
            },
            FlagSpec {
                name: "--start",
                kind: Some(ArgKind::UInt),
                default: Some("0"),
                help: "First frame of the job.",
            },
            FlagSpec {
                name: "--end",
                kind: Some(ArgKind::UInt),
                default: Some("7"),
                help: "Last frame of the job, inclusive.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("queue_out"),
                help: "Parent output folder; files land in <out>/<name>/.",
            },
            FlagSpec {
                name: "--name",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Job and run folder name; defaults to the scene file stem.",
            },
            FlagSpec {
                name: "--resolution",
                kind: Some(ArgKind::Size),
                default: Some("320x180"),
                help: "Image size WIDTHxHEIGHT.",
            },
            FlagSpec {
                name: "--fps",
                kind: Some(ArgKind::UInt),
                default: Some("30"),
                help: "Frame rate used by MP4 and recorded in the manifest.",
            },
            RES,
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file; defaults to OPENEMBER_QUEUE_FILE or the user data folder.",
            },
        ],
    },
    CommandSpec {
        name: "queue list",
        summary: "List render queue jobs with their status and progress.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file; defaults to OPENEMBER_QUEUE_FILE or the user data folder.",
            },
        ],
    },
    CommandSpec {
        name: "queue start",
        summary: "Run queued (and paused) render queue jobs headlessly until done, failed or cancelled.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file; defaults to OPENEMBER_QUEUE_FILE or the user data folder.",
            },
            FlagSpec {
                name: "--id",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Run only this job id.",
            },
        ],
    },
    CommandSpec {
        name: "queue status",
        summary: "Read render queue progress: status, current frame, frames done, elapsed and time left.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file; defaults to OPENEMBER_QUEUE_FILE or the user data folder.",
            },
            FlagSpec {
                name: "--id",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Read only this job id.",
            },
        ],
    },
    CommandSpec {
        name: "queue cancel",
        summary: "Cancel queued jobs, or ask a running job to stop at the next frame.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file; defaults to OPENEMBER_QUEUE_FILE or the user data folder.",
            },
            FlagSpec {
                name: "--id",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Cancel only this job id; without it, every open job is cancelled.",
            },
        ],
    },
    CommandSpec {
        name: "blender",
        summary: "Export an .ember project as a Blender package: a VDB sequence, an import script and a manifest.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project file to export.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("blender_bridge"),
                help: "Output folder for vdb/, openember_to_blender.py and blender_bridge.json.",
            },
            FlagSpec {
                name: "--frame",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Inclusive frame range such as 0..120 or 0-120; default is the project export window.",
            },
            FlagSpec {
                name: "--res",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "VDB grid size along one axis, 1 to 1024; default is the Render node render_resolution.",
            },
        ],
    },
    CommandSpec {
        name: "emitters",
        summary: "List the emitters of an .ember project and set their blend weights; several emitters on one Simulation mix in proportion to their weights.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to read.",
            },
            ArgSpec {
                name: "assignments",
                kind: ArgKind::Text,
                required: false,
                variadic: true,
                default: None,
                help: "Optional blend weight edits as emitter_name_or_id=weight, weight 0 to 1, for example Flame=0.25.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Save the edited project here instead of in place.",
            },
        ],
    },
    CommandSpec {
        name: "curves",
        summary: "List or edit the density and temperature curves of an emitter in an .ember project: presets, mirror, reverse and copy from another emitter.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to read or edit.",
            },
            ArgSpec {
                name: "emitter",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "Emitter name or #id whose curves are read or edited.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Save the edited project here instead of in place.",
            },
            FlagSpec {
                name: "--density-preset",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Replace the density curve with linear, ease-in, ease-out or pulse.",
            },
            FlagSpec {
                name: "--temperature-preset",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Replace the temperature curve with linear, ease-in, ease-out or pulse.",
            },
            FlagSpec {
                name: "--mirror-density",
                kind: None,
                default: None,
                help: "Mirror density multipliers around 1.0.",
            },
            FlagSpec {
                name: "--reverse-density",
                kind: None,
                default: None,
                help: "Reverse the density curve over age.",
            },
            FlagSpec {
                name: "--mirror-temperature",
                kind: None,
                default: None,
                help: "Mirror temperature multipliers around 1.0.",
            },
            FlagSpec {
                name: "--reverse-temperature",
                kind: None,
                default: None,
                help: "Reverse the temperature curve over age.",
            },
            FlagSpec {
                name: "--copy-density-from",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Copy the density curve from another emitter name or #id.",
            },
            FlagSpec {
                name: "--copy-temperature-from",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Copy the temperature curve from another emitter name or #id.",
            },
        ],
    },
    CommandSpec {
        name: "node",
        summary: "List a project's nodes, read one node parameter, or set any node parameter by name and save the .ember project.",
        args: &[
            ArgSpec {
                name: "action",
                kind: ArgKind::Text,
                required: true,
                variadic: false,
                default: None,
                help: "list a node's parameters, get one parameter, or set parameters.",
            },
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project file to read or edit.",
            },
            ArgSpec {
                name: "rest",
                kind: ArgKind::Text,
                required: false,
                variadic: true,
                default: None,
                help: "For list: optional node name or id. For get/set: node name or #id, then path=value pairs such as pressure_falloff=0.4 or backplate_top=[0.1,0.2,0.3].",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Save the edited project here instead of in place.",
            },
        ],
    },
    CommandSpec {
        name: "params",
        summary: "List every simulation and render field with its type and default.",
        args: &[],
        flags: &[JSON],
    },
    CommandSpec {
        name: "open",
        summary: "Read a .ember project or .json scene, print its summary and add it to the recent list.",
        args: &[ArgSpec {
            name: "path",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Project or scene file to open.",
        }],
        flags: &[JSON],
    },
    CommandSpec {
        name: "save",
        summary: "Save a project or scene in the canonical format, in place or to a new path.",
        args: &[ArgSpec {
            name: "path",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Project or scene file to save.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Write the saved file here instead of in place.",
            },
        ],
    },
    CommandSpec {
        name: "recent list",
        summary: "List the recent projects and scenes, newest first.",
        args: &[],
        flags: &[JSON],
    },
    CommandSpec {
        name: "preset load",
        summary: "Load a built-in preset or shipped example by name and write it as an .ember project.",
        args: &[ArgSpec {
            name: "name",
            kind: ArgKind::Text,
            required: true,
            variadic: false,
            default: None,
            help: "Preset id, title, file stem or sample name, for example candle or Campfire Night.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("preset.ember"),
                help: "Project file to write.",
            },
        ],
    },
    CommandSpec {
        name: "preset list",
        summary: "List the shipped scene presets.",
        args: &[],
        flags: &[JSON],
    },
    CommandSpec {
        name: "preset apply",
        summary: "Write a shipped preset to a scene file.",
        args: &[ArgSpec {
            name: "name",
            kind: ArgKind::Name,
            required: true,
            variadic: false,
            default: None,
            help: "One of plume, explosion, candle or chimney.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("scene.json"),
                help: "Scene file to write.",
            },
        ],
    },
    CommandSpec {
        name: "profile",
        summary: "Capture a headless frame profile and report per-pass min, median, mean, p95 and max milliseconds.",
        args: &[],
        flags: &[
            JSON,
            RES,
            ALLOW_LARGE,
            FlagSpec {
                name: "--frames",
                kind: Some(ArgKind::UInt),
                default: Some("120"),
                help: "Captured frames; the steady-state aggregate skips the first 30.",
            },
            FlagSpec {
                name: "--warmup",
                kind: Some(ArgKind::UInt),
                default: Some("30"),
                help: "Warm-up frames run before the capture starts.",
            },
            FlagSpec {
                name: "--substeps",
                kind: Some(ArgKind::UInt),
                default: Some("1"),
                help: "Fixed substeps per captured step.",
            },
            FlagSpec {
                name: "--budget",
                kind: Some(ArgKind::Text),
                default: Some("16"),
                help: "Frame budget in milliseconds; over-budget passes are flagged.",
            },
            FlagSpec {
                name: "--backend",
                kind: Some(ArgKind::Text),
                default: Some("auto"),
                help: "Solver backend: auto, gpu or cpu.",
            },
            FlagSpec {
                name: "--threads",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "CPU solver worker threads (1 to 64; default from the machine).",
            },
            FlagSpec {
                name: "--modulators",
                kind: None,
                default: None,
                help: "Drive the profile scene with an oscillator and a modulator: evaluate the generic writes and recompile the graph every frame.",
            },
            FlagSpec {
                name: "--pressure-warm-start",
                kind: None,
                default: None,
                help: "Start each pressure projection from the previous pressure.",
            },
            FlagSpec {
                name: "--pressure-tolerance",
                kind: Some(ArgKind::Text),
                default: Some("0"),
                help: "CPU pressure residual tolerance in grid divergence units; 0 keeps the fixed cycle count.",
            },
            FlagSpec {
                name: "--pressure-cycles",
                kind: Some(ArgKind::UInt),
                default: Some("1"),
                help: "CPU pressure V-cycles per projection (CPU only).",
            },
            FlagSpec {
                name: "--export",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Write the profile JSON report (schema version 1) to this file.",
            },
        ],
    },
    CommandSpec {
        name: "benchmark",
        summary: "Time solver steps at one resolution and report milliseconds per step.",
        args: &[],
        flags: &[
            JSON,
            RES,
            FlagSpec {
                name: "--grid",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Cubic grid size per axis, an alias for --res (for example --grid 128).",
            },
            FlagSpec {
                name: "--runs",
                kind: Some(ArgKind::UInt),
                default: Some("1"),
                help: "Timed runs; the result reports the median and the min-max range (1 to 100).",
            },
            MATRIX,
            ALLOW_LARGE,
            FlagSpec {
                name: "--substeps",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Fixed substeps per step; disables the adaptive substep count.",
            },
            FlagSpec {
                name: "--device",
                kind: None,
                default: None,
                help: "Time the device-only step (no host copy each step).",
            },
            FlagSpec {
                name: "--steps",
                kind: Some(ArgKind::UInt),
                default: Some("10"),
                help: "Timed steps after one warmup step.",
            },
            FlagSpec {
                name: "--backend",
                kind: Some(ArgKind::Text),
                default: Some("auto"),
                help: "Solver backend: auto, gpu or cpu.",
            },
            FlagSpec {
                name: "--threads",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "CPU solver worker threads (1 to 64; default from the machine).",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Write the benchmark JSON result to this file as well.",
            },
            PROJECTION,
            PRESSURE_ITERATIONS,
            PROJECTION_RELAX,
            ADVECTION,
            MAC_CORMACK,
            NO_MAC_CORMACK,
            SUBGRID_STRENGTH,
            SUBGRID_SCALE,
            SUBGRID_OCTAVES,
            ADAPTIVE_SUBSTEPS,
            NO_ADAPTIVE_SUBSTEPS,
            CFL,
            MAX_SUBSTEPS,
            TURBULENCE_FIELD_STRENGTH,
            TURBULENCE_FIELD_FREQUENCY,
            TURBULENCE_FIELD_OCTAVES,
            TURBULENCE_FIELD_SEED,
            TURBULENCE_FIELD_TIME_SCALE,
        ],
    },
    CommandSpec {
        name: "bench",
        summary: "Run the performance close-out suite, write bench-report.json and bench-report.md, and optionally compare with a baseline report.",
        args: &[],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out-dir",
                kind: Some(ArgKind::Path),
                default: Some("."),
                help: "Folder for bench-report.json and bench-report.md.",
            },
            FlagSpec {
                name: "--steps",
                kind: Some(ArgKind::UInt),
                default: Some("2"),
                help: "Timed steps per run for the 256^3 and sparse/dense cases.",
            },
            FlagSpec {
                name: "--runs",
                kind: Some(ArgKind::UInt),
                default: Some("3"),
                help: "Timed runs per case (1 to 20).",
            },
            FlagSpec {
                name: "--only",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Comma list of cases: sim256, memory, viewport, sparse, vdb. Default runs all.",
            },
            FlagSpec {
                name: "--compare",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Baseline bench-report.json to compare with; reports each case as faster, slower or new and exits non-zero when a case regresses more than 10%.",
            },
        ],
    },
    CommandSpec {
        name: "variations plan",
        summary: "Print the full seeded list of export variations without rendering.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Project or scene file whose variation plan to read.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--seed",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Plan seed; the same seed gives the same list.",
            },
            FlagSpec {
                name: "--count",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Number of variations, 1 to 64.",
            },
            FlagSpec {
                name: "--params",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Enabled axes as key=min:max:step[:range|step], comma separated; replaces the scene plan axes.",
            },
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Write the variation list JSON to this file.",
            },
        ],
    },
    CommandSpec {
        name: "variations run",
        summary: "Run a variation plan as one batch queue job with one subfolder per variation and a JSON manifest.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Project or scene file to render for every variation.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: Some("variations"),
                help: "Parent output folder; the batch writes <out>/<name>/variations.json.",
            },
            FlagSpec {
                name: "--name",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Batch folder and file stem; default from the scene file.",
            },
            FlagSpec {
                name: "--format",
                kind: Some(ArgKind::Text),
                default: Some("png"),
                help: "Output format: png, flipbook, mp4 or animation.",
            },
            FlagSpec {
                name: "--resolution",
                kind: Some(ArgKind::Size),
                default: Some("320x180"),
                help: "Frame size WIDTHxHEIGHT.",
            },
            FlagSpec {
                name: "--frames",
                kind: Some(ArgKind::UInt),
                default: Some("8"),
                help: "Frames per variation unless the plan varies frames.",
            },
            FlagSpec {
                name: "--seed",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Plan seed; the same seed gives the same list and output.",
            },
            FlagSpec {
                name: "--count",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Number of variations, 1 to 64.",
            },
            FlagSpec {
                name: "--params",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Enabled axes as key=min:max:step[:range|step], comma separated; replaces the scene plan axes.",
            },
            FlagSpec {
                name: "--queue",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Queue file to add the batch job to; a temporary queue is used when omitted.",
            },
        ],
    },
    CommandSpec {
        name: "domains list",
        summary: "List the ordered simulation domains of a project: name, resolution, voxel size, bounds, step scale, substeps, projection preset, enabled toggle and blend mode.",
        args: &[ArgSpec {
            name: "project",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: ".ember project or .oeg document whose Simulation domains to list.",
        }],
        flags: &[JSON],
    },
    CommandSpec {
        name: "domains set",
        summary: "Edit the ordered simulation domains of a project and save it: add, remove, duplicate, reorder, and set any domain field.",
        args: &[
            ArgSpec {
                name: "project",
                kind: ArgKind::Path,
                required: true,
                variadic: false,
                default: None,
                help: ".ember project or .oeg document to edit.",
            },
            ArgSpec {
                name: "assignments",
                kind: ArgKind::Text,
                required: false,
                variadic: true,
                default: None,
                help: "Zero or more assignments: 0.field=value, add=Name, remove=index, duplicate=index, move=from:to, or order=i,j,k.",
            },
        ],
        flags: &[
            JSON,
            FlagSpec {
                name: "--out",
                kind: Some(ArgKind::Path),
                default: None,
                help: "Save the edited project here instead of in place.",
            },
            FlagSpec {
                name: "--add",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Add a new domain with this name; repeat for more than one.",
            },
            FlagSpec {
                name: "--remove",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Remove the domain at this index; the last domain cannot be removed.",
            },
            FlagSpec {
                name: "--duplicate",
                kind: Some(ArgKind::UInt),
                default: None,
                help: "Duplicate the domain at this index after itself.",
            },
            FlagSpec {
                name: "--move",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Move a domain with from:to, for example 1:0.",
            },
            FlagSpec {
                name: "--order",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Reorder the list to these comma-separated indices, for example 1,0.",
            },
        ],
    },
    CommandSpec {
        name: "graph tree",
        summary: "Print the node graph tree: every node by section, its parents, and its parameter count.",
        args: &[ArgSpec {
            name: "scene",
            kind: ArgKind::Path,
            required: true,
            variadic: false,
            default: None,
            help: "Project or scene file whose graph tree to list.",
        }],
        flags: &[
            JSON,
            FlagSpec {
                name: "--filter",
                kind: Some(ArgKind::Text),
                default: None,
                help: "Show only nodes whose name contains this text.",
            },
        ],
    },
];

/// Simulation and render fields.
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec {
        name: "dt",
        kind: "f32",
        default: "0.016666668",
        help: "Seconds per step.",
    },
    ParamSpec {
        name: "substeps",
        kind: "u32",
        default: "8",
        help: "Fixed substep count when adaptive substepping is off.",
    },
    ParamSpec {
        name: "adaptive_substeps",
        kind: "bool",
        default: "true",
        help: "Pick each frame's substep count from the CFL rule.",
    },
    ParamSpec {
        name: "cfl",
        kind: "f32",
        default: "0.5",
        help: "Courant number the adaptive substep count holds, 0.01 to 2.0.",
    },
    ParamSpec {
        name: "max_substeps",
        kind: "u32",
        default: "8",
        help: "Most substeps one frame may take when adaptive substepping is on, 1 to 64.",
    },
    ParamSpec {
        name: "buoyancy",
        kind: "f32",
        default: "1.0",
        help: "Upward force per temperature unit.",
    },
    ParamSpec {
        name: "vorticity",
        kind: "f32",
        default: "0.2",
        help: "Vorticity confinement strength.",
    },
    ParamSpec {
        name: "cooling",
        kind: "f32",
        default: "1.0",
        help: "Cooling rate towards ambient.",
    },
    ParamSpec {
        name: "ambient_temperature",
        kind: "f32",
        default: "0.0",
        help: "Ambient temperature.",
    },
    ParamSpec {
        name: "density_dissipation",
        kind: "f32",
        default: "0.0",
        help: "Density removed per second.",
    },
    ParamSpec {
        name: "gravity",
        kind: "[f32; 3]",
        default: "0,-9.81,0",
        help: "Gravity in metres per second squared.",
    },
    ParamSpec {
        name: "wind",
        kind: "[f32; 3]",
        default: "0,0,0",
        help: "Constant wind in metres per second.",
    },
    ParamSpec {
        name: "ignition_temperature",
        kind: "f32",
        default: "1.0",
        help: "Temperature at which fuel ignites.",
    },
    ParamSpec {
        name: "turbulence",
        kind: "f32",
        default: "0.0",
        help: "Turbulence force strength.",
    },
    ParamSpec {
        name: "turbulence_frequency",
        kind: "f32",
        default: "0.25",
        help: "Built-in turbulence spatial frequency in cycles per cell, 0.01 to 4.",
    },
    ParamSpec {
        name: "turbulence_octaves",
        kind: "u32",
        default: "2",
        help: "Built-in turbulence octaves, 1 to 4.",
    },
    ParamSpec {
        name: "turbulence_time_scale",
        kind: "f32",
        default: "1.0",
        help: "Built-in turbulence time scale, 0 to 100.",
    },
    ParamSpec {
        name: "velocity_damping",
        kind: "f32",
        default: "0.0",
        help: "Velocity damping per second.",
    },
    ParamSpec {
        name: "pressure_iterations",
        kind: "u32",
        default: "20",
        help: "Pressure solve iteration count, 1 to 128; the preset sets the starting value.",
    },
    ParamSpec {
        name: "projection_relax",
        kind: "f32",
        default: "1.0",
        help: "Projection relaxation per Jacobi sweep, 0.1 to 1.0.",
    },
    ParamSpec {
        name: "advection",
        kind: "text",
        default: "semi-lagrangian",
        help: "Advection scheme: semi-lagrangian or mac-cormack.",
    },
    ParamSpec {
        name: "mac_cormack",
        kind: "bool",
        default: "false",
        help: "Second-order advection correction.",
    },
    ParamSpec {
        name: "subgrid_strength",
        kind: "f32",
        default: "0.0",
        help: "Sub-grid curl-noise strength, 0 to 2.",
    },
    ParamSpec {
        name: "subgrid_scale",
        kind: "f32",
        default: "4.0",
        help: "Sub-grid curl-noise wavelength in cells, 0.1 to 4.",
    },
    ParamSpec {
        name: "subgrid_octaves",
        kind: "u32",
        default: "1",
        help: "Sub-grid curl-noise octaves, 1 to 4.",
    },
    ParamSpec {
        name: "turbulence_seed",
        kind: "u32",
        default: "2654435769",
        help: "Turbulence noise seed.",
    },
    ParamSpec {
        name: "burner_holes",
        kind: "u32",
        default: "1",
        help: "Burner hole count, from 1 to 12.",
    },
    ParamSpec {
        name: "burner_spacing",
        kind: "f32",
        default: "0.22",
        help: "Centre-to-centre hole spacing in metres.",
    },
    ParamSpec {
        name: "confinement",
        kind: "f32",
        default: "0.0",
        help: "Extra small-eddy vorticity confinement strength.",
    },
    ParamSpec {
        name: "exposure",
        kind: "render f32",
        default: "1.2",
        help: "Exposure in stops before tone mapping.",
    },
    ParamSpec {
        name: "smoke_sigma",
        kind: "render f32",
        default: "7.0",
        help: "Smoke extinction per unit density.",
    },
    ParamSpec {
        name: "emission",
        kind: "render f32",
        default: "0.0",
        help: "Blackbody emission multiplier.",
    },
    ParamSpec {
        name: "fire_threshold",
        kind: "render f32",
        default: "1.6",
        help: "Emission start temperature.",
    },
    ParamSpec {
        name: "zoom",
        kind: "render f32",
        default: "1.0",
        help: "Camera distance multiplier.",
    },
];

/// Largest grid this build accepts without `--allow-large` (128^3).
pub const MAX_VOXELS: u64 = 128 * 128 * 128;

/// Finds a command by exact name.
pub fn command(name: &str) -> Option<&'static CommandSpec> {
    COMMANDS.iter().find(|command| command.name == name)
}

/// Renders the whole table as plain text. The CLI prints this for `help`.
pub fn help_text() -> String {
    let mut text = String::from(
        "openember-cli — make smoke, tune it and export it with no window.\n\nCommands:\n",
    );
    for command in COMMANDS {
        text.push_str("  ");
        text.push_str(command.name);
        for arg in command.args {
            text.push(' ');
            if arg.required {
                text.push('<');
                text.push_str(arg.name);
                text.push('>');
            } else {
                text.push('[');
                text.push_str(arg.name);
                text.push(']');
            }
        }
        text.push('\n');
        text.push_str("      ");
        text.push_str(command.summary);
        text.push('\n');
        for arg in command.args {
            text.push_str("      ");
            text.push_str(arg.name);
            text.push_str(": ");
            text.push_str(arg.help);
            if let Some(default) = arg.default {
                text.push_str(" (default ");
                text.push_str(default);
                text.push(')');
            }
            text.push('\n');
        }
        for flag in command.flags {
            text.push_str("      ");
            text.push_str(flag.name);
            if flag.kind.is_some() {
                text.push_str(" <value>");
            }
            text.push_str(": ");
            text.push_str(flag.help);
            if let Some(default) = flag.default {
                text.push_str(" (default ");
                text.push_str(default);
                text.push(')');
            }
            text.push('\n');
        }
    }
    text.push_str("\nEvery command accepts --json. Exit 0 is success; exit 1 is failure.\n");
    text
}
