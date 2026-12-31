//! Scene JSON, version 1.

use std::fs;
use std::path::{Path, PathBuf};

use openember_core::SimParams;
use serde::{Deserialize, Serialize};

use crate::ExportError;

/// The only scene version this build reads and writes.
pub const SCENE_VERSION: u32 = 1;

/// Scene files shipped with the app.
pub const PRESET_NAMES: [&str; 4] = ["plume", "explosion", "candle", "chimney"];

/// A complete scene: parameters, look and the preset it came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// Format version. Must be 1.
    pub version: u32,
    /// Name of the source preset, for example `plume`.
    pub preset: String,
    /// Solver parameters.
    pub sim: SceneSim,
    /// Render settings.
    pub render: SceneRender,
}

/// All `SimParams` fields, copied so the frozen core type stays untouched.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneSim {
    /// Simulation time step in seconds.
    pub dt: f32,
    /// Solver substeps per step.
    pub substeps: u32,
    /// Upward force per temperature unit.
    pub buoyancy: f32,
    /// Vorticity confinement strength.
    pub vorticity: f32,
    /// Cooling rate.
    pub cooling: f32,
    /// Ambient temperature.
    pub ambient_temperature: f32,
    /// Density removed per second.
    pub density_dissipation: f32,
    /// Gravity in metres per second squared.
    pub gravity: [f32; 3],
    /// Constant wind in metres per second.
    pub wind: [f32; 3],
    /// Ignition temperature.
    pub ignition_temperature: f32,
    /// Turbulence strength.
    pub turbulence: f32,
    /// Velocity damping per second.
    pub velocity_damping: f32,
    /// Jacobi iterations.
    pub pressure_iterations: u32,
    /// MacCormack correction.
    pub mac_cormack: bool,
    /// Enables four-stage Runge-Kutta advection.
    #[serde(default)]
    pub rk4: bool,
    /// Turbulence seed.
    pub turbulence_seed: u32,
    /// Burner hole count.
    #[serde(default = "default_burner_holes")]
    pub burner_holes: u32,
    /// Burner hole spacing in metres.
    #[serde(default = "default_burner_spacing")]
    pub burner_spacing: f32,
    /// Extra confinement strength.
    #[serde(default)]
    pub confinement: f32,
    /// Projection relaxation per sweep.
    #[serde(default = "default_relax")]
    pub projection_relax: f32,
    /// Sub-grid turbulence strength.
    #[serde(default)]
    pub subgrid_strength: f32,
    /// Sub-grid turbulence wavelength, in cells.
    #[serde(default = "default_subgrid_scale")]
    pub subgrid_scale: f32,
    /// Sub-grid turbulence octaves.
    #[serde(default = "default_subgrid_octaves")]
    pub subgrid_octaves: u32,
    /// Adaptive substep count from the CFL rule.
    #[serde(default = "default_adaptive_substeps")]
    pub adaptive_substeps: bool,
    /// Courant number the adaptive substep count holds.
    #[serde(default = "default_cfl")]
    pub cfl: f32,
    /// Most substeps one frame may take when adaptive substepping is on.
    /// Zero in an older scene means the fixed `substeps` value is the cap.
    #[serde(default)]
    pub max_substeps: u32,
    /// Spatial frequency of the built-in turbulence force, cycles per cell.
    #[serde(default = "default_turbulence_frequency")]
    pub turbulence_frequency: f32,
    /// Octaves of the built-in turbulence force.
    #[serde(default = "default_turbulence_octaves")]
    pub turbulence_octaves: u32,
    /// Time scale of the built-in turbulence force's slow twist and shear.
    #[serde(default = "default_turbulence_time_scale")]
    pub turbulence_time_scale: f32,
    /// Fast single-level pressure projection switch (v0.59.0).
    #[serde(default)]
    pub fast_projection: bool,
    /// Pressure residual tolerance for the CPU solver (v0.59.0).
    #[serde(default = "default_pressure_tolerance")]
    pub pressure_tolerance: f32,
    /// Thin-sheet flame curl strength in inverse seconds (v0.60.0).
    #[serde(default)]
    pub flame_curl: f32,
    /// Thin-sheet flame tear threshold in inverse seconds (v0.60.0).
    #[serde(default)]
    pub flame_tear: f32,
}

fn default_subgrid_octaves() -> u32 {
    1
}

fn default_adaptive_substeps() -> bool {
    true
}

fn default_cfl() -> f32 {
    0.5
}

fn default_turbulence_frequency() -> f32 {
    0.25
}

fn default_turbulence_octaves() -> u32 {
    2
}

fn default_turbulence_time_scale() -> f32 {
    1.0
}

fn default_pressure_tolerance() -> f32 {
    0.05
}

fn default_relax() -> f32 {
    1.0
}

fn default_subgrid_scale() -> f32 {
    4.0
}

fn default_burner_holes() -> u32 {
    1
}

fn default_burner_spacing() -> f32 {
    0.22
}

