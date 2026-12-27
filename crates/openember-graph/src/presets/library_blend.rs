//! A preset that shows the Blend node: two solvers, one blend.
//!
//! The first Simulation node holds the left plume and the second one holds the
//! right plume. The Blend node takes both volumes, so factor 0 shows the left
//! plume, factor 0.5 both of them, and factor 1 the right one.

use crate::params::{
    BlendParams, EmitterParams, Falloff, RenderParams, ShapeParams, SimulationParams,
    TransformParams, VolumeBlend,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// The solver both plumes run on: a slow, cool rise so each plume stays clear.
fn twin_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.4,
        vorticity_confinement: 1.5,
        turbulence: 0.43,
        smoke_dissipation: 0.06,
        temperature_dissipation: 0.3,
        pressure_iterations: 18,
        ..base_sim()
    }
}

/// One plume: a soft sphere at `x`, rising straight up.
fn plume(x: f32, hot: bool) -> (ShapeParams, EmitterParams) {
    let shape = ShapeParams::sphere(0.13, [x, -0.86, 0.0]).with_falloff(Falloff::radial(0.03));
    let emitter = EmitterParams {
        fuel: if hot { 1.4 } else { 1.0 },
        temperature: if hot { 2.6 } else { 0.8 },
        velocity: [0.0, 4.2, 0.0],
        velocity_rate: 2.6,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    (shape, emitter)
}

/// Two plumes, two solvers and one Blend node into the Render node.
pub fn twin_plumes_document() -> Document {
    let mut graph = Graph::default();
    let look = RenderParams {
        exposure: 2.2,
        emission_strength: 0.8,
        blackbody_ramp_position: 1.4,
        ambient_light: 0.0,
        ..RenderParams::default()
    };
    let mut solvers = Vec::new();
    for (index, (x, hot)) in [(-0.55f32, true), (0.55f32, false)].into_iter().enumerate() {
        let (shape, emitter) = plume(x, hot);
        let simulation = graph
            .add_node(NodeKind::Simulation(twin_sim()))
            .expect("a second simulation is allowed");
        if let Some(node) = graph.node_mut(simulation) {
            node.name = format!("Simulation {}", index + 1);
        }
        let shape_node = graph
            .add_node(NodeKind::Shape(shape))
            .expect("a shape always fits");
        let emitter_node = graph
            .add_node(NodeKind::Emitter(emitter))
            .expect("an emitter always fits");
        link(&mut graph, shape_node, PinKind::Shape, emitter_node);
        link(&mut graph, emitter_node, PinKind::Emitter, simulation);
        solvers.push(simulation);
    }
    let blend = graph
        .add_node(NodeKind::Blend(BlendParams {
            on: true,
            mode: VolumeBlend::Mix,
            factor: 0.5,
        }))
        .expect("a blend always fits");
    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    // The first volume reaches the Blend node through a Volume pin, so it goes
    // through a Transform node left at its identity values.
    let pass = graph
        .add_node(NodeKind::Transform(TransformParams::default()))
        .expect("a volume node always fits");
    link(&mut graph, solvers[0], PinKind::Simulation, pass);
    link(&mut graph, pass, PinKind::Volume, blend);
    link(&mut graph, solvers[1], PinKind::Simulation, blend);
    link(&mut graph, blend, PinKind::Volume, render);
    ranged(Document::new("twin_plumes", graph), 60, 160)
}
