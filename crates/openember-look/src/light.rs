//! Point lights inside the volume. They light the smoke, not the camera.

use serde::{Deserialize, Serialize};

/// The solver and the shader hold at most this many lights.
pub const MAX_LIGHTS: usize = 8;

/// One point light in the volume, in metres from the box centre.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    /// Centre in metres.
    pub position: [f32; 3],
    /// Reach in metres.
    pub radius: f32,
    /// Linear colour.
    pub color: [f32; 3],
    /// Strength at the centre.
    pub strength: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0, 0.0],
            radius: 1.0,
            color: [1.0, 0.85, 0.6],
            strength: 1.0,
        }
    }
}

impl Light {
    /// True when the light can do anything.
    pub fn is_usable(&self) -> bool {
        self.radius > 0.0 && self.strength > 0.0
    }
}

/// The first four usable lights, so a document cannot overflow the shader.
pub fn clamp_lights(lights: &[Light]) -> Vec<Light> {
    lights
        .iter()
        .filter(|light| light.is_usable())
        .take(MAX_LIGHTS)
        .copied()
        .collect()
}

/// Radiance the lights put on a point, as a multiplier on the smoke colour.
///
/// The falloff is inverse square inside `radius`, so the smoke near a light is
/// bright and the smoke outside it is not lit at all.
pub fn glow(lights: &[Light], point: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for light in clamp_lights(lights).iter() {
        let delta = [
            point[0] - light.position[0],
            point[1] - light.position[1],
            point[2] - light.position[2],
        ];
        let distance = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if distance >= light.radius {
            continue;
        }
        let reach = (1.0 - distance / light.radius).max(0.0);
        let falloff = reach * reach / (0.05 + distance * distance);
        for (o, c) in out.iter_mut().zip(light.color.iter()) {
            *o += c * light.strength * falloff;
        }
    }
    out
}
