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
    /// Many iterations: a smoother pressure field, slower.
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
            Self::High => "Accurate",
        }
    }

    /// Parses the fast/balanced/accurate names and their older draft/normal/high
    /// aliases.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "fast" | "draft" => Some(Self::Draft),
            "balanced" | "normal" => Some(Self::Normal),
            "accurate" | "high" => Some(Self::High),
            _ => None,
        }
    }

    /// Lowercase name used in JSON, the CLI and the docs.
    pub fn key(self) -> &'static str {
        match self {
            Self::Draft => "fast",
            Self::Normal => "balanced",
            Self::High => "accurate",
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

    /// One line for the panel and the tooltip.
    pub fn summary(self) -> String {
        format!(
            "{} iterations, relaxation {:.2}",
            self.iterations(),
            self.relax()
        )
    }

    /// Writes both numbers into a set of parameters.
    pub fn apply(self, params: &mut SimParams) {
        params.pressure_iterations = self.iterations();
        params.projection_relax = self.relax();
    }
}

/// How many Jacobi sweeps per multigrid level a pair of numbers asks for.
///
/// A preset names its depth: draft smooths once a level, normal twice and high
/// four times. Any other pair keeps two, the depth every release before the
/// presets used, so a saved project with its own iteration count steps to the
/// numbers it did then.
pub fn level_sweeps(iterations: u32, relax: f32) -> u32 {
    match ProjectionPreset::from_settings(iterations, relax) {
        Some(ProjectionPreset::Draft) => 1,
        Some(ProjectionPreset::High) => 4,
        _ => 2,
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
        // A count no preset names keeps the depth it always had.
        assert_eq!(level_sweeps(8, 1.0), 2);
        assert_eq!(level_sweeps(16, 1.0), 2);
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
