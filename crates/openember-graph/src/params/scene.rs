//! Scene nodes: lights, the camera lens and the tone curve.

use serde::{Deserialize, Serialize};

/// One point light inside the volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PointLightParams {
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
    /// Radius of the glow in metres.
    pub radius: f32,
    /// How fast the glow falls off, 1 is a soft edge, 4 is tight.
    pub falloff: f32,
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
}

impl Default for PointLightParams {
    fn default() -> Self {
        Self {
            color: [1.0, 0.78, 0.52],
            intensity: 1.2,
            radius: 0.55,
            falloff: 2.0,
            position: [0.45, -0.30, 0.35],
        }
    }
}

impl PointLightParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "point r {:.2}, {:.2} at [{:.2}, {:.2}, {:.2}]",
            self.radius, self.intensity, self.position[0], self.position[1], self.position[2]
        )
    }
}

/// A spot light: a cone of light from one point toward another.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpotLightParams {
    /// Set turns the light on.
    pub active: bool,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
    /// Where the cone starts, in metres from the box centre.
    pub position: [f32; 3],
    /// 0 aims at `target`, 1 aims with `azimuth` and `elevation`.
    pub direction_mode: u32,
    /// Turn around the up axis, in degrees, for the angle mode.
    pub azimuth: f32,
    /// Angle above the ground, in degrees, for the angle mode.
    pub elevation: f32,
    /// Where the cone points, in metres from the box centre.
    pub target: [f32; 3],
    /// Half angle of the cone, in degrees.
    pub cone_angle: f32,
    /// Soft edge of the cone in degrees; 0 keeps the old soft edge.
    pub penumbra_angle: f32,
    /// Radius of the light bulb in metres; 0 keeps a point source.
    pub bulb_size: f32,
}

impl Default for SpotLightParams {
    fn default() -> Self {
        Self {
            active: true,
            color: [1.0, 0.82, 0.58],
            intensity: 2.0,
            position: [0.9, 0.9, 0.9],
            direction_mode: 0,
            azimuth: -45.0,
            elevation: 45.0,
            target: [0.0, 0.0, 0.0],
            cone_angle: 28.0,
            penumbra_angle: 0.0,
            bulb_size: 0.0,
        }
    }
}

impl SpotLightParams {
    /// Unit vector the cone points along.
    pub fn direction(&self) -> [f32; 3] {
        if self.direction_mode == 1 {
            let azimuth = self.azimuth.to_radians();
            let elevation = self.elevation.clamp(-89.0, 89.0).to_radians();
            let horizontal = elevation.cos();
            return [
                azimuth.sin() * horizontal,
                elevation.sin(),
                azimuth.cos() * horizontal,
            ];
        }
        let delta = [
            self.target[0] - self.position[0],
            self.target[1] - self.position[1],
            self.target[2] - self.position[2],
        ];
        let length = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2])
            .sqrt()
            .max(1.0e-4);
        [delta[0] / length, delta[1] / length, delta[2] / length]
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "spot {:.2}, cone {:.0}°, penumbra {:.0}°, {}",
            self.intensity,
            self.cone_angle,
            self.penumbra_angle,
            if self.active { "on" } else { "off" }
        )
    }
}

/// A Camera: Look At node, aimed at a point relative to the volume centre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraLookAtParams {
    /// Set makes the camera look at the point.
    pub active: bool,
    /// Look-at point in metres from the box centre.
    pub position: [f32; 3],
    /// Field of view in degrees; 0 keeps the lens field of view.
    pub fov: f32,
    /// 0 Fixed Position, 1 Fixed Orientation.
    pub coordinate_space: u32,
    /// Camera position in metres, Fixed Position mode.
    pub camera_position: [f32; 3],
    /// Distance from the focus point in metres, Fixed Orientation mode.
    pub camera_radius: f32,
    /// Turn around the focus point in degrees, Fixed Orientation mode.
    pub yaw: f32,
    /// Angle above the focus point in degrees, Fixed Orientation mode.
    pub pitch: f32,
}

