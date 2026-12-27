//! Two presets that show each solver keeping its own physics.
//!
//! Both graphs hold a left plume and a right plume, each on its own Simulation
//! node, with a Blend node between them. The left solver is left plain; only
//! the right one gets a force or a collider, so the two plumes differ.

use crate::params::{
    BlendParams, ChannelMask, ColliderParams, EmitterParams, Falloff, ForceKind, ForceParams,
    RenderParams, ShapeParams, SimulationParams, TransformParams, VolumeBlend,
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

/// The look both presets share.
fn twin_look() -> RenderParams {
    RenderParams {
        exposure: 2.2,
        emission_strength: 0.8,
        blackbody_ramp_position: 1.4,
        ambient_light: 0.0,
        ..RenderParams::default()
    }
}

/// Adds a Simulation node with one plume, and returns the node id.
fn add_solver(graph: &mut Graph, index: usize, hot: bool) -> crate::NodeId {
    let x = if index == 0 { -0.55 } else { 0.55 };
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
    link(graph, shape_node, PinKind::Shape, emitter_node);
    link(graph, emitter_node, PinKind::Emitter, simulation);
    simulation
}

/// Wires the two solvers into a Blend node and a Render node.
fn finish(name: &str, mut graph: Graph, left: crate::NodeId, right: crate::NodeId) -> Document {
    let blend = graph
        .add_node(NodeKind::Blend(BlendParams {
            on: true,
            mode: VolumeBlend::Mix,
            factor: 0.5,
        }))
        .expect("a blend always fits");
    if let Some(node) = graph.node_mut(blend) {
        node.name = "Blend".to_string();
    }
    let render = graph
        .add_node(NodeKind::Render(twin_look()))
        .expect("a render node always fits");
    // A Simulation node only outputs a Simulation pin, so the left volume
    // reaches the Blend node through a Transform left at its identity values.
    let pass = graph
        .add_node(NodeKind::Transform(TransformParams::default()))
        .expect("a volume node always fits");
    link(&mut graph, left, PinKind::Simulation, pass);
    link(&mut graph, pass, PinKind::Volume, blend);
    link(&mut graph, right, PinKind::Simulation, blend);
    link(&mut graph, blend, PinKind::Volume, render);
    ranged(Document::new(name, graph), 60, 160)
}

/// The left plume rises straight; the right one bends in its own wind.
pub fn twin_wind_document() -> Document {
    let mut graph = Graph::default();
    let left = add_solver(&mut graph, 0, true);
    let right = add_solver(&mut graph, 1, false);
    // Wind pushes +x, and it is wired into the second Simulation node only.
    let wind = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            strength: 5.0,
            position: [0.0, 0.10, 0.0],
            size: [2.0, 1.6, 2.0],
            falloff: 0.6,
            direction: [1.0, 0.0, 0.0],
            mask: ChannelMask::velocity_only(),
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    if let Some(node) = graph.node_mut(wind) {
        node.name = "Wind".to_string();
    }
    link(&mut graph, wind, PinKind::Force, right);
    finish("twin_wind", graph, left, right)
}

/// The left plume rises free; only the right one meets a box.
pub fn twin_colliders_document() -> Document {
    let mut graph = Graph::default();
    let left = add_solver(&mut graph, 0, true);
    let right = add_solver(&mut graph, 1, false);
    // A box above the right emitter, wired into the second Simulation node only.
    let boxed = graph
        .add_node(NodeKind::Collider(ColliderParams {
            size: [0.34, 0.18, 0.34],
            position: [0.55, -0.34, 0.0],
            ..ColliderParams::default()
        }))
        .expect("a collider always fits");
    if let Some(node) = graph.node_mut(boxed) {
        node.name = "Box".to_string();
    }
    link(&mut graph, boxed, PinKind::Collider, right);
    finish("twin_colliders", graph, left, right)
}
