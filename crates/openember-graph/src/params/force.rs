//! Forces that move the smoke.
//!
//! One Force node, four kinds. Every force acts inside its box (`position`,
//! `size`) with a soft edge (`falloff`) and touches only the channels its mask
//! allows. The compiler turns a node into a [`crate::CompiledForce`] and the
//! solver applies it every substep.
//!
//! Which fields each kind reads:
//!
//! - `wind`: `direction`, `strength`, box, `falloff`.
//! - `vortex`: `axis`, `radius`, `strength`, `pull`, box, `falloff`.
//! - `drag`: `strength` only; it damps the velocity inside the box.
//! - `turbulence`: `strength`, `frequency` (cycles per metre, with `scale` as
//!   the legacy fallback), `time_scale` (multiplies `speed`), `octaves`,
//!   `seed`, box, `falloff`.
//!
//! A force applies to the whole simulation: the graph has one Simulation node
//! and the compiler collects every Force node wired into it. A Force node that
//! is not wired to the Simulation does nothing.

use serde::{Deserialize, Serialize};

use super::ChannelMask;
use crate::sample::rotation_matrix;

/// The kinds of force a graph can hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceKind {
    /// A steady push along a direction.
    #[serde(alias = "directional")]
    Wind,
    /// A swirl around an axis, with a pull in or out.
    ///
    /// Old files wrote this kind as `point`, so that name still reads as a
    /// vortex. The newer point force saves as `point_push`.
    #[serde(alias = "point")]
    Vortex,
    /// Damping of the velocity inside the box.
    Drag,
    /// Noise that breaks the smoke into folds.
    #[default]
    #[serde(alias = "noise")]
    Turbulence,
    /// A push along a line, strongest on the line itself.
    Line,
    /// A swirl around a ring.
    Toroidal,
    /// A push away from, or towards, one point.
    #[serde(rename = "point_push")]
    Point,
    /// A fixed field of directions, the same every frame.
    #[serde(alias = "vector_field")]
    VectorField,
    /// A seeded set of small vortices.
    Vorticles,
}

impl ForceKind {
    /// Word used in the UI and in the kind chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::Wind => "wind",
            Self::Vortex => "vortex",
            Self::Drag => "drag",
            Self::Turbulence => "turbulence",
            Self::Line => "line",
            Self::Toroidal => "toroidal",
            Self::Point => "point",
            Self::VectorField => "vector field",
            Self::Vorticles => "vorticles",
        }
    }

    /// Every kind, in menu order.
    pub const ALL: [ForceKind; 9] = [
        Self::Wind,
        Self::Vortex,
        Self::Drag,
        Self::Turbulence,
        Self::Line,
        Self::Toroidal,
        Self::Point,
        Self::VectorField,
        Self::Vorticles,
    ];
}

/// What a force moves: the smoke volume, the particle puffs, or both.
///
/// This is the EmberGen **Mode** row of every Force node. A force that is set
/// to `volume` runs only in the solver, a force set to `particles` runs only
/// on the particle flight, and `both` (the default, and what older files
/// read as) runs in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceMode {
    /// The smoke volume only.
    Volume,
    /// The particle puffs only.
    Particles,
    /// The smoke volume and the particle puffs.
    #[default]
    Both,
}

impl ForceMode {
    /// Word used in the UI and in the kind chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::Volume => "volume",
            Self::Particles => "particles",
            Self::Both => "volume and particles",
        }
    }

    /// Every mode, in menu order.
    pub const ALL: [ForceMode; 3] = [Self::Volume, Self::Particles, Self::Both];

    /// True when the solver applies this force to the smoke.
    pub fn hits_volume(self) -> bool {
        matches!(self, Self::Volume | Self::Both)
    }

    /// True when the particle flight applies this force to the puffs.
    pub fn hits_particles(self) -> bool {
        matches!(self, Self::Particles | Self::Both)
    }
}

/// How a force fades with distance from its centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceFalloff {
    /// Straight line from the centre to the radius.
    Linear,
    /// Smooth at both ends.
    #[default]
    Smooth,
    /// Fast near the centre, long tail.
    InverseSquare,
}

impl ForceFalloff {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Smooth => "smooth",
            Self::InverseSquare => "inverse square",
        }
    }

    /// Every mode, in menu order.
    pub const ALL: [ForceFalloff; 3] = [Self::Linear, Self::Smooth, Self::InverseSquare];

    /// Code the solver reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Linear => 0,
            Self::Smooth => 1,
            Self::InverseSquare => 2,
        }
    }
}

/// Shape of the falloff region a force acts inside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceFalloffShape {
    /// A box of `size`, the shape every earlier force used.
    #[default]
    Box,
    /// A sphere whose radius is half of `size[0]`.
    Sphere,
    /// A cylinder along y: radius half of `size[0]`, height `size[1]`.
    Cylinder,
}

impl ForceFalloffShape {
    /// Word used in the UI and the docs.
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Cylinder => "cylinder",
        }
    }

    /// Every shape, in menu order.
    pub const ALL: [ForceFalloffShape; 3] = [Self::Box, Self::Sphere, Self::Cylinder];

    /// Code the solver and the viewport guide read.
    pub fn code(self) -> u32 {
        match self {
            Self::Box => 0,
            Self::Sphere => 1,
            Self::Cylinder => 2,
        }
    }
}

