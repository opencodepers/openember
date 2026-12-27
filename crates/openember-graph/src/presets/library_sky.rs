//! Presets that show the sky and the ground: a plume over a floor at dusk.

use crate::params::{
    AmbientParams, CameraNodeParams, DirectionalLightParams, EmitterParams, GroundParams,
    RenderParams, ShadeParams, ShapeParams, SimulationParams, SkyboxParams, ToneCurveParams,
    TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A plume over a floor, under a dusk sky, lit from the left.
pub fn dusk_plume_document() -> Document {
    let shape = ShapeParams::sphere(0.24, [0.0, -0.85, 0.0]).with_noise(0.11, 7.0, 19);
    let source = EmitterParams {
        fuel: 2.1,
        temperature: 0.4,
        velocity: [0.0, 1.3, 0.0],
        velocity_rate: 1.2,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.6,
        vorticity_confinement: 2.4,
        turbulence: 1.1,
        smoke_dissipation: 0.04,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look = RenderParams {
        // The sky node draws the background, so the Render ramp stays plain.
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        exposure: 2.5,
        bloom_strength: 0.04,
        multiple_scattering: 0.25,
        background: "gradient".to_string(),
        background_top: [0.10, 0.13, 0.17],
        background_bottom: [0.03, 0.04, 0.055],
        camera_yaw: 30.0,
        camera_pitch: 9.0,
        camera_radius: 4.5,
        camera_target: [0.0, -0.30, 0.0],
        // Backlit: the warm key sits behind the plume on the right and the
        // cool rim sits behind it on the left, so the visible body is in
        // shadow and the thin edges carry the blue rim line.
        light_azimuth: 140.0,
        light_elevation: 20.0,
        rim_temperature: 8000.0,
        rim_azimuth: 195.0,
        rim_elevation: 22.0,
        rim_ratio: 0.45,
        ..RenderParams::default()
    };
    let sky = SkyboxParams {
        top: [0.10, 0.13, 0.17],
        horizon: [0.13, 0.155, 0.19],
        bottom: [0.03, 0.04, 0.055],
        strength: 1.0,
        noise: 0.0,
        stars: 0.0,
    };
    let ground = GroundParams {
        height: -1.2,
        color: [0.12, 0.135, 0.16],
        roughness: 0.84,
        receive_shadows: true,
        soft_edge: 0.6,
    };
    // Warm key from above and behind one shoulder; cool rim opposite it.
    let key = DirectionalLightParams {
        color: [1.0, 0.45, 0.18],
        intensity: 1.05,
        azimuth: 140.0,
        elevation: 20.0,
    };
    let ambient = AmbientParams {
        color: [0.72, 0.79, 1.0],
        intensity: 0.04,
    };
    let camera = CameraNodeParams {
        focal_length: 44.0,
        sensor: 36.0,
        aperture: 2.8,
        focus_distance: 3.0,
        exposure: 0.2,
        enabled: true,
        ..CameraNodeParams::default()
    };
    let tone = ToneCurveParams {
        exposure: 0.4,
        contrast: 1.15,
        ..ToneCurveParams::from_preset(TonePreset::Filmic)
    };

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, primitive, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    for node in [
        NodeKind::Skybox(sky),
        NodeKind::Ground(ground),
        NodeKind::DirectionalLight(key),
        NodeKind::Ambient(ambient),
        NodeKind::Camera(camera),
        NodeKind::ToneCurve(tone),
        NodeKind::VolumeShade(ShadeParams {
            albedo: [0.88, 0.92, 0.96],
            ..ShadeParams::default()
        }),
    ] {
        let id = graph.add_node(node).expect("a scene node always fits");
        link(&mut graph, id, PinKind::Scene, render);
    }

    ranged(Document::new("dusk_plume", graph), 0, 120)
}
