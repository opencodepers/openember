//! The EmberGen-style split volume processing nodes: Blur, Remap, Transform
//! and Blend.
//!
//! These sit beside the older, smaller Blur, Remap, Transform and Blend nodes
//! and do not replace them. Each carries the full parameter set of its EmberGen
//! Volume Processing tab, is saved in `.ember`, and drives the look or the
//! blend pass.

use serde::{Deserialize, Serialize};

use super::volume_ops::VolumeBlend;

/// The Post Process style of a volume processing blur node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostProcessMode {
    /// No post processing.
    #[default]
    None,
    /// Blur the volume along its velocity.
    MotionBlur,
    /// Sharpen each channel; negative values blur.
    Sharpen,
    /// Grow or shrink the volume.
    Dilate,
}

impl PostProcessMode {
    /// Every style, in menu order.
    pub const ALL: [Self; 4] = [Self::None, Self::MotionBlur, Self::Sharpen, Self::Dilate];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::MotionBlur => "Motion Blur",
            Self::Sharpen => "Sharpen",
            Self::Dilate => "Dilate",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::None => 0,
            Self::MotionBlur => 1,
            Self::Sharpen => 2,
            Self::Dilate => 3,
        }
    }
}

/// How one channel is blurred by a Motion Blur post process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelStyle {
    /// The channel is left alone.
    None,
    /// Two taps along the velocity.
    #[default]
    Box,
    /// Three taps along the velocity with a Gaussian weight.
    Gaussian,
}

impl ChannelStyle {
    /// Every style, in menu order.
    pub const ALL: [Self; 3] = [Self::None, Self::Box, Self::Gaussian];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Box => "Box",
            Self::Gaussian => "Gaussian",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Box => 1,
            Self::Gaussian => 2,
        }
    }
}

/// The source of a Post Modulation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModSource {
    /// No masking source; used by the masking selector.
    None,
    /// The smoke density.
    #[default]
    Smoke,
    /// The temperature.
    Temperature,
    /// The fuel field.
    Fuel,
    /// The flame channel, read from the temperature.
    Flames,
    /// The velocity magnitude, in metres per second.
    Velocity,
    /// The pressure field magnitude, a vorticity-like source.
    Vorticity,
    /// The height through the box, 0 at the bottom and 1 at the top.
    Height,
    /// The smoke after the Post Process and the older remap.
    PostProcessedSmoke,
    /// The raw smoke before any processing.
    PreProcessedSmoke,
    /// A centred sphere signed distance, as a stand-in for mask shapes.
    MaskingShapesSdf,
    /// A 3D value noise built from the noise rows.
    Noise,
    /// A constant value.
    Constant,
}

impl ModSource {
    /// Every source, in menu order.
    pub const ALL: [Self; 13] = [
        Self::None,
        Self::Smoke,
        Self::Temperature,
        Self::Fuel,
        Self::Flames,
        Self::Velocity,
        Self::Vorticity,
        Self::Height,
        Self::PostProcessedSmoke,
        Self::PreProcessedSmoke,
        Self::MaskingShapesSdf,
        Self::Noise,
        Self::Constant,
    ];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Smoke => "Smoke",
            Self::Temperature => "Temperature",
            Self::Fuel => "Fuel",
            Self::Flames => "Flames",
            Self::Velocity => "Velocity",
            Self::Vorticity => "Vorticity",
            Self::Height => "Height",
            Self::PostProcessedSmoke => "Post Processed Smoke",
            Self::PreProcessedSmoke => "Pre Processed Smoke",
            Self::MaskingShapesSdf => "Masking Shapes SDF",
            Self::Noise => "Noise",
            Self::Constant => "Constant",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Smoke => 1,
            Self::Temperature => 2,
            Self::Fuel => 3,
            Self::Flames => 4,
            Self::Velocity => 5,
            Self::Vorticity => 6,
            Self::Height => 7,
            Self::PostProcessedSmoke => 8,
            Self::PreProcessedSmoke => 9,
            Self::MaskingShapesSdf => 10,
            Self::Noise => 11,
            Self::Constant => 12,
        }
    }
}

/// The channel a Post Modulation changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModTarget {
    /// Smoke density.
    #[default]
    Smoke,
    /// Temperature.
    Temperature,
    /// Fuel.
    Fuel,
    /// Flames, read from the temperature.
    Flames,
    /// Every volume channel in one pass.
    All,
}

