//! The egui interface for OpenEmber.
//!
//! Every control writes the real [`SimParams`] or render value that the app
//! passes to the solver and the renderer. `show` also owns the transport state,
//! the resolution presets and the camera view.

pub mod details;
pub mod fonts;
pub mod icons;
mod icons_data;
pub mod meridian;
pub mod spectrum;
pub mod spectrum_tokens;
pub mod theme;
pub mod theme_style;

use std::ops::RangeInclusive;

use egui::{Rect, Sense, Ui};
use openember_core::{Grid, ProjectionPreset, SimParams};

/// Width of the side panel in logical points.
pub const PANEL_WIDTH: f32 = 300.0;
/// Physical width of the simulation box in metres, at every resolution.
pub const DOMAIN_SIZE: f32 = 2.16;
/// Bytes one cell of a grid costs on the GPU.
///
/// The solver holds two copies of the velocity (three `f32` a cell) and of the
/// scalars (density, temperature, fuel and age), the curl and its magnitude,
/// the noise, the divergence, the pressure fields of every multigrid level, and
/// the three `R32Float` textures the renderer shows.
///
/// This is the figure the solver measured on the device at 128³ (see
/// `crates/openember-gpu/tests/memory.rs`). The app overrides it with its own
/// solver's count when it has one, so the list follows the build that runs.
pub const GRID_BYTES_PER_CELL: f64 = 88.0;

/// Bytes in words, such as `"512 MB"` or `"3.0 GB"`.
pub fn memory_text(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    if bytes >= GIB {
        format!("{:.1} GB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.0} KB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// The quality levels: label, cells on the longest axis, substeps, cost line.
///
/// The two numbers are what the Simulation node stores; a level is only the
/// shorthand the row offers.
pub const QUALITY_LEVELS: [(&str, u32, u32, &str); 4] = [
    ("Low", 48, 1, "Low: fastest, softest detail"),
    ("Medium", 64, 2, "Medium: balanced, twice the work of Low"),
    ("High", 96, 2, "High: crisper plumes, four times Low"),
    ("Ultra", 128, 4, "Ultra: slowest, finest detail"),
];

/// The grid presets, cheapest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// 32^3 cells.
    Draft,
    /// 48^3 cells.
    Small,
    /// 64^3 cells.
    Preview,
    /// 96^3 cells.
    Large,
    /// 128^3 cells.
    Final,
    /// 256^3 cells.
    Double,
    /// 512^3 cells.
    Quad,
    /// 768^3 cells.
    Heavy,
    /// 1024^3 cells.
    Max,
}

impl Resolution {
    /// Every preset in menu order.
    pub const ALL: [Self; 9] = [
        Self::Draft,
        Self::Small,
        Self::Preview,
        Self::Large,
        Self::Final,
        Self::Double,
        Self::Quad,
        Self::Heavy,
        Self::Max,
    ];

    /// Cells along one axis.
    pub fn size(self) -> u32 {
        match self {
            Self::Draft => 32,
            Self::Small => 48,
            Self::Preview => 64,
            Self::Large => 96,
            Self::Final => 128,
            Self::Double => 256,
            Self::Quad => 512,
            Self::Heavy => 768,
            Self::Max => 1024,
        }
    }

    /// Short name for the menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Small => "Small",
            Self::Preview => "Preview",
            Self::Large => "Large",
            Self::Final => "Final",
            Self::Double => "Double",
            Self::Quad => "Huge",
            Self::Heavy => "Colossal",
            Self::Max => "Max",
        }
    }

    /// The preset with this many cells on one axis, if any.
    pub fn of_size(size: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.size() == size)
    }

    /// Total number of cells.
    pub fn cells(self) -> u64 {
        let n = self.size() as u64;
        n * n * n
    }

    /// The GPU memory a grid of this size needs, in bytes.
    ///
    /// A grid holds six `f32` fields a cell, so it costs
    /// [`GRID_BYTES_PER_CELL`] a cell. The solver cuts a grid that large into
    /// slabs, so this is the total and not the size of one buffer.
    pub fn memory_bytes(self) -> u64 {
        self.memory_bytes_at(GRID_BYTES_PER_CELL)
    }

    /// The same at a measured cost a cell, such as the one the solver reports.
    pub fn memory_bytes_at(self, bytes_per_cell: f64) -> u64 {
        let per_cell = if bytes_per_cell > 0.0 {
            bytes_per_cell
        } else {
            GRID_BYTES_PER_CELL
        };
        (self.cells() as f64 * per_cell) as u64
    }

    /// The same in words at a measured cost a cell.
    pub fn memory_text_at(self, bytes_per_cell: f64) -> String {
        memory_text(self.memory_bytes_at(bytes_per_cell))
    }

    /// The same in words, such as `"3.0 GB"`.
    pub fn memory_text(self) -> String {
        memory_text(self.memory_bytes())
    }

    /// Cell edge in metres, chosen so the box keeps the same physical size.
    pub fn cell_size(self) -> f32 {
        DOMAIN_SIZE / self.size() as f32
    }

    /// The grid for this preset.
    pub fn grid(self) -> Grid {
        Grid {
            size: [self.size(); 3],
            cell_size: self.cell_size(),
        }
    }
}

/// The four preset scenes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenePreset {
    /// Three small smoke holes in a ring at the bottom centre.
    Plume,
    /// A strong burst that becomes a shrinking fire.
    Explosion,
    /// A small steady flame with a thin smoke thread.
    Candle,
    /// A wide grey plume from a side wall opening.
    Chimney,
}

/// One frame of burner injection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourceFrame {
    /// Temperature added at the holes.
    pub heat: f32,
    /// Noise strength.
    pub noise: f32,
    /// Hole radius in metres.
    pub radius: f32,
    /// Origin offset from the box centre in metres.
    pub origin: [f32; 3],
    /// 0 for an upward source, 1 for a source from the left wall.
    pub axis: u32,
}

impl ScenePreset {
    /// Every preset in menu order.
    pub const ALL: [Self; 4] = [Self::Plume, Self::Explosion, Self::Candle, Self::Chimney];

    /// Name shown in the menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::Plume => "Plume",
            Self::Explosion => "Explosion in a box",
            Self::Candle => "Candle",
            Self::Chimney => "Chimney",
        }
    }

    /// Name of the matching scene file and menu entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::Plume => "plume",
            Self::Explosion => "explosion",
            Self::Candle => "candle",
            Self::Chimney => "chimney",
        }
    }

    /// A second, smoke-only source above the candle flame.
    pub fn extra_source(self, _frame: u64) -> Option<SourceFrame> {
        match self {
            Self::Candle => Some(SourceFrame {
                heat: 0.15,
                noise: 0.05,
                radius: 0.025,
                origin: [0.0, -0.25, 0.0],
                axis: 0,
            }),
            _ => None,
        }
    }

    /// Burner values for a frame. The explosion is strong for eight frames,
    /// then its heat and radius shrink to a small burning remnant.
    pub fn source(self, frame: u64) -> SourceFrame {
        match self {
            Self::Plume => SourceFrame {
                heat: 0.5,
                noise: 0.65,
                radius: 0.07,
                origin: [0.0, -1.05, 0.0],
                axis: 0,
            },
            Self::Explosion => {
                if frame < 8 {
                    SourceFrame {
                        heat: 5.0,
                        noise: 1.25,
                        radius: 0.13,
                        origin: [0.0; 3],
                        axis: 0,
                    }
                } else {
                    let t = ((frame - 8) as f32 / 40.0).clamp(0.0, 1.0);
                    SourceFrame {
                        heat: 3.0 - 1.8 * t,
                        noise: 1.0 - 0.6 * t,
                        radius: 0.10 - 0.06 * t,
                        origin: [0.0; 3],
                        axis: 0,
                    }
                }
            }
            Self::Candle => SourceFrame {
                heat: 1.8,
                noise: 0.05,
                radius: 0.10,
                origin: [0.0, -0.62, 0.0],
                axis: 0,
            },
            Self::Chimney => SourceFrame {
                heat: 1.6,
                noise: 0.20,
                radius: 0.10,
                origin: [-0.72, -0.70, 0.0],
                axis: 1,
            },
        }
    }

    /// Real simulation values for this scene.
    pub fn params(self) -> SimParams {
        let base = SimParams::default();
        match self {
            Self::Plume => SimParams {
                // Two substeps apply the buoyancy force and move the density
                // inside one solver step, so a panel drag shows in one frame.
                substeps: 2,
                max_substeps: 2,
                buoyancy: 1.6,
                vorticity: 1.5,
                cooling: 0.7,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 0.29,
                pressure_iterations: 16,
                burner_holes: 3,
                burner_spacing: 0.18,
                confinement: 1.5,
                ..base
            },
            Self::Explosion => SimParams {
                substeps: 2,
                max_substeps: 2,
                buoyancy: 0.4,
                vorticity: 3.5,
                cooling: 0.2,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 5.0,
                velocity_damping: 0.9,
                pressure_iterations: 24,
                burner_holes: 12,
                burner_spacing: 0.12,
                confinement: 3.5,
                ..base
            },
            Self::Candle => SimParams {
                substeps: 2,
                max_substeps: 2,
                buoyancy: 0.015,
                vorticity: 1.2,
                cooling: 1.0,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 0.05,
                velocity_damping: 4.0,
                pressure_iterations: 20,
                burner_holes: 1,
                burner_spacing: 0.10,
                confinement: 0.5,
                turbulence_seed: 7,
                ..base
            },
            Self::Chimney => SimParams {
                substeps: 2,
                max_substeps: 2,
                buoyancy: 2.0,
                vorticity: 1.5,
                cooling: 0.10,
                density_dissipation: 0.0,
                wind: [0.15, 0.0, -0.10],
                gravity: [0.0, 0.0, 0.0],
                turbulence: 1.0,
                velocity_damping: 0.1,
                pressure_iterations: 18,
                burner_holes: 1,
                burner_spacing: 0.50,
                confinement: 1.2,
                turbulence_seed: 12345,
                ..base
            },
        }
    }

    /// Real render values for this scene.
    pub fn render(self) -> RenderKnobs {
        match self {
            Self::Plume => RenderKnobs {
                exposure: 2.4,
                white_point: 6.0,
                bloom: 0.12,
                bloom_threshold: 1.0,
                smoke_sigma: 7.5,
                emission: 0.0,
                fire_threshold: 2.0,
                detail: 1.0,
                iso_threshold: 0.35,
                render_resolution: 256,
            },
            Self::Explosion => RenderKnobs {
                exposure: 1.8,
                white_point: 6.0,
                bloom: 0.18,
                bloom_threshold: 0.8,
                smoke_sigma: 5.0,
                emission: 1.0,
                fire_threshold: 0.8,
                detail: 1.0,
                iso_threshold: 0.35,
                render_resolution: 256,
            },
            Self::Candle => RenderKnobs {
                exposure: 2.0,
                white_point: 6.0,
                bloom: 0.25,
                bloom_threshold: 0.6,
                smoke_sigma: 8.0,
                emission: 2.2,
                fire_threshold: 0.4,
                detail: 1.0,
                iso_threshold: 0.35,
                render_resolution: 256,
            },
            Self::Chimney => RenderKnobs {
                exposure: 2.0,
                white_point: 6.0,
                bloom: 0.10,
                bloom_threshold: 1.0,
                smoke_sigma: 5.5,
                emission: 0.0,
                fire_threshold: 2.0,
                detail: 1.0,
                iso_threshold: 0.35,
                render_resolution: 256,
            },
        }
    }
}

