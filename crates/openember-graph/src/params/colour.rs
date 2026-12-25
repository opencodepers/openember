//! Colour nodes: a ramp of stops, a map from a ramp onto the render, and a
//! hue, saturation, brightness and contrast adjustment.

use serde::{Deserialize, Serialize};

/// One stop of a colour ramp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RampStop {
    /// Where the stop sits on the ramp, 0 to 1.
    pub at: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
}

impl Default for RampStop {
    fn default() -> Self {
        Self {
            at: 0.0,
            color: [0.0; 3],
        }
    }
}

impl RampStop {
    /// A stop at `at` with `color`.
    pub const fn new(at: f32, color: [f32; 3]) -> Self {
        Self { at, color }
    }
}

/// What a ramp reads along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RampChannel {
    /// How old the gas is, taken from its height in the box.
    #[default]
    Age,
    /// How thick the gas is.
    Density,
    /// How hot the gas is.
    Temperature,
    /// How fast the gas moves.
    Speed,
}

impl RampChannel {
    /// Name used in the UI and in the scene file.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Age => "age",
            Self::Density => "density",
            Self::Temperature => "temperature",
            Self::Speed => "speed",
        }
    }

    /// The channel for a name, `age` when the name is not known.
    pub fn from_name(name: &str) -> Self {
        match name {
            "density" => Self::Density,
            "temperature" => Self::Temperature,
            "speed" => Self::Speed,
            _ => Self::Age,
        }
    }

    /// The four channels, in the order the dropdown lists them.
    pub fn all() -> [Self; 4] {
        [Self::Age, Self::Density, Self::Temperature, Self::Speed]
    }

    /// Name for the inspector, with the unit it reads.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Age => "Age (from height)",
            Self::Density => "Density",
            Self::Temperature => "Temperature",
            Self::Speed => "Speed",
        }
    }

    /// Code the renderer uses, 0 temperature, 1 density, 2 age, 3 speed.
    pub fn code(&self) -> u32 {
        match self {
            Self::Temperature => 0,
            Self::Density => 1,
            Self::Age => 2,
            Self::Speed => 3,
        }
    }
}

/// A flat colour for the shading of the smoke.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourParams {
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// False turns the colour off so the look keeps its own shading.
    pub enabled: bool,
}

impl Default for ColourParams {
    fn default() -> Self {
        Self {
            color: [0.90, 0.36, 0.12],
            enabled: true,
        }
    }
}

impl ColourParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "color [{:.2}, {:.2}, {:.2}]",
            self.color[0], self.color[1], self.color[2]
        )
    }
}

/// A Color Selector: reads one spark colour at a position along the ramp.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourSelectorParams {
    /// Position along the selector ramp, 0 to 1.
    pub position: f32,
    /// False turns the selector off so the look keeps its own shading.
    pub enabled: bool,
}

impl Default for ColourSelectorParams {
    fn default() -> Self {
        Self {
            position: 0.5,
            enabled: true,
        }
    }
}

impl ColourSelectorParams {
    /// The picked colour from the fixed ember selector ramp.
    pub fn sample(&self) -> [f32; 3] {
        self.sample_with(None)
    }

    /// The picked colour from a wired Color Gradient ramp, or the fixed ramp
    /// when no gradient is wired.
    pub fn sample_with(&self, gradient: Option<&[RampStop]>) -> [f32; 3] {
        if let Some(stops) = gradient
            && !stops.is_empty()
        {
            let ramp = ColourRampParams {
                stops: stops.to_vec(),
                ..ColourRampParams::default()
            };
            return ramp.sample(self.position);
        }
        let t = self.position.clamp(0.0, 1.0);
        let stops = [
            (0.0, [0.08, 0.02, 0.12]),
            (0.35, [0.85, 0.14, 0.05]),
            (0.70, [1.0, 0.62, 0.12]),
            (1.0, [1.0, 0.96, 0.82]),
        ];
        for pair in stops.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            if t <= right.0 {
                let span = (right.0 - left.0).max(1.0e-5);
                let k = ((t - left.0) / span).clamp(0.0, 1.0);
                return [
                    left.1[0] + (right.1[0] - left.1[0]) * k,
                    left.1[1] + (right.1[1] - left.1[1]) * k,
                    left.1[2] + (right.1[2] - left.1[2]) * k,
                ];
            }
        }
        stops[3].1
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!("position {:.2}", self.position)
    }
}

