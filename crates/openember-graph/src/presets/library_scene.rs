//! Presets that show the scene nodes: one light low at one side, and a lens.

use crate::params::{
    AmbientParams, CameraNodeParams, EmitterParams, PointLightParams, RenderParams, ShapeParams,
    SimulationParams, ToneCurveParams, TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A plume lit by one point light low on the left, seen through a 70 mm lens.
pub fn single_light_document() -> Document {
    let shape = ShapeParams::sphere(0.26, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 9.0,
        temperature: 0.4,
        velocity: [0.0, 2.4, 0.0],
        velocity_rate: 1.5,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        smoke_dissipation: 0.03,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        exposure: 0.4,
        background: "gradient".to_string(),
        background_top: [0.01, 0.012, 0.02],
        background_bottom: [0.05, 0.045, 0.05],
        ..RenderParams::default()
    };
    // One warm lamp low on the left, close enough to graze the plume.
    let light = PointLightParams {
        color: [1.0, 0.62, 0.32],
        intensity: 4.0,
        radius: 0.9,
        falloff: 1.0,
        position: [-0.75, -0.55, 0.25],
    };
    let ambient = AmbientParams {
        color: [0.55, 0.62, 0.80],
        intensity: 0.04,
    };
    let camera = CameraNodeParams {
        focal_length: 70.0,
        sensor: 36.0,
        aperture: 2.0,
        focus_distance: 3.2,
        exposure: 0.2,
        enabled: true,
        ..CameraNodeParams::default()
    };
    let tone = ToneCurveParams {
        exposure: -0.4,
        contrast: 1.1,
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

    let light_node = graph
        .add_node(NodeKind::PointLight(light))
        .expect("a light always fits");
    link(&mut graph, light_node, PinKind::Scene, render);
    let ambient_node = graph
        .add_node(NodeKind::Ambient(ambient))
        .expect("ambient always fits");
    link(&mut graph, ambient_node, PinKind::Scene, render);
    let camera_node = graph
        .add_node(NodeKind::Camera(camera))
        .expect("a camera always fits");
    link(&mut graph, camera_node, PinKind::Scene, render);
    let tone_node = graph
        .add_node(NodeKind::ToneCurve(tone))
        .expect("a tone curve always fits");
    link(&mut graph, tone_node, PinKind::Scene, render);

    ranged(Document::new("single_light", graph), 0, 120)
}
