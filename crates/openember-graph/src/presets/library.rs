//! Shared builders for the library presets.
//!
//! Each library preset is a small graph: a Simulation node, one Shape and
//! Emitter pair per source, and a Render node. The helpers here keep each
//! preset down to the values that make it look different.

use crate::params::{
    EmitterParams, Falloff, ForceParams, RenderParams, ShapeParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::link;

/// Turbulence seed that the frozen `SimParams::default` uses.
pub(crate) const SEED: u32 = 2_654_435_769;

/// Solver values every library preset starts from.
pub(crate) fn base_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        substeps: 2,
        // 0.52.0 render quality: the showcase presets start at 128^3 with the
        // limited MacCormack advection and three octaves of sub-grid curl
        // noise, so a new preset has a sharp plume from the first frame.
        grid_resolution: 128,
        mac_cormack: true,
        subgrid_strength: 0.65,
        subgrid_scale: 3.0,
        subgrid_octaves: 3,
        frame_rate: 60.0,
        turbulence_seed: SEED,
        adaptive_substeps: true,
        burner_holes: 1,
        burner_spacing: 0.18,
        ignition_temperature: 0.0,
        // Library smoke presets keep the neutral old path; the fire presets
        // set the 0.68.0 quiet sheet curl and tear explicitly.
        flame_curl: 0.0,
        flame_tear: 0.0,
        ..SimulationParams::default()
    }
}

/// A render node with the fire look at a given exposure and emission.
pub(crate) fn fire_look(exposure: f32, emission: f32, ramp: f32) -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: ramp,
        emission_strength: emission,
        exposure,
        ..RenderParams::default()
    }
}

/// A render node with the smoke look, no emission.
///
/// The background is kept dark on purpose: grey smoke on a light sky has no
/// contrast, and a card is only 320 pixels wide.
pub(crate) fn smoke_look(exposure: f32, top: [f32; 3], bottom: [f32; 3]) -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        exposure: exposure * 1.4,
        background: "gradient".to_string(),
        background_top: [
            0.012 + top[0] * 0.05,
            0.014 + top[1] * 0.05,
            0.020 + top[2] * 0.05,
        ],
        background_bottom: [
            0.004 + bottom[0] * 0.03,
            0.004 + bottom[1] * 0.03,
            0.006 + bottom[2] * 0.03,
        ],
        ..RenderParams::default()
    }
}

/// An emitter with the usual defaults and the values that matter.
pub(crate) fn emitter(
    shape: &ShapeParams,
    fuel: f32,
    temperature: f32,
    velocity: [f32; 3],
    rate: f32,
) -> EmitterParams {
    EmitterParams {
        fuel,
        temperature,
        velocity,
        velocity_rate: rate,
        shape: shape.clone(),
        ..EmitterParams::default()
    }
}

/// Builds a document from its sources, solver values, look and frame range.
pub(crate) fn build(
    name: &str,
    sources: Vec<(ShapeParams, EmitterParams)>,
    sim: SimulationParams,
    look: RenderParams,
    range: (u32, u32),
) -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    for (index, (shape, emitter)) in sources.into_iter().enumerate() {
        let shape_node = graph
            .add_node(NodeKind::Shape(shape))
            .expect("a shape always fits");
        let emitter_node = graph
            .add_node(NodeKind::Emitter(emitter))
            .expect("an emitter always fits");
        if let Some(node) = graph.node_mut(emitter_node) {
            node.name = format!("Emitter {}", index + 1);
        }
        link(&mut graph, shape_node, PinKind::Shape, emitter_node);
        link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    }
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    let mut document = Document::new(name, graph);
    document.timeline.start = range.0;
    document.timeline.end = range.1;
    document
}

/// Adds force nodes to the Simulation node of a document.
pub(crate) fn add_forces(document: &mut Document, forces: Vec<ForceParams>) {
    let simulation = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id);
    let Some(simulation) = simulation else {
        return;
    };
    for force in forces {
        if let Ok(node) = document.graph.add_node(NodeKind::Force(force)) {
            link(&mut document.graph, node, PinKind::Force, simulation);
        }
    }
}

/// A soft round source, used by the flame presets.
pub(crate) fn soft_sphere(radius: f32, position: [f32; 3]) -> ShapeParams {
    ShapeParams::sphere(radius, position)
        .with_falloff(Falloff::radial(radius * 0.5))
        .with_noise(radius * 0.35, 9.0, 7)
}

/// A flat source on the floor, used by the smoke presets.
pub(crate) fn floor_box(size: [f32; 3], y: f32) -> ShapeParams {
    ShapeParams::boxed(size, [0.0, y, 0.0])
        .with_falloff(Falloff::radial(0.08))
        .with_noise(size[0].min(size[2]) * 0.30, 7.0, 11)
}
