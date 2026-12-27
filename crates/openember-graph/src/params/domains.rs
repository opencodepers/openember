//! Simulation domains: the ordered list the Simulation node runs.
//!
//! Each domain has its own name, grid resolution, voxel size, bounds, step
//! scale, substeps, projection preset, enabled toggle, turbulence seed and
//! blend mode against the result of the domains before it. Old project files
//! have no `domains` field; they load with one `Main` domain copied from the
//! node's grid resolution, substeps and projection preset.

use openember_core::{AdvectionScheme, DomainBlend as CoreBlend, DomainConfig, ProjectionPreset};
use serde::{Deserialize, Serialize};

/// The blend mode of a domain against the previous domains: replace, add,
/// max or over.
pub type DomainBlend = CoreBlend;

/// The projection quality preset of one domain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainProjection {
    /// Fast: few pressure iterations, quick preview.
    Fast,
    /// Balanced: the default 20 iterations.
    #[default]
    Balanced,
    /// Quality: 64 iterations with 0.9 relaxation and four sweeps per level.
    #[serde(alias = "accurate", alias = "high")]
    Quality,
}

impl DomainProjection {
    /// Every preset, in menu order.
    pub const ALL: [Self; 3] = [Self::Fast, Self::Balanced, Self::Quality];

    /// The word shown in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::Fast => "Fast",
            Self::Balanced => "Balanced",
            Self::Quality => "Quality",
        }
    }

    /// The lowercase name written to files and accepted by the CLI.
    pub fn key(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Balanced => "balanced",
            Self::Quality => "quality",
        }
    }

    /// Parses the fast/balanced/quality names and their draft/normal/high
    /// and accurate aliases.
    pub fn parse(text: &str) -> Option<Self> {
        match ProjectionPreset::parse(text)? {
            ProjectionPreset::Draft => Some(Self::Fast),
            ProjectionPreset::Normal => Some(Self::Balanced),
            ProjectionPreset::High => Some(Self::Quality),
        }
    }

    /// The core projection preset this maps to.
    pub fn preset(self) -> ProjectionPreset {
        match self {
            Self::Fast => ProjectionPreset::Draft,
            Self::Balanced => ProjectionPreset::Normal,
            Self::Quality => ProjectionPreset::High,
        }
    }

    /// The domain preset for a core preset.
    pub fn from_preset(preset: ProjectionPreset) -> Self {
        match preset {
            ProjectionPreset::Draft => Self::Fast,
            ProjectionPreset::Normal => Self::Balanced,
            ProjectionPreset::High => Self::Quality,
        }
    }
}

/// The advection scheme of one domain.
pub type DomainAdvection = AdvectionScheme;

/// One simulation domain of the Simulation node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SimDomain {
    /// Name shown in the Domains list.
    pub name: String,
    /// Cells along one axis of the domain grid.
    pub resolution: u32,
    /// Edge of one domain cell in metres. Zero or less is derived from the
    /// resolution.
    pub voxel_size: f32,
    /// Minimum corner of the domain box, in normalised scene space.
    pub bounds_min: [f32; 3],
    /// Maximum corner of the domain box, in normalised scene space.
    pub bounds_max: [f32; 3],
    /// Multiplier on the node's time step.
    pub step_scale: f32,
    /// Substeps per frame for this domain.
    pub substeps: u32,
    /// Projection quality preset.
    pub projection: DomainProjection,
    /// False when the domain is skipped.
    pub enabled: bool,
    /// Blend mode against the previous domains.
    pub blend: DomainBlend,
    /// Turbulence and ignition seed; zero uses the node's seed.
    pub seed: u32,
    /// Pressure iteration count, 1 to 128. The preset sets the starting
    /// value; the user's edit is kept for this domain alone. Old files
    /// without this field use the preset count.
    #[serde(default)]
    pub pressure_iterations: u32,
    /// Projection relaxation, 0.1 to 1.0. Zero in an old file uses the
    /// preset relaxation.
    #[serde(default)]
    pub projection_relax: f32,
    /// Advection scheme; absent in old files and then Semi-Lagrangian.
    #[serde(default)]
    pub advection: DomainAdvection,
    /// Sub-grid curl-noise strength, 0 to 2.
    #[serde(default)]
    pub subgrid_strength: f32,
    /// Sub-grid curl-noise wavelength, in cells, 0.1 to 4.
    #[serde(default)]
    pub subgrid_scale: f32,
    /// Sub-grid curl-noise octaves, 1 to 4.
    #[serde(default)]
    pub subgrid_octaves: u32,
}

impl Default for SimDomain {
    fn default() -> Self {
        Self::main(128, 2, None).with_name("Main")
    }
}

impl SimDomain {
    /// The single domain an old project loads with, copied from the node's
    /// grid resolution, substeps and projection preset.
    pub fn main(resolution: u32, substeps: u32, projection: Option<ProjectionPreset>) -> Self {
        let resolution = resolution.clamp(8, 256);
        Self {
            name: "Main".to_string(),
            resolution,
            voxel_size: 2.16 / resolution as f32,
            bounds_min: [0.0; 3],
            bounds_max: [1.0; 3],
            step_scale: 1.0,
            substeps: substeps.clamp(1, 16),
            projection: projection
                .map_or(DomainProjection::Balanced, DomainProjection::from_preset),
            enabled: true,
            blend: DomainBlend::Replace,
            seed: 0,
            pressure_iterations: projection.map_or(20, |preset| preset.iterations()),
            projection_relax: projection.map_or(1.0, |preset| preset.relax()),
            advection: DomainAdvection::SemiLagrangian,
            subgrid_strength: 0.0,
            subgrid_scale: 4.0,
            subgrid_octaves: 1,
        }
    }

