//! The look of the finished volume: ramp, tonemap, bloom, depth of field,
//! background and lights.

use serde::{Deserialize, Serialize};

/// One point light in the volume.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LightParams {
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
    /// Radius of the glow in metres.
    pub radius: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub strength: f32,
}

impl Default for LightParams {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            radius: 0.4,
            color: [1.0, 0.75, 0.45],
            strength: 1.0,
        }
    }
}

impl LightParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "light r {:.2}, strength {:.2} at [{:.2}, {:.2}, {:.2}]",
            self.radius, self.strength, self.position[0], self.position[1], self.position[2]
        )
    }
}

/// How many lights the look uses.
pub const MAX_LIGHTS: usize = 8;

/// A ground material preset. Each one sets the floor colours, roughness and
/// checker contrast used by the scene floor and the CLI renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GroundMaterial {
    /// Neutral studio grey, the default for existing projects.
    #[default]
    Studio,
    /// Cool cast concrete.
    Concrete,
    /// Dark charred ash with a faint ember tint.
    Charred,
}

impl GroundMaterial {
    /// Every preset, in menu order.
    pub const ALL: [Self; 3] = [Self::Studio, Self::Concrete, Self::Charred];

    /// The name shown in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Studio => "Studio",
            Self::Concrete => "Concrete",
            Self::Charred => "Charred",
        }
    }

    /// The lowercase name saved in `.ember`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Studio => "studio",
            Self::Concrete => "concrete",
            Self::Charred => "charred",
        }
    }

    /// Parses a preset key or label.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|item| item.key() == text || item.label().eq_ignore_ascii_case(&text))
    }

    /// Checker colour A for the scene floor.
    pub fn color_a(self) -> [f32; 3] {
        match self {
            Self::Studio => [0.20, 0.20, 0.22],
            Self::Concrete => [0.34, 0.33, 0.31],
            Self::Charred => [0.10, 0.085, 0.075],
        }
    }

    /// Checker colour B for the scene floor.
    pub fn color_b(self) -> [f32; 3] {
        match self {
            Self::Studio => [0.07, 0.07, 0.08],
            Self::Concrete => [0.20, 0.20, 0.19],
            Self::Charred => [0.035, 0.030, 0.028],
        }
    }

    /// Roughness of the floor, 0 mirror to 1 matte.
    pub fn roughness(self) -> f32 {
        match self {
            Self::Studio => 0.85,
            Self::Concrete => 0.68,
            Self::Charred => 0.94,
        }
    }

    /// Checker contrast, 0 plain to 1 full checker.
    pub fn checker(self) -> f32 {
        match self {
            Self::Studio => 0.85,
            Self::Concrete => 0.55,
            Self::Charred => 0.95,
        }
    }
}

