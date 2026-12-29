//! Typed parameter sets, one per node kind.

mod burst;
mod channel_mask;
mod collider;
mod colour;
mod domains;
mod emitter;
mod export_particles;
mod falloff;
mod force;
mod grids;
mod hole;
mod import;
mod mask_node;
pub mod modulator;
mod oscillator;
pub mod param;
mod particles;
mod quality;
mod render;
mod scene;
mod shade;
mod shape;
mod shape_nodes;
mod simulation;
mod sky;
mod volume_ops;
mod volume_processing;

pub use burst::{BurstParams, BurstParticle, burst_particles};
pub use channel_mask::ChannelMask;
pub use collider::{ColliderKind, ColliderParams};
pub use colour::{
    ColourAdjustParams, ColourParams, ColourRampParams, ColourSelectorParams, GradientMapParams,
    RampChannel, RampStop, turn_hue,
};
pub use domains::{DomainAdvection, DomainBlend, DomainProjection, SimDomain};
pub use emitter::{
    EmissionCurve, EmissionPoint, EmissionPreset, EmitterParams, Mask, MaskKind, normalized_age,
};
pub use export_particles::{ExportParticlesParams, ParticleFileFormat, ParticleStreamType};
pub use falloff::{Falloff, FalloffMode};
pub use force::{ForceFalloff, ForceFalloffShape, ForceKind, ForceMode, ForceParams};
pub use grids::{GridRow, GridSettings, role_index};
pub use hole::{Hole, HoleKind};
pub use import::{
    CameraImportParams, ChannelRoute, ImportParams, MeshFlowParams, MeshImportParams, MeshPlayback,
    MidiImportParams, MidiTarget, VdbComposite, VdbFieldMap, VdbImportParams, VdbResample,
    VdbSource,
};
pub use mask_node::{MaskChannel, MaskShape, VolumeMaskParams};
pub use modulator::{
    BlendKind, MathOp, ModulatorKind, ModulatorParams, WaveShape, Write, WritePath, WriteTarget,
};
pub use oscillator::{OSCILLATOR_AMPLITUDE_MAX, OSCILLATOR_RATE_MAX, OscillatorParams};
pub use param::{ParamTarget, numeric_paths, read_param, read_target, write_param, write_target};
pub use particles::{
    ColourStop, PARTICLE_COUNT_MAX, PARTICLE_LIFE_MAX, ParticleBlend, ParticleBounds,
    ParticleEmissionStyle, ParticleParams, ParticleRender, ParticleSpawnShape, ParticleSpeedType,
    step as particle_step,
};
pub use quality::Quality;
pub use render::{GroundMaterial, LightParams, MAX_LIGHTS, RenderParams};
pub use scene::curve_value;
pub use scene::{
    AmbientParams, CameraLookAtParams, CameraNodeParams, DirectionalLightParams, PointLightParams,
    SpotLightParams, ToneCurveParams, TonePreset, VolumeLightParams,
};
pub use shade::ShadeParams;
pub use shape::{MeshMode, MeshShape, ShapeKind, ShapeParams, ShapeSource};
pub use shape_nodes::{
    BlendMode, ShapeBlend, ShapeBlendParams, ShapeModifierParams, ShapeNoise, ShapeNoiseParams,
    ShapeTransformParams,
};
pub use simulation::SimulationParams;
pub use sky::{GroundParams, SkyboxParams};
pub use volume_ops::{BlendParams, BlurParams, RemapParams, TransformParams, VolumeBlend};
pub use volume_processing::{
    ChannelStyle, CurveInterp, ModOperator, ModSource, ModTarget, PostProcessMode, SliceAxis,
    VolumeBlendParams, VolumeBlurParams, VolumeRemapParams, VolumeTransformParams, curve_sample,
};
