//! The six flame presets of the library.

use crate::params::{Falloff, RenderParams, ShapeParams, SimulationParams};
use crate::{Document, NodeKind};

use super::library::{base_sim, build, emitter, fire_look, soft_sphere};

/// A small steady flame on a wick: a flat disc of fuel at the wick base and a
/// thin wick column of hot gas above it.
///
/// The disc is a `Ring` with `ring_inner` 0 m, `ring_width` 0.11 m and
/// `ring_thickness` 0.03 m at y -0.96 m, torn by noise of strength 0.35 at
/// 4 grids cells per feature, 2 octaves, seed 7: fuel 0.7, temperature 1.6,
/// velocity [0, 1.2, 0] at rate 0.9. The wick column is a sphere of radius
/// 0.035 m at y -0.86 m: fuel 1.3, temperature 3.4, velocity [0, 2.2, 0] at
/// rate 1.4.
pub fn candle_document() -> Document {
    let disc = ShapeParams {
        ring_noise: 0.35,
        ring_noise_scale: 4.0,
        ring_noise_octaves: 2,
        ring_noise_seed: 7,
        ..ShapeParams::ring(0.0, 0.11, 0.03, [0.0, -0.96, 0.0])
    };
    let disc_source = emitter(&disc, 0.7, 1.6, [0.0, 1.2, 0.0], 0.9);
    let wick = soft_sphere(0.035, [0.0, -0.86, 0.0]);
    let wick_source = emitter(&wick, 1.3, 3.4, [0.0, 2.2, 0.0], 1.4);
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
        vec![(disc, disc_source), (wick, wick_source)],
        sim,
        fire_look(3.0, 1.6, 0.7),
        (45, 135),
    )
}

/// A ring of flame with a cool middle, emitted from one thin annulus.
///
/// A campfire is a ring of logs, so the fuel comes from one thin flat ring and
/// not from separate round puffs: `ring_inner` 0.34 m, `ring_width` 0.07 m and
/// `ring_thickness` 0.045 m at y -1.02 m, one fuel source with fuel 2.0,
/// temperature 1.4, velocity [0, 3.2, 0] at rate 2.0 (6.4 m/s up). Seeded
/// noise of strength 0.85 at 8 grid cells per feature, 3 octaves, seed 17, tears the fuel rate
/// and the injection velocity so the annulus breaks into separate tongues.
/// The hole in the middle stays open from a raised 3/4 camera.
pub fn campfire_ring_document() -> Document {
    let shape = ShapeParams {
        ring_noise: 0.85,
        ring_noise_scale: 8.0,
        ring_noise_octaves: 3,
        ring_noise_seed: 17,
        ..ShapeParams::ring(0.34, 0.07, 0.045, [0.0, -1.02, 0.0])
    };
    let source = emitter(&shape, 2.0, 1.4, [0.0, 3.2, 0.0], 2.0);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 4.0,
        vorticity_confinement: 4.0,
        smoke_dissipation: 0.02,
        temperature_dissipation: 0.6,
        pressure_iterations: 18,
        turbulence: 2.8,
        confinement: 1.3,
        ..base_sim()
    };
    build(
        "campfire_ring",
        vec![(shape, source)],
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
        params.scene_ground_b = [0.10, 0.35, 0.60];
        params.scene_horizon = 0.18;
        params.scene_fog = 0.50;
        params.scene_sun = 1.0;
        // 0.58.0 smoke column: a brighter blue dusk sky behind the soot plume.
        params.background_top = [0.16, 0.26, 0.42];
        params.background_bottom = [0.25, 0.30, 0.38];
        // 0.54.0 three-tone look: the blackbody spans 900 K to 5600 K over
        // temperature 0 to 4.0, the core keeps a yellow-white shoulder
        // without clipping, and the blue band peaks at temperature 0.85.
        // 0.58.0: the hot gate adds yellow-white (R > G > B), smoke colour is
        // explicit dark soot, and the emission is raised for the thinner
        // reaction-sheet flame.
        params.exposure = 1.0;
        params.emission_strength = 3.2;
        params.tonemap = "aces".to_string();
        params.bloom_strength = 0.0;
        params.bloom_threshold = 1.2;
        params.soot_density = 10.0;
        params.soot_emission = 0.7;
        params.blue_emission = 2.6;
        params.blue_temperature = 1.2;
        params.fuel_burn_rate = 3.2;
        params.temperature_min_k = 900.0;
        params.temperature_max_k = 5600.0;
        params.detail_warp = 3.0;
        params.smoke_fire_split = 0.9;
        params.smoke_coloring = 1;
        params.smoke_colour = [0.12, 0.13, 0.16];
        params.scatter_albedo = [0.60, 0.61, 0.65];
        params.smoke_density_scale = 1.6;
        params.self_shadow = true;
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
        params.camera_radius = 2.0;
        params.camera_fov = 28.0;
        params.camera_pitch = 12.0;
        params.camera_radius = 2.57;
        params.camera_fov = 28.0;
        params.camera_target = [0.0, -0.35, 0.0];
        params.render_resolution = 128;
        params.render_samples = 32;
        params.supersample = 2;
    }
    // 0.58.0 flame sheets: the ring burns in a thin reaction band and the
    // emitter injects a fast flat fuel sheet from above the annulus.
    let ids: Vec<_> = document.graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        match &mut node.kind {
            NodeKind::Emitter(emitter) => {
                emitter.fuel = 1.4;
                emitter.temperature = 1.20;
                emitter.velocity = [0.0, 4.5, 0.0];
                emitter.velocity_rate = 2.4;
                emitter.flame_sheet = 0.60;
                emitter.sheet_speed = 1.2;
                emitter.sheet_height = 0.05;
                emitter.soot = 0.60;
            }
            NodeKind::Simulation(sim) => {
                // 0.59.0: a thinner, faster reaction band was tried and
                // rejected: the darker broken-up sheet cut the edge-gradient
                // mean (116.0 vs 164.1 at 128³), so the v0.58.0 tune stays.
                sim.ignition_temperature = 0.40;
                sim.reaction_sheet = 12.0;
                sim.sheet_thickness = 0.12;
                sim.flame_curl = 3.2;
                sim.flame_tear = 6.0;
                sim.smoke_dissipation = 0.0;
                sim.temperature_dissipation = 0.80;
                sim.buoyancy = 5.5;
                sim.vorticity_confinement = 6.0;
                sim.turbulence = 4.0;
                sim.confinement = 2.0;
            }
            _ => {}
        }
    }
    document
}