impl ModTarget {
    /// Every target, in menu order.
    pub const ALL: [Self; 5] = [
        Self::Smoke,
        Self::Temperature,
        Self::Fuel,
        Self::Flames,
        Self::All,
    ];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Smoke => "Smoke",
            Self::Temperature => "Temperature",
            Self::Fuel => "Fuel",
            Self::Flames => "Flames",
            Self::All => "All",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Smoke => 1,
            Self::Temperature => 2,
            Self::Fuel => 3,
            Self::Flames => 4,
            Self::All => 5,
        }
    }

    /// True when this target changes the smoke density.
    pub fn hits_smoke(self) -> bool {
        matches!(self, Self::Smoke | Self::All)
    }

    /// True when this target changes the temperature or the flames.
    pub fn hits_temperature(self) -> bool {
        matches!(self, Self::Temperature | Self::Flames | Self::All)
    }

    /// True when this target changes the fuel.
    pub fn hits_fuel(self) -> bool {
        matches!(self, Self::Fuel | Self::All)
    }
}

/// How a Post Modulation combines the source with the target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModOperator {
    /// Replace the target with the source.
    Replace,
    /// Add the source; a negative low target bound subtracts.
    AddSub,
    /// Keep the lower of source and target.
    Min,
    /// Keep the higher of source and target.
    Max,
    /// Multiply the target by the source.
    #[default]
    Multiply,
}

impl ModOperator {
    /// Every operator, in menu order.
    pub const ALL: [Self; 5] = [
        Self::Replace,
        Self::AddSub,
        Self::Min,
        Self::Max,
        Self::Multiply,
    ];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Replace => "Replace",
            Self::AddSub => "Add Sub",
            Self::Min => "Min",
            Self::Max => "Max",
            Self::Multiply => "Multiply",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Replace => 0,
            Self::AddSub => 1,
            Self::Min => 2,
            Self::Max => 3,
            Self::Multiply => 4,
        }
    }
}

/// How the four remapping curve points are joined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurveInterp {
    /// Straight lines between the points.
    #[default]
    Linear,
    /// A smooth Hermite curve between the points.
    Smooth,
    /// Hold each point until the next one.
    Constant,
}

impl CurveInterp {
    /// Every interpolation, in menu order.
    pub const ALL: [Self; 3] = [Self::Linear, Self::Smooth, Self::Constant];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Smooth => "Smooth",
            Self::Constant => "Constant",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Linear => 0,
            Self::Smooth => 1,
            Self::Constant => 2,
        }
    }
}

/// The wall a Slicing Mask crops inwards from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SliceAxis {
    /// Crop from the low X wall.
    #[default]
    X,
    /// Crop from the low Y wall.
    Y,
    /// Crop from the low Z wall.
    Z,
}

impl SliceAxis {
    /// Every axis, in menu order.
    pub const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// One sample of a four-point remapping curve.
pub fn curve_sample(points: [f32; 4], interpolation: CurveInterp, value: f32) -> f32 {
    let x = value.clamp(0.0, 1.0);
    if x >= 1.0 {
        return points[3];
    }
    let scale = x * 3.0;
    let index = (scale.floor() as usize).min(2);
    let t = scale - index as f32;
    let a = points[index];
    let b = points[index + 1];
    match interpolation {
        CurveInterp::Linear => a + (b - a) * t,
        CurveInterp::Smooth => {
            let s = t * t * (3.0 - 2.0 * t);
            a + (b - a) * s
        }
        CurveInterp::Constant => a,
    }
}

/// Full Post Process tab of the split Volume Processing node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeBlurParams {
    /// True when the node runs.
    pub on: bool,
    /// The Post Process style.
    pub post_process: PostProcessMode,
    /// How far the motion blur reaches along the velocity.
    pub motion_blur_intensity: f32,
    /// How the smoke is blurred in Motion Blur.
    pub smoke_style: ChannelStyle,
    /// How the temperature is blurred in Motion Blur.
    pub temperature_style: ChannelStyle,
    /// How the fuel is blurred in Motion Blur.
    pub fuel_style: ChannelStyle,
    /// How the flames are blurred in Motion Blur.
    pub flames_style: ChannelStyle,
    /// Sharpen amount for smoke, temperature, flames, fuel and colors.
    pub sharpen: [f32; 5],
    /// Dilate amount for smoke, temperature, flames, fuel and colored smoke.
    pub dilate: [f32; 5],
    /// How much the dilation is damped.
    pub dilate_softness: f32,
}

impl Default for VolumeBlurParams {
    fn default() -> Self {
        Self {
            on: true,
            post_process: PostProcessMode::None,
            motion_blur_intensity: 0.5,
            smoke_style: ChannelStyle::Box,
            temperature_style: ChannelStyle::Box,
            fuel_style: ChannelStyle::Box,
            flames_style: ChannelStyle::Box,
            sharpen: [0.0; 5],
            dilate: [0.0; 5],
            dilate_softness: 0.0,
        }
    }
}

