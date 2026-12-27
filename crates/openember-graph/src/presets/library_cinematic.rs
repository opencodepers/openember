//! Three cinematic presets tuned on rendered frames: a slow rolling smoke,
//! an explosive fireball and a close candle flame.
//!
//! Every preset follows the look contract in `docs/LOOK-SPEC.md`: a saved 3/4
//! low camera with a 40-50 mm lens, a warm key, a cool rim, a dark studio
//! stage with a gradient backdrop, and exposure and bloom in the showcase
//! range. They render at 128^3 so the saved preview frames match the project.

use crate::Document;
use crate::params::{RenderParams, ShapeParams, SimulationParams};

use super::library::{base_sim, build, emitter, soft_sphere};

/// A slow, wide billow of unlit smoke that rolls over itself on a dark stage.
///
/// Low buoyancy and a closed, heavy turbulence field keep the plume folding
/// instead of jetting upward; the warm key sits behind the right shoulder and
/// the cool rim picks out the thin top and left edge.
pub fn rolling_smoke_document() -> Document {
    let shape = soft_sphere(0.34, [0.0, -0.78, 0.0]);
    let source = emitter(&shape, 3.4, 0.45, [0.0, 1.15, 0.0], 1.15);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.25,
        vorticity_confinement: 3.4,
        smoke_dissipation: 0.012,
        temperature_dissipation: 0.30,
        pressure_iterations: 20,
        turbulence: 1.55,
        confinement: 1.5,
        wind: [0.08, 0.0, 0.03],
        ..base_sim()
    };
    let look = RenderParams {
        render_resolution: 128,
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        ambient_light: 0.025,
        exposure: 2.75,
        bloom_strength: 0.05,
        bloom_threshold: 1.25,
        multiple_scattering: 0.30,
        background: "gradient".to_string(),
        background_top: [0.085, 0.105, 0.135],
        background_bottom: [0.018, 0.022, 0.030],
        light_azimuth: 138.0,
        light_elevation: 22.0,
        key_temperature: 3000.0,
        rim_on: true,
        rim_azimuth: 198.0,
        rim_elevation: 24.0,
        rim_temperature: 8200.0,
        rim_ratio: 0.44,
        stage_on: true,
        stage_ground: true,
        stage_ground_color: [0.10, 0.12, 0.15],
        stage_ground_roughness: 0.86,
        stage_contact_shadow: 0.9,
        stage_environment: 0.72,
        camera_on: true,
        camera_yaw: 32.0,
        camera_pitch: 11.0,
        camera_radius: 3.9,
        camera_fov: 26.0,
        camera_target: [0.0, -0.04, 0.0],
        ..RenderParams::default()
    };
    build("rolling_smoke", vec![(shape, source)], sim, look, (30, 150))
}

/// A short, hot fireball that tears into a ragged dark smoke shell.
///
/// The blast is a single brief sphere source with high fuel and temperature,
/// a strong vorticity field and enough turbulence to break the shell apart
/// after the first frames. The warm key grazes the core while the cool blue
/// rim outlines the smoke.
pub fn fireball_document() -> Document {
    let shape = soft_sphere(0.34, [0.0, -0.16, 0.0]);
    let mut source = emitter(&shape, 2.4, 3.2, [0.0, 0.45, 0.0], 2.4);
    source.duration = Some(0.11);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.0,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.08,
        temperature_dissipation: 0.55,
        pressure_iterations: 22,
        turbulence: 0.85,
        confinement: 1.5,
        ..base_sim()
    };
    let look = RenderParams {
        render_resolution: 128,
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 0.82,
        emission_strength: 0.46,
        ambient_light: 0.03,
        exposure: 1.65,
        bloom_strength: 0.30,
        bloom_threshold: 1.25,
        background: "gradient".to_string(),
        background_top: [0.075, 0.048, 0.040],
        background_bottom: [0.014, 0.012, 0.014],
        light_azimuth: -36.0,
        light_elevation: 46.0,
        key_temperature: 3100.0,
        rim_on: true,
        rim_azimuth: 142.0,
        rim_elevation: 26.0,
        rim_temperature: 8400.0,
        rim_ratio: 0.36,
        stage_on: true,
        stage_ground: true,
        stage_ground_color: [0.11, 0.115, 0.13],
        stage_ground_roughness: 0.84,
        stage_contact_shadow: 0.9,
        stage_environment: 0.70,
        camera_on: true,
        camera_yaw: 36.0,
        camera_pitch: 14.0,
        camera_radius: 4.8,
        camera_fov: 26.0,
        camera_target: [0.0, 0.12, 0.0],
        ..RenderParams::default()
    };
    build("fireball", vec![(shape, source)], sim, look, (12, 112))
}

/// A small steady candle flame: a warm teardrop on a dark tabletop.
///
/// The source is a tight wick-sized sphere with high buoyancy and a gentle
/// wobble; the camera sits close and low so the flame fills the frame against
/// a nearly black backdrop.
pub fn candle_flame_document() -> Document {
    let wick = ShapeParams::sphere(0.095, [0.0, -0.88, 0.0])
        .with_falloff(crate::params::Falloff::radial(0.045))
        .with_noise(0.018, 11.0, 23);
    let source = emitter(&wick, 0.95, 2.5, [0.0, 0.45, 0.0], 0.90);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.15,
        vorticity_confinement: 1.1,
        smoke_dissipation: 1.40,
        temperature_dissipation: 3.60,
        pressure_iterations: 18,
        turbulence: 0.45,
        confinement: 0.50,
        ..base_sim()
    };
    let look = RenderParams {
        render_resolution: 128,
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 0.85,
        emission_strength: 1.15,
        ambient_light: 0.02,
        exposure: 1.85,
        bloom_strength: 0.20,
        bloom_threshold: 1.20,
        background: "gradient".to_string(),
        background_top: [0.050, 0.042, 0.045],
        background_bottom: [0.010, 0.009, 0.012],
        light_azimuth: -42.0,
        light_elevation: 44.0,
        key_temperature: 2900.0,
        rim_on: true,
        rim_azimuth: 148.0,
        rim_elevation: 30.0,
        rim_temperature: 7200.0,
        rim_ratio: 0.30,
        stage_on: true,
        stage_ground: true,
        stage_ground_color: [0.09, 0.10, 0.13],
        stage_ground_roughness: 0.82,
        stage_contact_shadow: 0.92,
        stage_environment: 0.68,
        camera_on: true,
        camera_yaw: 26.0,
        camera_pitch: 8.0,
        camera_radius: 2.35,
        camera_fov: 25.0,
        camera_target: [0.0, -0.66, 0.0],
        ..RenderParams::default()
    };
    build("candle_flame", vec![(wick, source)], sim, look, (45, 165))
}