/// Render values the panel owns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderKnobs {
    /// Exposure in stops before tone mapping.
    pub exposure: f32,
    /// Input value that maps to white.
    pub white_point: f32,
    /// Bloom strength added before tone mapping.
    pub bloom: f32,
    /// Luminance above which bloom starts.
    pub bloom_threshold: f32,
    /// Extinction per unit of density per metre.
    pub smoke_sigma: f32,
    /// Blackbody emission multiplier.
    pub emission: f32,
    /// Temperature at which emission starts.
    pub fire_threshold: f32,
    /// Multiplier on primary raymarch steps.
    pub detail: f32,
    /// Density threshold of the isosurface pass, 0 to 1.
    pub iso_threshold: f32,
    /// Cells along one axis for a headless render. The live viewport keeps its
    /// own tier, so a 256³ preset still previews at 128³.
    pub render_resolution: u32,
}

impl Default for RenderKnobs {
    fn default() -> Self {
        ScenePreset::Plume.render()
    }
}

/// The render settings of the EmberGen parity pass: shadows, scattering, the
/// emission ramp and the tone curve. Every field starts at the value 0.11.0
/// drew with, so a project made before these rows existed renders as it did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderExtras {
    /// True runs the light march, so the smoke casts shadows.
    pub shadows: bool,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_strength: f32,
    /// Direction of the key light around the up axis, in degrees.
    pub light_azimuth: f32,
    /// Angle of the key light above the ground, in degrees.
    pub light_elevation: f32,
    /// True lets the smoke shadow the smoke.
    pub self_shadow: bool,
    /// How dark the self shadow goes, 1 keeps the full shadow.
    pub self_shadow_strength: f32,
    /// Extra absorption per metre on the light march, 0 keeps the density term.
    pub smoke_absorption: f32,
    /// True lets the smoke scatter the key light.
    pub scattering: bool,
    /// Multiplier on the scattered light.
    pub scatter_amount: f32,
    /// Steps of the short light march, 0 picks them from the quality setting.
    pub shadow_steps: u32,
    /// True colours the emission with [`RenderExtras::emission_ramp`].
    pub emission_ramp_on: bool,
    /// 0 maps the ramp from temperature, 1 from density.
    pub emission_source: u32,
    /// Emission control points as `[r, g, b, position]`, position 0 to 1.
    pub emission_ramp: [[f32; 4]; 4],
    /// 0 is the ACES fit, 1 the filmic curve.
    pub tonemap: u32,
    /// Display gamma after the tone curve.
    pub gamma: f32,
    pub vibrance: f32,
    pub brightness: f32,
    pub saturation: f32,
    pub swizzle: u32,
    pub vignette_width: f32,
    pub vignette_offset: f32,
    pub vignette_roundness: f32,
    pub vignette_intensity: f32,
    pub dithering: f32,
    pub style: u32,
    pub pixel_size: f32,
    pub quantize_levels: f32,
    pub bloom_radius: f32,
    pub alpha_blend: u32,
    pub emissive_alpha: u32,
    pub invert_alpha: bool,
    pub shapes_rendering: u32,
    pub shapes_masking: f32,
    pub invert_shapes_alpha: bool,
    pub volume_occlude_particles: bool,
    pub particles_occlude_volume: bool,
    pub render_volume: bool,
    pub render_particles: bool,
    pub smoke_range_min: f32,
    pub smoke_range_max: f32,
    pub flames_range_min: f32,
    pub flames_range_max: f32,
    pub temperature_range_min: f32,
    pub temperature_range_max: f32,
    pub depth_min: f32,
    pub depth_max: f32,
    pub mv_outer_blur: f32,
    pub mv_inner_blur: f32,
    pub volumetric_shadow_intensity: f32,
    pub shapes_shadow_intensity: f32,
    pub shadow_density_clamp: f32,
    pub smoke_shadow_density: f32,
    pub smoke_shadow_intensity: f32,
    pub flames_contribution: f32,
    pub scattering_radius: f32,
    pub scattering_occlusion: f32,
    pub shadow_softness: f32,
    pub cloud_powder: f32,
    pub ao_active: bool,
    pub ao_intensity: f32,
    pub ao_radius: f32,
    pub ao_direct_scale: f32,
    pub ao_direct_max: f32,
    pub ao_emissive_scale: f32,
    pub ao_emissive_max: f32,
    pub ao_tint: [f32; 3],
    pub render_flames: bool,
    pub flames_remap_min: f32,
    pub flames_remap_max: f32,
    pub flames_remap_ramp: f32,
    pub flames_remap_clamp: bool,
    pub shaping_flames: f32,
    pub shaping_density: f32,
    pub flames_coloring: bool,
    pub flames_colour: [f32; 3],
    pub flames_translucent: bool,
    pub flames_translucent_level: f32,
    pub flames_translucent_width: f32,
    pub flames_min_limit: f32,
    pub flames_density_scale: f32,
    pub flames_opacity: f32,
    pub render_smoke: bool,
    pub smoke_remap_temperature: bool,
    pub smoke_remap_min: f32,
    pub smoke_remap_max: f32,
    pub smoke_remap_ramp: f32,
    pub smoke_coloring: bool,
    pub smoke_colour: [f32; 3],
    pub smoke_min_limit: f32,
    pub smoke_density_clamp: f32,
    pub smoke_density_scale: f32,
    pub render_fuel: bool,
    pub fuel_min_limit: f32,
    pub fuel_density_scale: f32,
    pub fuel_color: [f32; 3],
    pub fuel_range_min: f32,
    pub fuel_range_max: f32,
    pub motion_blur: f32,
}

impl Default for RenderExtras {
    fn default() -> Self {
        let d = openember_render::LookSettings::default();
        Self {
            shadows: true,
            shadow_strength: 1.0,
            light_azimuth: Self::DEFAULT_AZIMUTH,
            light_elevation: Self::DEFAULT_ELEVATION,
            self_shadow: true,
            self_shadow_strength: 1.0,
            smoke_absorption: 0.0,
            scattering: true,
            scatter_amount: 1.0,
            shadow_steps: 0,
            emission_ramp_on: false,
            emission_source: 0,
            emission_ramp: openember_render::emission_stops(),
            tonemap: 0,
            gamma: 2.2,
            vibrance: d.vibrance,
            brightness: d.brightness,
            saturation: d.saturation,
            swizzle: d.swizzle,
            vignette_width: d.vignette_width,
            vignette_offset: d.vignette_offset,
            vignette_roundness: d.vignette_roundness,
            vignette_intensity: d.vignette_intensity,
            dithering: d.dithering,
            style: d.style,
            pixel_size: d.pixel_size,
            quantize_levels: d.quantize_levels,
            bloom_radius: d.bloom_radius,
            alpha_blend: d.alpha_blend,
            emissive_alpha: d.emissive_alpha,
            invert_alpha: d.invert_alpha > 0,
            shapes_rendering: d.shapes_rendering,
            shapes_masking: d.shapes_masking,
            invert_shapes_alpha: d.invert_shapes_alpha > 0,
            volume_occlude_particles: d.volume_occlude_particles > 0,
            particles_occlude_volume: d.particles_occlude_volume > 0,
            render_volume: d.render_volume > 0,
            render_particles: d.render_particles > 0,
            smoke_range_min: d.smoke_range_min,
            smoke_range_max: d.smoke_range_max,
            flames_range_min: d.flames_range_min,
            flames_range_max: d.flames_range_max,
            temperature_range_min: d.temperature_range_min,
            temperature_range_max: d.temperature_range_max,
            depth_min: d.depth_min,
            depth_max: d.depth_max,
            mv_outer_blur: d.mv_outer_blur,
            mv_inner_blur: d.mv_inner_blur,
            volumetric_shadow_intensity: d.volumetric_shadow_intensity,
            shapes_shadow_intensity: d.shapes_shadow_intensity,
            shadow_density_clamp: d.shadow_density_clamp,
            smoke_shadow_density: d.smoke_shadow_density,
            smoke_shadow_intensity: d.smoke_shadow_intensity,
            flames_contribution: d.flames_contribution,
            scattering_radius: d.scattering_radius,
            scattering_occlusion: d.scattering_occlusion,
            shadow_softness: d.shadow_softness,
            cloud_powder: d.cloud_powder,
            ao_active: d.ao_active > 0,
            ao_intensity: d.ao_intensity,
            ao_radius: d.ao_radius,
            ao_direct_scale: d.ao_direct_scale,
            ao_direct_max: d.ao_direct_max,
            ao_emissive_scale: d.ao_emissive_scale,
            ao_emissive_max: d.ao_emissive_max,
            ao_tint: d.ao_tint,
            render_flames: d.render_flames > 0,
            flames_remap_min: d.flames_remap_min,
            flames_remap_max: d.flames_remap_max,
            flames_remap_ramp: d.flames_remap_ramp,
            flames_remap_clamp: d.flames_remap_clamp > 0,
            shaping_flames: d.shaping_flames,
            shaping_density: d.shaping_density,
            flames_coloring: d.flames_coloring > 0,
            flames_colour: d.flames_colour,
            flames_translucent: d.flames_translucent > 0,
            flames_translucent_level: d.flames_translucent_level,
            flames_translucent_width: d.flames_translucent_width,
            flames_min_limit: d.flames_min_limit,
            flames_density_scale: d.flames_density_scale,
            flames_opacity: d.flames_opacity,
            render_smoke: d.render_smoke > 0,
            smoke_remap_temperature: d.smoke_remap_temperature > 0,
            smoke_remap_min: d.smoke_remap_min,
            smoke_remap_max: d.smoke_remap_max,
            smoke_remap_ramp: d.smoke_remap_ramp,
            smoke_coloring: d.smoke_coloring > 0,
            smoke_colour: d.smoke_colour,
            smoke_min_limit: d.smoke_min_limit,
            smoke_density_clamp: d.smoke_density_clamp,
            smoke_density_scale: d.smoke_density_scale,
            render_fuel: d.render_fuel > 0,
            fuel_min_limit: d.fuel_min_limit,
            fuel_density_scale: d.fuel_density_scale,
            fuel_color: d.fuel_color,
            fuel_range_min: d.fuel_range_min,
            fuel_range_max: d.fuel_range_max,
            motion_blur: d.motion_blur,
        }
    }
}

impl RenderExtras {
    /// Azimuth of the key light the look ships with, in degrees.
    pub const DEFAULT_AZIMUTH: f32 = -52.0;
    /// Elevation of the key light the look ships with, in degrees.
    pub const DEFAULT_ELEVATION: f32 = 55.0;

