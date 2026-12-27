//! Presets that show the colour nodes: a ramp that colours a plume by age.

use crate::params::{
    ColourRampParams, EmitterParams, RampStop, RenderParams, ShapeParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind, RampChannel};

use super::library::base_sim;
use super::{link, ranged};

/// A plume whose colour runs from blue at the source to green at the top.
pub fn colour_fade_document() -> Document {
    let shape = ShapeParams::sphere(0.26, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 3.0,
        temperature: 0.4,
        velocity: [0.0, 2.8, 0.0],
        velocity_rate: 1.6,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        smoke_dissipation: 0.10,
        pressure_iterations: 18,
        ..base_sim()
    };
    // The ramp adds its colour, so the emission is on and the exposure keeps it
    // out of white.
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.30,
        exposure: 1.4,
        background: "gradient".to_string(),
        background_top: [0.02, 0.02, 0.03],
        background_bottom: [0.06, 0.05, 0.06],
        ..RenderParams::default()
    };
    let ramp = ColourRampParams {
        // Two stops only: a cold blue at the source, a green at the top.
        stops: vec![
            RampStop::new(0.0, [0.05, 0.18, 0.80]),
            RampStop::new(0.55, [0.05, 0.42, 0.10]),
        ],
        channel: RampChannel::Age,
        age_field: false,
        strength: 1.0,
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

    let ramp_node = graph
        .add_node(NodeKind::ColourRamp(ramp))
        .expect("a colour ramp always fits");

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);
    // The ramp colours the render, so the plume is blue at the source and
    // green at the top instead of the preset's grey.
    link(&mut graph, ramp_node, PinKind::Colour, render);

    ranged(Document::new("colour_fade", graph), 0, 120)
}
