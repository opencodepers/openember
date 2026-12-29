//! The node kinds, their pins and one-liners for the panel.

use std::fmt;

use crate::params::{
    AmbientParams, BlendParams, BlurParams, BurstParams, CameraImportParams, CameraLookAtParams,
    CameraNodeParams, ColliderParams, ColourAdjustParams, ColourParams, ColourRampParams,
    ColourSelectorParams, DirectionalLightParams, EmitterParams, ExportParticlesParams,
    ForceParams, GradientMapParams, GroundParams, ImportParams, MeshImportParams, MidiImportParams,
    ModulatorParams, OscillatorParams, ParticleParams, PointLightParams, RemapParams, RenderParams,
    ShadeParams, ShapeBlendParams, ShapeModifierParams, ShapeNoiseParams, ShapeParams,
    ShapeTransformParams, SimulationParams, SkyboxParams, SpotLightParams, ToneCurveParams,
    TransformParams, VdbImportParams, VolumeBlendParams, VolumeBlurParams, VolumeLightParams,
    VolumeMaskParams, VolumeRemapParams, VolumeTransformParams,
};
use crate::pin::PinKind;
use serde::{Deserialize, Serialize};

/// Stable identifier of one node in a graph.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct NodeId(pub u64);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// A node and its typed parameter set.
///
/// The tag is `type`, because `ShapeParams` and `ForceParams` already carry a
/// `kind` field of their own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum NodeKind {
    /// The solver settings. One per graph.
    Simulation(SimulationParams),
    /// A source of fuel and temperature.
    Emitter(EmitterParams),
    /// A cloud of small puffs that writes into the same fields.
    ParticleEmitter(ParticleParams),
    /// A Shapes: Burst node: one packet of particles into the volume.
    Burst(BurstParams),
    /// An Export: Particles node: writes the particle stream to disk.
    ExportParticles(ExportParticlesParams),
    /// A number that moves over the timeline.
    Modulator(ModulatorParams),
    /// A modulator that holds one constant value.
    ModConstant(ModulatorParams),
    /// A modulator that repeats a cycle.
    ModCycle(ModulatorParams),
    /// A modulator that blends two inputs.
    ModCombine(ModulatorParams),
    /// An ADSR envelope modulator.
    ModAdsr(ModulatorParams),
    /// A wave with a rate and an amplitude.
    Oscillator(OscillatorParams),
    /// A reusable primitive: box, sphere, cylinder, cone, torus, plane or
    /// capsule.
    Shape(ShapeParams),
    /// Moves, turns and scales a shape.
    ShapeTransform(ShapeTransformParams),
    /// Combines two shapes.
    ShapeBlend(ShapeBlendParams),
    /// Inflates, sharpens or clips a shape.
    ShapeModifier(ShapeModifierParams),
    /// Roughens the surface of a shape.
    ShapeNoise(ShapeNoiseParams),
    /// A force that moves the smoke.
    Force(ForceParams),
    /// A solid that smoke cannot enter.
    Collider(ColliderParams),
    /// A cylinder collider, along any axis.
    CylinderCollider(ColliderParams),
    /// Scales one channel inside a shape.
    VolumeMask(VolumeMaskParams),
    /// A ramp of colour stops the render reads along one channel.
    ColourRamp(ColourRampParams),
    /// Maps the colour of a ramp onto the render.
    GradientMap(GradientMapParams),
    /// Turns the hue, saturation, brightness and contrast of the look.
    ColourAdjust(ColourAdjustParams),
    /// A flat colour for the shading of the smoke.
    Colour(ColourParams),
    /// One colour read from a selector ramp position.
    ColourSelector(ColourSelectorParams),
    /// A light inside the volume.
    PointLight(PointLightParams),
    /// A cone of light from one point toward another.
    SpotLight(SpotLightParams),
    /// A light from one direction.
    DirectionalLight(DirectionalLightParams),
    /// Light from every side.
    Ambient(AmbientParams),
    /// A point or directional light that shines through the smoke.
    VolumeLight(VolumeLightParams),
    /// The lens the viewport and the export look through.
    Camera(CameraNodeParams),
    /// The point the camera looks at.
    CameraLookAt(CameraLookAtParams),
    /// The tone curve of the image.
    ToneCurve(ToneCurveParams),
    /// The sky behind the volume.
    Skybox(SkyboxParams),
    /// The floor under the volume.
    Ground(GroundParams),
    /// The colour and quality of the smoke.
    VolumeShade(ShadeParams),
    /// A soft blur over the density and the temperature.
    Blur(BlurParams),
    /// A stretch of the density between two levels.
    Remap(RemapParams),
    /// A move, a turn and a scale of the whole volume.
    Transform(TransformParams),
    /// A blend of two volumes into one.
    Blend(BlendParams),
    /// EmberGen-style split Volume Processing: full Post Process set.
    VolumeBlur(VolumeBlurParams),
    /// EmberGen-style split Volume Processing: full Post Modulation set.
    VolumeRemap(VolumeRemapParams),
    /// EmberGen-style split Volume Processing: Slicing Mask and Transform.
    VolumeTransform(VolumeTransformParams),
    /// EmberGen-style split Volume Processing: full Blend set.
    VolumeBlend(VolumeBlendParams),
    /// An OBJ mesh and a VDB volume read from files: a shape and a density
    /// source in one node.
    Import(ImportParams),
    /// A mesh file used as a solid or as an emitter surface.
    MeshImport(MeshImportParams),
    /// A volume grid read from a file and placed in the box.
    VdbImport(VdbImportParams),
    /// A camera read from a small JSON file.
    CameraImport(CameraImportParams),
    /// A MIDI file whose channels drive values over the timeline.
    MidiImport(MidiImportParams),
    /// The look of the finished volume.
    Render(RenderParams),
}