/// Parameters of one force.
///
/// `position` is in metres from the centre of the box and `rotation` is Euler
/// degrees about x, then y, then z, the same convention the Shape node uses.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, from = "ForceParamsWire")]
pub struct ForceParams {
    /// Force kind.
    pub kind: ForceKind,
    /// What the force moves: the smoke, the particles, or both.
    #[serde(default)]
    pub mode: ForceMode,
    /// Overall strength. Metres per second squared for wind, vortex and
    /// turbulence; a damping rate per second for drag.
    pub strength: f32,
    /// Centre of the box the force acts in, in metres.
    pub position: [f32; 3],
    /// Full size of that box, in metres.
    pub size: [f32; 3],
    /// Soft edge of the box, 0 (sharp) to 1 (fades from the centre).
    pub falloff: f32,
    /// Euler degrees that turn `direction` and `axis`.
    pub rotation: [f32; 3],
    /// Direction of a wind, before rotation.
    pub direction: [f32; 3],
    /// Axis of a vortex, before rotation.
    pub axis: [f32; 3],
    /// Radius of the vortex swirl, in metres.
    pub radius: f32,
    /// Pull of the vortex: -1 inwards, 0 none, +1 outwards.
    pub pull: f32,
    /// Spatial scale of the turbulence, in metres. Kept for older files;
    /// when `frequency` is above zero, `frequency` wins.
    pub scale: f32,
    /// Spatial frequency of the turbulence, in cycles per metre. Zero keeps
    /// the older `scale` (1/scale cycles per metre).
    pub frequency: f32,
    /// Multiplies the turbulence animation speed so the pattern can be slowed
    /// down or sped up without changing the pattern's shape.
    #[serde(default = "default_time_scale")]
    pub time_scale: f32,
    /// True when the turbulence pattern evolves over time. Off freezes the
    /// seeded curl-noise pattern at time zero, for a steady field.
    #[serde(default = "default_animated")]
    pub animated: bool,
    /// How fast the turbulence pattern moves, in cycles per second.
    pub speed: f32,
    /// Octaves of turbulence, 1 to 4.
    pub octaves: u32,
    /// Random seed for the turbulence.
    pub seed: u32,
    /// Old files stored "pull in" as a switch. Read when `pull` is 0.
    #[serde(default)]
    pub attract: bool,
    /// Channels the force may touch.
    pub mask: ChannelMask,
    /// Half length of a line force, in metres.
    pub length: f32,
    /// How hard a toroidal force swirls around its ring, 0 to 1.
    pub swirl: f32,
    /// How the force fades with distance.
    pub falloff_mode: ForceFalloff,
    /// Shape of the region the force acts inside.
    #[serde(default)]
    pub falloff_shape: ForceFalloffShape,
    /// Number of vorticles.
    pub vorticles: u32,
    /// Radius of one vorticle, in metres.
    pub vorticle_size: f32,
    /// Spin of a vorticle, -1 to +1.
    pub spin: f32,
}