    /// The rows that read back from a loaded look, so a project opens with its
    /// own settings on the panel.
    pub fn of(look: &openember_render::LookSettings) -> Self {
        Self {
            shadows: look.shadows_on > 0,
            shadow_strength: look.shadow_strength,
            self_shadow: look.self_shadow > 0,
            self_shadow_strength: look.self_shadow_strength,
            smoke_absorption: look.smoke_absorption,
            scattering: look.scatter_on > 0,
            scatter_amount: look.scatter_amount,
            shadow_steps: look.light_steps,
            emission_ramp_on: look.emission_ramp_on > 0,
            emission_source: look.emission_source,
            emission_ramp: look.emission_ramp,
            tonemap: look.tonemap,
            gamma: look.gamma,
            light_azimuth: Self::DEFAULT_AZIMUTH,
            light_elevation: Self::DEFAULT_ELEVATION,
            vibrance: look.vibrance,
            brightness: look.brightness,
            saturation: look.saturation,
            swizzle: look.swizzle,
            vignette_width: look.vignette_width,
            vignette_offset: look.vignette_offset,
            vignette_roundness: look.vignette_roundness,
            vignette_intensity: look.vignette_intensity,
            dithering: look.dithering,
            style: look.style,
            pixel_size: look.pixel_size,
            quantize_levels: look.quantize_levels,
            bloom_radius: look.bloom_radius,
            alpha_blend: look.alpha_blend,
            emissive_alpha: look.emissive_alpha,
            invert_alpha: look.invert_alpha > 0,
            shapes_rendering: look.shapes_rendering,
            shapes_masking: look.shapes_masking,
            invert_shapes_alpha: look.invert_shapes_alpha > 0,
            volume_occlude_particles: look.volume_occlude_particles > 0,
            particles_occlude_volume: look.particles_occlude_volume > 0,
            render_volume: look.render_volume > 0,
            render_particles: look.render_particles > 0,
            smoke_range_min: look.smoke_range_min,
            smoke_range_max: look.smoke_range_max,
            flames_range_min: look.flames_range_min,
            flames_range_max: look.flames_range_max,
            temperature_range_min: look.temperature_range_min,
            temperature_range_max: look.temperature_range_max,
            depth_min: look.depth_min,
            depth_max: look.depth_max,
            mv_outer_blur: look.mv_outer_blur,
            mv_inner_blur: look.mv_inner_blur,
            volumetric_shadow_intensity: look.volumetric_shadow_intensity,
            shapes_shadow_intensity: look.shapes_shadow_intensity,
            shadow_density_clamp: look.shadow_density_clamp,
            smoke_shadow_density: look.smoke_shadow_density,
            smoke_shadow_intensity: look.smoke_shadow_intensity,
            flames_contribution: look.flames_contribution,
            scattering_radius: look.scattering_radius,
            scattering_occlusion: look.scattering_occlusion,
            shadow_softness: look.shadow_softness,
            cloud_powder: look.cloud_powder,
            ao_active: look.ao_active > 0,
            ao_intensity: look.ao_intensity,
            ao_radius: look.ao_radius,
            ao_direct_scale: look.ao_direct_scale,
            ao_direct_max: look.ao_direct_max,
            ao_emissive_scale: look.ao_emissive_scale,
            ao_emissive_max: look.ao_emissive_max,
            ao_tint: look.ao_tint,
            render_flames: look.render_flames > 0,
            flames_remap_min: look.flames_remap_min,
            flames_remap_max: look.flames_remap_max,
            flames_remap_ramp: look.flames_remap_ramp,
            flames_remap_clamp: look.flames_remap_clamp > 0,
            shaping_flames: look.shaping_flames,
            shaping_density: look.shaping_density,
            flames_coloring: look.flames_coloring > 0,
            flames_colour: look.flames_colour,
            flames_translucent: look.flames_translucent > 0,
            flames_translucent_level: look.flames_translucent_level,
            flames_translucent_width: look.flames_translucent_width,
            flames_min_limit: look.flames_min_limit,
            flames_density_scale: look.flames_density_scale,
            flames_opacity: look.flames_opacity,
            render_smoke: look.render_smoke > 0,
            smoke_remap_temperature: look.smoke_remap_temperature > 0,
            smoke_remap_min: look.smoke_remap_min,
            smoke_remap_max: look.smoke_remap_max,
            smoke_remap_ramp: look.smoke_remap_ramp,
            smoke_coloring: look.smoke_coloring > 0,
            smoke_colour: look.smoke_colour,
            smoke_min_limit: look.smoke_min_limit,
            smoke_density_clamp: look.smoke_density_clamp,
            smoke_density_scale: look.smoke_density_scale,
            render_fuel: look.render_fuel > 0,
            fuel_min_limit: look.fuel_min_limit,
            fuel_density_scale: look.fuel_density_scale,
            fuel_color: look.fuel_color,
            fuel_range_min: look.fuel_range_min,
            fuel_range_max: look.fuel_range_max,
            motion_blur: look.motion_blur,
        }
    }

    /// Copies every value into the look the viewport draws.
    pub fn apply(&self, look: &mut openember_render::LookSettings) {
        look.shadows_on = u32::from(u8::from(self.shadows));
        look.shadow_strength = self.shadow_strength;
        look.self_shadow = u32::from(u8::from(self.self_shadow));
        look.self_shadow_strength = self.self_shadow_strength;
        look.smoke_absorption = self.smoke_absorption;
        look.scatter_on = u32::from(u8::from(self.scattering));
        look.scatter_amount = self.scatter_amount;
        look.light_steps = self.shadow_steps;
        look.emission_ramp_on = u32::from(u8::from(self.emission_ramp_on));
        look.emission_source = self.emission_source;
        look.emission_ramp = self.emission_ramp;
        look.tonemap = self.tonemap;
        look.gamma = self.gamma;
        look.vibrance = self.vibrance;
        look.brightness = self.brightness;
        look.saturation = self.saturation;
        look.swizzle = self.swizzle;
        look.vignette_width = self.vignette_width;
        look.vignette_offset = self.vignette_offset;
        look.vignette_roundness = self.vignette_roundness;
        look.vignette_intensity = self.vignette_intensity;
        look.dithering = self.dithering;
        look.style = self.style;
        look.pixel_size = self.pixel_size;
        look.quantize_levels = self.quantize_levels;
        look.bloom_radius = self.bloom_radius;
        look.alpha_blend = self.alpha_blend;
        look.emissive_alpha = self.emissive_alpha;
        look.invert_alpha = u32::from(u8::from(self.invert_alpha));
        look.shapes_rendering = self.shapes_rendering;
        look.shapes_masking = self.shapes_masking;
        look.invert_shapes_alpha = u32::from(u8::from(self.invert_shapes_alpha));
        look.volume_occlude_particles = u32::from(u8::from(self.volume_occlude_particles));
        look.particles_occlude_volume = u32::from(u8::from(self.particles_occlude_volume));
        look.render_volume = u32::from(u8::from(self.render_volume));
        look.render_particles = u32::from(u8::from(self.render_particles));
        look.smoke_range_min = self.smoke_range_min;
        look.smoke_range_max = self.smoke_range_max;
        look.flames_range_min = self.flames_range_min;
        look.flames_range_max = self.flames_range_max;
        look.temperature_range_min = self.temperature_range_min;
        look.temperature_range_max = self.temperature_range_max;
        look.depth_min = self.depth_min;
        look.depth_max = self.depth_max;
        look.mv_outer_blur = self.mv_outer_blur;
        look.mv_inner_blur = self.mv_inner_blur;
        look.volumetric_shadow_intensity = self.volumetric_shadow_intensity;
        look.shapes_shadow_intensity = self.shapes_shadow_intensity;
        look.shadow_density_clamp = self.shadow_density_clamp;
        look.smoke_shadow_density = self.smoke_shadow_density;
        look.smoke_shadow_intensity = self.smoke_shadow_intensity;
        look.flames_contribution = self.flames_contribution;
        look.scattering_radius = self.scattering_radius;
        look.scattering_occlusion = self.scattering_occlusion;
        look.shadow_softness = self.shadow_softness;
        look.cloud_powder = self.cloud_powder;
        look.ao_active = u32::from(u8::from(self.ao_active));
        look.ao_intensity = self.ao_intensity;
        look.ao_radius = self.ao_radius;
        look.ao_direct_scale = self.ao_direct_scale;
        look.ao_direct_max = self.ao_direct_max;
        look.ao_emissive_scale = self.ao_emissive_scale;
        look.ao_emissive_max = self.ao_emissive_max;
        look.ao_tint = self.ao_tint;
        look.render_flames = u32::from(u8::from(self.render_flames));
        look.flames_remap_min = self.flames_remap_min;
        look.flames_remap_max = self.flames_remap_max;
        look.flames_remap_ramp = self.flames_remap_ramp;
        look.flames_remap_clamp = u32::from(u8::from(self.flames_remap_clamp));
        look.shaping_flames = self.shaping_flames;
        look.shaping_density = self.shaping_density;
        look.flames_coloring = u32::from(u8::from(self.flames_coloring));
        look.flames_colour = self.flames_colour;
        look.flames_translucent = u32::from(u8::from(self.flames_translucent));
        look.flames_translucent_level = self.flames_translucent_level;
        look.flames_translucent_width = self.flames_translucent_width;
        look.flames_min_limit = self.flames_min_limit;
        look.flames_density_scale = self.flames_density_scale;
        look.flames_opacity = self.flames_opacity;
        look.render_smoke = u32::from(u8::from(self.render_smoke));
        look.smoke_remap_temperature = u32::from(u8::from(self.smoke_remap_temperature));
        look.smoke_remap_min = self.smoke_remap_min;
        look.smoke_remap_max = self.smoke_remap_max;
        look.smoke_remap_ramp = self.smoke_remap_ramp;
        look.smoke_coloring = u32::from(u8::from(self.smoke_coloring));
        look.smoke_colour = self.smoke_colour;
        look.smoke_min_limit = self.smoke_min_limit;
        look.smoke_density_clamp = self.smoke_density_clamp;
        look.smoke_density_scale = self.smoke_density_scale;
        look.render_fuel = u32::from(u8::from(self.render_fuel));
        look.fuel_min_limit = self.fuel_min_limit;
        look.fuel_density_scale = self.fuel_density_scale;
        look.fuel_color = self.fuel_color;
        look.fuel_range_min = self.fuel_range_min;
        look.fuel_range_max = self.fuel_range_max;
        look.motion_blur = self.motion_blur;
        // The default angles are the key light the look already ships with, so
        // they are left alone and the direction stays bit for bit the same.
        if self.light_azimuth != Self::DEFAULT_AZIMUTH
            || self.light_elevation != Self::DEFAULT_ELEVATION
        {
            look.key_direction =
                openember_render::direction_from_angles(self.light_azimuth, self.light_elevation);
        }
    }
}

/// The tabs of the Shading node's parameter set, in EmberGen's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShadingTab {
    /// Lighting: shadows and the Lighting advanced rows.
    #[default]
    Lighting,
    /// Scattering: the scatter rows and the Scattering advanced rows.
    Scattering,
    /// AO (adv): the ambient occlusion rows.
    Ao,
    /// Emissive Masking: the emission ramp rows.
    EmissiveMasking,
    /// Flames: the flame rows and the temperature pass range.
    Flames,
    /// Smoke: the smoke rows and the smoke pass range.
    Smoke,
    /// Fuel: the fuel rows and the fuel pass range.
    Fuel,
    /// Rendering: the raymarch quality rows.
    Rendering,
}

impl ShadingTab {
    /// Every tab, in the order of the row.
    pub const ALL: [Self; 8] = [
        Self::Lighting,
        Self::Scattering,
        Self::Ao,
        Self::EmissiveMasking,
        Self::Flames,
        Self::Smoke,
        Self::Fuel,
        Self::Rendering,
    ];

    /// The name on the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Lighting => "Lighting",
            Self::Scattering => "Scattering",
            Self::Ao => "AO (adv)",
            Self::EmissiveMasking => "Emissive Masking",
            Self::Flames => "Flames",
            Self::Smoke => "Smoke",
            Self::Fuel => "Fuel",
            Self::Rendering => "Rendering",
        }
    }
}

/// The three alpha blending modes of the Render node, by saved value.
pub const ALPHA_BLEND_MODES: [&str; 3] = ["Opaque", "Alpha", "Straight Alpha"];

/// What the viewport shows when the Simulation node has domains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DomainView {
    /// The composite of every enabled domain in list order.
    #[default]
    Composite,
    /// One domain alone, by list index.
    Single(usize),
    /// Every domain as a bounding box.
    Boxes,
}

impl DomainView {
    /// A short name for the picker and the status line.
    pub fn label(self) -> String {
        match self {
            Self::Composite => "Composite".to_string(),
            Self::Single(index) => format!("Domain {}", index + 1),
            Self::Boxes => "Boxes".to_string(),
        }
    }
}