impl NodeKind {
    /// Name used in the UI.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Simulation(_) => "Simulation",
            Self::Emitter(_) => "Emitter",
            Self::ParticleEmitter(_) => "Particle Emitter",
            Self::Burst(_) => "Shapes: Burst",
            Self::ExportParticles(_) => "Export: Particles",
            Self::Modulator(_) => "Modulator",
            Self::ModConstant(_) => "Modulator: Constant",
            Self::ModCycle(_) => "Modulator: Cycle",
            Self::ModCombine(_) => "Modulator: Combine",
            Self::ModAdsr(_) => "Modulator: ADSR",
            Self::Oscillator(_) => "Oscillator",
            Self::Import(_) => "Import",
            Self::Shape(_) => "Shape",
            Self::ShapeTransform(_) => "Shape: Transform",
            Self::ShapeBlend(_) => "Shape: Blend",
            Self::ShapeModifier(_) => "Shape: Modifier",
            Self::ShapeNoise(_) => "Shape: Noise",
            Self::Force(params) => match params.kind {
                crate::params::ForceKind::Turbulence => "Turbulence Force",
                _ => "Force",
            },
            Self::Collider(_) => "Collider",
            Self::CylinderCollider(_) => "Cylinder Collider",
            Self::VolumeMask(_) => "Mask",
            Self::ColourRamp(_) => "Colour Ramp",
            Self::GradientMap(_) => "Gradient Map",
            Self::ColourAdjust(_) => "Colour Adjust",
            Self::Colour(_) => "Color",
            Self::ColourSelector(_) => "Color: Selector",
            Self::PointLight(_) => "Point Light",
            Self::SpotLight(_) => "Spot Light",
            Self::DirectionalLight(_) => "Directional Light",
            Self::Ambient(_) => "Ambient",
            Self::VolumeLight(_) => "Volumetric Light",
            Self::Camera(_) => "Camera",
            Self::CameraLookAt(_) => "Camera: Look At",
            Self::ToneCurve(_) => "Tone Curve",
            Self::Skybox(_) => "Skybox",
            Self::Ground(_) => "Ground",
            Self::VolumeShade(_) => "Volume Shade",
            Self::Blur(_) => "Blur",
            Self::Remap(_) => "Remap",
            Self::Transform(_) => "Transform",
            Self::Blend(_) => "Blend",
            Self::VolumeBlur(_) => "Volume Processing: Blur",
            Self::VolumeRemap(_) => "Volume Processing: Remap",
            Self::VolumeTransform(_) => "Volume Processing: Transform",
            Self::VolumeBlend(_) => "Volume Processing: Blend",
            Self::MeshImport(_) => "Mesh Import",
            Self::VdbImport(_) => "VDB Import",
            Self::CameraImport(_) => "Camera Import",
            Self::MidiImport(_) => "MIDI Import",
            Self::Render(_) => "Render",
        }
    }

    /// Input pins this kind accepts.
    pub fn inputs(&self) -> &'static [PinKind] {
        match self {
            Self::Simulation(_) => &[
                PinKind::Emitter,
                PinKind::Force,
                PinKind::Collider,
                PinKind::Mask,
            ],
            // An emitter takes its own force and its own mask, so one source
            // can be pushed and cut differently from another.
            Self::Emitter(_) | Self::ParticleEmitter(_) => &[
                PinKind::Shape,
                PinKind::Force,
                PinKind::Mask,
                PinKind::Modulator,
            ],
            Self::Burst(_) => &[PinKind::Shape, PinKind::Modulator],
            Self::ExportParticles(_) => &[],
            Self::Render(_) => &[
                PinKind::Simulation,
                PinKind::Volume,
                PinKind::Colour,
                PinKind::Scene,
            ],
            // The processing nodes sit between the solver and the render.
            Self::Blur(_)
            | Self::Remap(_)
            | Self::Transform(_)
            | Self::VolumeBlur(_)
            | Self::VolumeRemap(_)
            | Self::VolumeTransform(_) => &[PinKind::Simulation, PinKind::Volume],
            // The first volume comes down the volume chain, the second one
            // straight from its own solver.
            Self::Blend(_) | Self::VolumeBlend(_) => &[PinKind::Volume, PinKind::Simulation],
            Self::PointLight(_)
            | Self::SpotLight(_)
            | Self::DirectionalLight(_)
            | Self::Ambient(_)
            | Self::VolumeLight(_)
            | Self::Camera(_)
            | Self::CameraLookAt(_)
            | Self::ToneCurve(_)
            | Self::Skybox(_)
            | Self::Ground(_)
            | Self::VolumeShade(_) => &[PinKind::Scene],
            Self::ColourRamp(_)
            | Self::GradientMap(_)
            | Self::ColourAdjust(_)
            | Self::Colour(_) => &[PinKind::Colour],
            Self::ColourSelector(_) => &[PinKind::Colour, PinKind::Gradient],
            Self::Force(_) => &[
                PinKind::Shape,
                PinKind::Force,
                PinKind::Mask,
                PinKind::Modulator,
            ],
            Self::Modulator(_) | Self::ModCycle(_) | Self::ModCombine(_) => &[PinKind::Modulator],
            Self::ModConstant(_) | Self::ModAdsr(_) => &[],
            // An oscillator reads nothing: its own rows are its whole input.
            Self::Oscillator(_) => &[PinKind::Modulator],
            Self::Collider(_) | Self::CylinderCollider(_) => &[PinKind::Shape],
            Self::VolumeMask(_) => &[PinKind::Shape, PinKind::Mask],
            Self::Import(_) | Self::MeshImport(_) | Self::VdbImport(_) | Self::CameraImport(_) => {
                &[]
            }
            Self::MidiImport(_) => &[],
            Self::Shape(_) => &[PinKind::Modulator],
            Self::ShapeTransform(_)
            | Self::ShapeBlend(_)
            | Self::ShapeModifier(_)
            | Self::ShapeNoise(_) => &[PinKind::Shape],
        }
    }

    /// Output pins this kind provides.
    pub fn outputs(&self) -> &'static [PinKind] {
        match self {
            Self::Simulation(_) => &[PinKind::Simulation],
            Self::Emitter(_) | Self::ParticleEmitter(_) | Self::Burst(_) => &[PinKind::Emitter],
            Self::Modulator(_)
            | Self::ModConstant(_)
            | Self::ModCycle(_)
            | Self::ModCombine(_)
            | Self::ModAdsr(_)
            | Self::Oscillator(_) => &[PinKind::Modulator],
            Self::Colour(_) | Self::ColourSelector(_) => &[PinKind::Colour],
            Self::ColourRamp(_) => &[PinKind::Colour, PinKind::Gradient],
            Self::GradientMap(_) | Self::ColourAdjust(_) => &[PinKind::Colour],
            Self::PointLight(_)
            | Self::SpotLight(_)
            | Self::DirectionalLight(_)
            | Self::Ambient(_)
            | Self::VolumeLight(_)
            | Self::Camera(_)
            | Self::CameraLookAt(_)
            | Self::ToneCurve(_)
            | Self::Skybox(_)
            | Self::Ground(_)
            | Self::VolumeShade(_) => &[PinKind::Scene],
            Self::Blur(_)
            | Self::Remap(_)
            | Self::Transform(_)
            | Self::Blend(_)
            | Self::VolumeBlur(_)
            | Self::VolumeRemap(_)
            | Self::VolumeTransform(_)
            | Self::VolumeBlend(_) => &[PinKind::Volume],
            Self::Shape(_) => &[PinKind::Shape],
            Self::ShapeTransform(_)
            | Self::ShapeBlend(_)
            | Self::ShapeModifier(_)
            | Self::ShapeNoise(_) => &[PinKind::Shape],
            Self::Force(_) => &[
                PinKind::Shape,
                PinKind::Force,
                PinKind::Mask,
                PinKind::Modulator,
            ],
            Self::Collider(_) | Self::CylinderCollider(_) => &[PinKind::Collider],
            // A mesh can stand in as a solid and as an emitter surface, and an
            // import node also carries a volume into the render chain.
            Self::Import(_) => &[PinKind::Shape, PinKind::Collider, PinKind::Volume],
            Self::MeshImport(_) => &[PinKind::Shape, PinKind::Collider],
            Self::VdbImport(_) | Self::CameraImport(_) | Self::MidiImport(_) => &[PinKind::Scene],
            Self::VolumeMask(_) => &[PinKind::Mask],
            Self::Render(_) | Self::ExportParticles(_) => &[],
        }
    }

    /// Every node type with default parameters, for the add menu.
    ///
    /// The list is built from the variants, so a new kind shows up here as soon
    /// as it is declared.
    pub fn catalogue() -> Vec<NodeKind> {
        vec![
            Self::Simulation(SimulationParams::default()),
            Self::Emitter(EmitterParams::default()),
            Self::ParticleEmitter(ParticleParams::default()),
            Self::Burst(BurstParams::default()),
            Self::ExportParticles(ExportParticlesParams::default()),
            Self::Shape(ShapeParams::default()),
            Self::ShapeTransform(ShapeTransformParams::default()),
            Self::ShapeBlend(ShapeBlendParams::default()),
            Self::ShapeModifier(ShapeModifierParams::default()),
            Self::ShapeNoise(ShapeNoiseParams::default()),
            Self::Force(ForceParams::default()),
            Self::Collider(ColliderParams::default()),
            Self::CylinderCollider(ColliderParams::cylinder_along(
                0.3,
                0.9,
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
            )),
            Self::VolumeMask(VolumeMaskParams::default()),
            Self::ColourRamp(ColourRampParams::default()),
            Self::GradientMap(GradientMapParams::default()),
            Self::ColourAdjust(ColourAdjustParams::default()),
            Self::Colour(ColourParams::default()),
            Self::ColourSelector(ColourSelectorParams::default()),
            Self::PointLight(PointLightParams::default()),
            Self::SpotLight(SpotLightParams::default()),
            Self::DirectionalLight(DirectionalLightParams::default()),
            Self::Ambient(AmbientParams::default()),
            Self::VolumeLight(VolumeLightParams::default()),
            Self::Camera(CameraNodeParams::default()),
            Self::CameraLookAt(CameraLookAtParams::default()),
            Self::Modulator(ModulatorParams::default()),
            Self::ModConstant(ModulatorParams::constant(0.5)),
            Self::ModCycle(ModulatorParams {
                kind: crate::params::ModulatorKind::Cycle,
                ..ModulatorParams::default()
            }),
            Self::ModCombine(ModulatorParams {
                kind: crate::params::ModulatorKind::Combine,
                ..ModulatorParams::default()
            }),
            Self::ModAdsr(ModulatorParams {
                kind: crate::params::ModulatorKind::Adsr,
                ..ModulatorParams::default()
            }),
            Self::ToneCurve(ToneCurveParams::default()),
            Self::Skybox(SkyboxParams::default()),
            Self::Ground(GroundParams::default()),
            Self::VolumeShade(ShadeParams::default()),
            Self::Blur(BlurParams::default()),
            Self::Remap(RemapParams::default()),
            Self::Transform(TransformParams::default()),
            Self::Blend(BlendParams::default()),
            Self::VolumeBlur(VolumeBlurParams::default()),
            Self::VolumeRemap(VolumeRemapParams::default()),
            Self::VolumeTransform(VolumeTransformParams::default()),
            Self::VolumeBlend(VolumeBlendParams::default()),
            Self::Import(ImportParams::default()),
            Self::MeshImport(MeshImportParams::default()),
            Self::VdbImport(VdbImportParams::default()),
            Self::CameraImport(CameraImportParams::default()),
            Self::MidiImport(MidiImportParams::default()),
            Self::Render(RenderParams::default()),
            Self::Oscillator(OscillatorParams::default()),
        ]
    }

    /// The parameters of a modulator node kind, in any of its forms.
    pub fn modulator_params(&self) -> Option<&ModulatorParams> {
        match self {
            Self::Modulator(params)
            | Self::ModConstant(params)
            | Self::ModCycle(params)
            | Self::ModCombine(params)
            | Self::ModAdsr(params) => Some(params),
            _ => None,
        }
    }

    /// The same, mutably.
    pub fn modulator_params_mut(&mut self) -> Option<&mut ModulatorParams> {
        match self {
            Self::Modulator(params)
            | Self::ModConstant(params)
            | Self::ModCycle(params)
            | Self::ModCombine(params)
            | Self::ModAdsr(params) => Some(params),
            _ => None,
        }
    }

    /// True for the one Simulation node.
    pub fn is_simulation(&self) -> bool {
        matches!(self, Self::Simulation(_))
    }

    /// One line that sums up the parameter set.
    pub fn summary(&self) -> String {
        match self {
            Self::Simulation(params) => params.summary(),
            Self::Emitter(params) => params.summary(),
            Self::ParticleEmitter(params) => params.summary(),
            Self::Burst(params) => params.summary(),
            Self::ExportParticles(params) => params.summary(),
            Self::Modulator(params)
            | Self::ModConstant(params)
            | Self::ModCycle(params)
            | Self::ModCombine(params)
            | Self::ModAdsr(params) => params.summary(),
            Self::Oscillator(params) => params.summary(),
            Self::Import(params) => params.summary(),
            Self::Shape(params) => params.summary(),
            Self::ShapeTransform(params) => params.summary(),
            Self::ShapeBlend(params) => params.summary(),
            Self::ShapeModifier(params) => params.summary(),
            Self::ShapeNoise(params) => params.summary(),
            Self::Force(params) => params.summary(),
            Self::Collider(params) => params.summary(),
            Self::CylinderCollider(params) => params.summary(),
            Self::VolumeMask(params) => params.summary(),
            Self::ColourRamp(params) => params.summary(),
            Self::GradientMap(params) => params.summary(),
            Self::ColourAdjust(params) => params.summary(),
            Self::Colour(params) => params.summary(),
            Self::ColourSelector(params) => params.summary(),
            Self::PointLight(params) => params.summary(),
            Self::SpotLight(params) => params.summary(),
            Self::DirectionalLight(params) => params.summary(),
            Self::Ambient(params) => params.summary(),
            Self::VolumeLight(params) => params.summary(),
            Self::Camera(params) => params.summary(),
            Self::CameraLookAt(params) => params.summary(),
            Self::ToneCurve(params) => params.summary(),
            Self::Skybox(params) => params.summary(),
            Self::Ground(params) => params.summary(),
            Self::VolumeShade(params) => params.summary(),
            Self::Blur(params) => params.summary(),
            Self::Remap(params) => params.summary(),
            Self::Blend(params) => params.summary(),
            Self::Transform(params) => params.summary(),
            Self::VolumeBlur(params) => params.summary(),
            Self::VolumeRemap(params) => params.summary(),
            Self::VolumeTransform(params) => params.summary(),
            Self::VolumeBlend(params) => params.summary(),
            Self::MeshImport(params) => params.summary(),
            Self::VdbImport(params) => params.summary(),
            Self::CameraImport(params) => params.summary(),
            Self::MidiImport(params) => params.summary(),
            Self::Render(params) => params.summary(),
        }
    }
}

/// One node: an id, a display name and a typed parameter set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// Unique id inside the graph.
    pub id: NodeId,
    /// Name shown in the panel.
    #[serde(default)]
    pub name: String,
    /// Canvas position in graph units. Older files leave it out, and the
    /// automatic layout fills it in. The JSON key is `canvas`, because some
    /// parameter sets have a `position` of their own.
    #[serde(default, rename = "canvas", skip_serializing_if = "Option::is_none")]
    pub position: Option<[f32; 2]>,
    /// The node itself.
    #[serde(flatten)]
    pub kind: NodeKind,
}

impl Node {
    /// Builds a node with the default name for its kind.
    pub fn new(id: NodeId, kind: NodeKind) -> Self {
        let name = kind.label().to_string();
        Self {
            id,
            name,
            position: None,
            kind,
        }
    }
}
