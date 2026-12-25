//! CPU mirrors of the look shader, so a test can check the maths without a
//! device. The shader does the same work in `look.wgsl` and `tonemap.wgsl`.

use crate::look::LookSettings;

impl LookSettings {
    /// Colour of the ramp at `kelvin`, the same as `look_ramp`.
    pub fn ramp_color(&self, kelvin: f32) -> [f32; 3] {
        if self.ramp_blackbody != 0 {
            return crate::look::blackbody_color(kelvin);
        }
        let mut color = [self.ramp[0][1], self.ramp[0][2], self.ramp[0][3]];
        let mut previous = self.ramp[0][0];
        for point in self.ramp.iter().skip(1) {
            if point[0] > previous {
                let t = ((kelvin - previous) / (point[0] - previous)).clamp(0.0, 1.0);
                for channel in 0..3 {
                    color[channel] += (point[channel + 1] - color[channel]) * t;
                }
                previous = point[0];
            }
        }
        color
    }

    /// Light added at a world point, the same as `look_light_at`.
    pub fn light_at(&self, point: [f32; 3]) -> [f32; 3] {
        let mut sum = [0.0f32; 3];
        for light in &self.lights {
            if light.radius <= 0.0 {
                continue;
            }
            let offset = [
                light.position[0] - point[0],
                light.position[1] - point[1],
                light.position[2] - point[2],
            ];
            let distance =
                (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
            let falloff = (1.0 - distance / light.radius).clamp(0.0, 1.0);
            for (s, c) in sum.iter_mut().zip(light.color.iter()) {
                *s += c * light.strength * falloff * falloff;
            }
        }
        sum
    }

    /// Exposure, tone curve and gamma, the same as the tone pass.
    pub fn grade(&self, color: [f32; 3]) -> [f32; 3] {
        let gain = self.exposure.exp2();
        let exposed = [color[0] * gain, color[1] * gain, color[2] * gain];
        let mapped = if self.tonemap == 1 {
            filmic(exposed)
        } else {
            aces(exposed)
        };
        let gamma = 1.0 / self.gamma.max(0.1);
        [
            mapped[0].max(0.0).powf(gamma),
            mapped[1].max(0.0).powf(gamma),
            mapped[2].max(0.0).powf(gamma),
        ]
    }
}

fn aces(color: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for channel in 0..3 {
        let v = color[channel];
        let a = v * (v + 0.0245786) - 0.000090537;
        let b = v * (0.983729 * v + 0.432951) + 0.238081;
        out[channel] = (a / b).clamp(0.0, 1.0);
    }
    out
}

fn filmic(color: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for channel in 0..3 {
        let x = (color[channel] - 0.004).max(0.0);
        let v = (x * (6.2 * x + 0.5)) / (x * (6.2 * x + 1.7) + 0.06);
        out[channel] = v.clamp(0.0, 1.0);
    }
    out
}