/// The state the panel edits and reads.
#[derive(Clone, Debug)]
pub struct UiState {
    /// Live solver values.
    pub sim: SimParams,
    /// Live render values.
    pub render: RenderKnobs,
    /// Shadows, scattering, the emission ramp and the tone curve.
    pub extras: RenderExtras,
    /// The picked tab of the Shading parameter panel.
    pub shading_tab: ShadingTab,
    /// The picked tab of the selected node in the Node Details panel.
    pub node_tab: usize,
    /// The graded look of the viewport. `LookSettings::legacy()` draws the old
    /// look.
    pub look: openember_render::LookSettings,
    /// Selected grid.
    pub resolution: Resolution,
    /// Selected scene.
    pub preset: ScenePreset,
    /// Name of the loaded graph document, shown instead of the preset name.
    pub scene_label: Option<String>,
    /// True while the simulation advances every frame.
    pub playing: bool,
    /// Steps taken since the scene was built.
    pub frame: u64,
    /// Simulated seconds since the scene was built.
    pub elapsed: f64,
    /// Camera yaw in radians.
    pub yaw: f32,
    /// Camera pitch in radians.
    pub pitch: f32,
    /// Camera distance multiplier.
    pub zoom: f32,
    /// Camera roll about the view axis, in radians.
    pub roll: f32,
    /// Lens focal length in millimetres.
    pub focal_length: f32,
    /// Lens aperture. Zero is a pinhole, so nothing is blurred.
    pub aperture: f32,
    /// True while the preview camera circles the volume.
    pub auto_orbit: bool,
    /// Multiplier on primary raymarch steps.
    pub detail: f32,
    /// Accumulated render samples while paused.
    pub samples: u32,
    /// Substeps the solver chose on the last step.
    pub substeps: u32,
    /// Mean solver step time over the last 30 steps, in milliseconds.
    pub step_ms: f32,
    /// Largest grid memory the device can hold, in bytes. Zero means unknown,
    /// so no size is called out as too large.
    pub gpu_budget: u64,
    /// The bytes a cell the solver measured on the device. Zero means the
    /// solver has not counted yet, so the list uses [`GRID_BYTES_PER_CELL`].
    pub bytes_per_cell: f64,
    /// Slowest of those steps, in milliseconds.
    pub max_step_ms: f32,
    /// Wall time of the last whole frame, in milliseconds.
    pub frame_ms: f32,
    /// Cells the solver visits per second at the current step time.
    pub cells_per_s: f32,
    /// Where the details tab starts scrolled, in points. Zero keeps it at the
    /// top; a capture sets it to bring a lower row into the picture.
    pub details_scroll: f32,
    /// The selected row of the Simulation node's Domains list.
    pub domain_selected: usize,
    /// What the viewport shows for the domains: one, composite or boxes.
    pub domain_view: DomainView,
    touched: Vec<&'static str>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            sim: SimParams::default(),
            render: RenderKnobs::default(),
            extras: RenderExtras::default(),
            shading_tab: ShadingTab::default(),
            node_tab: 0,
            look: openember_render::LookSettings::legacy(),
            resolution: Resolution::Final,
            preset: ScenePreset::Plume,
            scene_label: None,
            playing: true,
            frame: 0,
            elapsed: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            roll: 0.0,
            focal_length: 50.0,
            aperture: 0.5,
            auto_orbit: false,
            detail: 1.0,
            samples: 0,
            substeps: 1,
            gpu_budget: 0,
            bytes_per_cell: 0.0,
            step_ms: 0.0,
            max_step_ms: 0.0,
            frame_ms: 0.0,
            cells_per_s: 0.0,
            details_scroll: 0.0,
            domain_selected: 0,
            domain_view: DomainView::Composite,
            touched: Vec::new(),
        }
    }
}

impl UiState {
    /// Controls built during the last `show` call. Used by the headless test
    /// that proves every parameter has a widget.
    pub fn touched(&self) -> &[&'static str] {
        &self.touched
    }

    fn touch(&mut self, id: &'static str) {
        self.touched.push(id);
    }

    fn reset_view(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.zoom = 1.0;
    }
}

/// What the app must do after one panel pass.
#[derive(Clone, Copy, Debug)]
pub struct UiOutput {
    /// Area left for the 3D viewport, in logical points.
    pub viewport: Rect,
    /// A single step was requested this frame.
    pub step: bool,
}

impl Default for UiOutput {
    fn default() -> Self {
        Self {
            viewport: Rect::NOTHING,
            step: false,
        }
    }
}

/// Keys to show on the transport buttons, filled from the app's key map, so a
/// button names the key that does the same thing.
#[derive(Clone, Debug, Default)]
pub struct KeyTips {
    /// Tip of the play and pause button.
    pub play: String,
    /// Tip of the step button.
    pub step: String,
}

/// Draws the panel and handles the viewport camera.
///
/// Keys are owned by the app's one key map, so this function reads none.
pub fn show(ui: &mut Ui, state: &mut UiState, adapter_name: &str, tips: &KeyTips) -> UiOutput {
    state.touched.clear();
    let mut output = UiOutput::default();

    let screen = ui.available_rect_before_wrap();
    let margin = theme::SPACE_8 as i8;
    let panel = egui::Panel::left("openember_panel")
        .exact_size(PANEL_WIDTH)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(theme::surface())
                .stroke(egui::Stroke::new(1.0, theme::PANEL_EDGE))
                .inner_margin(egui::Margin {
                    left: margin,
                    right: margin,
                    top: 0,
                    bottom: margin,
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading("OpenEmber");
                    ui.label("Smoke, fire and explosions in a box.");
                    ui.separator();

                    preset_menu(ui, state);
                    transport(ui, state, &mut output, tips);
                    ui.separator();
                    inspector(ui, state);
                    ui.separator();
                    ui.label(egui::RichText::new(format!("GPU: {adapter_name}")).small());
                    ui.label(
                        egui::RichText::new(
                            "Space play · Z next frame · R reset · Settings ▸ Shortcuts",
                        )
                        .small(),
                    );
                    ui.add_space(6.0);
                });
        });

    let viewport = Rect::from_min_max(
        egui::pos2(panel.response.rect.max.x, screen.min.y),
        screen.max,
    );
    output.viewport = viewport;
    camera(ui, state, viewport);
    output
}

/// The parameter rows of the node info panel: every group, in order.
///
/// No scroll area and no header here, so both the old side panel and the node
/// info panel of the window can show the same rows.
pub fn inspector(ui: &mut Ui, state: &mut UiState) {
    simulation_group(ui, state);
    forces_group(ui, state);
    turbulence_group(ui, state);
    combustion_group(ui, state);
    fire_group(ui, state);
    advection_group(ui, state);
    projection_group(ui, state);
    render_group(ui, state);
    shading_tabs(ui, state);
}

/// The Shading node: one tab per parameter group, the way EmberGen shows it.
/// The per-pass ranges live in the tab of the channel they belong to.
fn shading_tabs(ui: &mut Ui, state: &mut UiState) {
    ui.separator();
    ui.label(
        egui::RichText::new("SHADING")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal_wrapped(|ui| {
        for tab in ShadingTab::ALL {
            let active = state.shading_tab == tab;
            let text = egui::RichText::new(tab.label())
                .size(theme::FONT_SMALL)
                .color(if active {
                    theme::text()
                } else {
                    theme::muted()
                });
            if ui.selectable_label(active, text).clicked() {
                state.shading_tab = tab;
            }
        }
    });
    ui.separator();
    match state.shading_tab {
        ShadingTab::Lighting => {
            shadows_group(ui, state);
            advanced_group(ui, state);
            depth_range_rows(ui, state);
        }
        ShadingTab::Scattering => scattering_group(ui, state),
        ShadingTab::Ao => ao_group(ui, state),
        ShadingTab::EmissiveMasking => emission_group(ui, state),
        ShadingTab::Flames => {
            flames_group(ui, state);
            flames_range_rows(ui, state);
            temperature_range_rows(ui, state);
        }
        ShadingTab::Smoke => {
            smoke_group(ui, state);
            smoke_range_rows(ui, state);
        }
        ShadingTab::Fuel => fuel_group(ui, state),
        ShadingTab::Rendering => {
            ui.label(
                egui::RichText::new("Raymarch sharpening rows are not wired in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
    }
}

/// The flames pass range, in the Flames tab.
fn flames_range_rows(ui: &mut Ui, state: &mut UiState) {
    let defaults = RenderExtras::default();
    ui.label("Flames Pass");
    slider(
        ui,
        "Flames Range Min",
        &mut state.extras.flames_range_min,
        0.0..=1.0,
        defaults.flames_range_min,
    );
    state.touch("flames_range_min");
    slider(
        ui,
        "Flames Range Max",
        &mut state.extras.flames_range_max,
        0.0..=1.0,
        defaults.flames_range_max,
    );
    state.touch("flames_range_max");
    state.extras.apply(&mut state.look);
    ui.add_space(4.0);
}

/// The Fuel tab: the fuel rows and the fuel pass range.
fn fuel_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Fuel");
    let defaults = RenderExtras::default();
    toggle_row(ui, "Render Fuel", &mut state.extras.render_fuel);
    state.touch("render_fuel");
    colour_row(ui, "Fuel Color", &mut state.extras.fuel_color);
    state.touch("fuel_color");
    slider(
        ui,
        "Fuel Density Min Limit",
        &mut state.extras.fuel_min_limit,
        0.0..=1.0,
        defaults.fuel_min_limit,
    );
    state.touch("fuel_min_limit");
    slider(
        ui,
        "Fuel Density Scale",
        &mut state.extras.fuel_density_scale,
        0.0..=4.0,
        defaults.fuel_density_scale,
    );
    state.touch("fuel_density_scale");
    ui.label("Fuel Pass");
    slider(
        ui,
        "Fuel Range Min",
        &mut state.extras.fuel_range_min,
        0.0..=1.0,
        defaults.fuel_range_min,
    );
    state.touch("fuel_range_min");
    slider(
        ui,
        "Fuel Range Max",
        &mut state.extras.fuel_range_max,
        0.0..=1.0,
        defaults.fuel_range_max,
    );
    state.touch("fuel_range_max");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.render_fuel = defaults.render_fuel;
        state.extras.fuel_min_limit = defaults.fuel_min_limit;
        state.extras.fuel_density_scale = defaults.fuel_density_scale;
        state.extras.fuel_color = defaults.fuel_color;
        state.extras.fuel_range_min = defaults.fuel_range_min;
        state.extras.fuel_range_max = defaults.fuel_range_max;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

/// The smoke pass range, in the Smoke tab.
fn smoke_range_rows(ui: &mut Ui, state: &mut UiState) {
    let defaults = RenderExtras::default();
    ui.label("Smoke Pass");
    slider(
        ui,
        "Smoke Range Min",
        &mut state.extras.smoke_range_min,
        0.0..=1.0,
        defaults.smoke_range_min,
    );
    state.touch("smoke_range_min");
    slider(
        ui,
        "Smoke Range Max",
        &mut state.extras.smoke_range_max,
        0.0..=1.0,
        defaults.smoke_range_max,
    );
    state.touch("smoke_range_max");
    state.extras.apply(&mut state.look);
    ui.add_space(4.0);
}

/// The temperature pass range, in the Flames tab.
fn temperature_range_rows(ui: &mut Ui, state: &mut UiState) {
    let defaults = RenderExtras::default();
    ui.label("Temperature Pass");
    slider(
        ui,
        "Temperature Range Min",
        &mut state.extras.temperature_range_min,
        0.0..=1.0,
        defaults.temperature_range_min,
    );
    state.touch("temperature_range_min");
    slider(
        ui,
        "Temperature Range Max",
        &mut state.extras.temperature_range_max,
        0.0..=1.0,
        defaults.temperature_range_max,
    );
    state.touch("temperature_range_max");
    state.extras.apply(&mut state.look);
    ui.add_space(4.0);
}

/// The depth pass range, in the Lighting tab.
fn depth_range_rows(ui: &mut Ui, state: &mut UiState) {
    let defaults = RenderExtras::default();
    ui.label("Depth Pass");
    slider(
        ui,
        "Depth Min",
        &mut state.extras.depth_min,
        0.0..=100.0,
        defaults.depth_min,
    );
    state.touch("depth_min");
    slider(
        ui,
        "Depth Max",
        &mut state.extras.depth_max,
        0.0..=100.0,
        defaults.depth_max,
    );
    state.touch("depth_max");
    state.extras.apply(&mut state.look);
    ui.add_space(4.0);
}

/// The scrollable body of the node info panel.
pub fn node_info(ui: &mut Ui, state: &mut UiState) {
    egui::ScrollArea::vertical()
        .id_salt("openember_node_info")
        .auto_shrink([false, false])
        .vertical_scroll_offset(state.details_scroll.max(0.0))
        .show(ui, |ui| inspector(ui, state));
}

fn preset_menu(ui: &mut Ui, state: &mut UiState) {
    let previous = state.preset;
    let selected = state
        .scene_label
        .clone()
        .unwrap_or_else(|| state.preset.label().to_string());
    egui::ComboBox::from_label("Scene")
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for preset in ScenePreset::ALL {
                ui.selectable_value(&mut state.preset, preset, preset.label());
            }
        });
    if state.preset != previous {
        state.scene_label = None;
        state.sim = state.preset.params();
        state.render = state.preset.render();
        state.reset_view();
    }
    ui.add_space(4.0);
}

fn transport(ui: &mut Ui, state: &mut UiState, output: &mut UiOutput, tips: &KeyTips) {
    ui.horizontal(|ui| {
        let label = if state.playing { "Pause" } else { "Play" };
        let play = if tips.play.is_empty() {
            "start or stop the simulation".to_string()
        } else {
            tips.play.clone()
        };
        if ui.button(label).on_hover_text(play).clicked() {
            state.playing = !state.playing;
        }
        let step = if tips.step.is_empty() {
            "one frame".to_string()
        } else {
            tips.step.clone()
        };
        if ui.button("Step").on_hover_text(step).clicked() {
            output.step = true;
        }
    });
    ui.label(format!("Frame {} · {:.2} s", state.frame, state.elapsed));
    if state.playing {
        ui.label(egui::RichText::new(format!("{} substeps", state.substeps)).small());
    }
    if !state.playing {
        ui.label(egui::RichText::new(format!("{} / 256 samples", state.samples)).small());
    }
}

/// The quality row: four levels that set resolution and substeps together.
fn quality_row(ui: &mut Ui, state: &mut UiState) {
    ui.label("Quality");
    ui.horizontal_wrapped(|ui| {
        for (label, cells, substeps, _) in QUALITY_LEVELS {
            let active = state.resolution.size() == cells && state.sim.substeps == substeps;
            let text = format!("{label} {cells}/{substeps}");
            if ui.selectable_label(active, text).clicked() {
                if let Some(resolution) = Resolution::of_size(cells) {
                    state.resolution = resolution;
                }
                state.sim.substeps = substeps;
                state.touch("quality");
            }
        }
    });
    let caption = QUALITY_LEVELS
        .iter()
        .find(|(_, cells, substeps, _)| {
            state.resolution.size() == *cells && state.sim.substeps == *substeps
        })
        .map(|(_, _, _, cost)| *cost)
        .unwrap_or("Custom: your own resolution and substeps");
    ui.label(
        egui::RichText::new(caption)
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
}

/// One line of measured timings, or dashes before the first step.
fn timing_line(state: &UiState) -> String {
    if state.step_ms <= 0.0 || !state.step_ms.is_finite() {
        return "step — ms · frame — ms · — Mcell/s".to_string();
    }
    let rate = state.cells_per_s;
    let cells = if rate >= 1.0e6 {
        format!("{:.1} Mcell/s", rate / 1.0e6)
    } else {
        format!("{:.0} kcell/s", rate / 1.0e3)
    };
    format!(
        "step {:.1} ms · frame {:.1} ms · {cells}",
        state.step_ms, state.frame_ms
    )
}

fn simulation_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Timing Control");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "dt (s)",
        &mut state.sim.dt,
        0.0005,
        0.001..=0.05,
        defaults.dt,
    );
    state.touch("dt");
    drag_u32(
        ui,
        "Substeps",
        &mut state.sim.substeps,
        1.0,
        1..=4,
        defaults.substeps,
    );
    state.touch("substeps");
    ui.checkbox(&mut state.sim.adaptive_substeps, "Adaptive (CFL)");
    state.touch("adaptive_substeps");
    quality_row(ui, state);
    ui.label("Grid size");
    for resolution in Resolution::ALL {
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut state.resolution,
                resolution,
                format!("{} {}³", resolution.label(), resolution.size()),
            );
            ui.label(
                egui::RichText::new(format!(
                    "{} cells · {}",
                    thousands(resolution.cells()),
                    resolution.memory_text()
                ))
                .small(),
            );
        });
    }
    // A size that needs more memory than the device allows says so before it
    // is picked, so a run that cannot start is not a surprise.
    if state.gpu_budget > 0
        && state.resolution.memory_bytes_at(state.bytes_per_cell) > state.gpu_budget
    {
        ui.label(
            egui::RichText::new(format!(
                "does not fit: needs {}, this device allows {}",
                state.resolution.memory_text_at(state.bytes_per_cell),
                memory_text(state.gpu_budget)
            ))
            .size(theme::FONT_SMALL)
            .color(theme::danger()),
        );
    }
    state.touch("resolution");
    ui.label(
        egui::RichText::new(timing_line(state))
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    if reset {
        let defaults = SimParams::default();
        state.sim.dt = defaults.dt;
        state.sim.substeps = defaults.substeps;
        state.sim.adaptive_substeps = defaults.adaptive_substeps;
        state.resolution = Resolution::Final;
    }
    ui.add_space(4.0);
}