impl Default for CameraLookAtParams {
    fn default() -> Self {
        Self {
            active: true,
            position: [0.0, 0.0, 0.0],
            fov: 0.0,
            coordinate_space: 0,
            camera_position: [0.0, 0.0, 0.0],
            camera_radius: 3.0,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

impl CameraLookAtParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "look at [{:.2}, {:.2}, {:.2}]{}",
            self.position[0],
            self.position[1],
            self.position[2],
            if self.active { "" } else { " (off)" }
        )
    }
}

/// A light from one direction, as far away as the box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DirectionalLightParams {
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
    /// Turn around the up axis, in degrees.
    pub azimuth: f32,
    /// Angle above the ground, in degrees.
    pub elevation: f32,
}

impl Default for DirectionalLightParams {
    fn default() -> Self {
        Self {
            color: [1.0, 0.96, 0.90],
            intensity: 1.05,
            azimuth: -52.0,
            elevation: 55.0,
        }
    }
}

impl DirectionalLightParams {
    /// The direction the light travels, as a unit vector. The key light of the
    /// look sits at about -52 degrees and 55 degrees up.
    pub fn direction(&self) -> [f32; 3] {
        let azimuth = self.azimuth.to_radians();
        let elevation = self.elevation.clamp(-90.0, 90.0).to_radians();
        let horizontal = elevation.cos();
        let x = azimuth.sin() * horizontal;
        let z = azimuth.cos() * horizontal;
        let y = elevation.sin();
        let length = (x * x + y * y + z * z).sqrt().max(1.0e-4);
        [x / length, y / length, z / length]
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "key {:.2}, azimuth {:.0}°, elevation {:.0}°",
            self.intensity, self.azimuth, self.elevation
        )
    }
}

/// Light that comes from every side at once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AmbientParams {
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
}

impl Default for AmbientParams {
    fn default() -> Self {
        Self {
            color: [0.66, 0.70, 0.78],
            intensity: 0.14,
        }
    }
}

impl AmbientParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!("ambient {:.2}", self.intensity)
    }
}

/// A volumetric light that shines through the smoke.
///
/// A point light sits at `position` and reaches `falloff` metres; a
/// directional light travels along `direction` and reaches across the box.
/// `angle` is an optional cone half angle in degrees, zero for a full sphere
/// (point) or a full sky (directional). `shadow_density` scales how strongly
/// the smoke between the light and a sample blocks it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeLightParams {
    /// Off keeps the node wired but dark.
    pub enabled: bool,
    /// `point` or `directional`.
    pub kind: String,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub intensity: f32,
    /// Centre of a point light, in metres from the box centre.
    pub position: [f32; 3],
    /// Direction a directional light travels, toward the smoke.
    pub direction: [f32; 3],
    /// Reach of a point light in metres.
    pub falloff: f32,
    /// Cone half angle in degrees; zero is no cone.
    pub angle: f32,
    /// How strongly smoke shadows this light, zero for none, one for full.
    pub shadow_density: f32,
}

impl Default for VolumeLightParams {
    fn default() -> Self {
        Self {
            enabled: true,
            kind: "point".to_string(),
            color: [1.0, 0.72, 0.42],
            intensity: 2.5,
            position: [0.0, 0.1, 0.0],
            direction: [0.35, -1.0, 0.2],
            falloff: 2.0,
            angle: 0.0,
            shadow_density: 1.0,
        }
    }
}

impl VolumeLightParams {
    /// True when the light travels in one direction.
    pub fn directional(&self) -> bool {
        self.kind.eq_ignore_ascii_case("directional")
    }

    /// The travel direction, normalised; the default is straight down.
    pub fn unit_direction(&self) -> [f32; 3] {
        let [x, y, z] = self.direction;
        let length = (x * x + y * y + z * z).sqrt();
        if length < 1.0e-5 {
            [0.0, -1.0, 0.0]
        } else {
            [x / length, y / length, z / length]
        }
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} volumetric light {:.2}, shadow {:.2}",
            if self.directional() {
                "directional"
            } else {
                "point"
            },
            self.intensity,
            self.shadow_density
        )
    }
}

