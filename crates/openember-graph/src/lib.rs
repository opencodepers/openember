//! The OpenEmber node graph: a versioned document, typed links and a compiler
//! that turns the graph into the frozen [`openember_core::SimParams`] plus an
//! emitter list.
//!
//! The graph sits above the frozen core types and never changes them. Values
//! that `SimParams` does not carry stay here: the grid resolution, the frame
//! rate, the emitter list and the render look.
//!
//! ```
//! use openember_graph::{document::Document, presets};
//!
//! let document = presets::plume_document();
//! let compiled = document.compile().expect("plume graph compiles");
//! assert!((compiled.params.buoyancy - 1.6).abs() < f32::EPSILON);
//! ```

pub mod camera;
pub mod camera_keys;
pub mod colliders;
mod compile;
mod graph;
pub mod layout;
pub mod mask_keys;
pub mod masks;
pub mod midi;
mod node;
pub mod params;
pub mod particle_stream;
mod pin;
pub mod presets;
pub mod project;
pub mod sample;
pub mod timeline;
pub mod turbulence;
pub mod variations;
pub mod volume_forces;

pub mod document;

use thiserror::Error;

pub use camera::{
    CameraParams, FOCAL_MAX, FOCAL_MIN, PITCH_LIMIT, ZOOM_MAX, ZOOM_MIN, aim, orbit_direction,
};
pub use compile::{
    CompiledForce, CompiledGraph, CompiledSim, EmitterSource, compile, compile_for,
    compile_with_root, emitters_for,
};
pub use document::{DOCUMENT_EXTENSION, DOCUMENT_VERSION, Document, OverrideState};
pub use graph::{Graph, Link};
pub use mask_keys::MASK as MASK_KEYS;
pub use masks::{CompiledMask, MaskGrid, apply_masks, force_scale, mask_factor, mask_fields};
pub use node::{Node, NodeId, NodeKind};
pub use params::MeshMode;
pub use params::curve_value;
pub use params::modulator::{
    GenericWrite as ModulatorGenericWrite, Write as ModulatorWrite, WritePath, WriteTarget,
    apply_generic as apply_modulation, curve as modulator_curve, generic_writes,
    has_generic_modulation, remap as modulator_remap, value as modulator_value, wave,
    writes as modulator_writes,
};
pub use params::{
    AmbientParams, CameraLookAtParams, CameraNodeParams, DirectionalLightParams, PointLightParams,
    SpotLightParams, ToneCurveParams, TonePreset, VolumeLightParams,
};
pub use params::{
    BlendParams, BlurParams, GroundParams, RemapParams, ShadeParams, SkyboxParams, TransformParams,
    VolumeBlend,
};
pub use params::{
    BurstParams, BurstParticle, ColourAdjustParams, ColourParams, ColourRampParams,
    ColourSelectorParams, ExportParticlesParams, GradientMapParams, ParticleFileFormat,
    ParticleStreamType, RampChannel, RampStop, burst_particles, turn_hue,
};
pub use params::{
    CameraImportParams, ChannelRoute, ImportParams, MeshImportParams, MeshShape, MidiImportParams,
    MidiTarget, VdbComposite, VdbFieldMap, VdbImportParams, VdbResample, VdbSource,
};
pub use params::{
    ChannelMask, ColliderKind, ColliderParams, EmissionCurve, EmissionPoint, EmissionPreset,
    EmitterParams, Falloff, FalloffMode, ForceFalloff, ForceFalloffShape, ForceKind, ForceMode,
    ForceParams, GridRow, GridSettings, GroundMaterial, Hole, HoleKind, LightParams, MAX_LIGHTS,
    Mask, MaskChannel, MaskKind, MaskShape, Quality, RenderParams, ShapeKind, ShapeParams,
    SimulationParams, VolumeMaskParams, normalized_age, role_index,
};
pub use params::{
    ChannelStyle, CurveInterp, ModOperator, ModSource, ModTarget, PostProcessMode, SliceAxis,
    VolumeBlendParams, VolumeBlurParams, VolumeRemapParams, VolumeTransformParams, curve_sample,
};
pub use params::{DomainAdvection, DomainBlend, DomainProjection, SimDomain};
pub use params::{
    OSCILLATOR_AMPLITUDE_MAX, OSCILLATOR_RATE_MAX, PARTICLE_COUNT_MAX, PARTICLE_LIFE_MAX,
};
pub use params::{OscillatorParams, ParticleRender, particle_step};
pub use params::{ParamTarget, numeric_paths, read_param, read_target, write_param, write_target};
pub use particle_stream::{ParticleRow, csv_for, json_for, rows_for_frame};
pub use pin::{Direction, Pin, PinKind, PinRef};
pub use project::{
    HISTORY_LIMIT, InteractiveScale, PROJECT_EXTENSION, PROJECT_FORMAT, PROJECT_VERSION,
    Preferences, Project, ProjectExport, ProjectHistory, ProjectRender, TimelineUnit,
};
pub use sample::weight as shape_weight;
pub use sample::{EmitterFields, emitter_field, emitter_fields, emitter_fields_over};
pub use shape_keys::SHAPE as SHAPE_KEYS;
pub mod shape_keys;
pub use timeline::{Interpolation, Key, Timeline};
pub use turbulence::{TURBULENCE_PRESETS, TurbulencePreset};
pub use variations::{
    VARIATION_PARAMS, Variation, VariationAxis, VariationMode, VariationParam, VariationPlan,
    VariationRow, variation_param,
};

