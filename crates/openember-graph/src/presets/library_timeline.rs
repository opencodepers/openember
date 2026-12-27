//! A preset that shows a keyed burst: the fuel of the source falls to zero
//! over the first forty frames, so the plume bursts and then stops.

use crate::params::{
    EmitterParams, RenderParams, ShadeParams, ShapeParams, SimulationParams, ToneCurveParams,
    TonePreset,
};
use crate::pin::PinKind;
use crate::timeline::{Interpolation, Key};
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A plume that bursts from a keyed fuel and then dies away.
pub fn keyed_burst_document() -> Document {
    let shape = ShapeParams::sphere(0.22, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 3.6,
        temperature: 0.4,
        velocity: [0.0, 2.4, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        smoke_dissipation: 0.18,
        pressure_iterations: 14,
        ..base_sim()
    };
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        emission_strength: 0.0,
        exposure: 0.25,
        bloom_strength: 0.05,
        ..RenderParams::default()
    };
    let tone = ToneCurveParams {
        exposure: 0.3,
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
    let tone_id = graph
        .add_node(NodeKind::ToneCurve(tone))
        .expect("a tone curve always fits");
    link(&mut graph, tone_id, PinKind::Scene, render);
    let shade_id = graph
        .add_node(NodeKind::VolumeShade(ShadeParams::default()))
        .expect("a shade node always fits");
    link(&mut graph, shade_id, PinKind::Scene, render);

    let mut document = ranged(Document::new("keyed_burst", graph), 0, 120);
    // The burst: a full source, a shorter one, then nothing. The key row under
    // the timeline shows one dot per key for the emitter.
    document.timeline.keys = vec![
        Key {
            path: "emitter.fuel".to_string(),
            frame: 0,
            value: 3.6,
            interpolation: Interpolation::Smooth,
            handle_in: [0.0, 0.0],
            handle_out: [0.0, 0.0],
        },
        Key {
            path: "emitter.fuel".to_string(),
            frame: 20,
            value: 2.0,
            interpolation: Interpolation::Linear,
            handle_in: [0.0, 0.0],
            handle_out: [0.0, 0.0],
        },
        Key {
            path: "emitter.fuel".to_string(),
            frame: 40,
            value: 0.0,
            interpolation: Interpolation::Step,
            handle_in: [0.0, 0.0],
            handle_out: [0.0, 0.0],
        },
    ];
    document
}
