//! The three shape presets: a box jet, a hollow torus and two emitters.

use crate::params::{EmitterParams, Falloff, RenderParams, ShapeParams, SimulationParams};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::{link, ranged};

/// Solver values every shape preset starts from.
///
/// `ignition_temperature` is 0, so the fuel that the emitters write burns as
/// soon as it lands. The GPU solver only takes a fuel field from the host.
fn base_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence_seed: 2_654_435_769,
        adaptive_substeps: true,
        burner_holes: 1,
        burner_spacing: 0.18,
        ignition_temperature: 0.0,
        ..SimulationParams::default()
    }
}

fn render(exposure: f32, emission: f32, ramp: f32) -> RenderParams {
    RenderParams {
        blackbody_ramp_position: ramp,
        emission_strength: emission,
        exposure,
        ..RenderParams::default()
    }
}

/// Builds one shape preset: a Simulation node, one Shape and Emitter pair per
/// source, then the Render node.
fn scene(
    graph: &mut Graph,
    sources: Vec<(ShapeParams, EmitterParams)>,
    sim: SimulationParams,
    look: RenderParams,
) {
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
        link(graph, shape_node, PinKind::Shape, emitter_node);
        link(graph, emitter_node, PinKind::Emitter, simulation);
    }
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(graph, simulation, PinKind::Simulation, render_node);
}

/// A wide slot on the floor that fires a hard-edged sheet of flame.
pub fn box_jet_document() -> Document {
    let mut graph = Graph::default();
    // Wide in x, thin in z: the source is a slot, not a round hole, so the
    // flame leaves as a flat sheet with straight sides.
    let shape = ShapeParams::boxed([0.75, 0.05, 0.18], [0.0, -1.00, 0.0])
        .with_falloff(Falloff::radial(0.015))
        .with_noise(0.035, 8.0, 13);
    let emitter = EmitterParams {
        fuel: 5.0,
        temperature: 5.0,
        velocity: [0.0, 4.0, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    // Enough swirl and noise to break the sheet into rolling billows.
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 3.0,
        vorticity_confinement: 2.2,
        smoke_dissipation: 0.10,
        temperature_dissipation: 0.4,
        pressure_iterations: 18,
        turbulence: 3.20,
        confinement: 1.2,
        ..base_sim()
    };
    scene(
        &mut graph,
        vec![(shape, emitter)],
        sim,
        render(2.0, 0.9, 1.1),
    );
    ranged(Document::new("box_jet", graph), 60, 150)
}

/// A ring of smoke: a torus with nothing in its middle.
pub fn hollow_torus_document() -> Document {
    let mut graph = Graph::default();
    let shape =
        ShapeParams::torus(0.50, 0.14, [0.0, -0.45, 0.0]).with_falloff(Falloff::radial(0.04));
    let emitter = EmitterParams {
        fuel: 0.6,
        temperature: 1.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 0.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    // No rise at all: the ring stays where it is emitted, so the hole stays
    // open. A rising ring becomes a column within a second.
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.8,
        temperature_dissipation: 1.0,
        pressure_iterations: 18,
        turbulence: 0.0,
        velocity_damping: 2.0,
        confinement: 0.6,
        ..base_sim()
    };
    scene(
        &mut graph,
        vec![(shape, emitter)],
        sim,
        render(2.2, 0.6, 1.3),
    );
    ranged(Document::new("hollow_torus", graph), 40, 130)
}

/// Two separate plumes side by side: a hot one and a cool one.
pub fn two_emitters_document() -> Document {
    let mut graph = Graph::default();
    let hot = ShapeParams::sphere(0.14, [-0.42, -0.86, 0.0]);
    let hot_emitter = EmitterParams {
        fuel: 2.8,
        temperature: 2.8,
        velocity: [0.0, 1.8, 0.0],
        velocity_rate: 1.6,
        shape: hot.clone(),
        ..EmitterParams::default()
    };
    let cool = ShapeParams::boxed([0.10, 0.10, 0.10], [0.42, -0.88, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let cool_emitter = EmitterParams {
        fuel: 0.15,
        temperature: 0.3,
        velocity: [0.0, 2.6, 0.0],
        velocity_rate: 3.0,
        shape: cool.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 3.0,
        vorticity_confinement: 2.2,
        smoke_dissipation: 0.04,
        temperature_dissipation: 0.35,
        pressure_iterations: 18,
        turbulence: 0.54,
        confinement: 0.8,
        ..base_sim()
    };
    scene(
        &mut graph,
        vec![(hot, hot_emitter), (cool, cool_emitter)],
        sim,
        render(2.4, 1.0, 0.9),
    );
    ranged(Document::new("two_emitters", graph), 50, 140)
}