    /// Applies a projection preset as the starting point: its iteration
    /// count and relaxation. Later edits to the iteration count stay.
    pub fn set_projection(&mut self, preset: ProjectionPreset) {
        self.projection = DomainProjection::from_preset(preset);
        self.pressure_iterations = preset.iterations();
        self.projection_relax = preset.relax();
    }

    /// The preset the domain's iteration count and relaxation name, if any.
    pub fn projection_preset(&self) -> Option<ProjectionPreset> {
        let iterations = if self.pressure_iterations == 0 {
            self.projection.preset().iterations()
        } else {
            self.pressure_iterations
        };
        let relax = if self.projection_relax == 0.0 {
            self.projection.preset().relax()
        } else {
            self.projection_relax
        };
        ProjectionPreset::from_settings(iterations, relax)
    }

    /// The same domain with another name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Clamps every field to a value the solver and the panel accept.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            self.name = "Domain".to_string();
        }
        self.resolution = self.resolution.clamp(8, 256);
        if !self.voxel_size.is_finite() || self.voxel_size <= 0.0 {
            self.voxel_size = 2.16 / self.resolution as f32;
        }
        self.voxel_size = self.voxel_size.clamp(1.0e-4, 10.0);
        for axis in 0..3 {
            if !self.bounds_min[axis].is_finite() {
                self.bounds_min[axis] = 0.0;
            }
            if !self.bounds_max[axis].is_finite() {
                self.bounds_max[axis] = 1.0;
            }
            if self.bounds_max[axis] <= self.bounds_min[axis] {
                self.bounds_max[axis] = self.bounds_min[axis] + 1.0e-3;
            }
        }
        if !self.step_scale.is_finite() {
            self.step_scale = 1.0;
        }
        self.step_scale = self.step_scale.clamp(0.05, 8.0);
        self.substeps = self.substeps.clamp(1, 16);
        self.pressure_iterations =
            openember_core::clamp_pressure_iterations(if self.pressure_iterations == 0 {
                self.projection.preset().iterations()
            } else {
                self.pressure_iterations
            });
        self.projection_relax = if self.projection_relax.is_finite() && self.projection_relax >= 0.1
        {
            self.projection_relax.clamp(0.1, 1.0)
        } else {
            self.projection.preset().relax()
        };
        self.subgrid_strength = if self.subgrid_strength.is_finite() {
            self.subgrid_strength.clamp(0.0, 2.0)
        } else {
            0.0
        };
        self.subgrid_scale = if self.subgrid_scale.is_finite() && self.subgrid_scale > 0.0 {
            self.subgrid_scale.clamp(0.1, 4.0)
        } else {
            4.0
        };
        self.subgrid_octaves = self.subgrid_octaves.clamp(1, 4);
        self
    }

    /// The runtime configuration for this domain.
    pub fn config(&self, fallback_seed: u32) -> DomainConfig {
        let domain = self.clone().normalized();
        DomainConfig {
            name: domain.name,
            resolution: domain.resolution,
            voxel_size: domain.voxel_size,
            bounds_min: domain.bounds_min,
            bounds_max: domain.bounds_max,
            step_scale: domain.step_scale,
            substeps: domain.substeps,
            projection: domain.projection.preset(),
            pressure_iterations: domain.pressure_iterations,
            projection_relax: domain.projection_relax,
            advection: domain.advection,
            subgrid_strength: domain.subgrid_strength,
            subgrid_scale: domain.subgrid_scale,
            subgrid_octaves: domain.subgrid_octaves,
            enabled: domain.enabled,
            blend: domain.blend,
            seed: if domain.seed == 0 {
                fallback_seed
            } else {
                domain.seed
            },
        }
    }

    /// One line for the CLI list.
    pub fn summary(&self) -> String {
        format!(
            "{} {}³ {:.4} m/cell scale {:.2} {} substeps {} {} iters {} relax {:.2} {} subgrid {:.2}@{:.2}x{} blend={} seed={}",
            self.name,
            self.resolution,
            self.voxel_size,
            self.step_scale,
            self.substeps,
            self.projection.label(),
            self.pressure_iterations,
            self.projection_relax,
            self.advection.key(),
            self.subgrid_strength,
            self.subgrid_scale,
            self.subgrid_octaves,
            if self.enabled { "on" } else { "off" },
            self.blend.key(),
            self.seed
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_domain_is_a_full_cube_main_domain() {
        let domain = SimDomain::default();
        assert_eq!(domain.name, "Main");
        assert_eq!(domain.resolution, 128);
        assert_eq!(domain.bounds_min, [0.0; 3]);
        assert_eq!(domain.bounds_max, [1.0; 3]);
        assert!(domain.enabled);
        assert_eq!(domain.blend, DomainBlend::Replace);
    }

    #[test]
    fn blend_and_projection_names_round_trip() {
        for blend in DomainBlend::ALL {
            assert_eq!(DomainBlend::parse(blend.key()), Some(blend));
        }
        for projection in DomainProjection::ALL {
            assert_eq!(DomainProjection::parse(projection.key()), Some(projection));
        }
    }
}