/// 0.54.0 Scene Plume: the EmberGen-style plume, emitted from a flat disc
/// with a strong upward velocity and a low-frequency sway.
///
/// Source: a `Ring` disc with `ring_inner` 0.26 m, `ring_width` 0.08 m and
/// `ring_thickness` 0.05 m at y -1.02 m, fuel 2.4, temperature 1.4, velocity
/// [0, 3.2, 0] at rate 2.0 (6.4 m/s upward), torn by noise of strength 0.80
/// at 8 grid cells per feature, 3 octaves, seed 41. Sway: a low-frequency
/// turbulence force (strength 0.35, scale 0.45, seed 91) bends the column,
/// with a finer turbulence force (strength 0.25, scale 1.3, seed 7301) on top.
/// It simulates at 256^3 (Quality) with MacCormack advection, vorticity
/// confinement and three octaves of sub-grid curl noise, on the checker floor.
pub fn scene_plume_document() -> Document {
    let shape = ShapeParams {
        ring_noise: 0.80,
        ring_noise_scale: 8.0,
        ring_noise_octaves: 3,
        ring_noise_seed: 41,
        ..ShapeParams::ring(0.26, 0.08, 0.05, [0.0, -1.02, 0.0])
    };
    let mut source = emitter(&shape, 1.2, 1.20, [0.0, 4.5, 0.0], 2.4);
    source.flame_sheet = 0.60;
    source.sheet_speed = 1.2;
    source.sheet_height = 0.05;
    source.soot = 0.60;
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 5.5,
        vorticity_confinement: 6.0,
        smoke_dissipation: 0.0,
        temperature_dissipation: 0.80,
        pressure_iterations: 18,
        turbulence: 2.0,
        confinement: 2.0,
        grid_resolution: 256,
        subgrid_strength: 0.7,
        subgrid_scale: 3.0,
        subgrid_octaves: 3,
        ignition_temperature: 0.40,
        reaction_sheet: 12.0,
        sheet_thickness: 0.12,
        flame_curl: 3.2,
        flame_tear: 6.0,
        ..base_sim()
    };
    let mut graph = crate::Graph::default();
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    let sway = graph
        .add_node(NodeKind::Force(crate::params::ForceParams {
            kind: crate::params::ForceKind::Turbulence,
            strength: 0.35,
            scale: 0.45,
            seed: 91,
            ..crate::params::ForceParams::default()
        }))
        .expect("a force always fits");
    let fine = graph
        .add_node(NodeKind::Force(crate::params::ForceParams {
            kind: crate::params::ForceKind::Turbulence,
            strength: 0.25,
            scale: 1.3,
            seed: 7301,
            ..crate::params::ForceParams::default()
        }))
        .expect("a force always fits");
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let render_node = graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("the render node always fits");
    super::link(
        &mut graph,
        shape_node,
        crate::pin::PinKind::Shape,
        emitter_node,
    );
    super::link(
        &mut graph,
        emitter_node,
        crate::pin::PinKind::Emitter,
        simulation,
    );
    super::link(&mut graph, sway, crate::pin::PinKind::Force, simulation);
    super::link(&mut graph, fine, crate::pin::PinKind::Force, simulation);
    super::link(
        &mut graph,
        simulation,
        crate::pin::PinKind::Simulation,
        render_node,
    );
    let mut document = Document::new("scene_plume", graph);
    if let Some(params) = render_params(&mut document) {
        params.physical_fire = true;
        params.scene_on = true;
        params.scene_checker = 0.85;
        params.scene_ground_size = 0.24;
        params.scene_ground_a = [0.30, 0.29, 0.28];
        params.scene_ground_b = [0.10, 0.35, 0.60];
        params.scene_horizon = 0.18;
        params.scene_fog = 0.50;
        params.scene_sun = 1.0;
        params.background_top = [0.16, 0.26, 0.42];
        params.background_bottom = [0.25, 0.30, 0.38];
        params.exposure = 1.0;
        params.emission_strength = 3.6;
        params.tonemap = "aces".to_string();
        params.bloom_strength = 0.0;
        params.bloom_threshold = 1.2;
        params.soot_density = 10.0;
        params.soot_emission = 0.7;
        params.blue_emission = 2.6;
        params.blue_temperature = 1.2;
        params.fuel_burn_rate = 3.2;
        params.temperature_min_k = 900.0;
        params.temperature_max_k = 5600.0;
        params.detail_warp = 3.0;
        params.smoke_coloring = 1;
        params.smoke_colour = [0.12, 0.13, 0.16];
        params.scatter_albedo = [0.60, 0.61, 0.65];
        params.smoke_density_scale = 1.6;
        params.self_shadow = true;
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
        params.camera_radius = 2.68;
        params.camera_fov = 28.0;
        params.camera_pitch = 12.0;
        params.camera_target = [0.0, -0.30, 0.0];
        params.render_resolution = 256;
        params.render_samples = 32;
        params.supersample = 2;
    }
    document
}

