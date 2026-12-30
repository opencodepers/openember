//! v0.63.0 item 1: generic modulator writes reach the compiled solver inputs.
//!
//! The desktop stepping path (and the web engine) applies `apply_modulation`
//! onto a runtime copy of the graph and compiles it. This test pins that the
//! compiled emitter fuel and force strength change while the stored graph stays
//! untouched, so a modulator edit changes real solver parameters.

use openember_graph::params::{
    EmitterParams, ForceParams, ModulatorParams, OscillatorParams, ParamTarget, WaveShape,
};
use openember_graph::{
    Document, Graph, NodeKind, Pin, PinKind, PinRef, apply_modulation, compile, read_param,
};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-5
}

fn live_graph() -> Graph {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 0.5,
            ..ForceParams::default()
        }))
        .unwrap();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 0.25,
            rate: 1.0,
            ..EmitterParams::default()
        }))
        .unwrap();
    graph
        .add_link(
            PinRef::new(force, Pin::output(PinKind::Force)),
            PinRef::new(sim, Pin::input(PinKind::Force)),
        )
        .unwrap();
    graph
        .add_link(
            PinRef::new(emitter, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .unwrap();
    graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Constant, 1.0, 3.0)
                .driving(ParamTarget::new(force, "strength")),
        ))
        .unwrap();
    graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            target_param: Some(ParamTarget::new(emitter, "fuel")),
            ..ModulatorParams::constant(2.0)
        }))
        .unwrap();
    graph
}

#[test]
fn modulator_writes_change_compiled_emitter_fuel_and_force_strength() {
    let graph = live_graph();
    let before = compile(&graph).expect("compile before");
    assert!(near(before.emitters[0].fuel, 0.25));

    let mut runtime = graph.clone();
    assert_eq!(apply_modulation(&mut runtime, 15.0, 60.0), 2);
    let after = compile(&runtime).expect("compile after");
    assert!(
        near(after.emitters[0].fuel, 2.0),
        "compiled fuel {}",
        after.emitters[0].fuel
    );
    assert!(
        near(after.forces[0].strength, 3.0),
        "compiled strength {}",
        after.forces[0].strength
    );
    assert!(near(before.forces[0].strength, 0.5));
    // The stored graph remains the source of truth.
    let stored_force = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Force(_)))
        .unwrap();
    assert!(near(
        read_param(&stored_force.kind, "strength").unwrap(),
        0.5
    ));
    let stored_emitter = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Emitter(_)))
        .unwrap();
    assert!(near(
        read_param(&stored_emitter.kind, "fuel").unwrap(),
        0.25
    ));
    let document = Document::new("v063-live", graph);
    let project = openember_graph::Project::new(document);
    assert!(
        project
            .document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Oscillator(_)))
    );
}