/// A graph rule that a link or a document breaks.
#[derive(Debug, Error)]
pub enum GraphError {
    /// The node id is not in the graph.
    #[error("node #{0} is not in the graph")]
    UnknownNode(NodeId),
    /// A link must start at an output pin.
    #[error("{0} is an input; a link starts at an output")]
    NotOutput(PinRef),
    /// A link must end at an input pin.
    #[error("{0} is an output; a link ends at an input")]
    NotInput(PinRef),
    /// The node kind has no such pin.
    #[error("{node} has no {pin} pin")]
    MissingPin {
        /// Node that should own the pin.
        node: NodeId,
        /// Pin that was requested.
        pin: Pin,
    },
    /// The two pins carry different types.
    #[error("cannot link a {:?} pin to a {:?} pin", from.kind, to.kind)]
    TypeMismatch {
        /// Output pin that was requested.
        from: Pin,
        /// Input pin that was requested.
        to: Pin,
    },
    /// A node cannot link to itself.
    #[error("node #{0} cannot link to itself")]
    SelfLink(NodeId),
    /// An output pin already feeds one input.
    #[error("{0} already has an outgoing link; an output pin takes one link")]
    OutputInUse(PinRef),
    /// The link would close a loop.
    #[error("linking {from} to {to} would make a cycle")]
    Cycle {
        /// Node the link starts at.
        from: NodeId,
        /// Node the link ends at.
        to: NodeId,
    },
    /// The graph has no Simulation node to compile.
    #[error("the graph has no Simulation node")]
    NoSimulation,
    /// The document file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// Source path.
        path: String,
        /// Operating system error.
        #[source]
        source: std::io::Error,
    },
    /// The document file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// Destination path.
        path: String,
        /// Operating system error.
        #[source]
        source: std::io::Error,
    },
    /// The text is not graph JSON.
    #[error("invalid graph JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The file uses a version this build does not read.
    #[error("document version {found} is newer than this build (version {DOCUMENT_VERSION})")]
    Version {
        /// Version found in the file.
        found: u32,
    },
    /// A mesh collider file is missing, too big or malformed.
    #[error("mesh {path}: {reason}")]
    Mesh {
        /// Path that was read.
        path: String,
        /// What is wrong with the file, in one sentence.
        reason: String,
    },
}