impl VolumeBlurParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.on || self.post_process == PostProcessMode::None {
            return "post process off".to_string();
        }
        match self.post_process {
            PostProcessMode::None => "post process off".to_string(),
            PostProcessMode::MotionBlur => {
                format!("motion blur {:.2}", self.motion_blur_intensity.max(0.0))
            }
            PostProcessMode::Sharpen => {
                format!("sharpen {:.2}", self.sharpen[0])
            }
            PostProcessMode::Dilate => format!("dilate {:.2}", self.dilate[0]),
        }
    }

    /// True when the node changes the volume.
    pub fn is_on(&self) -> bool {
        if !self.on || self.post_process == PostProcessMode::None {
            return false;
        }
        match self.post_process {
            PostProcessMode::None => false,
            PostProcessMode::MotionBlur => self.motion_blur_intensity > 0.0,
            PostProcessMode::Sharpen => self.sharpen.iter().any(|value| value.abs() > 1.0e-6),
            PostProcessMode::Dilate => self.dilate.iter().any(|value| value.abs() > 1.0e-6),
        }
    }
}

/// Full Post Modulation tab of the split Volume Processing node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeRemapParams {
    /// True when the node runs.
    pub on: bool,
    /// True when the modulation changes anything.
    pub active: bool,
    /// The component the modulation reads.
    pub source: ModSource,
    /// Noise seed.
    pub noise_seed: u32,
    /// Size of the noise pattern.
    pub noise_scale: f32,
    /// Centre of the noise pattern, in metres from the box centre.
    pub noise_position: [f32; 3],
    /// Animation speed of the noise.
    pub noise_speed: f32,
    /// How many noise octaves are summed.
    pub noise_octaves: u32,
    /// Frequency multiplier between octaves.
    pub noise_lacunarity: f32,
    /// Amplitude multiplier between octaves.
    pub noise_gain: f32,
    /// Amplitude used by the Constant source.
    pub constant_amplitude: f32,
    /// The component the modulation changes.
    pub target: ModTarget,
    /// How the source is combined with the target.
    pub operator: ModOperator,
    /// Input range of the source before the curve.
    pub source_range: [f32; 2],
    /// Output range of the curve.
    pub target_range: [f32; 2],
    /// How the four curve points are joined.
    pub interpolation: CurveInterp,
    /// Remapping curve points at 0, 1/3, 2/3 and 1.
    pub remapping_curve: [f32; 4],
    /// A source that masks the modulation effect.
    pub masking_source: ModSource,
    /// Input range of the masking source.
    pub masking_range: [f32; 2],
}

impl Default for VolumeRemapParams {
    fn default() -> Self {
        Self {
            on: true,
            active: false,
            source: ModSource::Smoke,
            noise_seed: 1,
            noise_scale: 1.0,
            noise_position: [0.0; 3],
            noise_speed: 0.0,
            noise_octaves: 3,
            noise_lacunarity: 2.0,
            noise_gain: 0.5,
            constant_amplitude: 1.0,
            target: ModTarget::Smoke,
            operator: ModOperator::Multiply,
            source_range: [0.0, 1.0],
            target_range: [0.0, 1.0],
            interpolation: CurveInterp::Linear,
            remapping_curve: [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
            masking_source: ModSource::None,
            masking_range: [0.0, 1.0],
        }
    }
}

impl VolumeRemapParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.is_on() {
            return "post modulation off".to_string();
        }
        format!(
            "{} {} → {}",
            self.source.label(),
            self.operator.label(),
            self.target.label()
        )
    }

    /// True when the node changes the volume.
    pub fn is_on(&self) -> bool {
        self.on && self.active
    }

    /// The remapped value for a source sample, the same as the shader.
    pub fn remap(&self, source: f32, target: f32, mask: f32) -> f32 {
        let low = self.source_range[0];
        let high = self.source_range[1];
        let span = (high - low).max(1.0e-4);
        let normalized = ((source - low) / span).clamp(0.0, 1.0);
        let curved = curve_sample(self.remapping_curve, self.interpolation, normalized);
        let out_low = self.target_range[0];
        let out_high = self.target_range[1];
        let value = out_low + (out_high - out_low) * curved;
        let changed = match self.operator {
            ModOperator::Replace => value,
            ModOperator::AddSub => target + value,
            ModOperator::Min => target.min(value),
            ModOperator::Max => target.max(value),
            ModOperator::Multiply => target * value,
        };
        let width = (self.masking_range[1] - self.masking_range[0]).max(1.0e-4);
        let mask_gain = ((mask - self.masking_range[0]) / width).clamp(0.0, 1.0);
        let gain = if self.masking_source == ModSource::None {
            1.0
        } else {
            mask_gain
        };
        target + (changed - target) * gain
    }

    /// The value of the Constant source, or zero for the other sources.
    pub fn noise_or_constant(&self) -> f32 {
        match self.source {
            ModSource::Constant => self.constant_amplitude,
            _ => 0.0,
        }
    }
}