/// The lens the viewport and the export look through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraNodeParams {
    /// Focal length in millimetres. A long lens narrows the view.
    pub focal_length: f32,
    /// Sensor width in millimetres.
    pub sensor: f32,
    /// Aperture as an f-stop number. A small number blurs more.
    pub aperture: f32,
    /// Distance that stays sharp, in metres.
    pub focus_distance: f32,
    /// Exposure in stops.
    pub exposure: f32,
    /// Off when the viewport keeps its own framing.
    pub enabled: bool,
    /// Camera position in metres from the box centre. All zeros keeps the
    /// viewport's own framing.
    pub position: [f32; 3],
    /// The point the camera aims at, in metres from the box centre.
    pub target: [f32; 3],
    /// True draws the backplate colour behind the volume.
    pub backplate: bool,
    /// Top colour of the backplate, 0 to 1 per channel.
    pub backplate_top: [f32; 3],
    /// Bottom colour of the backplate, 0 to 1 per channel.
    pub backplate_bottom: [f32; 3],
    /// True blends top to bottom; false draws the top colour flat.
    pub backplate_gradient: bool,
}

impl Default for CameraNodeParams {
    fn default() -> Self {
        Self {
            focal_length: 50.0,
            sensor: 36.0,
            aperture: 2.8,
            focus_distance: 4.0,
            exposure: 0.0,
            enabled: true,
            position: [0.0; 3],
            target: [0.0; 3],
            backplate: false,
            backplate_top: [0.02, 0.03, 0.05],
            backplate_bottom: [0.08, 0.09, 0.12],
            backplate_gradient: true,
        }
    }
}

impl CameraNodeParams {
    /// The field of view across the sensor, in degrees.
    pub fn fov_degrees(&self) -> f32 {
        let focal = self.focal_length.max(1.0);
        let sensor = self.sensor.max(1.0);
        let half = (sensor / (2.0 * focal)).atan();
        (2.0 * half).to_degrees().clamp(2.0, 150.0)
    }

    /// How far back the camera stands so the volume keeps its size in frame.
    /// A long lens sees less, so the eye moves back and the view flattens.
    pub fn distance_scale(&self) -> f32 {
        let half = self.fov_degrees().to_radians() * 0.5;
        // The viewport's own field of view is 42 degrees.
        let base = 21.0f32.to_radians().tan();
        (base / half.tan().max(1.0e-4)).clamp(0.05, 20.0)
    }

    /// True when the Transform tab places the camera: a position away from the
    /// box centre.
    pub fn placed(&self) -> bool {
        self.position.iter().any(|value| value.abs() > 1.0e-6)
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        let placed = if self.placed() {
            format!(", at {:?}", self.position)
        } else {
            String::new()
        };
        let plate = if self.backplate { ", backplate" } else { "" };
        format!(
            "{} mm, f{:.1}, {:.0}° fov, focus {:.2} m{placed}{plate}",
            self.focal_length as i32,
            self.aperture,
            self.fov_degrees(),
            self.focus_distance
        )
    }
}

/// The tone curve a document can ship.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TonePreset {
    /// A straight line: no curve.
    Linear,
    /// The filmic shoulder.
    #[default]
    Filmic,
    /// The ACES fit.
    Aces,
}

impl TonePreset {
    /// The three presets, in the order the dropdown lists them.
    pub const ALL: [Self; 3] = [Self::Linear, Self::Filmic, Self::Aces];

    /// Name used in the UI and in the scene file.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Filmic => "filmic",
            Self::Aces => "aces",
        }
    }

    /// The preset for a name, `filmic` when the name is not known.
    pub fn from_name(name: &str) -> Self {
        match name {
            "linear" => Self::Linear,
            "aces" => Self::Aces,
            _ => Self::Filmic,
        }
    }

    /// Name shown in the dropdown.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Filmic => "Filmic",
            Self::Aces => "ACES",
        }
    }

    /// Code the renderer uses, 0 linear, 1 filmic, 2 aces.
    pub fn code(&self) -> u32 {
        match self {
            Self::Linear => 0,
            Self::Filmic => 1,
            Self::Aces => 2,
        }
    }

    /// The four control points of the preset, `[x, y]` in 0 to 1.
    pub fn points(&self) -> [[f32; 2]; 4] {
        match self {
            Self::Linear => [
                [0.0, 0.0],
                [1.0 / 3.0, 1.0 / 3.0],
                [2.0 / 3.0, 2.0 / 3.0],
                [1.0, 1.0],
            ],
            Self::Filmic => [[0.0, 0.0], [0.25, 0.34], [0.60, 0.78], [1.0, 1.0]],
            Self::Aces => [[0.0, 0.0], [0.25, 0.30], [0.60, 0.72], [1.0, 1.0]],
        }
    }
}

