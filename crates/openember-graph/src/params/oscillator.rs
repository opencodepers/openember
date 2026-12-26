//! The oscillator: one wave that drives a number, with a rate and an
//! amplitude. The oscillator node is the simple form of the modulator: it has
//! no kind and no inputs, so the panel shows one set of rows.

use serde::{Deserialize, Serialize};

use super::modulator::{WaveShape, wave};
use super::param::ParamTarget;

/// Fastest wave the panel offers, in cycles per second.
pub const OSCILLATOR_RATE_MAX: f32 = 20.0;
/// Largest amplitude the panel offers.
pub const OSCILLATOR_AMPLITUDE_MAX: f32 = 100.0;

/// One oscillator node: a shape, a rate, an amplitude, a phase and a middle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OscillatorParams {
    /// The wave it repeats.
    pub shape: WaveShape,
    /// Cycles per second.
    pub rate: f32,
    /// Height of the wave above and below its middle.
    pub amplitude: f32,
    /// Where the wave starts, 0 to 1 of a cycle.
    pub phase: f32,
    /// The number the wave swings around.
    pub offset: f32,
    /// Generic target parameter: any numeric field of any node.
    pub target: Option<ParamTarget>,
}

impl Default for OscillatorParams {
    fn default() -> Self {
        Self {
            shape: WaveShape::Sine,
            rate: 0.5,
            amplitude: 1.0,
            phase: 0.0,
            offset: 0.0,
            target: None,
        }
    }
}

impl OscillatorParams {
    /// An oscillator of `shape` at `rate` cycles per second, `amplitude` high.
    pub fn new(shape: WaveShape, rate: f32, amplitude: f32) -> Self {
        Self {
            shape,
            rate,
            amplitude,
            ..Self::default()
        }
    }

    /// The same oscillator driving a generic node parameter.
    pub fn driving(mut self, target: ParamTarget) -> Self {
        self.target = Some(target);
        self
    }

    /// The number the oscillator gives at `seconds`.
    pub fn value(&self, seconds: f32) -> f32 {
        self.offset + wave(self.shape, seconds * self.rate + self.phase) * self.amplitude
    }

    /// One line for the node card.
    pub fn summary(&self) -> String {
        if let Some(target) = &self.target {
            return format!(
                "{} {:.2} Hz -> #{} {}",
                self.shape.label(),
                self.rate,
                target.node.0,
                target.param
            );
        }
        format!(
            "{} {:.2} Hz, amplitude {:.2}",
            self.shape.label(),
            self.rate,
            self.amplitude
        )
    }

    /// The value sampled across a time range, for the small plot.
    pub fn curve(&self, start: f32, end: f32, samples: usize) -> Vec<f32> {
        let count = samples.max(2);
        let span = (end - start).max(1.0e-3);
        (0..count)
            .map(|index| self.value(start + span * index as f32 / (count - 1) as f32))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_and_constant_are_deterministic_shapes() {
        assert_eq!(wave(WaveShape::Constant, 0.3), 1.0);
        assert_eq!(wave(WaveShape::Noise, 0.2), wave(WaveShape::Noise, 0.8));
        assert_ne!(wave(WaveShape::Noise, 0.2), wave(WaveShape::Noise, 1.2));
        assert_eq!(WaveShape::ALL.len(), 6);
    }

    #[test]
    fn the_wave_swings_between_its_amplitude_and_its_offset() {
        let osc = OscillatorParams {
            rate: 1.0,
            amplitude: 2.0,
            offset: 1.0,
            ..OscillatorParams::default()
        };
        // A sine starts in the middle, a quarter cycle up, half a cycle down.
        assert!((osc.value(0.0) - 1.0).abs() < 1.0e-5);
        assert!((osc.value(0.25) - 3.0).abs() < 1.0e-5);
        assert!((osc.value(0.5) - 1.0).abs() < 1.0e-5);
        assert!((osc.value(0.75) - -1.0).abs() < 1.0e-5);
    }

    #[test]
    fn the_phase_moves_the_wave_along() {
        let plain = OscillatorParams::new(WaveShape::Sine, 1.0, 1.0);
        let shifted = OscillatorParams {
            phase: 0.25,
            ..plain.clone()
        };
        assert!((shifted.value(0.0) - plain.value(0.25)).abs() < 1.0e-5);
    }

    #[test]
    fn the_plot_has_one_value_per_sample() {
        let osc = OscillatorParams::default();
        let curve = osc.curve(0.0, 4.0, 9);
        assert_eq!(curve.len(), 9);
        assert_eq!(curve[0], osc.value(0.0));
        assert!((curve[8] - osc.value(4.0)).abs() < 1.0e-5);
    }
}