/// Full Slicing Mask and Transform tabs of the split Volume Processing node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeTransformParams {
    /// True when the node runs.
    pub on: bool,
    /// Where the volume sits, in metres from the centre of the box.
    pub position: [f32; 3],
    /// How far the volume turns about each axis, in degrees.
    pub rotation: [f32; 3],
    /// How much the volume grows about each axis.
    pub scale: [f32; 3],
    /// True when the slicing mask crops the volume.
    pub slice_on: bool,
    /// Percentage of cropping inwards from the chosen wall, 0 to 1.
    pub slice_offset: f32,
    /// Width of the slice transition, 0 to 1.
    pub slice_width: f32,
    /// Gamma interpolation between the sliced and unsliced parts.
    pub slice_ramp: f32,
    /// The wall the crop starts from.
    pub slice_axis: SliceAxis,
}

impl Default for VolumeTransformParams {
    fn default() -> Self {
        Self {
            on: true,
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            slice_on: false,
            slice_offset: 0.0,
            slice_width: 0.1,
            slice_ramp: 1.0,
            slice_axis: SliceAxis::X,
        }
    }
}

impl VolumeTransformParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.on {
            return "transform off".to_string();
        }
        if self.slice_on && !self.moves() {
            return format!(
                "slice {} {:.2} w {:.2}",
                self.slice_axis.label(),
                self.slice_offset,
                self.slice_width
            );
        }
        format!(
            "at [{:.2}, {:.2}, {:.2}] · scale [{:.2}, {:.2}, {:.2}]{}",
            self.position[0],
            self.position[1],
            self.position[2],
            self.scale[0],
            self.scale[1],
            self.scale[2],
            if self.slice_on { " · slice" } else { "" }
        )
    }

    /// True when the transform rows change the sample point.
    pub fn moves(&self) -> bool {
        self.position.iter().any(|value| *value != 0.0)
            || self.rotation.iter().any(|value| *value != 0.0)
            || self.scale.iter().any(|value| (*value - 1.0).abs() > 1.0e-6)
    }

    /// True when the node changes anything.
    pub fn is_on(&self) -> bool {
        self.on && (self.moves() || self.slice_on)
    }

    /// Scale held away from zero, so the shader never divides by it.
    pub fn safe_scale(&self) -> [f32; 3] {
        self.scale.map(|value| {
            if value.abs() < 1.0e-3 {
                1.0e-3_f32.copysign(value)
            } else {
                value
            }
        })
    }

    /// The slicing mask at box coordinate `u` along the chosen axis, 0 to 1.
    pub fn slice_sample(&self, u: f32) -> f32 {
        if !self.slice_on {
            return 1.0;
        }
        let width = self.slice_width.max(1.0e-4);
        let t = ((u - self.slice_offset) / width).clamp(0.0, 1.0);
        t.powf(self.slice_ramp.max(0.05))
    }
}

/// Full Blend tab of the split Volume Processing node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeBlendParams {
    /// True when the blend runs; off passes the first volume through.
    pub on: bool,
    /// How the two volumes are combined.
    pub mode: VolumeBlend,
    /// How far the blend moves towards the second volume, 0 to 1.
    pub factor: f32,
    /// True blends the smoke density.
    pub blend_smoke: bool,
    /// True blends the temperature.
    pub blend_temperature: bool,
    /// True blends the age field.
    pub blend_age: bool,
}

impl Default for VolumeBlendParams {
    fn default() -> Self {
        Self {
            on: true,
            mode: VolumeBlend::Mix,
            factor: 0.5,
            blend_smoke: true,
            blend_temperature: true,
            blend_age: true,
        }
    }
}

impl VolumeBlendParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.on {
            return "blend off".to_string();
        }
        format!(
            "{} at {:.2}",
            self.mode.label(),
            self.factor.clamp(0.0, 1.0)
        )
    }

    /// The factor held to the range the shader reads.
    pub fn factor_or_default(&self) -> f32 {
        self.factor.clamp(0.0, 1.0)
    }

    /// True when the node blends at least one channel.
    pub fn is_on(&self) -> bool {
        self.on && (self.blend_smoke || self.blend_temperature || self.blend_age)
    }
}
