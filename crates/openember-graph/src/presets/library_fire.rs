//! The six flame presets of the library.

use crate::params::{Falloff, RenderParams, ShapeParams, SimulationParams};
use crate::{Document, NodeKind};

use super::library::{base_sim, build, emitter, fire_look, soft_sphere};

/// A small steady flame on a wick.
pub fn candle_document() -> Document {
    let shape = soft_sphere(0.10, [0.0, -0.92, 0.0]);
    let source = emitter(&shape, 1.2, 3.0, [0.0, 2.5, 0.0], 1.2);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 6.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.05,
        temperature_dissipation: 0.25,
        pressure_iterations: 18,
        turbulence: 1.08,
        confinement: 0.5,
        ..base_sim()
    };
    build(
        "candle",
        vec![(shape, source)],
        sim,
        fire_look(3.0, 1.6, 0.7),
        (45, 135),
    )
}

/// A ring of flame with a cool middle.
///
/// The ring is a circle of small flame sources rather than one smooth torus:
/// each source gives a softly noisy tongue, so the wall breaks into flames
/// and the hole in the middle stays readable from a raised 3/4 camera.
pub fn campfire_ring_document() -> Document {
    let mut sources = Vec::new();
    let count = 8;
    for index in 0..count {
        let angle = std::f32::consts::TAU * index as f32 / count as f32 + 0.21;
        let radius = 0.080 + 0.016 * ((index * 7) % 3) as f32;
        let x = 0.40 * angle.sin();
        let z = 0.40 * angle.cos();
        let shape = ShapeParams::sphere(radius, [x, -1.00, z])
            .with_falloff(Falloff::radial(radius * 0.55))
            .with_noise(radius * 0.55, 10.0, 17 + index as u64);
        let fuel = 0.75 + 0.15 * ((index * 3) % 3) as f32;
        let temperature = 2.4 + 0.25 * ((index * 5) % 3) as f32;
        let source = emitter(
            &shape,
            fuel,
            temperature,
            [-x * 0.45, 0.45 + 0.10 * ((index * 5) % 3) as f32, -z * 0.45],
            0.9,
        );
        sources.push((shape, source));
    }
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.3,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.12,
        temperature_dissipation: 0.50,
        pressure_iterations: 18,
        turbulence: 2.4,
        confinement: 1.1,
        ..base_sim()
    };
    build(
        "campfire_ring",
        sources,
        sim,
        RenderParams {
            camera_yaw: 35.0,
            camera_pitch: 26.0,
            camera_radius: 2.55,
            camera_target: [0.0, -0.55, 0.0],
            ..fire_look(1.5, 0.175, 1.0)
        },
        (45, 135),
    )
}

/// A hot exhaust that shoots sideways and down.
pub fn jet_engine_document() -> Document {
    let shape = soft_sphere(0.18, [0.0, -0.20, 0.0]);
    let source = emitter(&shape, 2.6, 3.0, [0.7, -1.0, 0.0], 4.0);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.2,
        vorticity_confinement: 1.6,
        smoke_dissipation: 0.15,
        temperature_dissipation: 0.7,
        pressure_iterations: 20,
        turbulence: 0.04,
        confinement: 1.0,
        ..base_sim()
    };
    build(
        "jet_engine",
        vec![(shape, source)],
        sim,
        fire_look(2.2, 1.7, 0.8),
        (30, 120),
    )
}

/// A short blast from a sphere in the middle of the box.
pub fn explosion_box_document() -> Document {
    let shape = soft_sphere(0.35, [0.0, -0.10, 0.0]);
    let mut source = emitter(&shape, 3.0, 3.5, [0.0, 1.0, 0.0], 3.0);
    source.duration = Some(0.12);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.0,
        vorticity_confinement: 2.6,
        smoke_dissipation: 0.08,
        temperature_dissipation: 0.4,
        pressure_iterations: 20,
        turbulence: 0.60,
        confinement: 1.2,
        ..base_sim()
    };
    build(
        "explosion_box",
        vec![(shape, source)],
        sim,
        RenderParams {
            camera_radius: 4.0,
            camera_target: [0.0, 0.38, 0.0],
            ..fire_look(1.7, 0.55, 0.6)
        },
        (20, 110),
    )
}

/// A fast, flat flash that leaves a thin trail.
pub fn muzzle_flash_document() -> Document {
    let shape = soft_sphere(0.16, [0.0, -0.10, 0.0]);
    let mut source = emitter(&shape, 5.0, 5.0, [1.0, 0.2, 0.0], 6.0);
    source.duration = Some(0.10);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.2,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.5,
        temperature_dissipation: 1.2,
        pressure_iterations: 18,
        turbulence: 0.04,
        confinement: 0.6,
        ..base_sim()
    };
    build(
        "muzzle_flash",
        vec![(shape, source)],
        sim,
        RenderParams {
            bloom_strength: 0.30,
            ..fire_look(1.9, 1.2, 0.9)
        },
        (4, 94),
    )
}

/// A tall, narrow, spinning column of fire.
pub fn fire_tornado_document() -> Document {
    let shape = ShapeParams::cylinder(0.11, 0.35, true, [0.0, -0.78, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let source = emitter(&shape, 9.0, 4.0, [0.0, 6.0, 0.0], 2.2);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 9.0,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.10,
        temperature_dissipation: 0.25,
        pressure_iterations: 20,
        turbulence: 1.62,
        confinement: 1.2,
        wind: [0.0, 0.0, 0.0],
        ..base_sim()
    };
    build(
        "fire_tornado",
        vec![(shape, source)],
        sim,
        fire_look(2.0, 0.7, 1.4),
        (50, 140),
    )
}

/// The Render node of a document, so a scene preset can tune its look.
fn render_params(document: &mut Document) -> Option<&mut RenderParams> {
    let id = document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Render(_) => Some(node.id),
            _ => None,
        })?;
    match &mut document.graph.node_mut(id)?.kind {
        NodeKind::Render(params) => Some(params),
        _ => None,
    }
}