/// Look settings that belong to the Render node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenderParams {
    /// Cells along one axis for a headless render. The live viewport keeps its
    /// own tier, so a 256³ preset still previews at 128³.
    pub render_resolution: u32,
    /// Samples accumulated per exported or still frame, 1 to 1024.
    pub render_samples: u32,
    /// Render quality tier: `draft`, `balanced` or `high`.
    pub render_quality: String,
    /// Position on the blackbody ramp where emission starts, in temperature
    /// units.
    pub blackbody_ramp_position: f32,
    /// Multiplier on the blackbody emission.
    pub emission_strength: f32,
    /// Ambient light added to the volume.
    pub ambient_light: f32,
    /// Exposure in stops before tone mapping.
    pub exposure: f32,
    /// Colour ramp preset: `blackbody` (default) or the artist ramps `fire`,
    /// `smoke` or `ember`.
    pub ramp: String,
    /// Tone curve preset: `aces`, `filmic` or `linear`.
    pub tonemap: String,
    /// Gamma applied after the tone curve.
    pub gamma: f32,
    /// How much of the glow is added back.
    pub bloom_strength: f32,
    /// Brightness above which the glow starts.
    pub bloom_threshold: f32,
    /// Focus distance in metres.
    pub dof_focus: f32,
    /// Blur amount; zero keeps every depth sharp.
    pub dof_strength: f32,
    /// `flat` or `gradient`.
    pub background: String,
    /// Colour at the top of a gradient background.
    pub background_top: [f32; 3],
    /// Colour at the bottom of a gradient background.
    pub background_bottom: [f32; 3],
    /// Point lights in the volume. At most [`MAX_LIGHTS`] are used.
    pub lights: Vec<LightParams>,
    /// `look` draws the graded look, `legacy` draws the old viewport look.
    pub grade: String,
    /// Output pass of the viewport: `beauty`, `density`, `temperature`,
    /// `velocity`, `pressure`, `matte`, `depth`, `isosurface` or `shaded`.
    pub pass: String,
    /// Density at which the isosurface pass places its shell, 0 to 1.
    pub iso_threshold: f32,
    /// True when an EXR export writes every pass as its own layer, false when
    /// it writes the beauty pass alone.
    pub export_all_passes: bool,
    /// True runs the light march, so the smoke shadows itself. Off draws every
    /// sample lit.
    pub shadows: bool,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_strength: f32,
    /// True lets the smoke shadow the smoke inside the volume.
    pub self_shadow: bool,
    /// How dark the self shadow goes, 1 keeps the full shadow.
    pub self_shadow_strength: f32,
    /// Reach of the density self-shadow march as a fraction of the box
    /// diagonal. 0.65 is the v0.37.0 reach.
    pub self_shadow_distance: f32,
    /// Extra absorption per metre on the light march, on top of the density.
    pub smoke_absorption: f32,
    /// True lets the smoke scatter the key light.
    pub scattering: bool,
    /// Multiplier on the scattered light.
    pub scatter_amount: f32,
    /// Colour of the light the smoke scatters, usually white.
    pub scatter_color: [f32; 3],
    /// Single-scatter albedo of the smoke, per channel.
    pub scatter_albedo: [f32; 3],
    /// Forward/backward scattering anisotropy, -1 to 1. Zero is the
    /// symmetric phase the look shipped with.
    pub scatter_anisotropy: f32,
    /// Steps of the short light march, 0 picks them from the quality setting.
    pub shadow_steps: u32,
    /// Cheap steps of the density self-shadow march; 0 turns it off.
    pub self_shadow_steps: u32,
    /// Multiple scattering fill, 0 keeps the single-scattered shadow.
    pub multiple_scattering: f32,
    /// True colours the emission with [`Self::emission_ramp`].
    pub emission_ramp_on: bool,
    /// What the ramp reads: `temperature` or `density`.
    pub emission_source: String,
    /// Emission control points as `[r, g, b, position]`, position 0 to 1. The
    /// stops match `openember_render::emission_stops`; this crate does not
    /// depend on the renderer, so they are written out here.
    pub emission_ramp: [[f32; 4]; 4],
    /// Variable emission intensity ramp over temperature, as
    /// `[r, g, b, position, intensity]` stops. Empty keeps the four fixed
    /// [`Self::emission_ramp`] stops.
    pub emission_temperature_ramp: Vec<[f32; 5]>,
    /// Variable emission intensity ramp over density, as
    /// `[r, g, b, position, intensity]` stops. Empty keeps the fixed stops.
    pub emission_density_ramp: Vec<[f32; 5]>,
    /// True colours the smoke with [`Self::density_ramp`] over its density.
    pub density_ramp_on: bool,
    /// Density control points as `[r, g, b, position]`, position 0 to 1.
    pub density_ramp: [[f32; 4]; 4],
    /// Angle around the up axis of the key light, in degrees.
    pub light_azimuth: f32,
    /// Angle of the key light above the ground, in degrees.
    pub light_elevation: f32,
    /// Explicit direction the key light travels. When all three are zero the
    /// azimuth and elevation choose the direction.
    pub key_direction: [f32; 3],
    /// Explicit key light colour, 0 to 1 per channel. When all three are zero
    /// [`Self::key_temperature`] chooses the colour.
    pub key_color: [f32; 3],
    /// Explicit ambient light colour. When all three are zero the cool 8000 K
    /// ambient colour is used.
    pub ambient_color: [f32; 3],
    /// Scene grade, style and output.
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
    /// Render node output rows.
    pub alpha_blend: u32,
    pub emissive_alpha: u32,
    pub invert_alpha: u32,
    pub shapes_rendering: u32,
    pub shapes_masking: f32,
    pub invert_shapes_alpha: u32,
    pub volume_occlude_particles: u32,
    pub particles_occlude_volume: u32,
    pub render_volume: u32,
    pub render_particles: u32,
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
    /// 0.18.0: Fuel tab, render motion blur and pass range.
    pub render_fuel: u32,
    pub fuel_min_limit: f32,
    pub fuel_density_scale: f32,
    pub fuel_range_min: f32,
    pub fuel_range_max: f32,
    pub fuel_color: [f32; 3],
    pub motion_blur: f32,
    /// Shutter angle of the motion blur in degrees, 180 is a half-frame.
    pub motion_shutter: f32,
    /// Taps along the velocity per ray sample, 1 to 16.
    pub motion_samples: u32,
    /// Shading node, Lighting advanced.
    pub volumetric_shadow_intensity: f32,
    pub shapes_shadow_intensity: f32,
    pub shadow_density_clamp: f32,
    pub smoke_shadow_density: f32,
    pub smoke_shadow_intensity: f32,
    /// Shading node, Scattering advanced.
    pub flames_contribution: f32,
    pub scattering_radius: f32,
    pub scattering_occlusion: f32,
    pub shadow_softness: f32,
    pub cloud_powder: f32,
    /// Shading node, AO (adv) tab.
    pub ao_active: u32,
    pub ao_intensity: f32,
    pub ao_radius: f32,
    pub ao_direct_scale: f32,
    pub ao_direct_max: f32,
    pub ao_emissive_scale: f32,
    pub ao_emissive_max: f32,
    pub ao_tint: [f32; 3],
    /// Shading node, Flames tab.
    pub render_flames: u32,
    pub flames_remap_min: f32,
    pub flames_remap_max: f32,
    pub flames_remap_ramp: f32,
    pub flames_remap_clamp: u32,
    pub shaping_flames: f32,
    pub shaping_density: f32,
    pub flames_coloring: u32,
    pub flames_colour: [f32; 3],
    pub flames_translucent: u32,
    pub flames_translucent_level: f32,
    pub flames_translucent_width: f32,
    pub flames_min_limit: f32,
    pub flames_density_scale: f32,
    pub flames_opacity: f32,
    /// Shading node, Smoke tab.
    pub render_smoke: u32,
    pub smoke_remap_temperature: u32,
    pub smoke_remap_min: f32,
    pub smoke_remap_max: f32,
    pub smoke_remap_ramp: f32,
    pub smoke_coloring: u32,
    pub smoke_colour: [f32; 3],
    pub smoke_min_limit: f32,
    pub smoke_density_clamp: f32,
    pub smoke_density_scale: f32,
    // ---- 0.22.0 phase 3: stage, light rig and saved showcase camera ----
    /// Blackbody temperature of the warm key light, in kelvin.
    pub key_temperature: f32,
    /// True turns the cool rim light on.
    pub rim_on: bool,
    /// Angle around the up axis of the rim light, in degrees.
    pub rim_azimuth: f32,
    /// Angle of the rim light above the ground, in degrees.
    pub rim_elevation: f32,
    /// Blackbody temperature of the cool rim light, in kelvin.
    pub rim_temperature: f32,
    /// Rim brightness as a fraction of the key brightness.
    pub rim_ratio: f32,
    /// True draws the dark studio backdrop and stage lighting.
    pub stage_on: bool,
    /// True draws the dark rough stage ground with its contact shadow.
    pub stage_ground: bool,
    /// Colour of the stage ground.
    pub stage_ground_color: [f32; 3],
    /// 0 mirror, 1 fully matte.
    pub stage_ground_roughness: f32,
    /// How strongly the volume darkens the stage ground.
    pub stage_contact_shadow: f32,
    /// Strength of the cool environment gradient.
    pub stage_environment: f32,
    /// True uses the saved 3/4 low showcase camera in the CLI render.
    pub camera_on: bool,
    /// Yaw of the saved camera around the subject, in degrees.
    pub camera_yaw: f32,
    /// Pitch of the saved camera above the subject, in degrees.
    pub camera_pitch: f32,
    /// Distance from the subject to the saved camera, in metres.
    pub camera_radius: f32,
    /// Vertical field of view of the saved camera, in degrees. 26 degrees is
    /// about a 44 mm lens on a 36 mm sensor at 16:9.
    pub camera_fov: f32,
    /// Focus point of the saved camera, in metres from the box centre.
    pub camera_target: [f32; 3],
    // ---- 0.52.0 render quality: physical fire and the scene ----
    /// True shades fire through the physical blackbody curve with fuel-weighted
    /// emission, the blue base band and soot absorption.
    pub physical_fire: bool,
    /// Fuel burn rate in inverse seconds used to read the reaction front.
    pub fuel_burn_rate: f32,
    /// Extinction added per unit of hot soot density, 0 to 8.
    pub soot_density: f32,
    /// How much soot absorbs its own emission, 0 to 1.
    pub soot_emission: f32,
    /// Blue chemiluminescence strength at the flame base.
    pub blue_emission: f32,
    /// Temperature in simulation units where the blue band peaks.
    pub blue_temperature: f32,
    /// Kelvin at temperature 0 of the physical blackbody.
    pub temperature_min_k: f32,
    /// Kelvin at temperature 4 of the physical blackbody.
    pub temperature_max_k: f32,
    /// Render-time curl-noise warp of density and temperature, in grid cells.
    pub detail_warp: f32,
    /// True draws the scene floor and sky with the key light shadow.
    pub scene_on: bool,
    /// Checker contrast of the scene floor, 0 plain to 1 full checker.
    pub scene_checker: f32,
    /// Checker cell size in metres.
    pub scene_ground_size: f32,
    /// First checker colour of the scene floor.
    pub scene_ground_a: [f32; 3],
    /// Second checker colour of the scene floor.
    pub scene_ground_b: [f32; 3],
    /// Horizon band softness of the scene sky, in direction.y units.
    pub scene_horizon: f32,
    /// Distance fog density of the scene, 0 turns the fog off.
    pub scene_fog: f32,
    /// Sun shadow strength the floor receives from the volume, 0 to 1.
    pub scene_sun: f32,
    /// Ground material preset, saved as its lowercase key.
    pub ground_material: GroundMaterial,
    /// True draws the floor only as a shadow catcher: the volume shadow is
    /// composited over an invisible floor.
    pub shadow_catcher: bool,
    /// Optional path to a Radiance `.hdr` sky file. Empty uses the gradient.
    pub sky_hdr: String,
    /// True draws the viewport rotation gizmo and allows ring drag orbiting.
    pub rotation_gizmo: bool,
    /// Supersampling factor for stills, 1 to 4.
    pub supersample: u32,
    /// Emissive/absorption split for smoke and fire, 0 to 1. Zero keeps the
    /// old render. Positive values keep the hot flame core bright while the
    /// cooler smoke above it carries the absorption, so smoke does not shroud
    /// the flame.
    #[serde(default)]
    pub smoke_fire_split: f32,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            render_resolution: 256,
            render_samples: 8,
            render_quality: "high".to_string(),
            blackbody_ramp_position: 1.6,
            emission_strength: 0.0,
            ambient_light: 0.04,
            exposure: 1.2,
            ramp: "blackbody".to_string(),
            tonemap: "aces".to_string(),
            gamma: 2.2,
            bloom_strength: 0.25,
            bloom_threshold: 1.2,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: "gradient".to_string(),
            background_top: [0.10, 0.13, 0.17],
            background_bottom: [0.03, 0.04, 0.055],
            lights: Vec::new(),
            grade: "look".to_string(),
            pass: "beauty".to_string(),
            iso_threshold: 0.35,
            export_all_passes: false,
            shadows: true,
            shadow_strength: 1.0,
            self_shadow: true,
            self_shadow_strength: 1.0,
            self_shadow_distance: 0.65,
            smoke_absorption: 2.0,
            scattering: true,
            scatter_amount: 1.0,
            scatter_color: [1.0, 1.0, 1.0],
            scatter_albedo: [0.88, 0.92, 0.96],
            scatter_anisotropy: 0.0,
            shadow_steps: 40,
            self_shadow_steps: 8,
            emission_ramp_on: false,
            emission_source: "temperature".to_string(),
            emission_ramp: [
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 0.28, 0.05, 0.35],
                [1.0, 0.62, 0.18, 0.70],
                [1.0, 0.95, 0.85, 1.0],
            ],
            emission_temperature_ramp: Vec::new(),
            emission_density_ramp: Vec::new(),
            density_ramp_on: false,
            density_ramp: [
                [0.06, 0.07, 0.09, 0.0],
                [0.42, 0.46, 0.52, 0.35],
                [0.82, 0.85, 0.90, 0.70],
                [1.0, 1.0, 1.0, 1.0],
            ],
            light_azimuth: -38.0,
            light_elevation: 46.0,
            key_direction: [0.0; 3],
            key_color: [0.0; 3],
            ambient_color: [0.0; 3],
            vibrance: 0.0,
            brightness: 1.0,
            saturation: 1.0,
            swizzle: 0,
            vignette_width: 0.4,
            vignette_offset: 0.0,
            vignette_roundness: 1.0,
            vignette_intensity: 0.22,
            dithering: 0.4,
            style: 0,
            pixel_size: 8.0,
            quantize_levels: 8.0,
            bloom_radius: 1.0,
            alpha_blend: 0,
            emissive_alpha: 0,
            invert_alpha: 0,
            shapes_rendering: 1,
            shapes_masking: 1.0,
            invert_shapes_alpha: 0,
            volume_occlude_particles: 0,
            particles_occlude_volume: 0,
            render_volume: 1,
            render_particles: 1,
            smoke_range_min: 0.0,
            smoke_range_max: 1.0,
            flames_range_min: 0.0,
            flames_range_max: 1.0,
            temperature_range_min: 0.0,
            temperature_range_max: 1.0,
            depth_min: 0.0,
            depth_max: 100.0,
            mv_outer_blur: 0.0,
            mv_inner_blur: 0.0,
            render_fuel: 0,
            fuel_min_limit: 0.0,
            fuel_density_scale: 1.0,
            fuel_range_min: 0.0,
            fuel_range_max: 1.0,
            fuel_color: [1.0, 0.55, 0.15],
            motion_blur: 0.0,
            motion_shutter: 180.0,
            motion_samples: 4,
            volumetric_shadow_intensity: 1.0,
            shapes_shadow_intensity: 1.0,
            shadow_density_clamp: 0.8,
            smoke_shadow_density: 1.0,
            smoke_shadow_intensity: 1.0,
            flames_contribution: 0.0,
            scattering_radius: 0.0,
            scattering_occlusion: 0.0,
            shadow_softness: 0.0,
            cloud_powder: 0.0,
            ao_active: 0,
            ao_intensity: 0.0,
            ao_radius: 1.5,
            ao_direct_scale: 1.0,
            ao_direct_max: 0.0,
            ao_emissive_scale: 1.0,
            ao_emissive_max: 0.0,
            ao_tint: [0.0; 3],
            render_flames: 1,
            flames_remap_min: 0.0,
            flames_remap_max: 1.0,
            flames_remap_ramp: 1.0,
            flames_remap_clamp: 0,
            shaping_flames: 1.0,
            shaping_density: 1.0,
            flames_coloring: 0,
            flames_colour: [1.0, 0.5, 0.1],
            flames_translucent: 0,
            flames_translucent_level: 1.0,
            flames_translucent_width: 0.5,
            flames_min_limit: 0.0,
            flames_density_scale: 1.0,
            flames_opacity: 1.0,
            render_smoke: 1,
            smoke_remap_temperature: 0,
            smoke_remap_min: 0.0,
            smoke_remap_max: 1.0,
            smoke_remap_ramp: 1.0,
            smoke_coloring: 0,
            smoke_colour: [0.66, 0.68, 0.72],
            multiple_scattering: 0.45,
            smoke_min_limit: 0.0,
            smoke_density_clamp: 0.0,
            smoke_density_scale: 1.0,
            key_temperature: 3000.0,
            rim_on: true,
            rim_azimuth: 140.0,
            rim_elevation: 28.0,
            rim_temperature: 8000.0,
            rim_ratio: 0.34,
            stage_on: true,
            stage_ground: true,
            stage_ground_color: [0.12, 0.135, 0.16],
            stage_ground_roughness: 0.84,
            stage_contact_shadow: 0.85,
            stage_environment: 0.75,
            camera_on: true,
            camera_yaw: 35.0,
            camera_pitch: 10.0,
            camera_radius: 4.6,
            camera_fov: 26.0,
            camera_target: [0.0, -0.12, 0.0],
            physical_fire: true,
            fuel_burn_rate: 3.0,
            soot_density: 1.6,
            soot_emission: 0.65,
            blue_emission: 0.9,
            blue_temperature: 1.2,
            temperature_min_k: 900.0,
            temperature_max_k: 3800.0,
            detail_warp: 1.0,
            scene_on: true,
            scene_checker: 0.80,
            scene_ground_size: 0.25,
            scene_ground_a: [0.21, 0.21, 0.23],
            scene_ground_b: [0.07, 0.07, 0.08],
            scene_horizon: 0.14,
            scene_fog: 0.35,
            scene_sun: 1.0,
            ground_material: GroundMaterial::Studio,
            shadow_catcher: false,
            sky_hdr: String::new(),
            rotation_gizmo: true,
            supersample: 2,
            smoke_fire_split: 0.0,
        }
    }
}

