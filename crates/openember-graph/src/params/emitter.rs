//! The source that adds fuel and temperature to the volume.

use serde::{Deserialize, Serialize};

use super::ShapeParams;

/// Shape of the region where an emitter may inject.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskKind {
    /// No limit.
    #[default]
    All,
    /// Only inside a box.
    Box,
    /// Only inside a sphere.
    Sphere,
}

impl MaskKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Box => "box",
            Self::Sphere => "sphere",
        }
    }
}

/// A region that limits where an emitter may inject.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mask {
    /// Region kind.
    pub kind: MaskKind,
    /// Full extent in metres.
    pub size: [f32; 3],
    /// Centre in metres, from the box centre.
    pub position: [f32; 3],
}

impl Default for Mask {
    fn default() -> Self {
        Self {
            kind: MaskKind::All,
            size: [1.0; 3],
            position: [0.0; 3],
        }
    }
}

impl Mask {
    /// True when `point`, in metres from the box centre, may receive fuel.
    pub fn contains(&self, point: [f32; 3]) -> bool {
        let local = [
            point[0] - self.position[0],
            point[1] - self.position[1],
            point[2] - self.position[2],
        ];
        match self.kind {
            MaskKind::All => true,
            MaskKind::Box => (0..3).all(|axis| local[axis].abs() <= self.size[axis] * 0.5),
            MaskKind::Sphere => {
                let radius = self.size[0] * 0.5;
                local[0] * local[0] + local[1] * local[1] + local[2] * local[2] <= radius * radius
            }
        }
    }
}

/// Fuel, heat, timing, direction and mask of one source.
///
/// The shape comes from the Shape node linked to the emitter's shape input.
/// The `shape` field is the fallback used when nothing is linked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmitterParams {
    /// Fuel injected per second.
    pub fuel: f32,
    /// Multiplier on the fuel per second, so one key can fade the source
    /// without moving the fuel value. 1.0 leaves the emitter as it was.
    pub rate: f32,
    /// Temperature injected per second.
    pub temperature: f32,
    /// Seconds after the run starts before the emitter fires.
    pub start_time: f32,
    /// Seconds the emitter fires. `None` keeps it on for the whole run.
    pub duration: Option<f32>,
    /// Direction that the injected fuel is pushed along.
    pub velocity: [f32; 3],
    /// Speed of that push in metres per second.
    pub velocity_rate: f32,
    /// Shape used when no Shape node is linked.
    pub shape: ShapeParams,
    /// Region that limits injection.
    pub mask: Mask,
    /// Blend weight of this emitter in the mix, 0 to 1. Several emitters that
    /// cover the same cell mix in proportion to their weights, and zero removes
    /// the emitter from the mix. One leaves it at full strength.
    #[serde(default = "one")]
    pub weight: f32,
    /// Outward pressure speed in metres per second at the emitter shape, 0 is
    /// off. Every injected cell gets a radial push away from the shape centre.
    pub pressure: f32,
    /// Distance in metres beyond the shape where the pressure push fades to
    /// zero. Zero keeps the push inside the shape only.
    pub pressure_falloff: f32,
    /// True draws this emitter's shape outline in the viewport.
    pub show_shape: bool,
    /// Scale of the drawn shape outline, 1 is the emitter shape's own scale.
    pub visual_scale: f32,
    /// Colour of the drawn shape dot, 0 to 1 per channel.
    pub visual_color: [f32; 3],
}

/// Default blend weight of an emitter, for files written before weights.
fn one() -> f32 {
    1.0
}

impl Default for EmitterParams {
    fn default() -> Self {
        Self {
            fuel: 1.0,
            rate: 1.0,
            temperature: 1.0,
            start_time: 0.0,
            duration: None,
            velocity: [0.0, 1.0, 0.0],
            velocity_rate: 0.0,
            shape: ShapeParams::default(),
            mask: Mask::default(),
            weight: 1.0,
            pressure: 0.0,
            pressure_falloff: 0.0,
            show_shape: false,
            visual_scale: 1.0,
            visual_color: [0.24, 0.52, 0.98],
        }
    }
}

impl EmitterParams {
    /// True when the emitter fires at `time`, in seconds since the run start.
    pub fn is_active(&self, time: f32) -> bool {
        if time < self.start_time {
            return false;
        }
        match self.duration {
            Some(duration) => time <= self.start_time + duration,
            None => true,
        }
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        let duration = match self.duration {
            Some(seconds) => format!("{seconds:.2}s"),
            None => "hold".to_string(),
        };
        format!(
            "fuel {:.2}, temp {:.2}, {:.1} m/s {:?}, from {:.2}s {duration}, mask {}",
            self.fuel,
            self.temperature,
            self.velocity_rate,
            self.velocity,
            self.start_time,
            self.mask.kind.label()
        )
    }
}
