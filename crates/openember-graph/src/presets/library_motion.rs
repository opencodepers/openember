//! The two moving presets: a flame that sweeps across the box and a jet that
//! pulses in density and size.
//!
//! Both drive a Shape through the same timeline keys as every other animated
//! value (`shape.position.0`, `shape.density`, `shape.scale`), so the solver
//! reads the shape at each substep moment and a fast move leaves a trail.

use crate::params::{EmitterParams, RenderParams, ShapeParams, SimulationParams};
use crate::pin::PinKind;
use crate::{Document, Graph, Interpolation, NodeKind, Timeline};

use super::library::base_sim;
use super::{link, ranged};

/// Turbulence seed the other library presets use.
const SEED: u32 = 2_654_435_769;

/// A warm fire look.
fn fire_render() -> RenderParams {
    RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 1.2,
        emission_strength: 0.8,
        exposure: 1.15,
        ..RenderParams::default()
    }
}

/// The sweep needs a dimmer look, or the trail burns to white at its head.
fn sweep_render() -> RenderParams {
    RenderParams {
        emission_strength: 0.6,
        exposure: 0.85,
        ..fire_render()
    }
}

/// A keyed move across x, smooth in between: slow at the ends, fast in the
/// middle, so the trail forms where the shape travels quickest.
fn sweep(timeline: &mut Timeline, path: &str, first: (u32, f32), last: (u32, f32)) {
    timeline.set_key(path, first.0, first.1);
    timeline.set_key(path, last.0, last.1);
    timeline.set_interpolation(path, first.0, Interpolation::Smooth);
}

/// A shape, its emitter and the simulation, linked to the Render node.
fn scene(
    graph: &mut Graph,
    shape: ShapeParams,
    emitter: EmitterParams,
    sim: SimulationParams,
    render: RenderParams,
) -> crate::NodeId {
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    link(graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(render))
        .expect("a render node always fits");
    link(graph, simulation, PinKind::Simulation, render_node);
    simulation
}

/// A flame that sweeps across the box and leaves a trail.
///
/// The shape travels from x −0.40 to x +0.40 over 40 frames while it burns, so
/// the lit gas stays behind it as a warm ribbon.
pub fn sweeping_flame_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::sphere(0.28, [0.0, -0.84, 0.0]);
    let emitter = EmitterParams {
        fuel: 3.2,
        temperature: 2.6,
        velocity: [0.0, 2.0, 0.0],
        velocity_rate: 1.4,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.8,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.01,
        temperature_dissipation: 0.05,
        pressure_iterations: 20,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.14,
        turbulence_seed: SEED,
        confinement: 0.7,
        ..base_sim()
    };
    scene(&mut graph, shape, emitter, sim, sweep_render());

    // The sweep runs on frames 10 to 50, so the three stills at 10, 30 and 50
    // catch the start, the middle and the end of the move.
    let mut document = ranged(Document::new("sweeping_flame", graph), 10, 110);
    sweep(
        &mut document.timeline,
        "shape.position.0",
        (10, -0.85),
        (50, 0.85),
    );
    document
}

/// A jet whose density and size pulse on a smooth curve.
///
/// Two cycles over 60 frames (keys at 30, 45, 60, 75, 90): the fuel nearly
/// doubles while the nozzle grows, then both fall away, so the plume beats in
/// and out.
pub fn pulsing_jet_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::cylinder(0.10, 0.10, true, [0.0, -0.92, 0.0]);
    let emitter = EmitterParams {
        fuel: 5.0,
        temperature: 4.0,
        velocity: [0.0, 5.5, 0.0],
        velocity_rate: 3.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.4,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.05,
        temperature_dissipation: 0.30,
        pressure_iterations: 20,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.43,
        turbulence_seed: SEED,
        confinement: 0.6,
        ..base_sim()
    };
    scene(&mut graph, shape, emitter, sim, fire_render());

    let mut document = ranged(Document::new("pulsing_jet", graph), 40, 110);
    // Two beats: down at 30, 60 and 90, up at 45 and 75.
    let beats = [(30, 0.35, 0.55), (45, 1.70, 1.55), (60, 0.35, 0.55)];
    let mut timeline = document.timeline.clone();
    for (frame, density, scale) in beats {
        timeline.set_key("shape.density", frame, density);
        timeline.set_key("shape.scale", frame, scale);
        timeline.set_interpolation("shape.density", frame, Interpolation::Smooth);
        timeline.set_interpolation("shape.scale", frame, Interpolation::Smooth);
    }
    // The second beat repeats the first, one cycle later.
    for (frame, density, scale) in [(45, 1.70, 1.55), (60, 0.35, 0.55), (75, 1.70, 1.55)] {
        timeline.set_key("shape.density", frame, density);
        timeline.set_key("shape.scale", frame, scale);
        timeline.set_interpolation("shape.density", frame, Interpolation::Smooth);
        timeline.set_interpolation("shape.scale", frame, Interpolation::Smooth);
    }
    timeline.set_key("shape.density", 90, 0.35);
    timeline.set_key("shape.scale", 90, 0.55);
    timeline.set_interpolation("shape.density", 90, Interpolation::Smooth);
    timeline.set_interpolation("shape.scale", 90, Interpolation::Smooth);
    document.timeline = timeline;
    document
}
