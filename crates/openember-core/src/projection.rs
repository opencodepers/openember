//! Named projection quality: how hard the pressure solve works, and how far
//! each Jacobi sweep moves the pressure.
//!
//! A preset is a named pair of numbers, so the details panel can show three
//! choices and a saved project keeps the two numbers it was made with. The
//! default pair is the one the solver used before the presets existed, so a
//! project saved then loads and steps to the same numbers.

use crate::params::SimParams;

/// The pressure solve quality, as the details panel offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionPreset {
    /// Few iterations: quick, for a preview.
    Draft,
    /// The default: the solve every release before the presets used.
    Normal,
    /// Many iterations with a lower relaxation: a smoother pressure field,
    /// slower.
    High,
}

impl ProjectionPreset {
    /// Every preset, in the order the panel lists them.
    pub const ALL: [ProjectionPreset; 3] = [Self::Draft, Self::Normal, Self::High];

    /// The word the panel shows.
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Fast",
            Self::Normal => "Balanced",
            Self::High => "Quality",
        }
    }

    /// Parses the fast/balanced/quality names and their older draft/normal/high
    /// and accurate aliases.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "fast" | "draft" => Some(Self::Draft),
            "balanced" | "normal" => Some(Self::Normal),
            "quality" | "accurate" | "high" => Some(Self::High),
            _ => None,
        }
    }

    /// Lowercase name used in JSON, the CLI and the docs.
    pub fn key(self) -> &'static str {
        match self {
            Self::Draft => "fast",
            Self::Normal => "balanced",
            Self::High => "quality",
        }
    }

    /// Pressure iterations the preset asks for.
    pub fn iterations(self) -> u32 {
        match self {
            Self::Draft => 6,
            Self::Normal => 20,
            Self::High => 64,
        }
    }

    /// Projection relaxation per Jacobi sweep, from 0 to 1.
    pub fn relax(self) -> f32 {
        match self {
            Self::Draft => 1.0,
            Self::Normal => 1.0,
            Self::High => 0.9,
        }
    }

    /// The preset a pair of numbers names, if it names one.
    pub fn from_settings(iterations: u32, relax: f32) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| {
            preset.iterations() == iterations && (preset.relax() - relax).abs() < 1.0e-6
        })
    }

    /// Jacobi sweeps per multigrid level this preset runs. The preset names
    /// its convergence depth as well as its iteration count.
    pub fn sweeps(self) -> u32 {
        match self {
            Self::Draft => 1,
            Self::Normal => 2,
            Self::High => 4,
        }
    }

    /// One line for the panel and the tooltip.
    pub fn summary(self) -> String {
        format!(
            "{} iterations, relaxation {:.2}, {} sweep(s) per level",
            self.iterations(),
            self.relax(),
            self.sweeps()
        )
    }

    /// Writes both numbers into a set of parameters.
    pub fn apply(self, params: &mut SimParams) {
        params.pressure_iterations = self.iterations();
        params.projection_relax = self.relax();
    }
}

/// The largest pressure iteration count the solver accepts.
pub const MAX_PRESSURE_ITERATIONS: u32 = 128;
/// The smallest pressure iteration count the solver accepts.
pub const MIN_PRESSURE_ITERATIONS: u32 = 1;

/// Clamps a pressure iteration count to the range the controls accept.
pub fn clamp_pressure_iterations(iterations: u32) -> u32 {
    iterations.clamp(MIN_PRESSURE_ITERATIONS, MAX_PRESSURE_ITERATIONS)
}

/// How many Jacobi sweeps per multigrid level a pair of numbers asks for.
///
/// A preset names its depth: Fast smooths once a level, Balanced twice and
/// Quality four times. Any other pair derives the depth from the iteration
/// count, ten iterations to a sweep, clamped to 2 through 8: the minimum of
/// two keeps the depth every custom count had before the presets, so a saved
/// project with its own count stays bit-identical. The default 20 iterations
/// and 1.0 relaxation give two sweeps for the same reason.
pub fn level_sweeps(iterations: u32, relax: f32) -> u32 {
    match ProjectionPreset::from_settings(iterations, relax) {
        Some(ProjectionPreset::Draft) => 1,
        Some(ProjectionPreset::High) => 4,
        Some(ProjectionPreset::Normal) => 2,
        None => iterations.div_ceil(10).clamp(2, 8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_parameters_are_the_normal_preset() {
        let params = SimParams::default();
        assert_eq!(
            ProjectionPreset::from_settings(params.pressure_iterations, params.projection_relax),
            Some(ProjectionPreset::Normal)
        );
        assert_eq!(
            level_sweeps(params.pressure_iterations, params.projection_relax),
            2
        );
        // A count no preset names derives its depth from the count, with a
        // floor of two so low custom counts keep the old depth.
        assert_eq!(level_sweeps(8, 1.0), 2);
        assert_eq!(level_sweeps(16, 1.0), 2);
        assert_eq!(level_sweeps(33, 1.0), 4);
        assert_eq!(level_sweeps(128, 1.0), 8);
    }

    #[test]
    fn the_presets_name_their_depth() {
        assert_eq!(level_sweeps(6, 1.0), 1);
        assert_eq!(level_sweeps(20, 1.0), 2);
        assert_eq!(level_sweeps(64, 0.9), 4);
    }

    #[test]
    fn the_presets_go_low_then_now_then_high() {
        assert!(ProjectionPreset::Draft.iterations() < ProjectionPreset::Normal.iterations());
        assert!(ProjectionPreset::Normal.iterations() < ProjectionPreset::High.iterations());
        assert_eq!(ProjectionPreset::Normal.relax(), 1.0);
        assert!(ProjectionPreset::High.relax() < 1.0);
    }

    #[test]
    fn a_preset_writes_both_numbers_and_reads_back() {
        let mut params = SimParams::default();
        for preset in ProjectionPreset::ALL {
            preset.apply(&mut params);
            assert_eq!(params.pressure_iterations, preset.iterations());
            assert_eq!(params.projection_relax, preset.relax());
            assert_eq!(
                ProjectionPreset::from_settings(
                    params.pressure_iterations,
                    params.projection_relax
                ),
                Some(preset)
            );
        }
        // A pair no preset names reads as none of them.
        assert_eq!(ProjectionPreset::from_settings(33, 1.0), None);
    }
}