/// A four point curve, plus the exposure, contrast and gamma around it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToneCurveParams {
    /// The preset the points started from.
    pub preset: TonePreset,
    /// Control points, `[x, y]` in 0 to 1. The ends are held at 0 and 1 in x.
    pub points: [[f32; 2]; 4],
    /// Exposure in stops, applied before the curve.
    pub exposure: f32,
    /// Contrast around the middle grey, 1 keeps it.
    pub contrast: f32,
    /// Gamma after the curve.
    pub gamma: f32,
    /// How much of the curve is applied, 0 turns it off.
    pub strength: f32,
}

impl Default for ToneCurveParams {
    fn default() -> Self {
        let preset = TonePreset::Filmic;
        Self {
            preset,
            points: preset.points(),
            exposure: 0.0,
            contrast: 1.0,
            gamma: 2.2,
            strength: 1.0,
        }
    }
}

/// The tone curve value at `x`, with the same smooth reach the shader uses.
///
/// The points are `[x, y]`, sorted by x. Below the first point and above the
/// last one the curve holds its end values.
pub fn curve_value(points: [[f32; 2]; 4], x: f32) -> f32 {
    let at = x.clamp(0.0, 1.0);
    if at <= points[0][0] {
        return points[0][1];
    }
    for index in 1..4 {
        if at <= points[index][0] {
            let span = points[index][0] - points[index - 1][0];
            if span <= 0.0 {
                return points[index][1];
            }
            let t = (at - points[index - 1][0]) / span;
            let eased = t * t * (3.0 - 2.0 * t);
            return points[index - 1][1] + (points[index][1] - points[index - 1][1]) * eased;
        }
    }
    points[3][1]
}

impl ToneCurveParams {
    /// The curve's value at `x`, the same as the shader computes it.
    pub fn value_at(&self, x: f32) -> f32 {
        curve_value(self.points, x)
    }

    /// A preset with its points filled in.
    pub fn from_preset(preset: TonePreset) -> Self {
        Self {
            preset,
            points: preset.points(),
            ..Self::default()
        }
    }

    /// The curve at `x`, straight between the points, held at the ends.
    pub fn sample(&self, x: f32) -> f32 {
        let points = self.sorted();
        let x = x.clamp(0.0, 1.0);
        if x <= points[0][0] {
            return points[0][1];
        }
        for pair in points.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            if x >= low[0] && x <= high[0] {
                let span = high[0] - low[0];
                if span <= 0.0 {
                    return high[1];
                }
                let t = (x - low[0]) / span;
                return low[1] + (high[1] - low[1]) * t;
            }
        }
        points[3][1]
    }

    /// The points in x order, held in 0 to 1.
    pub fn sorted(&self) -> [[f32; 2]; 4] {
        let mut points = self.points;
        for point in &mut points {
            point[0] = point[0].clamp(0.0, 1.0);
            point[1] = point[1].clamp(0.0, 1.0);
        }
        points.sort_by(|a, b| a[0].total_cmp(&b[0]));
        points
    }

    /// True when the curve changes nothing.
    pub fn is_identity(&self) -> bool {
        self.strength <= 0.0
            || (self.exposure == 0.0 && self.contrast == 1.0 && self.preset == TonePreset::Linear)
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{}, exp {:+.2}, contrast {:.2}, gamma {:.2}",
            self.preset.name(),
            self.exposure,
            self.contrast,
            self.gamma
        )
    }
}
