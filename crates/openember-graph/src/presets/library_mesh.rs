//! The two mesh presets: a flame out of a funnel and smoke over a chalice.
//!
//! Both read a small OBJ shipped in `assets/meshes`, written for this repo.

use crate::params::{
    ChannelMask, EmitterParams, ForceKind, ForceParams, MeshShape, RenderParams, ShapeParams,
    SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// Turbulence seed the other library presets use.
const SEED: u32 = 2_654_435_769;

/// The funnel file, relative to the working folder.
pub const FUNNEL: &str = "assets/meshes/funnel.obj";
/// The chalice file, relative to the working folder.
pub const CHALICE: &str = "assets/meshes/chalice.obj";

/// Adds a Shape and an Emitter fed by it. Returns the emitter node.
fn source(graph: &mut Graph, shape: ShapeParams, emitter: EmitterParams) -> crate::NodeId {
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    emitter_node
}

/// A warm fire look.
fn fire_render() -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 1.2,
        emission_strength: 1.6,
        exposure: 2.2,
        ..RenderParams::default()
    }
}

/// A cool smoke look.
fn smoke_render() -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        ambient_light: 0.0,
        exposure: 3.2,
        ..RenderParams::default()
    }
}

/// A flame rising out of the funnel.
///
/// The funnel emits from its own surface, so the mouth (the wide part, which
/// holds most of the area) supplies most of the fuel. A vortex with an inward
/// pull above the mouth narrows the column as it rises, so the flame keeps the
/// shape of the funnel instead of spreading into a ball.
pub fn funnel_flame_document() -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            domains: Vec::new(),
            buoyancy: 2.2,
            vorticity_confinement: 1.5,
            smoke_dissipation: 0.05,
            temperature_dissipation: 0.2,
            pressure_iterations: 20,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 0.40,
            turbulence_seed: SEED,
            confinement: 0.6,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");

    let mut shape = ShapeParams::sphere(0.12, [0.0, -0.30, 0.0]);
    shape.mesh = MeshShape::emit(FUNNEL, 4_000, [0.0, -0.42, 0.0], 1.0).with_injection(1.0, 3.0);
    let emitter_node = source(
        &mut graph,
        shape.clone(),
        EmitterParams {
            fuel: 11.0,
            temperature: 2.8,
            velocity: [0.0, 2.2, 0.0],
            velocity_rate: 1.5,
            shape,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);

    // The inward pull above the mouth keeps the flame narrow.
    let vortex = ForceParams {
        kind: ForceKind::Vortex,
        strength: 3.5,
        position: [0.0, 0.10, 0.0],
        size: [1.4, 2.6, 1.4],
        falloff: 0.6,
        axis: [0.0, 1.0, 0.0],
        radius: 0.38,
        pull: -0.5,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    let vortex_node = graph
        .add_node(NodeKind::Force(vortex))
        .expect("a force always fits");
    link(&mut graph, vortex_node, PinKind::Force, simulation);

    let render_node = graph
        .add_node(NodeKind::Render(fire_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new("funnel_flame", graph), 40, 130)
}

/// Smoke pouring over the chalice rim.
///
/// A thin torus on the lip is the main source, so the smoke leaves the rim
/// band and spills over the edge. The mesh stays in a faint emit mode so the
/// cup keeps a haze of its own shape without flooding the frame.
pub fn chalice_smoke_document() -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            domains: Vec::new(),
            buoyancy: 1.0,
            vorticity_confinement: 1.5,
            smoke_dissipation: 0.02,
            temperature_dissipation: 0.6,
            pressure_iterations: 20,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 0.18,
            turbulence_seed: SEED,
            confinement: 0.5,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");

    let mut cup = ShapeParams::sphere(0.12, [0.0, -0.20, 0.0]);
    cup.mesh = MeshShape::emit(CHALICE, 1_200, [0.0, -0.26, 0.0], 1.7).with_injection(0.10, 0.0);
    let cup_node = source(
        &mut graph,
        cup.clone(),
        EmitterParams {
            fuel: 4.0,
            temperature: 0.05,
            velocity: [0.0, 0.35, 0.0],
            velocity_rate: 0.1,
            shape: cup,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, cup_node, PinKind::Emitter, simulation);

    // The rim band: a thin ring on the lip, the real source of the plume.
    let rim = ShapeParams::torus(0.30, 0.045, [0.0, 0.215, 0.0]);
    let rim_node = source(
        &mut graph,
        rim.clone(),
        EmitterParams {
            fuel: 22.0,
            temperature: 0.05,
            velocity: [0.0, 0.45, 0.0],
            velocity_rate: 0.2,
            shape: rim,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, rim_node, PinKind::Emitter, simulation);

    let render_node = graph
        .add_node(NodeKind::Render(smoke_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new("chalice_smoke", graph), 40, 130)
}
