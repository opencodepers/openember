//! The collider preset: the jet hits a flat wall and splits around it.

use crate::params::{
    ColliderParams, EmitterParams, Falloff, RenderParams, ShapeParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::{link, ranged};

/// Turbulence seed that the frozen `SimParams::default` uses.
const SEED: u32 = 2_654_435_769;

/// The box jet every collider preset starts from.
fn jet_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 3.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.20,
        temperature_dissipation: 0.9,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.54,
        turbulence_seed: SEED,
        confinement: 1.0,
        wind: [0.0, 0.0, 0.0],
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        ignition_temperature: 0.0,
        mac_cormack: false,
        rk4: false,
        adaptive_substeps: true,
        burner_holes: 1,
        burner_spacing: 0.18,
        grids: crate::params::GridSettings::default(),
        projection_relax: 1.0,
        subgrid_strength: 0.0,
        subgrid_scale: 4.0,
        subgrid_octaves: 1,
        cfl: 0.5,
        max_substeps: 2,
        turbulence_frequency: 0.25,
        turbulence_octaves: 2,
        turbulence_time_scale: 1.0,
        reaction_sheet: 0.0,
        sheet_thickness: 0.25,
        flame_curl: 0.0,
        flame_tear: 0.0,
        fast_projection: false,
        pressure_tolerance: 0.05,
    }
}

fn jet_shape() -> ShapeParams {
    ShapeParams::boxed([0.55, 0.10, 0.55], [0.0, -1.00, 0.0]).with_falloff(Falloff::radial(0.05))
}

fn jet_emitter(shape: ShapeParams) -> EmitterParams {
    EmitterParams {
        fuel: 2.2,
        temperature: 2.2,
        velocity: [0.0, 4.0, 0.0],
        velocity_rate: 3.0,
        shape,
        ..EmitterParams::default()
    }
}

fn render() -> RenderParams {
    RenderParams {
        blackbody_ramp_position: 1.2,
        emission_strength: 0.8,
        ambient_light: 0.0,
        exposure: 2.2,
        ..RenderParams::default()
    }
}

/// Simulation, Shape, Emitter and Render, plus whatever the preset adds.
fn scene(graph: &mut Graph) -> (crate::NodeId, crate::NodeId) {
    let simulation = graph
        .add_node(NodeKind::Simulation(jet_sim()))
        .expect("the graph has no Simulation node yet");
    let shape = jet_shape();
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(jet_emitter(shape)))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    link(graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(render()))
        .expect("a render node always fits");
    link(graph, simulation, PinKind::Simulation, render_node);
    (simulation, emitter_node)
}

/// A jet that climbs into a flat wall above it and splits around it.
pub fn smoke_wall_document() -> Document {
    let mut graph = Graph::default();
    let (simulation, _) = scene(&mut graph);
    let wall = ColliderParams::boxed([1.50, 0.12, 1.50], [0.0, -0.30, 0.0]);
    let node = graph
        .add_node(NodeKind::Collider(wall))
        .expect("a collider always fits");
    link(&mut graph, node, PinKind::Collider, simulation);
    ranged(Document::new("smoke_wall", graph), 45, 135)
}
