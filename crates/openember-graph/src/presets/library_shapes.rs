//! A preset that shows the shape nodes: a cone, roughened, sharpened and moved.
//!
//! The chain is Primitive (cone) → Shape: Noise → Shape: Modifier →
//! Shape: Transform → Emitter. Every one of those nodes is folded into the one
//! shape the solver reads.

use crate::Document;
use crate::params::{
    EmitterParams, RenderParams, ShapeKind, ShapeModifierParams, ShapeNoiseParams, ShapeParams,
    ShapeSource, ShapeTransformParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Graph, NodeKind};

use super::library::{base_sim, fire_look};
use super::{link, ranged};

/// A cone of flame, with a rough surface and a crisp edge.
pub fn cone_flame_document() -> Document {
    let cone = ShapeParams {
        kind: ShapeKind::Cone,
        radius: 0.34,
        height: 0.62,
        position: [0.0, -0.85, 0.0],
        ..ShapeParams::default()
    };
    let source = EmitterParams {
        fuel: 9.0,
        temperature: 2.4,
        velocity: [0.0, 2.2, 0.0],
        velocity_rate: 1.6,
        shape: cone.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        smoke_dissipation: 0.04,
        temperature_dissipation: 0.5,
        ..base_sim()
    };
    let look: RenderParams = fire_look(2.1, 0.9, 0.8);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(cone))
        .expect("a shape always fits");
    let noise = graph
        .add_node(NodeKind::ShapeNoise(ShapeNoiseParams {
            amplitude: 0.05,
            frequency: 16.0,
            seed: 5,
            shape: ShapeSource::sphere(),
        }))
        .expect("a shape node always fits");
    let modifier = graph
        .add_node(NodeKind::ShapeModifier(ShapeModifierParams {
            inflate: 0.02,
            sharpen: 2.2,
            clip_on: false,
            clip: ShapeSource::boxed(),
            shape: ShapeSource::sphere(),
        }))
        .expect("a shape node always fits");
    let transform = graph
        .add_node(NodeKind::ShapeTransform(ShapeTransformParams {
            offset: [0.0, 0.05, 0.0],
            rotation: [0.0, 40.0, 0.0],
            scale: 1.0,
            shape: ShapeSource::sphere(),
        }))
        .expect("a shape node always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");

    link(&mut graph, primitive, PinKind::Shape, noise);
    link(&mut graph, noise, PinKind::Shape, modifier);
    link(&mut graph, modifier, PinKind::Shape, transform);
    link(&mut graph, transform, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("cone_flame", graph), 0, 110)
}