/// 0.59.0 Scene Column: a dense tapering smoke column that reaches the top of
/// frame, with a short reaction-sheet flame at its base and a soft sway.
///
/// Source: a cylinder of radius 0.09 m and height 0.16 m at y -0.94 m with a
/// radial 0.03 falloff, fuel 8.0, temperature 1.15, velocity [0.1, 6.0, 0] at
/// rate 2.0, soot 1.0 and a flame sheet of 0.30. The simulation runs at 64^3
/// with buoyancy 5.0, turbulence 0.9, a side wind [0.95, 0, 0], reaction sheet
/// 6.0 at thickness 0.12, pressure iterations 18 and sub-grid curl noise
/// (strength 0.65, scale 3.0, three octaves) on the lit checker floor under a
/// dusk sky.
pub fn scene_column_document() -> Document {
    // The cylinder source is dense enough to read as a column at frame 30,
    // with a small reaction-sheet flame at its base and a steady side wind
    // that leans the stem.
    let shape = ShapeParams::cylinder(0.09, 0.16, true, [0.0, -0.94, 0.0])
        .with_falloff(Falloff::radial(0.03));
    let mut source = emitter(&shape, 8.0, 1.15, [0.1, 6.0, 0.0], 2.0);
    source.flame_sheet = 0.30;
    source.sheet_speed = 1.0;
    source.sheet_height = 0.05;
    source.lean_angle = 14.0;
    source.soot = 1.0;
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 5.0,
        vorticity_confinement: 2.0,
        smoke_dissipation: 0.01,
        temperature_dissipation: 0.60,
        pressure_iterations: 18,
        turbulence: 0.9,
        confinement: 0.9,
        wind: [0.95, 0.0, 0.0],
        grid_resolution: 64,
        subgrid_strength: 0.65,
        subgrid_scale: 3.0,
        subgrid_octaves: 3,
        ignition_temperature: 0.55,
        reaction_sheet: 6.0,
        sheet_thickness: 0.12,
        flame_curl: 3.2,
        flame_tear: 6.0,
        fast_projection: false,
        pressure_tolerance: 0.05,
        ..base_sim()
    };
    let mut graph = crate::Graph::default();
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    let sway = graph
        .add_node(NodeKind::Force(crate::params::ForceParams {
            kind: crate::params::ForceKind::Turbulence,
            strength: 1.5,
            scale: 0.45,
            seed: 17,
            ..crate::params::ForceParams::default()
        }))
        .expect("a force always fits");
    let fine = graph
        .add_node(NodeKind::Force(crate::params::ForceParams {
            kind: crate::params::ForceKind::Turbulence,
            strength: 0.25,
            scale: 1.1,
            seed: 503,
            ..crate::params::ForceParams::default()
        }))
        .expect("a force always fits");
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("a simulation always fits");
    let render_node = graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("a render always fits");
    super::link(
        &mut graph,
        shape_node,
        crate::pin::PinKind::Shape,
        emitter_node,
    );
    super::link(
        &mut graph,
        emitter_node,
        crate::pin::PinKind::Emitter,
        simulation,
    );
    super::link(&mut graph, sway, crate::pin::PinKind::Force, simulation);
    super::link(&mut graph, fine, crate::pin::PinKind::Force, simulation);
    super::link(
        &mut graph,
        simulation,
        crate::pin::PinKind::Simulation,
        render_node,
    );
    let mut document = Document::new("scene_column", graph);
    if let Some(params) = render_params(&mut document) {
        params.physical_fire = true;
        params.scene_on = true;
        params.scene_checker = 0.85;
        params.scene_ground_size = 0.24;
        params.scene_ground_a = [0.28, 0.27, 0.27];
        params.scene_ground_b = [0.10, 0.33, 0.56];
        params.scene_horizon = 0.16;
        params.scene_fog = 0.35;
        params.scene_sun = 0.9;
        params.background_top = [0.20, 0.27, 0.38];
        params.background_bottom = [0.30, 0.34, 0.40];
        params.exposure = 0.9;
        params.emission_strength = 0.8;
        params.tonemap = "aces".to_string();
        params.bloom_strength = 0.0;
        params.bloom_threshold = 1.2;
        params.soot_density = 10.0;
        params.soot_emission = 0.7;
        params.blue_emission = 2.6;
        params.blue_temperature = 1.2;
        params.fuel_burn_rate = 3.2;
        params.temperature_min_k = 900.0;
        params.temperature_max_k = 5600.0;
        params.detail_warp = 3.0;
        params.smoke_coloring = 1;
        params.smoke_colour = [0.62, 0.65, 0.70];
        params.scatter_albedo = [0.60, 0.61, 0.65];
        params.smoke_density_scale = 1.6;
        params.soot_density = 0.2;
        params.self_shadow = true;
        params.light_azimuth = -48.0;
        params.light_elevation = 38.0;
        params.key_temperature = 3200.0;
        params.ambient_light = 0.4;
        params.rim_on = true;
        params.rim_ratio = 0.34;
        params.rim_temperature = 7000.0;
        params.stage_on = true;
        params.stage_ground = true;
        params.stage_ground_color = [0.12, 0.135, 0.16];
        params.camera_on = true;
        params.camera_yaw = 28.0;
        params.camera_radius = 2.6;
        params.camera_fov = 28.0;
        params.camera_pitch = 5.0;
        params.camera_target = [0.10, -0.05, 0.0];
        params.render_resolution = 128;
        params.render_samples = 32;
        params.supersample = 2;
        params.smoke_fire_split = 0.9;
    }
    document
}
