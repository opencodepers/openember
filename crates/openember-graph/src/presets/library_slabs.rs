//! The two slab presets: a block of smoke and a sheet held to the floor.

use crate::params::{
    EmitterParams, Falloff, MaskChannel, RenderParams, ShapeParams, SimulationParams,
    VolumeMaskParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// Turbulence seed that the frozen `SimParams::default` uses.
const SEED: u32 = 2_654_435_769;

/// Adds a Shape and an Emitter fed by it, and returns the emitter node.
fn source(graph: &mut Graph, shape: ShapeParams, emitter: EmitterParams) -> crate::NodeId {
    let shape_node = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    emitter_node
}

/// The grey smoke look the two slab presets share.
fn smoke_render() -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        ambient_light: 0.0,
        exposure: 3.4,
        ..RenderParams::default()
    }
}

/// A cuboid slab of grey smoke that holds its shape.
pub fn smoke_block_document() -> Document {
    let mut graph = Graph::default();
    // Almost no rise and almost no noise: the slab must stay a slab.
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            domains: Vec::new(),
            buoyancy: 0.2,
            vorticity_confinement: 1.5,
            smoke_dissipation: 0.005,
            temperature_dissipation: 0.5,
            pressure_iterations: 18,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 0.04,
            turbulence_seed: SEED,
            confinement: 0.5,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");
    // The source fills the slab: the smoke is the block, not a puff that
    // rises into one.
    let shape = ShapeParams::boxed([0.42, 0.38, 0.42], [0.0, -0.55, 0.0])
        .with_falloff(Falloff::radial(0.02));
    let emitter_node = source(
        &mut graph,
        shape.clone(),
        EmitterParams {
            fuel: 40.0,
            temperature: 0.05,
            velocity: [0.0, 0.0, 0.0],
            velocity_rate: 0.0,
            shape,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(smoke_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new("smoke_block", graph), 25, 115)
}

/// A thin sheet of smoke that hugs the floor and fades at its edges.
pub fn floor_mask_document() -> Document {
    let mut graph = Graph::default();
    // No rise at all: the sheet must stay on the floor.
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            domains: Vec::new(),
            buoyancy: 0.0,
            vorticity_confinement: 1.5,
            smoke_dissipation: 0.01,
            temperature_dissipation: 0.5,
            pressure_iterations: 18,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 0.15,
            turbulence_seed: SEED,
            confinement: 0.5,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");
    // A wide, flat source with a soft falloff, so the sheet thins at its rim.
    let shape = ShapeParams::boxed([1.30, 0.05, 1.30], [0.0, -0.97, 0.0])
        .with_falloff(Falloff::radial(0.45));
    let emitter_node = source(
        &mut graph,
        shape.clone(),
        EmitterParams {
            fuel: 25.0,
            temperature: 0.05,
            velocity: [0.0, 0.1, 0.0],
            velocity_rate: 0.0,
            shape,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(smoke_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    // The mask wipes the density above the floor, so the smoke stays a sheet
    // instead of rising into a column.
    let slab = ShapeParams::boxed([1.60, 0.60, 1.60], [0.0, -0.45, 0.0]);
    let shape_node = graph
        .add_node(NodeKind::Shape(slab.clone()))
        .expect("a shape always fits");
    let mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength: 0.0,
        invert: false,
        shape: slab,
    };
    let mask_node = graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask always fits");
    link(&mut graph, shape_node, PinKind::Shape, mask_node);
    link(&mut graph, mask_node, PinKind::Mask, simulation);
    ranged(Document::new("floor_mask", graph), 30, 120)
}