impl Default for ForceParams {
    fn default() -> Self {
        Self {
            kind: ForceKind::default(),
            mode: ForceMode::default(),
            strength: 1.0,
            position: [0.0; 3],
            size: [1.0, 1.0, 1.0],
            falloff: 0.5,
            rotation: [0.0; 3],
            direction: [1.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            radius: 1.0,
            pull: 0.0,
            scale: 0.3,
            frequency: 0.0,
            time_scale: 1.0,
            animated: true,
            speed: 1.0,
            octaves: 2,
            seed: 0,
            attract: false,
            mask: ChannelMask::all(),
            length: 0.6,
            swirl: 0.6,
            falloff_mode: ForceFalloff::default(),
            falloff_shape: ForceFalloffShape::default(),
            vorticles: 12,
            vorticle_size: 0.18,
            spin: 0.7,
        }
    }
}

/// Deserialisation form of [`ForceParams`].
///
/// Files written before 0.55 could spell the spatial scale as `frequency`.
/// A file with only `frequency` keeps that meaning (scale = frequency); a
/// file with both `scale` and `frequency` uses the newer cycles-per-metre
/// frequency. New saves always write both, so the two cases are distinct.
#[derive(Deserialize)]
#[serde(default)]
struct ForceParamsWire {
    kind: ForceKind,
    mode: ForceMode,
    strength: f32,
    position: [f32; 3],
    size: [f32; 3],
    falloff: f32,
    rotation: [f32; 3],
    direction: [f32; 3],
    axis: [f32; 3],
    radius: f32,
    pull: f32,
    scale: Option<f32>,
    frequency: Option<f32>,
    time_scale: f32,
    animated: bool,
    speed: f32,
    octaves: u32,
    seed: u32,
    attract: bool,
    mask: ChannelMask,
    length: f32,
    swirl: f32,
    falloff_mode: ForceFalloff,
    falloff_shape: ForceFalloffShape,
    vorticles: u32,
    vorticle_size: f32,
    spin: f32,
}

impl Default for ForceParamsWire {
    fn default() -> Self {
        let d = ForceParams::default();
        Self {
            kind: d.kind,
            mode: d.mode,
            strength: d.strength,
            position: d.position,
            size: d.size,
            falloff: d.falloff,
            rotation: d.rotation,
            direction: d.direction,
            axis: d.axis,
            radius: d.radius,
            pull: d.pull,
            scale: None,
            frequency: None,
            time_scale: d.time_scale,
            animated: d.animated,
            speed: d.speed,
            octaves: d.octaves,
            seed: d.seed,
            attract: d.attract,
            mask: d.mask,
            length: d.length,
            swirl: d.swirl,
            falloff_mode: d.falloff_mode,
            falloff_shape: d.falloff_shape,
            vorticles: d.vorticles,
            vorticle_size: d.vorticle_size,
            spin: d.spin,
        }
    }
}

impl From<ForceParamsWire> for ForceParams {
    fn from(wire: ForceParamsWire) -> Self {
        let default = ForceParams::default();
        let (scale, frequency) = match (wire.scale, wire.frequency) {
            (Some(scale), Some(frequency)) => (scale, frequency),
            (Some(scale), None) => (scale, 0.0),
            (None, Some(legacy)) => (legacy, 0.0),
            (None, None) => (default.scale, 0.0),
        };
        Self {
            kind: wire.kind,
            mode: wire.mode,
            strength: wire.strength,
            position: wire.position,
            size: wire.size,
            falloff: wire.falloff,
            rotation: wire.rotation,
            direction: wire.direction,
            axis: wire.axis,
            radius: wire.radius,
            pull: wire.pull,
            scale,
            frequency,
            time_scale: wire.time_scale,
            animated: wire.animated,
            speed: wire.speed,
            octaves: wire.octaves,
            seed: wire.seed,
            attract: wire.attract,
            mask: wire.mask,
            length: wire.length,
            swirl: wire.swirl,
            falloff_mode: wire.falloff_mode,
            falloff_shape: wire.falloff_shape,
            vorticles: wire.vorticles,
            vorticle_size: wire.vorticle_size,
            spin: wire.spin,
        }
    }
}

impl ForceParams {
    /// Spatial scale the turbulence force acts on, in metres. A positive
    /// `frequency` (cycles per metre) takes priority over the legacy `scale`.
    pub fn effective_scale(&self) -> f32 {
        if self.frequency.is_finite() && self.frequency > 0.0 {
            1.0 / self.frequency
        } else if self.scale.is_finite() && self.scale > 0.0 {
            self.scale
        } else {
            0.3
        }
    }

    /// Spatial frequency in cycles per metre the turbulence force uses.
    pub fn effective_frequency(&self) -> f32 {
        1.0 / self.effective_scale()
    }

    /// Animation speed in cycles per second: the legacy `speed` multiplied by
    /// `time_scale`, or zero when animated mode is off.
    pub fn effective_speed(&self) -> f32 {
        if !self.animated {
            return 0.0;
        }
        let speed = if self.speed.is_finite() {
            self.speed.max(0.0)
        } else {
            1.0
        };
        let time_scale = if self.time_scale.is_finite() {
            self.time_scale.max(0.0)
        } else {
            1.0
        };
        speed * time_scale
    }

    /// The pull of the vortex, -1 in to +1 out, honouring the old switch.
    pub fn pull_amount(&self) -> f32 {
        if self.pull != 0.0 {
            self.pull.clamp(-1.0, 1.0)
        } else if self.attract {
            -1.0
        } else {
            0.0
        }
    }

    /// The direction the force pushes along, turned by `rotation` and
    /// normalised. Wind uses `direction`; the vortex uses `axis`.
    pub fn vector(&self) -> [f32; 3] {
        let base = match self.kind {
            ForceKind::Wind | ForceKind::Line | ForceKind::VectorField => self.direction,
            _ => self.axis,
        };
        normalise(rotate(base, self.rotation))
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} strength {:.2}, {}, mask {}",
            self.kind.label(),
            self.strength,
            self.mode.label(),
            self.mask.label()
        )
    }
}

/// Turns `vector` by Euler degrees about x, then y, then z.
fn rotate(vector: [f32; 3], degrees: [f32; 3]) -> [f32; 3] {
    let m = rotation_matrix(degrees);
    [
        m[0][0] * vector[0] + m[0][1] * vector[1] + m[0][2] * vector[2],
        m[1][0] * vector[0] + m[1][1] * vector[1] + m[1][2] * vector[2],
        m[2][0] * vector[0] + m[2][1] * vector[1] + m[2][2] * vector[2],
    ]
}

/// Unit length, or the up axis when the input is too short to normalise.
fn normalise(vector: [f32; 3]) -> [f32; 3] {
    let length = vector[0].hypot(vector[1]).hypot(vector[2]);
    if !length.is_finite() || length < 1.0e-6 {
        return [0.0, 1.0, 0.0];
    }
    [vector[0] / length, vector[1] / length, vector[2] / length]
}
