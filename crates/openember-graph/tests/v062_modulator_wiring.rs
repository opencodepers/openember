//! Worked example for generic modulator parameter wiring, shared with
//! web/scripts/check-node-kinds.mjs. Desktop `generic_writes`/`apply_generic`
//! and the web `genericWrites`/`applyGenericWrites` produce the same write.

use openember_graph::params::{
    EmitterParams, ForceParams, ModulatorParams, OscillatorParams, ParamTarget, WaveShape,
};
use openember_graph::{Graph, NodeKind, apply_modulation, modulator_writes, read_param};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn worked_example_oscillator_and_constant_targets_match_the_web_check() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 1.25,
            ..ForceParams::default()
        }))
        .unwrap();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 1.2,
            ..EmitterParams::default()
        }))
        .unwrap();
    let oscillator = graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Sine, 1.0, 2.0)
                .driving(ParamTarget::new(emitter, "fuel")),
        ))
        .unwrap();
    let constant = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            target_param: Some(ParamTarget::new(force, "strength")),
            ..ModulatorParams::constant(3.0)
        }))
        .unwrap();
    // A broken target path writes nothing.
    let mut broken = graph.clone();
    if let Some(node) = broken.node_mut(constant)
        && let NodeKind::Modulator(params) = &mut node.kind
    {
        params.target_param = Some(ParamTarget::new(force, "not_a_field"));
    }
    let broken_writes = modulator_writes(&broken, 15.0, 60.0);
    assert!(
        !broken_writes
            .iter()
            .any(|w| w.param.as_deref() == Some("not_a_field"))
    );
    let _ = (oscillator, constant);

    // Frame 15 at 60 fps = 0.25 s: sine peaks at 2.0; the constant gives 3.0.
    let writes = modulator_writes(&graph, 15.0, 60.0);
    let fuel = writes
        .iter()
        .find(|w| w.node == emitter && w.param.as_deref() == Some("fuel"))
        .expect("oscillator writes emitter.fuel");
    let strength = writes
        .iter()
        .find(|w| w.node == force && w.param.as_deref() == Some("strength"))
        .expect("modulator writes force.strength");
    assert!(near(fuel.value, 2.0), "fuel write {}", fuel.value);
    assert!(
        near(strength.value, 3.0),
        "strength write {}",
        strength.value
    );

    assert_eq!(apply_modulation(&mut graph, 15.0, 60.0), 2);
    assert!(near(
        read_param(&graph.node(force).unwrap().kind, "strength").unwrap(),
        3.0
    ));
    assert!(near(
        read_param(&graph.node(emitter).unwrap().kind, "fuel").unwrap(),
        2.0
    ));
    // The same frame again is stable.
    apply_modulation(&mut graph, 15.0, 60.0);
    assert!(near(
        read_param(&graph.node(force).unwrap().kind, "strength").unwrap(),
        3.0
    ));
}

#[test]
fn param_target_json_uses_desktop_node_and_param_names() {
    let target = ParamTarget::new(openember_graph::NodeId(7), "gravity.1");
    let text = serde_json::to_string(&target).unwrap();
    assert_eq!(text, r#"{"node":7,"param":"gravity.1"}"#);
    let back: ParamTarget = serde_json::from_str(&text).unwrap();
    assert_eq!(back, target);
}