fn forces_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Forces");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Buoyancy",
        &mut state.sim.buoyancy,
        0.02,
        -10.0..=10.0,
        defaults.buoyancy,
    );
    state.touch("buoyancy");
    drag_f32(
        ui,
        "Vorticity",
        &mut state.sim.vorticity,
        0.02,
        0.0..=5.0,
        defaults.vorticity,
    );
    state.touch("vorticity");
    let gravity_defaults = defaults.gravity;
    for (index, axis) in ["x", "y", "z"].into_iter().enumerate() {
        drag_f32(
            ui,
            &format!("Gravity {axis}"),
            &mut state.sim.gravity[index],
            0.05,
            -20.0..=20.0,
            gravity_defaults[index],
        );
    }
    state.touch("gravity");
    let wind_defaults = defaults.wind;
    for (index, axis) in ["x", "y", "z"].into_iter().enumerate() {
        drag_f32(
            ui,
            &format!("Wind {axis}"),
            &mut state.sim.wind[index],
            0.02,
            -5.0..=5.0,
            wind_defaults[index],
        );
    }
    state.touch("wind");
    if reset {
        let defaults = SimParams::default();
        state.sim.buoyancy = defaults.buoyancy;
        state.sim.vorticity = defaults.vorticity;
        state.sim.gravity = defaults.gravity;
        state.sim.wind = defaults.wind;
    }
    ui.add_space(4.0);
}

fn turbulence_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Turbulence");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Strength",
        &mut state.sim.turbulence,
        0.02,
        0.0..=10.0,
        defaults.turbulence,
    );
    state.touch("turbulence");
    drag_u32(
        ui,
        "Seed",
        &mut state.sim.turbulence_seed,
        1.0,
        0..=u32::MAX,
        defaults.turbulence_seed,
    );
    state.touch("turbulence_seed");
    // The eddies the grid cannot hold, applied after advection. Zero strength
    // leaves a project exactly as it was.
    drag_f32(
        ui,
        "Sub-grid strength",
        &mut state.sim.subgrid_strength,
        0.02,
        0.0..=10.0,
        defaults.subgrid_strength,
    );
    state.touch("subgrid_strength");
    drag_f32(
        ui,
        "Sub-grid scale (cells)",
        &mut state.sim.subgrid_scale,
        0.1,
        1.0..=64.0,
        defaults.subgrid_scale,
    );
    state.touch("subgrid_scale");
    if reset {
        let defaults = SimParams::default();
        state.sim.turbulence = defaults.turbulence;
        state.sim.turbulence_seed = defaults.turbulence_seed;
        state.sim.subgrid_strength = defaults.subgrid_strength;
        state.sim.subgrid_scale = defaults.subgrid_scale;
    }
    ui.add_space(4.0);
}

fn combustion_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Combustion and cooling");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Ignition",
        &mut state.sim.ignition_temperature,
        0.02,
        0.0..=10.0,
        defaults.ignition_temperature,
    );
    state.touch("ignition_temperature");
    drag_f32(
        ui,
        "Cooling",
        &mut state.sim.cooling,
        0.02,
        0.0..=5.0,
        defaults.cooling,
    );
    state.touch("cooling");
    drag_f32(
        ui,
        "Ambient",
        &mut state.sim.ambient_temperature,
        0.02,
        -1.0..=5.0,
        defaults.ambient_temperature,
    );
    state.touch("ambient_temperature");
    drag_f32(
        ui,
        "Density loss",
        &mut state.sim.density_dissipation,
        0.01,
        0.0..=5.0,
        defaults.density_dissipation,
    );
    state.touch("density_dissipation");
    drag_f32(
        ui,
        "Velocity damping",
        &mut state.sim.velocity_damping,
        0.01,
        0.0..=5.0,
        defaults.velocity_damping,
    );
    state.touch("velocity_damping");
    if reset {
        let defaults = SimParams::default();
        state.sim.ignition_temperature = defaults.ignition_temperature;
        state.sim.cooling = defaults.cooling;
        state.sim.ambient_temperature = defaults.ambient_temperature;
        state.sim.density_dissipation = defaults.density_dissipation;
        state.sim.velocity_damping = defaults.velocity_damping;
    }
    ui.add_space(4.0);
}

fn fire_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Fire");
    let preset = state.preset.params();
    drag_u32(
        ui,
        "Burner holes",
        &mut state.sim.burner_holes,
        0.2,
        1..=12,
        preset.burner_holes,
    );
    state.touch("burner_holes");
    drag_f32(
        ui,
        "Hole spacing (m)",
        &mut state.sim.burner_spacing,
        0.005,
        0.05..=0.60,
        preset.burner_spacing,
    );
    state.touch("burner_spacing");
    drag_f32(
        ui,
        "Confinement",
        &mut state.sim.confinement,
        0.05,
        0.0..=10.0,
        preset.confinement,
    );
    state.touch("confinement");
    if reset {
        let defaults = state.preset.params();
        state.sim.burner_holes = defaults.burner_holes;
        state.sim.burner_spacing = defaults.burner_spacing;
        state.sim.confinement = defaults.confinement;
    }
    ui.add_space(4.0);
}

fn advection_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Advection");
    ui.checkbox(&mut state.sim.mac_cormack, "MacCormack correction");
    state.touch("mac_cormack");
    if reset {
        state.sim.mac_cormack = SimParams::default().mac_cormack;
    }
    ui.add_space(4.0);
}

fn projection_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Projection");
    let defaults = SimParams::default();
    drag_u32(
        ui,
        "Jacobi iterations",
        &mut state.sim.pressure_iterations,
        1.0,
        1..=100,
        defaults.pressure_iterations,
    );
    state.touch("pressure_iterations");
    // The three named choices, on the row beside the count they write. A pair
    // of numbers no preset names lights none of them, so a project with its own
    // count still reads as its own.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, 18.0],
            egui::Label::new(
                egui::RichText::new("Preset")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        let named = ProjectionPreset::from_settings(
            state.sim.pressure_iterations,
            state.sim.projection_relax,
        );
        for preset in ProjectionPreset::ALL {
            let active = named == Some(preset);
            if ui
                .selectable_label(active, preset.label())
                .on_hover_text(preset.summary())
                .clicked()
                && !active
            {
                preset.apply(&mut state.sim);
                state.touch("pressure_iterations");
                state.touch("projection_relax");
            }
        }
    });
    drag_f32(
        ui,
        "Relaxation",
        &mut state.sim.projection_relax,
        0.01,
        0.1..=1.0,
        defaults.projection_relax,
    );
    state.touch("projection_relax");
    if reset {
        state.sim.pressure_iterations = defaults.pressure_iterations;
        state.sim.projection_relax = defaults.projection_relax;
    }
    ui.add_space(4.0);
}