impl RenderParams {
    /// The layers an EXR export writes, in order.
    pub fn export_layers(&self) -> Vec<&'static str> {
        if self.export_all_passes {
            vec![
                "beauty",
                "emission",
                "density",
                "temperature",
                "velocity",
                "motion_vector",
                "depth",
                "normal",
                "shadow",
                "scattering",
            ]
        } else {
            vec!["beauty"]
        }
    }

    /// The output pass, or `beauty` when the name is not one we know.
    pub fn pass_name(&self) -> &str {
        match self.pass.as_str() {
            "density" | "temperature" | "velocity" | "pressure" | "matte" | "depth"
            | "isosurface" | "shaded" | "six-point" | "fuel" | "emission" | "motion_vector"
            | "normal" | "shadow" | "scattering" => self.pass.as_str(),
            _ => "beauty",
        }
    }

    /// True when the node asks for the old viewport look.
    pub fn legacy(&self) -> bool {
        self.grade == "legacy"
    }

    /// The first four lights with a radius above zero.
    pub fn used_lights(&self) -> Vec<LightParams> {
        self.lights
            .iter()
            .filter(|light| light.radius > 0.0)
            .take(MAX_LIGHTS)
            .copied()
            .collect()
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} ramp {:.2}, emission {:.2}, exposure {:.2}, {} tonemap, bloom {:.2}, {} light(s)",
            self.ramp,
            self.blackbody_ramp_position,
            self.emission_strength,
            self.exposure,
            self.tonemap,
            self.bloom_strength,
            self.used_lights().len()
        )
    }
}

