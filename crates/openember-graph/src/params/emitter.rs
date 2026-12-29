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

/// One point of an emission curve: `age` is the normalized age from 0 to 1
/// and `value` multiplies the emitter's density or temperature.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmissionPoint {
    /// Normalized age, 0 at start and 1 at the end of the emitter's life.
    pub age: f32,
    /// Multiplier at that age. One leaves the emitter's value unchanged.
    pub value: f32,
}

impl Default for EmissionPoint {
    fn default() -> Self {
        Self {
            age: 0.0,
            value: 1.0,
        }
    }
}

impl EmissionPoint {
    /// A point at `age` with multiplier `value`.
    pub fn new(age: f32, value: f32) -> Self {
        Self { age, value }
    }
}

/// A multiplier curve over the normalized life of an emitter.
///
/// No points, or an unchecked enable box, keeps the constant emission: the
/// factor is exactly one. Points are linearly interpolated and clamped at the
/// first and last age, so a file with unsorted points still samples cleanly.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmissionCurve {
    /// True when the curve scales emission. Off keeps a constant factor of 1.
    pub enabled: bool,
    /// Control points sorted by age on edit; sampling sorts a copy.
    pub points: Vec<EmissionPoint>,
}

impl EmissionCurve {
    /// A flat curve at 1 over the whole life, enabled.
    pub fn flat() -> Self {
        Self {
            enabled: true,
            points: vec![EmissionPoint::new(0.0, 1.0), EmissionPoint::new(1.0, 1.0)],
        }
    }

    /// True when the curve has no control points after cleaning.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Value at `age` in 0..1, ignoring `enabled`. An empty curve is 1.
    pub fn sample(&self, age: f32) -> f32 {
        if self.points.is_empty() {
            return 1.0;
        }
        let mut points: Vec<EmissionPoint> = self
            .points
            .iter()
            .map(|point| EmissionPoint {
                age: if point.age.is_finite() {
                    point.age.clamp(0.0, 1.0)
                } else {
                    0.0
                },
                value: if point.value.is_finite() {
                    point.value.max(0.0)
                } else {
                    1.0
                },
            })
            .collect();
        points.sort_by(|a, b| a.age.total_cmp(&b.age));
        let age = if age.is_finite() {
            age.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if age <= points[0].age {
            return points[0].value;
        }
        let last = points[points.len() - 1];
        if age >= last.age {
            return last.value;
        }
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if age >= a.age && age <= b.age {
                let span = b.age - a.age;
                if span <= 1.0e-6 {
                    return b.value;
                }
                let t = (age - a.age) / span;
                return a.value + (b.value - a.value) * t;
            }
        }
        last.value
    }

    /// Multiplier applied to emission at `age`: 1 when disabled or empty.
    pub fn factor(&self, age: f32) -> f32 {
        if !self.enabled || self.points.is_empty() {
            1.0
        } else {
            self.sample(age).max(0.0)
        }
    }
}

/// Normalized age of an emitter at `time`: `(time - start) / duration` when a
/// duration is set, otherwise over `span` seconds (the timeline range), or one
/// second when no span is known. Clamped to 0..1.
pub fn normalized_age(time: f32, start_time: f32, duration: Option<f32>, span: f32) -> f32 {
    let life = match duration {
        Some(duration) if duration.is_finite() && duration > 0.0 => duration,
        _ if span.is_finite() && span > 0.0 => span,
        _ => 1.0,
    };
    let age = (time - start_time) / life;
    if age.is_finite() {
        age.clamp(0.0, 1.0)
    } else {
        0.0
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
    /// Density multiplier over the normalized life of the emitter.
    #[serde(default)]
    pub density_curve: EmissionCurve,
    /// Temperature multiplier over the normalized life of the emitter.
    #[serde(default)]
    pub temperature_curve: EmissionCurve,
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
            density_curve: EmissionCurve::default(),
            temperature_curve: EmissionCurve::default(),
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