impl From<&SimParams> for SceneSim {
    fn from(params: &SimParams) -> Self {
        Self {
            dt: params.dt,
            substeps: params.substeps,
            buoyancy: params.buoyancy,
            vorticity: params.vorticity,
            cooling: params.cooling,
            ambient_temperature: params.ambient_temperature,
            density_dissipation: params.density_dissipation,
            gravity: params.gravity,
            wind: params.wind,
            ignition_temperature: params.ignition_temperature,
            turbulence: params.turbulence,
            velocity_damping: params.velocity_damping,
            pressure_iterations: params.pressure_iterations,
            mac_cormack: params.mac_cormack,
            rk4: params.rk4,
            turbulence_seed: params.turbulence_seed,
            burner_holes: params.burner_holes,
            burner_spacing: params.burner_spacing,
            confinement: params.confinement,
            projection_relax: params.projection_relax,
            subgrid_strength: params.subgrid_strength,
            subgrid_scale: params.subgrid_scale,
            subgrid_octaves: params.subgrid_octaves,
            adaptive_substeps: params.adaptive_substeps,
            cfl: params.cfl,
            max_substeps: params.max_substeps,
            turbulence_frequency: params.turbulence_frequency,
            turbulence_octaves: params.turbulence_octaves,
            turbulence_time_scale: params.turbulence_time_scale,
            fast_projection: params.fast_projection,
            pressure_tolerance: params.pressure_tolerance,
            flame_curl: params.flame_curl,
            flame_tear: params.flame_tear,
        }
    }
}

impl SceneSim {
    /// Copies the fields back to the frozen solver type.
    pub fn to_params(self) -> SimParams {
        SimParams {
            dt: self.dt,
            substeps: self.substeps,
            buoyancy: self.buoyancy,
            vorticity: self.vorticity,
            cooling: self.cooling,
            ambient_temperature: self.ambient_temperature,
            density_dissipation: self.density_dissipation,
            gravity: self.gravity,
            wind: self.wind,
            ignition_temperature: self.ignition_temperature,
            turbulence: self.turbulence,
            velocity_damping: self.velocity_damping,
            pressure_iterations: self.pressure_iterations,
            mac_cormack: self.mac_cormack,
            rk4: self.rk4,
            turbulence_seed: self.turbulence_seed,
            adaptive_substeps: self.adaptive_substeps,
            burner_holes: self.burner_holes,
            burner_spacing: self.burner_spacing,
            confinement: self.confinement,
            projection_relax: self.projection_relax,
            subgrid_strength: self.subgrid_strength,
            subgrid_scale: self.subgrid_scale,
            subgrid_octaves: self.subgrid_octaves,
            cfl: if self.cfl.is_finite() && self.cfl > 0.0 {
                self.cfl
            } else {
                0.5
            },
            max_substeps: if self.max_substeps == 0 {
                self.substeps.max(1)
            } else {
                self.max_substeps.max(1)
            },
            turbulence_frequency: if self.turbulence_frequency.is_finite()
                && self.turbulence_frequency > 0.0
            {
                self.turbulence_frequency
            } else {
                0.25
            },
            turbulence_octaves: self.turbulence_octaves.clamp(1, 4),
            turbulence_time_scale: if self.turbulence_time_scale.is_finite() {
                self.turbulence_time_scale.max(0.0)
            } else {
                1.0
            },
            reaction_sheet: 0.0,
            sheet_thickness: 0.25,
            fast_projection: self.fast_projection,
            flame_curl: if self.flame_curl.is_finite() {
                self.flame_curl.clamp(0.0, 8.0)
            } else {
                0.0
            },
            flame_tear: if self.flame_tear.is_finite() {
                self.flame_tear.clamp(0.0, 50.0)
            } else {
                0.0
            },
            pressure_tolerance: if self.pressure_tolerance.is_finite() {
                self.pressure_tolerance.clamp(0.0, 10.0)
            } else {
                0.05
            },
        }
    }
}

/// Render settings stored in a scene.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneRender {
    /// Exposure in stops before tone mapping.
    pub exposure: f32,
    /// Extinction per density unit per metre.
    pub smoke_sigma: f32,
    /// Blackbody emission multiplier.
    pub emission: f32,
    /// Emission start temperature.
    pub fire_threshold: f32,
    /// Camera distance multiplier.
    pub zoom: f32,
}

impl Default for SceneRender {
    fn default() -> Self {
        Self {
            exposure: 1.2,
            smoke_sigma: 7.0,
            emission: 0.0,
            fire_threshold: 1.6,
            zoom: 1.0,
        }
    }
}

impl Scene {
    /// Builds a version 1 scene from live values.
    pub fn new(preset: &str, sim: &SimParams, render: SceneRender) -> Self {
        Self {
            version: SCENE_VERSION,
            preset: preset.to_owned(),
            sim: SceneSim::from(sim),
            render,
        }
    }
}

/// Saves a scene as pretty JSON.
pub fn save_scene(path: &Path, scene: &Scene) -> Result<(), ExportError> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let mut scene = scene.clone();
    scene.version = SCENE_VERSION;
    let text =
        serde_json::to_string_pretty(&scene).map_err(|source| ExportError::Json { source })?;
    fs::write(path, text).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads a scene file and checks its version.
pub fn load_scene(path: &Path) -> Result<Scene, ExportError> {
    let text = fs::read_to_string(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_scene(&text)
}

/// Parses scene JSON. Unknown fields are ignored by serde.
pub fn parse_scene(text: &str) -> Result<Scene, ExportError> {
    let scene: Scene = serde_json::from_str(text).map_err(|source| ExportError::Json { source })?;
    if scene.version != SCENE_VERSION {
        return Err(ExportError::SceneVersion {
            found: scene.version,
        });
    }
    Ok(scene)
}

/// Path of a shipped preset.
pub fn preset_path(name: &str) -> PathBuf {
    Path::new("presets").join(format!("{name}.json"))
}

/// Loads one of the shipped presets.
pub fn load_preset(name: &str) -> Result<Scene, ExportError> {
    if !PRESET_NAMES.contains(&name) {
        return Err(ExportError::UnknownPreset {
            name: name.to_owned(),
        });
    }
    load_scene(&preset_path(name))
}