#[cfg(test)]
mod ground_material_tests {
    use super::GroundMaterial;

    #[test]
    fn ground_materials_round_trip_and_have_distinct_looks() {
        for material in GroundMaterial::ALL {
            assert_eq!(GroundMaterial::parse(material.key()), Some(material));
            assert_eq!(GroundMaterial::parse(material.label()), Some(material));
        }
        assert_eq!(GroundMaterial::default(), GroundMaterial::Studio);
        assert_eq!(GroundMaterial::parse("nope"), None);
        assert_ne!(
            GroundMaterial::Studio.color_a(),
            GroundMaterial::Concrete.color_a()
        );
        assert_ne!(
            GroundMaterial::Concrete.roughness(),
            GroundMaterial::Charred.roughness()
        );
    }

    #[test]
    fn scene_material_rows_save_and_load_in_a_document() {
        let params = super::RenderParams {
            ground_material: GroundMaterial::Charred,
            shadow_catcher: true,
            sky_hdr: "assets/samples/sky_dusk.hdr".to_string(),
            rotation_gizmo: true,
            ..super::RenderParams::default()
        };
        let text = serde_json::to_string(&params).expect("serialize");
        let back: super::RenderParams = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back.ground_material, GroundMaterial::Charred);
        assert!(back.shadow_catcher);
        assert_eq!(back.sky_hdr, "assets/samples/sky_dusk.hdr");
        assert!(back.rotation_gizmo);
    }
}