fn render_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Color");
    let defaults = state.preset.render();
    slider(
        ui,
        "Exposure (stops)",
        &mut state.render.exposure,
        -2.0..=4.0,
        defaults.exposure,
    );
    state.touch("exposure");
    ui.label("Render resolution");
    ui.horizontal(|ui| {
        for (label, cells) in [("128³", 128u32), ("256³", 256), ("512³", 512)] {
            if ui
                .selectable_label(state.render.render_resolution == cells, label)
                .clicked()
            {
                state.render.render_resolution = cells;
            }
        }
    });
    state.touch("render_resolution");
    ui.label("Tone map");
    ui.horizontal(|ui| {
        for (index, label) in ["ACES", "Filmic"].into_iter().enumerate() {
            if ui
                .selectable_label(state.extras.tonemap == index as u32, label)
                .clicked()
            {
                state.extras.tonemap = index as u32;
            }
        }
    });
    state.touch("tone_map");
    state.look.tonemap = state.extras.tonemap;
    slider(
        ui,
        "Gamma",
        &mut state.extras.gamma,
        0.6..=4.0,
        RenderExtras::default().gamma,
    );
    state.look.gamma = state.extras.gamma;
    state.touch("gamma");
    slider(
        ui,
        "Focal length (mm)",
        &mut state.focal_length,
        24.0..=120.0,
        50.0,
    );
    state.touch("focal_length");
    slider(ui, "Aperture", &mut state.aperture, 0.0..=1.0, 0.5);
    state.touch("aperture");
    slider(
        ui,
        "Iso threshold",
        &mut state.render.iso_threshold,
        0.0..=1.0,
        defaults.iso_threshold,
    );
    state.look.iso_threshold = state.render.iso_threshold;
    state.touch("iso_threshold");
    slider(
        ui,
        "White point",
        &mut state.render.white_point,
        1.0..=16.0,
        defaults.white_point,
    );
    state.touch("white_point");
    slider(
        ui,
        "Bloom",
        &mut state.render.bloom,
        0.0..=0.6,
        defaults.bloom,
    );
    state.touch("bloom");
    slider(
        ui,
        "Bloom threshold",
        &mut state.render.bloom_threshold,
        0.0..=4.0,
        defaults.bloom_threshold,
    );
    state.touch("bloom_threshold");
    slider(
        ui,
        "Smoke sigma",
        &mut state.render.smoke_sigma,
        0.0..=20.0,
        defaults.smoke_sigma,
    );
    state.touch("smoke_sigma");
    slider(
        ui,
        "Emission",
        &mut state.render.emission,
        0.0..=4.0,
        defaults.emission,
    );
    state.touch("emission");
    slider(
        ui,
        "Fire threshold",
        &mut state.render.fire_threshold,
        0.0..=5.0,
        defaults.fire_threshold,
    );
    state.touch("fire_threshold");
    slider(
        ui,
        "Detail",
        &mut state.render.detail,
        0.5..=2.0,
        defaults.detail,
    );
    state.touch("detail");
    let mut legacy = !state.look.enabled;
    if ui.checkbox(&mut legacy, "Legacy look").changed() {
        state.look.enabled = !legacy;
    }
    state.touch("legacy_look");
    let mut low = state.look.quality == 0;
    if ui.checkbox(&mut low, "Low quality").changed() {
        state.look.quality = u32::from(low);
    }
    state.touch("look_quality");
    let extras_defaults = RenderExtras::default();
    ui.label("Scene");
    slider(
        ui,
        "Vibrance",
        &mut state.extras.vibrance,
        -1.0..=1.0,
        extras_defaults.vibrance,
    );
    state.touch("vibrance");
    slider(
        ui,
        "Brightness",
        &mut state.extras.brightness,
        0.0..=4.0,
        extras_defaults.brightness,
    );
    state.touch("brightness");
    slider(
        ui,
        "Saturation",
        &mut state.extras.saturation,
        0.0..=4.0,
        extras_defaults.saturation,
    );
    state.touch("saturation");
    choice_row(
        ui,
        "Swizzle",
        &mut state.extras.swizzle,
        &["RGB", "RBG", "GRB", "GBR", "BRG", "BGR"],
    );
    state.touch("swizzle");
    slider(
        ui,
        "Vignette Width",
        &mut state.extras.vignette_width,
        0.0..=1.0,
        extras_defaults.vignette_width,
    );
    state.touch("vignette_width");
    slider(
        ui,
        "Vignette Offset",
        &mut state.extras.vignette_offset,
        0.0..=1.0,
        extras_defaults.vignette_offset,
    );
    state.touch("vignette_offset");
    slider(
        ui,
        "Vignette Roundness",
        &mut state.extras.vignette_roundness,
        0.0..=4.0,
        extras_defaults.vignette_roundness,
    );
    state.touch("vignette_roundness");
    slider(
        ui,
        "Vignette Intensity",
        &mut state.extras.vignette_intensity,
        0.0..=1.0,
        extras_defaults.vignette_intensity,
    );
    state.touch("vignette_intensity");
    slider(
        ui,
        "Dithering",
        &mut state.extras.dithering,
        0.0..=1.0,
        extras_defaults.dithering,
    );
    state.touch("dithering");
    choice_row(
        ui,
        "Style",
        &mut state.extras.style,
        &["Realistic", "Pixelized", "Edge Detect", "Quantized"],
    );
    state.touch("style");
    slider(
        ui,
        "Pixel Size",
        &mut state.extras.pixel_size,
        1.0..=64.0,
        extras_defaults.pixel_size,
    );
    state.touch("pixel_size");
    slider(
        ui,
        "Quantize Levels",
        &mut state.extras.quantize_levels,
        2.0..=64.0,
        extras_defaults.quantize_levels,
    );
    state.touch("quantize_levels");
    slider(
        ui,
        "Bloom Radius",
        &mut state.extras.bloom_radius,
        0.1..=4.0,
        extras_defaults.bloom_radius,
    );
    state.touch("bloom_radius");
    ui.label("Render");
    choice_row(
        ui,
        "Alpha Blending Mode",
        &mut state.extras.alpha_blend,
        &ALPHA_BLEND_MODES,
    );
    state.touch("alpha_blend");
    choice_row(
        ui,
        "Emissive Alpha Mode",
        &mut state.extras.emissive_alpha,
        &["None", "Black to Alpha", "Luminance"],
    );
    state.touch("emissive_alpha");
    toggle_row(ui, "Invert Render Alpha", &mut state.extras.invert_alpha);
    state.touch("invert_alpha");
    choice_row(
        ui,
        "Shapes Rendering",
        &mut state.extras.shapes_rendering,
        &["Ignore", "Lit", "Unlit", "Black", "Holdout"],
    );
    state.touch("shapes_rendering");
    slider(
        ui,
        "Shapes Masking",
        &mut state.extras.shapes_masking,
        0.0..=1.0,
        extras_defaults.shapes_masking,
    );
    state.touch("shapes_masking");
    toggle_row(
        ui,
        "Invert Shapes Alpha",
        &mut state.extras.invert_shapes_alpha,
    );
    state.touch("invert_shapes_alpha");
    toggle_row(ui, "Render Volume", &mut state.extras.render_volume);
    state.touch("render_volume");
    toggle_row(ui, "Render Particles", &mut state.extras.render_particles);
    state.touch("render_particles");
    toggle_row(
        ui,
        "Particles Occlude Volume",
        &mut state.extras.particles_occlude_volume,
    );
    state.touch("particles_occlude_volume");
    toggle_row(
        ui,
        "Volume Occlude Particles",
        &mut state.extras.volume_occlude_particles,
    );
    state.touch("volume_occlude_particles");
    slider(
        ui,
        "Motion Blur",
        &mut state.extras.motion_blur,
        0.0..=4.0,
        extras_defaults.motion_blur,
    );
    state.touch("motion_blur");
    slider(
        ui,
        "MV Outer Blur Radius",
        &mut state.extras.mv_outer_blur,
        0.0..=4.0,
        extras_defaults.mv_outer_blur,
    );
    state.touch("mv_outer_blur");
    slider(
        ui,
        "MV Inner Blur Radius",
        &mut state.extras.mv_inner_blur,
        0.0..=4.0,
        extras_defaults.mv_inner_blur,
    );
    state.touch("mv_inner_blur");
    state.extras.apply(&mut state.look);
    if reset {
        state.render = state.preset.render();
        state.look = openember_render::LookSettings::legacy();
        let defaults = RenderExtras::default();
        state.extras.vibrance = defaults.vibrance;
        state.extras.brightness = defaults.brightness;
        state.extras.saturation = defaults.saturation;
        state.extras.swizzle = defaults.swizzle;
        state.extras.vignette_width = defaults.vignette_width;
        state.extras.vignette_offset = defaults.vignette_offset;
        state.extras.vignette_roundness = defaults.vignette_roundness;
        state.extras.vignette_intensity = defaults.vignette_intensity;
        state.extras.dithering = defaults.dithering;
        state.extras.style = defaults.style;
        state.extras.pixel_size = defaults.pixel_size;
        state.extras.quantize_levels = defaults.quantize_levels;
        state.extras.bloom_radius = defaults.bloom_radius;
        state.extras.alpha_blend = defaults.alpha_blend;
        state.extras.emissive_alpha = defaults.emissive_alpha;
        state.extras.invert_alpha = defaults.invert_alpha;
        state.extras.shapes_rendering = defaults.shapes_rendering;
        state.extras.shapes_masking = defaults.shapes_masking;
        state.extras.invert_shapes_alpha = defaults.invert_shapes_alpha;
        state.extras.volume_occlude_particles = defaults.volume_occlude_particles;
        state.extras.particles_occlude_volume = defaults.particles_occlude_volume;
        state.extras.render_volume = defaults.render_volume;
        state.extras.render_particles = defaults.render_particles;
        state.extras.smoke_range_min = defaults.smoke_range_min;
        state.extras.smoke_range_max = defaults.smoke_range_max;
        state.extras.flames_range_min = defaults.flames_range_min;
        state.extras.flames_range_max = defaults.flames_range_max;
        state.extras.temperature_range_min = defaults.temperature_range_min;
        state.extras.temperature_range_max = defaults.temperature_range_max;
        state.extras.depth_min = defaults.depth_min;
        state.extras.depth_max = defaults.depth_max;
        state.extras.mv_outer_blur = defaults.mv_outer_blur;
        state.extras.mv_inner_blur = defaults.mv_inner_blur;
        state.extras.render_fuel = defaults.render_fuel;
        state.extras.fuel_min_limit = defaults.fuel_min_limit;
        state.extras.fuel_density_scale = defaults.fuel_density_scale;
        state.extras.fuel_color = defaults.fuel_color;
        state.extras.fuel_range_min = defaults.fuel_range_min;
        state.extras.fuel_range_max = defaults.fuel_range_max;
        state.extras.motion_blur = defaults.motion_blur;
    }
    ui.add_space(4.0);
}