/// A ramp of colour stops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourRampParams {
    /// Stops, in any order. Two are needed for a full ramp.
    pub stops: Vec<RampStop>,
    /// What the ramp reads along.
    pub channel: RampChannel,
    /// True when the Age channel reads the solver's smoke age instead of the
    /// height in the box. False keeps the old look, so a saved scene renders
    /// the same as before.
    pub age_field: bool,
    /// How much of the ramp colour is added to the look, 0 turns it off.
    pub strength: f32,
}

impl Default for ColourRampParams {
    fn default() -> Self {
        Self {
            stops: vec![
                RampStop::new(0.0, [0.02, 0.02, 0.03]),
                RampStop::new(1.0, [0.98, 0.95, 0.90]),
            ],
            channel: RampChannel::Age,
            age_field: false,
            strength: 1.0,
        }
    }
}

impl ColourRampParams {
    /// The channel code the renderer reads. Code 2 is the height and code 4
    /// is the smoke age field.
    pub fn source_code(&self) -> u32 {
        if self.channel == RampChannel::Age && self.age_field {
            4
        } else {
            self.channel.code()
        }
    }

    /// Stops in ramp order, with the positions held in 0 to 1.
    pub fn ordered(&self) -> Vec<RampStop> {
        let mut stops = self.stops.clone();
        for stop in &mut stops {
            stop.at = stop.at.clamp(0.0, 1.0);
        }
        stops.sort_by(|a, b| a.at.total_cmp(&b.at));
        stops
    }

    /// Colour at `t` along the ramp, held flat outside the first and last stop.
    pub fn sample(&self, t: f32) -> [f32; 3] {
        let stops = self.ordered();
        let Some(first) = stops.first().copied() else {
            return [0.0; 3];
        };
        let last = stops[stops.len() - 1];
        if t <= first.at || stops.len() == 1 {
            return first.color;
        }
        if t >= last.at {
            return last.color;
        }
        for pair in stops.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            if t >= low.at && t <= high.at {
                let span = high.at - low.at;
                let frac = if span > 0.0 { (t - low.at) / span } else { 0.0 };
                let mut out = [0.0; 3];
                for ((o, lo), hi) in out.iter_mut().zip(low.color.iter()).zip(high.color.iter()) {
                    *o = lo + (hi - lo) * frac;
                }
                return out;
            }
        }
        last.color
    }

    /// The ramp as four control points, `[position, r, g, b]`, for the
    /// renderer's fixed-size ramp block. More than four stops are averaged
    /// into the nearest point.
    pub fn packed(&self) -> [[f32; 4]; 4] {
        let mut out = [[0.0f32; 4]; 4];
        for (index, slot) in out.iter_mut().enumerate() {
            let at = index as f32 / 3.0;
            let color = self.sample(at);
            *slot = [at, color[0], color[1], color[2]];
        }
        out
    }

    /// Adds a stop in the middle of the largest gap.
    pub fn add_stop(&mut self) {
        let stops = self.ordered();
        let mut best = (0.0f32, 0.0f32);
        if stops.is_empty() {
            self.stops.push(RampStop::new(0.5, [0.5; 3]));
            return;
        }
        let mut previous = stops[0].at;
        for stop in stops.iter().skip(1) {
            let gap = stop.at - previous;
            if gap > best.1 {
                best = (previous + gap * 0.5, gap);
            }
            previous = stop.at;
        }
        if bounded(best.0) == bounded(stops[0].at) && bounded(best.0) == bounded(previous) {
            best.0 = (stops[0].at + previous) * 0.5;
        }
        let at = best.0.clamp(0.0, 1.0);
        let color = self.sample(at);
        self.stops.push(RampStop::new(at, color));
        self.stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    }

    /// Removes one stop, keeping at least two.
    pub fn remove_stop(&mut self, index: usize) {
        if self.stops.len() > 2 && index < self.stops.len() {
            self.stops.remove(index);
        }
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!("{} stops, {}", self.stops.len(), self.channel.name())
    }
}

