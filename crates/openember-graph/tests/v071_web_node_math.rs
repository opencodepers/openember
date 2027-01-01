//! Fixed-input comparison for the generic Modulator Constant and Oscillator
//! kinds and the Source remap path. The same fixtures and expected values are
//! asserted by web/scripts/check-node-kinds.mjs.

use openember_graph::params::{
    ForceParams, ModulatorKind, ModulatorParams, ParamTarget, WaveShape,
};
use openember_graph::{Graph, NodeId, NodeKind, modulator_value};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn generic_modulator_constant_matches_web_check() {
    let mut graph = Graph::default();
    let high = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 250.0,
            range_min: -100.0,
            range_max: 100.0,
            ..ModulatorParams::default()
        }))
        .expect("constant modulator");
    assert!(near(modulator_value(&graph, high, 0.0, 60.0), 100.0));
    let normal = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 2.75,
            range_min: -100.0,
            range_max: 100.0,
            ..ModulatorParams::default()
        }))
        .expect("constant modulator");
    assert!(near(modulator_value(&graph, normal, 42.0, 60.0), 2.75));
    let low = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: -5.0,
            range_min: -2.0,
            range_max: 3.0,
            ..ModulatorParams::default()
        }))
        .expect("constant modulator");
    assert!(near(modulator_value(&graph, low, 0.0, 60.0), -2.0));
}

#[test]
fn generic_modulator_oscillator_clamp_matches_web_check() {
    let mut graph = Graph::default();
    let osc = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Oscillator,
            shape: WaveShape::Sine,
            rate: 1.0,
            phase: 0.0,
            value: 3.0,
            range_min: -1.0,
            range_max: 1.0,
            ..ModulatorParams::default()
        }))
        .expect("oscillator modulator");
    // Frame 15 at 60 fps = 0.25 s; sine 1 Hz = 1; depth 3 = 3; clamp -> 1.
    assert!(near(modulator_value(&graph, osc, 15.0, 60.0), 1.0));
    let unclamped = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Oscillator,
            shape: WaveShape::Sine,
            rate: 1.0,
            phase: 0.0,
            value: 2.0,
            range_min: -100.0,
            range_max: 100.0,
            ..ModulatorParams::default()
        }))
        .expect("oscillator modulator");
    assert!(near(modulator_value(&graph, unclamped, 15.0, 60.0), 2.0));
}

#[test]
fn source_remap_and_generic_write_match_web_check() {
    let mut graph = Graph::default();
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 4.0,
            ..ForceParams::default()
        }))
        .expect("force");
    let remap = graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 0.0,
            input_min: 0.0,
            input_max: 10.0,
            output_min: 0.0,
            output_max: 1.0,
            response: 2.0,
            range_min: -100.0,
            range_max: 100.0,
            source: Some(ParamTarget::new(force, "strength")),
            ..ModulatorParams::default()
        }))
        .expect("constant with source");
    // strength 4 mapped through 0..10 -> 0.4, response 2 -> 0.16.
    assert!(near(modulator_value(&graph, remap, 0.0, 60.0), 0.16));

    let generic = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 0.0,
            input_min: 0.0,
            input_max: 10.0,
            output_min: 0.0,
            output_max: 1.0,
            response: 2.0,
            range_min: -100.0,
            range_max: 100.0,
            source: Some(ParamTarget::new(force, "strength")),
            ..ModulatorParams::default()
        }))
        .expect("generic constant with source");
    assert!(near(modulator_value(&graph, generic, 0.0, 60.0), 0.16));

    let missing = graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 7.0,
            input_min: 0.0,
            input_max: 10.0,
            output_min: 0.0,
            output_max: 1.0,
            response: 2.0,
            range_min: -100.0,
            range_max: 100.0,
            source: Some(ParamTarget::new(NodeId(99), "strength")),
            ..ModulatorParams::default()
        }))
        .expect("constant with missing source");
    assert!(near(modulator_value(&graph, missing, 0.0, 60.0), 0.0));

    let target = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 1.0,
            ..ForceParams::default()
        }))
        .expect("write target");
    if let Some(node) = graph.node_mut(remap)
        && let NodeKind::ModConstant(params) = &mut node.kind
    {
        params.target_param = Some(ParamTarget::new(target, "strength"));
    }
    let writes = openember_graph::modulator_writes(&graph, 0.0, 60.0);
    let write = writes
        .iter()
        .find(|w| w.node == target && w.param.as_deref() == Some("strength"))
        .expect("source remap write");
    assert!(near(write.value, 0.16), "write value {}", write.value);
}