fn shadows_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Shadows");
    let defaults = RenderExtras::default();
    ui.checkbox(&mut state.extras.shadows, "Shadows");
    state.touch("shadows");
    slider(
        ui,
        "Shadow strength",
        &mut state.extras.shadow_strength,
        0.0..=1.0,
        defaults.shadow_strength,
    );
    state.touch("shadow_strength");
    slider(
        ui,
        "Azimuth",
        &mut state.extras.light_azimuth,
        -180.0..=180.0,
        defaults.light_azimuth,
    );
    state.touch("light_azimuth");
    slider(
        ui,
        "Elevation",
        &mut state.extras.light_elevation,
        -90.0..=90.0,
        defaults.light_elevation,
    );
    state.touch("light_elevation");
    ui.checkbox(&mut state.extras.self_shadow, "Self shadow");
    state.touch("self_shadow");
    slider(
        ui,
        "Self shadow strength",
        &mut state.extras.self_shadow_strength,
        0.0..=1.0,
        defaults.self_shadow_strength,
    );
    state.touch("self_shadow_strength");
    slider(
        ui,
        "Smoke absorption",
        &mut state.extras.smoke_absorption,
        0.0..=4.0,
        defaults.smoke_absorption,
    );
    state.touch("smoke_absorption");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.shadows = defaults.shadows;
        state.extras.shadow_strength = defaults.shadow_strength;
        state.extras.light_azimuth = defaults.light_azimuth;
        state.extras.light_elevation = defaults.light_elevation;
        state.extras.self_shadow = defaults.self_shadow;
        state.extras.self_shadow_strength = defaults.self_shadow_strength;
        state.extras.smoke_absorption = defaults.smoke_absorption;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn scattering_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Scattering");
    let defaults = RenderExtras::default();
    ui.checkbox(&mut state.extras.scattering, "Scattering");
    state.touch("scattering");
    slider(
        ui,
        "Scatter amount",
        &mut state.extras.scatter_amount,
        0.0..=4.0,
        defaults.scatter_amount,
    );
    state.touch("scatter_amount");
    ui.label(
        egui::RichText::new(format!(
            "shadow steps: {}",
            if state.extras.shadow_steps == 0 {
                "auto".to_string()
            } else {
                state.extras.shadow_steps.to_string()
            }
        ))
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        let mut steps = state.extras.shadow_steps;
        let response = ui.add(
            egui::DragValue::new(&mut steps)
                .speed(1.0)
                .range(0..=256)
                .suffix(" steps"),
        );
        if response.changed() {
            state.extras.shadow_steps = steps;
        }
        if ui.small_button("↺").on_hover_text("back to auto").clicked() {
            state.extras.shadow_steps = defaults.shadow_steps;
        }
    });
    state.touch("shadow_steps");
    ui.label("Advanced");
    slider(
        ui,
        "Flames Contribution",
        &mut state.extras.flames_contribution,
        0.0..=2.0,
        defaults.flames_contribution,
    );
    state.touch("flames_contribution");
    slider(
        ui,
        "Scattering Radius",
        &mut state.extras.scattering_radius,
        0.0..=10.0,
        defaults.scattering_radius,
    );
    state.touch("scattering_radius");
    slider(
        ui,
        "Scattering Occlusion",
        &mut state.extras.scattering_occlusion,
        0.0..=1.0,
        defaults.scattering_occlusion,
    );
    state.touch("scattering_occlusion");
    slider(
        ui,
        "Shadow Softness",
        &mut state.extras.shadow_softness,
        0.0..=1.0,
        defaults.shadow_softness,
    );
    state.touch("shadow_softness");
    slider(
        ui,
        "Cloud Powder",
        &mut state.extras.cloud_powder,
        0.0..=1.0,
        defaults.cloud_powder,
    );
    state.touch("cloud_powder");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.scattering = defaults.scattering;
        state.extras.scatter_amount = defaults.scatter_amount;
        state.extras.shadow_steps = defaults.shadow_steps;
        let defaults = RenderExtras::default();
        state.extras.flames_contribution = defaults.flames_contribution;
        state.extras.scattering_radius = defaults.scattering_radius;
        state.extras.scattering_occlusion = defaults.scattering_occlusion;
        state.extras.shadow_softness = defaults.shadow_softness;
        state.extras.cloud_powder = defaults.cloud_powder;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn emission_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Emission Ramp");
    let defaults = RenderExtras::default();
    ui.checkbox(&mut state.extras.emission_ramp_on, "Emission ramp");
    state.touch("emission_ramp");
    ui.label("Source");
    ui.horizontal(|ui| {
        for (index, label) in ["Temperature", "Density"].into_iter().enumerate() {
            if ui
                .selectable_label(state.extras.emission_source == index as u32, label)
                .clicked()
            {
                state.extras.emission_source = index as u32;
            }
        }
    });
    state.touch("emission_source");
    for (index, stop_id) in EMISSION_STOP_IDS.iter().enumerate() {
        let label = format!("Stop {}", index + 1);
        if !details::row_visible(ui, &label) {
            continue;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let width = ui.max_rect().width();
            let label_width = (width * 0.22).clamp(70.0, 140.0);
            ui.add_sized(
                [label_width, 18.0],
                egui::Label::new(
                    egui::RichText::new(&label)
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                )
                .truncate(),
            );
            let mut position = state.extras.emission_ramp[index][3];
            if ui
                .add(
                    egui::Slider::new(&mut position, 0.0..=1.0)
                        .show_value(false)
                        .fixed_decimals(2),
                )
                .changed()
            {
                state.extras.emission_ramp[index][3] = position;
            }
            let mut rgb = [
                state.extras.emission_ramp[index][0],
                state.extras.emission_ramp[index][1],
                state.extras.emission_ramp[index][2],
            ];
            if egui::color_picker::color_edit_button_rgb(ui, &mut rgb).changed() {
                state.extras.emission_ramp[index][0] = rgb[0];
                state.extras.emission_ramp[index][1] = rgb[1];
                state.extras.emission_ramp[index][2] = rgb[2];
            }
            if ui
                .add(
                    egui::DragValue::new(&mut position)
                        .speed(0.01)
                        .range(0.0..=1.0),
                )
                .changed()
            {
                state.extras.emission_ramp[index][3] = position;
            }
            details::arrived(ui, &label);
        });
        state.touch(stop_id);
    }
    state.extras.apply(&mut state.look);
    if reset {
        state.extras.emission_ramp_on = defaults.emission_ramp_on;
        state.extras.emission_source = defaults.emission_source;
        state.extras.emission_ramp = defaults.emission_ramp;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

/// The touch ids of the four emission stops, in order.
const EMISSION_STOP_IDS: [&str; 4] = ["stop_1", "stop_2", "stop_3", "stop_4"];

fn advanced_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Advanced");
    let defaults = RenderExtras::default();
    slider(
        ui,
        "Volumetric Shadow Intensity",
        &mut state.extras.volumetric_shadow_intensity,
        0.0..=1.0,
        defaults.volumetric_shadow_intensity,
    );
    state.touch("volumetric_shadow_intensity");
    slider(
        ui,
        "Shapes Shadow Intensity",
        &mut state.extras.shapes_shadow_intensity,
        0.0..=1.0,
        defaults.shapes_shadow_intensity,
    );
    state.touch("shapes_shadow_intensity");
    slider(
        ui,
        "Shadow Density Clamp",
        &mut state.extras.shadow_density_clamp,
        0.0..=10.0,
        defaults.shadow_density_clamp,
    );
    state.touch("shadow_density_clamp");
    slider(
        ui,
        "Smoke Shadow Density",
        &mut state.extras.smoke_shadow_density,
        0.0..=4.0,
        defaults.smoke_shadow_density,
    );
    state.touch("smoke_shadow_density");
    slider(
        ui,
        "Smoke Shadow Intensity",
        &mut state.extras.smoke_shadow_intensity,
        0.0..=1.0,
        defaults.smoke_shadow_intensity,
    );
    state.touch("smoke_shadow_intensity");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.volumetric_shadow_intensity = defaults.volumetric_shadow_intensity;
        state.extras.shapes_shadow_intensity = defaults.shapes_shadow_intensity;
        state.extras.shadow_density_clamp = defaults.shadow_density_clamp;
        state.extras.smoke_shadow_density = defaults.smoke_shadow_density;
        state.extras.smoke_shadow_intensity = defaults.smoke_shadow_intensity;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn ao_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "AO (adv)");
    let defaults = RenderExtras::default();
    toggle_row(ui, "Enabled", &mut state.extras.ao_active);
    state.touch("ao_active");
    slider(
        ui,
        "Intensity",
        &mut state.extras.ao_intensity,
        0.0..=1.0,
        defaults.ao_intensity,
    );
    state.touch("ao_intensity");
    slider(
        ui,
        "Radius",
        &mut state.extras.ao_radius,
        0.0..=8.0,
        defaults.ao_radius,
    );
    state.touch("ao_radius");
    slider(
        ui,
        "Direct Scale",
        &mut state.extras.ao_direct_scale,
        0.0..=1.0,
        defaults.ao_direct_scale,
    );
    state.touch("ao_direct_scale");
    slider(
        ui,
        "Direct Max",
        &mut state.extras.ao_direct_max,
        0.0..=1.0,
        defaults.ao_direct_max,
    );
    state.touch("ao_direct_max");
    slider(
        ui,
        "Emissive Scale",
        &mut state.extras.ao_emissive_scale,
        0.0..=1.0,
        defaults.ao_emissive_scale,
    );
    state.touch("ao_emissive_scale");
    slider(
        ui,
        "Emissive Max",
        &mut state.extras.ao_emissive_max,
        0.0..=1.0,
        defaults.ao_emissive_max,
    );
    state.touch("ao_emissive_max");
    colour_row(ui, "Tint", &mut state.extras.ao_tint);
    state.touch("ao_tint");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.ao_active = defaults.ao_active;
        state.extras.ao_intensity = defaults.ao_intensity;
        state.extras.ao_radius = defaults.ao_radius;
        state.extras.ao_direct_scale = defaults.ao_direct_scale;
        state.extras.ao_direct_max = defaults.ao_direct_max;
        state.extras.ao_emissive_scale = defaults.ao_emissive_scale;
        state.extras.ao_emissive_max = defaults.ao_emissive_max;
        state.extras.ao_tint = defaults.ao_tint;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn flames_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Flames");
    let defaults = RenderExtras::default();
    toggle_row(ui, "Render Flames", &mut state.extras.render_flames);
    state.touch("render_flames");
    slider(
        ui,
        "Remap Min",
        &mut state.extras.flames_remap_min,
        0.0..=4.0,
        defaults.flames_remap_min,
    );
    state.touch("flames_remap_min");
    slider(
        ui,
        "Remap Max",
        &mut state.extras.flames_remap_max,
        0.0..=4.0,
        defaults.flames_remap_max,
    );
    state.touch("flames_remap_max");
    slider(
        ui,
        "Remap Ramp",
        &mut state.extras.flames_remap_ramp,
        0.05..=4.0,
        defaults.flames_remap_ramp,
    );
    state.touch("flames_remap_ramp");
    toggle_row(ui, "Clamp", &mut state.extras.flames_remap_clamp);
    state.touch("flames_remap_clamp");
    slider(
        ui,
        "Shaping Flames",
        &mut state.extras.shaping_flames,
        0.0..=2.0,
        defaults.shaping_flames,
    );
    state.touch("shaping_flames");
    slider(
        ui,
        "Shaping Density",
        &mut state.extras.shaping_density,
        0.0..=2.0,
        defaults.shaping_density,
    );
    state.touch("shaping_density");
    toggle_row(ui, "Coloring", &mut state.extras.flames_coloring);
    state.touch("flames_coloring");
    colour_row(ui, "Color", &mut state.extras.flames_colour);
    state.touch("flames_colour");
    toggle_row(ui, "Translucent", &mut state.extras.flames_translucent);
    state.touch("flames_translucent");
    slider(
        ui,
        "Translucent Level",
        &mut state.extras.flames_translucent_level,
        0.0..=4.0,
        defaults.flames_translucent_level,
    );
    state.touch("flames_translucent_level");
    slider(
        ui,
        "Translucent Width",
        &mut state.extras.flames_translucent_width,
        0.0..=1.0,
        defaults.flames_translucent_width,
    );
    state.touch("flames_translucent_width");
    slider(
        ui,
        "Min Limit",
        &mut state.extras.flames_min_limit,
        0.0..=1.0,
        defaults.flames_min_limit,
    );
    state.touch("flames_min_limit");
    slider(
        ui,
        "Density Scale",
        &mut state.extras.flames_density_scale,
        0.0..=4.0,
        defaults.flames_density_scale,
    );
    state.touch("flames_density_scale");
    slider(
        ui,
        "Opacity",
        &mut state.extras.flames_opacity,
        0.0..=1.0,
        defaults.flames_opacity,
    );
    state.touch("flames_opacity");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.render_flames = defaults.render_flames;
        state.extras.flames_remap_min = defaults.flames_remap_min;
        state.extras.flames_remap_max = defaults.flames_remap_max;
        state.extras.flames_remap_ramp = defaults.flames_remap_ramp;
        state.extras.flames_remap_clamp = defaults.flames_remap_clamp;
        state.extras.shaping_flames = defaults.shaping_flames;
        state.extras.shaping_density = defaults.shaping_density;
        state.extras.flames_coloring = defaults.flames_coloring;
        state.extras.flames_colour = defaults.flames_colour;
        state.extras.flames_translucent = defaults.flames_translucent;
        state.extras.flames_translucent_level = defaults.flames_translucent_level;
        state.extras.flames_translucent_width = defaults.flames_translucent_width;
        state.extras.flames_min_limit = defaults.flames_min_limit;
        state.extras.flames_density_scale = defaults.flames_density_scale;
        state.extras.flames_opacity = defaults.flames_opacity;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn smoke_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Smoke");
    let defaults = RenderExtras::default();
    toggle_row(ui, "Render Smoke", &mut state.extras.render_smoke);
    state.touch("render_smoke");
    toggle_row(
        ui,
        "Remap Temperature",
        &mut state.extras.smoke_remap_temperature,
    );
    state.touch("smoke_remap_temperature");
    slider(
        ui,
        "Remap Min",
        &mut state.extras.smoke_remap_min,
        0.0..=4.0,
        defaults.smoke_remap_min,
    );
    state.touch("smoke_remap_min");
    slider(
        ui,
        "Remap Max",
        &mut state.extras.smoke_remap_max,
        0.0..=4.0,
        defaults.smoke_remap_max,
    );
    state.touch("smoke_remap_max");
    slider(
        ui,
        "Remap Ramp",
        &mut state.extras.smoke_remap_ramp,
        0.05..=4.0,
        defaults.smoke_remap_ramp,
    );
    state.touch("smoke_remap_ramp");
    toggle_row(ui, "Coloring", &mut state.extras.smoke_coloring);
    state.touch("smoke_coloring");
    colour_row(ui, "Color", &mut state.extras.smoke_colour);
    state.touch("smoke_colour");
    slider(
        ui,
        "Min Limit",
        &mut state.extras.smoke_min_limit,
        0.0..=1.0,
        defaults.smoke_min_limit,
    );
    state.touch("smoke_min_limit");
    slider(
        ui,
        "Density Clamp",
        &mut state.extras.smoke_density_clamp,
        0.0..=10.0,
        defaults.smoke_density_clamp,
    );
    state.touch("smoke_density_clamp");
    slider(
        ui,
        "Density Scale",
        &mut state.extras.smoke_density_scale,
        0.0..=4.0,
        defaults.smoke_density_scale,
    );
    state.touch("smoke_density_scale");
    state.extras.apply(&mut state.look);
    if reset {
        let defaults = RenderExtras::default();
        state.extras.render_smoke = defaults.render_smoke;
        state.extras.smoke_remap_temperature = defaults.smoke_remap_temperature;
        state.extras.smoke_remap_min = defaults.smoke_remap_min;
        state.extras.smoke_remap_max = defaults.smoke_remap_max;
        state.extras.smoke_remap_ramp = defaults.smoke_remap_ramp;
        state.extras.smoke_coloring = defaults.smoke_coloring;
        state.extras.smoke_colour = defaults.smoke_colour;
        state.extras.smoke_min_limit = defaults.smoke_min_limit;
        state.extras.smoke_density_clamp = defaults.smoke_density_clamp;
        state.extras.smoke_density_scale = defaults.smoke_density_scale;
        state.extras.apply(&mut state.look);
    }
    ui.add_space(4.0);
}