/// 0.52.0 Scene: the Campfire Ring on a lit checker floor under a sky, shaded
/// with the physical blackbody, fuel-weighted emission and soot absorption.
pub fn scene_campfire_document() -> Document {
    let mut document = campfire_ring_document();
    document.name = "scene_campfire".to_string();
    if let Some(params) = render_params(&mut document) {
        params.physical_fire = true;
        params.scene_on = true;
        params.scene_checker = 0.85;
        params.scene_ground_size = 0.24;
        params.scene_ground_a = [0.30, 0.29, 0.28];
        params.scene_ground_b = [0.11, 0.11, 0.12];
        params.scene_horizon = 0.18;
        params.scene_fog = 0.50;
        params.scene_sun = 1.0;
        params.background_top = [0.045, 0.065, 0.12];
        params.background_bottom = [0.015, 0.02, 0.035];
        params.exposure = 0.7;
        params.emission_strength = 0.55;
        params.tonemap = "aces".to_string();
        params.bloom_strength = 0.35;
        params.bloom_threshold = 1.0;
        params.soot_density = 1.8;
        params.soot_emission = 0.6;
        params.blue_emission = 1.2;
        params.blue_temperature = 0.9;
        params.fuel_burn_rate = 3.0;
        params.temperature_min_k = 950.0;
        params.temperature_max_k = 3200.0;
        params.detail_warp = 1.2;
        params.light_azimuth = -48.0;
        params.light_elevation = 38.0;
        params.key_temperature = 3200.0;
        params.ambient_light = 0.08;
        params.rim_on = true;
        params.rim_ratio = 0.34;
        params.rim_temperature = 7000.0;
        params.stage_on = true;
        params.stage_ground = true;
        params.stage_ground_color = [0.12, 0.135, 0.16];
        params.camera_on = true;
        params.camera_yaw = 34.0;
        params.camera_pitch = 9.0;
        params.camera_radius = 4.2;
        params.camera_fov = 28.0;
        params.camera_target = [0.0, -0.35, 0.0];
        params.render_resolution = 128;
        params.render_samples = 32;
        params.supersample = 2;
    }
    document
}

/// 0.52.0 Scene Plume: the EmberGen-style plume. It simulates at 256^3
/// (Quality) with MacCormack advection, vorticity confinement and three
/// octaves of sub-grid curl noise, and stands on the checker floor.
pub fn scene_plume_document() -> Document {
    let mut document = super::plume::plume_document();
    document.name = "scene_plume".to_string();
    let sim = super::plume::plume_sim();
    let id = document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Simulation(_) => Some(node.id),
            _ => None,
        });
    if let Some(id) = id
        && let Some(node) = document.graph.node_mut(id)
        && let NodeKind::Simulation(params) = &mut node.kind
    {
        params.grid_resolution = 256;
        params.ignition_temperature = 0.0;
        params.mac_cormack = true;
        params.vorticity_confinement = 2.4;
        params.confinement = 1.6;
        params.subgrid_strength = 0.7;
        params.subgrid_scale = 3.0;
        params.subgrid_octaves = 3;
        params.buoyancy = sim.buoyancy.max(1.9);
        params.turbulence = 0.35;
    }
    if let Some(params) = render_params(&mut document) {
        params.physical_fire = true;
        params.scene_on = true;
        params.scene_checker = 0.85;
        params.scene_ground_size = 0.24;
        params.scene_ground_a = [0.30, 0.29, 0.28];
        params.scene_ground_b = [0.11, 0.11, 0.12];
        params.scene_horizon = 0.18;
        params.scene_fog = 0.50;
        params.scene_sun = 1.0;
        params.background_top = [0.045, 0.065, 0.12];
        params.background_bottom = [0.015, 0.02, 0.035];
        params.exposure = 0.8;
        params.emission_strength = 2.6;
        params.tonemap = "aces".to_string();
        params.bloom_strength = 0.32;
        params.bloom_threshold = 1.0;
        params.soot_density = 1.6;
        params.soot_emission = 0.6;
        params.blue_emission = 1.1;
        params.blue_temperature = 0.9;
        params.fuel_burn_rate = 3.0;
        params.temperature_min_k = 950.0;
        params.temperature_max_k = 3200.0;
        params.detail_warp = 1.2;
        params.light_azimuth = -48.0;
        params.light_elevation = 38.0;
        params.key_temperature = 3200.0;
        params.ambient_light = 0.08;
        params.rim_on = true;
        params.rim_ratio = 0.34;
        params.rim_temperature = 7000.0;
        params.stage_on = true;
        params.stage_ground = true;
        params.stage_ground_color = [0.12, 0.135, 0.16];
        params.camera_on = true;
        params.camera_yaw = 32.0;
        params.camera_pitch = 7.0;
        params.camera_radius = 4.4;
        params.camera_fov = 28.0;
        params.camera_target = [0.0, 0.05, 0.0];
        params.render_resolution = 256;
        params.render_samples = 32;
        params.supersample = 2;
    }
    document
}