fn bounded(value: f32) -> i32 {
    (value * 1000.0).round() as i32
}

/// Maps a ramp onto the render, so a greyscale field takes colour from it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GradientMapParams {
    /// How much of the mapped colour is added, 0 turns it off.
    pub strength: f32,
    /// Flips the ramp end to end.
    pub invert: bool,
}

impl Default for GradientMapParams {
    fn default() -> Self {
        Self {
            strength: 1.0,
            invert: false,
        }
    }
}

impl GradientMapParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "map {}, strength {:.2}",
            if self.invert { "inverted" } else { "straight" },
            self.strength
        )
    }
}

/// Turns the colour of the whole look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourAdjustParams {
    /// Hue turn in degrees.
    pub hue: f32,
    /// 1 keeps the saturation, 0 makes it grey.
    pub saturation: f32,
    /// 1 keeps the brightness.
    pub brightness: f32,
    /// 1 keeps the contrast, 0 flattens it.
    pub contrast: f32,
    /// How much of the adjustment is applied, 0 turns it off.
    pub strength: f32,
}

impl Default for ColourAdjustParams {
    fn default() -> Self {
        Self {
            hue: 0.0,
            saturation: 1.0,
            brightness: 1.0,
            contrast: 1.0,
            strength: 1.0,
        }
    }
}

impl ColourAdjustParams {
    /// True when the adjustment changes nothing.
    pub fn is_identity(&self) -> bool {
        self.strength <= 0.0
            || (self.hue == 0.0
                && self.saturation == 1.0
                && self.brightness == 1.0
                && self.contrast == 1.0)
    }

    /// The adjusted colour, mixed back by `strength`.
    pub fn apply(&self, color: [f32; 3]) -> [f32; 3] {
        if self.is_identity() {
            return color;
        }
        let turned = turn_hue(color, self.hue);
        let luma = turned[0] * 0.2126 + turned[1] * 0.7152 + turned[2] * 0.0722;
        let mut out = [0.0f32; 3];
        for channel in 0..3 {
            let saturated = luma + (turned[channel] - luma) * self.saturation.max(0.0);
            let contrasted = (saturated - 0.5) * self.contrast.max(0.0) + 0.5;
            // A hue turn can push a channel below zero; clamp it so the
            // colour does not go negative. Values above one are kept, because
            // the ramp adds light and a hot colour may exceed white.
            out[channel] = (contrasted * self.brightness.max(0.0)).max(0.0);
        }
        let mix = self.strength.clamp(0.0, 1.0);
        [
            color[0] + (out[0] - color[0]) * mix,
            color[1] + (out[1] - color[1]) * mix,
            color[2] + (out[2] - color[2]) * mix,
        ]
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "hue {:+.0}, sat {:.2}, bright {:.2}, contrast {:.2}",
            self.hue, self.saturation, self.brightness, self.contrast
        )
    }
}

/// Turns a colour around the grey axis. `degrees` is the shared hue input a
/// modulator can drive.
///
/// This is the usual hue-rotation matrix: the grey level stays where it is, a
/// grey stays grey, and the hue moves the way a colour wheel does.
pub fn turn_hue(color: [f32; 3], degrees: f32) -> [f32; 3] {
    if degrees == 0.0 {
        return color;
    }
    let angle = degrees.to_radians();
    let (sin, cos) = angle.sin_cos();
    let matrix = [
        [
            0.213 + cos * 0.787 - sin * 0.213,
            0.715 - cos * 0.715 - sin * 0.715,
            0.072 - cos * 0.072 + sin * 0.928,
        ],
        [
            0.213 - cos * 0.213 + sin * 0.143,
            0.715 + cos * 0.285 + sin * 0.140,
            0.072 - cos * 0.072 - sin * 0.283,
        ],
        [
            0.213 - cos * 0.213 - sin * 0.787,
            0.715 - cos * 0.715 + sin * 0.715,
            0.072 + cos * 0.928 + sin * 0.072,
        ],
    ];
    let mut out = [0.0f32; 3];
    for (row, slots) in matrix.iter().enumerate() {
        out[row] = slots[0] * color[0] + slots[1] * color[1] + slots[2] * color[2];
    }
    out
}