fn camera(ui: &mut Ui, state: &mut UiState, viewport: Rect) {
    if viewport.width() < 1.0 || viewport.height() < 1.0 {
        return;
    }
    let response = ui.interact(
        viewport,
        egui::Id::unique("openember_viewport"),
        Sense::drag(),
    );
    // The left button alone orbits. Alt pans, Ctrl zooms and Shift tilts, and
    // those three live in the app so they can move the camera target too.
    let plain = ui.input(|input| {
        !input.modifiers.alt
            && !input.modifiers.ctrl
            && !input.modifiers.command
            && !input.modifiers.shift
    });
    if response.dragged() && plain {
        let delta = response.drag_delta();
        state.yaw -= delta.x * 0.006;
        state.pitch = (state.pitch - delta.y * 0.006).clamp(-1.2, 1.2);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        ui.ctx().request_repaint();
    }
}

fn group_header(ui: &mut Ui, title: &str) -> bool {
    let mut reset = false;
    let spectrum = !theme::current(ui.ctx()).is_legacy();
    ui.horizontal(|ui| {
        if spectrum {
            ui.label(
                egui::RichText::new(title.to_uppercase())
                    .size(theme::FONT_LABEL)
                    .strong()
                    .color(theme::muted()),
            );
        } else {
            ui.strong(title);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            reset = ui.small_button("Reset").clicked();
        });
    });
    if spectrum {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            egui::Stroke::new(1.0, theme::line()),
        );
    }
    reset
}

/// One inspector row: the label, a small slider, a number field, and the
/// reset and randomise icons.
#[allow(clippy::too_many_arguments)]
fn value_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: RangeInclusive<f32>,
    default: f32,
) {
    if !details::row_visible(ui, label) {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, theme::CONTROL_HEIGHT],
            egui::Label::new(
                egui::RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        let icons = 46.0;
        let middle = (width - label_width - icons - 8.0).max(60.0);
        let number = (middle * 0.34).clamp(44.0, 66.0);
        let slider_width = (middle - number - 4.0).max(30.0);
        // S2 Slider: the 4 px `slider-track-height-medium` rail in `gray-300`
        // and the accent handle, with the S2 NumberField at the right.
        let row_height = theme::CONTROL_HEIGHT;
        ui.scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.extreme_bg_color = theme::track();
            for widget in [
                &mut visuals.widgets.inactive,
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
            ] {
                widget.bg_fill = theme::brand();
                widget.weak_bg_fill = theme::brand();
                widget.bg_stroke = egui::Stroke::new(theme::BORDER_WIDTH, theme::brand());
                widget.fg_stroke = egui::Stroke::new(theme::BORDER_WIDTH, theme::on_brand());
            }
            ui.spacing_mut().slider_rail_height = theme::TRACK_HEIGHT;
            ui.add_sized(
                [slider_width, row_height],
                egui::Slider::new(value, range.clone()).show_value(false),
            );
        });
        ui.add_sized(
            [number, row_height],
            egui::DragValue::new(value)
                .speed(speed)
                .range(range.clone()),
        );
        if icons::icon_button(ui, "sync", 12.0, theme::muted(), "reset this value").clicked() {
            *value = default;
        }
        if icons::icon_button(ui, "undo", 12.0, theme::muted(), "randomise this value").clicked() {
            *value = random_in(&range, label, ui);
        }
        details::chip(ui, label);
        details::arrived(ui, label);
    });
}

fn drag_f32(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: RangeInclusive<f32>,
    default: f32,
) {
    value_row(ui, label, value, speed, range, default);
}

fn drag_u32(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    speed: f32,
    range: RangeInclusive<u32>,
    default: u32,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, 18.0],
            egui::Label::new(
                egui::RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        ui.add(
            egui::DragValue::new(value)
                .speed(speed)
                .range(range.clone()),
        );
        if icons::icon_button(ui, "sync", 12.0, theme::muted(), "reset this value").clicked() {
            *value = default;
        }
        if icons::icon_button(ui, "undo", 12.0, theme::muted(), "randomise this value").clicked() {
            let span = range.end().saturating_sub(*range.start());
            *value = *range.start() + (random_unit(label, ui) * span as f32) as u32;
        }
    });
}

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: RangeInclusive<f32>, default: f32) {
    value_row(ui, label, value, 0.01, range, default);
}

/// A dropdown row: the label on the left, the options in a combo box.
fn choice_row(ui: &mut Ui, label: &str, value: &mut u32, options: &[&str]) {
    theme::row(ui, label, |ui| {
        egui::ComboBox::from_id_salt(label)
            .selected_text(options.get(*value as usize).copied().unwrap_or(""))
            .show_ui(ui, |ui| {
                for (index, text) in options.iter().enumerate() {
                    ui.selectable_value(value, index as u32, *text);
                }
            });
    });
}

/// A toggle row: the label on the left, an S2 Switch on the right
/// (`switch-control-width-medium` 26 px, `switch-control-height-medium` 16 px,
/// handle 8 px off / 10 px on, accent fill when on).
fn toggle_row(ui: &mut Ui, label: &str, value: &mut bool) {
    theme::row(ui, label, |ui| {
        let width = crate::spectrum_tokens::desktop::SWITCH_CONTROL_WIDTH_MEDIUM;
        let height = crate::spectrum_tokens::desktop::SWITCH_CONTROL_HEIGHT_MEDIUM;
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
        if response.clicked() {
            *value = !*value;
        }
        let on = *value;
        let track = if on {
            if response.is_pointer_button_down_on() {
                let dark = theme::brand_down();
                if theme::light_mode() {
                    crate::spectrum_tokens::light::ACCENT_BACKGROUND_COLOR_DOWN
                } else {
                    dark
                }
            } else if response.hovered() {
                theme::brand_hover()
            } else {
                theme::brand()
            }
        } else if response.hovered() || response.is_pointer_button_down_on() {
            theme::line_strong()
        } else {
            theme::line()
        };
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same((height * 0.5) as u8), track);
        let handle = if on {
            crate::spectrum_tokens::desktop::SWITCH_HANDLE_SELECTED_SIZE_MEDIUM
        } else {
            crate::spectrum_tokens::desktop::SWITCH_HANDLE_SIZE_MEDIUM
        };
        let center = if on {
            egui::pos2(rect.right() - height * 0.5, rect.center().y)
        } else {
            egui::pos2(rect.left() + height * 0.5, rect.center().y)
        };
        painter.circle_filled(center, handle * 0.5, theme::on_brand());
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(crate::spectrum::FOCUS_OFFSET),
                egui::CornerRadius::same((height * 0.5) as u8 + 2),
                egui::Stroke::new(theme::FOCUS_WIDTH, theme::focus_ring()),
                egui::StrokeKind::Outside,
            );
        }
        response.on_hover_text(if on { "on" } else { "off" });
    });
}

/// A colour row: the label on the left, a colour button on the right.
fn colour_row(ui: &mut Ui, label: &str, value: &mut [f32; 3]) {
    theme::row(ui, label, |ui| {
        egui::color_picker::color_edit_button_rgb(ui, value);
    });
}

/// A number between 0 and 1, the same for one frame and one label.
fn random_unit(label: &str, ui: &Ui) -> f32 {
    let time = ui.input(|input| input.time);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in label.bytes().chain(time.to_bits().to_ne_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ((hash >> 40) as f32) / 16_777_216.0
}

/// A random value inside a range.
fn random_in(range: &RangeInclusive<f32>, label: &str, ui: &Ui) -> f32 {
    let unit = random_unit(label, ui);
    range.start() + unit * (range.end() - range.start())
}

fn thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
