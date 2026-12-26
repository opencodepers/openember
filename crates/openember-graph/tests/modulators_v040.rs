//! v0.40.0: six oscillator shapes, generic parameter targets, modulator
//! sources with range remap, response curve and clamp, and scene round trips.

use openember_graph::params::{
    EmitterParams, ForceParams, ModulatorParams, OscillatorParams, ParamTarget, WaveShape,
    WritePath, WriteTarget,
};
use openember_graph::{
    Document, Graph, NodeKind, Pin, PinKind, PinRef, apply_modulation, has_generic_modulation,
    modulator_value, modulator_writes, read_param, wave,
};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn all_six_oscillator_shapes_exist_and_noise_is_deterministic() {
    assert_eq!(WaveShape::ALL.len(), 6);
    assert!(near(wave(WaveShape::Constant, 0.0), 1.0));
    assert!(near(wave(WaveShape::Constant, 0.72), 1.0));
    let first = wave(WaveShape::Noise, 0.1);
    assert!((first.abs() - 1.0).abs() < 1.0e-5 || first.is_finite());
    assert_eq!(first, wave(WaveShape::Noise, 0.9));
    assert_eq!(wave(WaveShape::Noise, 1.1), wave(WaveShape::Noise, 1.9));
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::Oscillator(OscillatorParams {
            shape: WaveShape::Noise,
            ..OscillatorParams::default()
        }))
        .unwrap();
    assert_eq!(
        modulator_value(&graph, id, 15.0, 60.0),
        wave(WaveShape::Noise, 0.25)
    );
}

#[test]
fn an_oscillator_drives_any_numeric_parameter_of_any_node() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let force = graph
        .add_node(NodeKind::Force(ForceParams::default()))
        .unwrap();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .unwrap();
    let oscillator = graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Sine, 1.0, 2.0)
                .driving(ParamTarget::new(emitter, "fuel")),
        ))
        .unwrap();
    graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Square, 1.0, 4.0)
                .driving(ParamTarget::new(force, "strength")),
        ))
        .unwrap();
    assert!(has_generic_modulation(&graph));
    let writes = modulator_writes(&graph, 0.0, 60.0);
    assert!(writes.iter().any(|write| write.node == force
        && write.param.as_deref() == Some("strength")
        && near(write.value, 4.0)));
    apply_modulation(&mut graph, 0.0, 60.0);
    assert!(near(
        read_param(&graph.node(force).unwrap().kind, "strength").unwrap(),
        4.0
    ));
    assert!(near(
        read_param(&graph.node(emitter).unwrap().kind, "fuel").unwrap(),
        0.0
    ));
    // A quarter of a cycle later the sine peaks at 2 and the square is still 4.
    apply_modulation(&mut graph, 15.0, 60.0);
    assert!(near(
        read_param(&graph.node(emitter).unwrap().kind, "fuel").unwrap(),
        2.0
    ));
    // Same frame again is stable and does not drift.
    apply_modulation(&mut graph, 15.0, 60.0);
    assert!(near(
        read_param(&graph.node(emitter).unwrap().kind, "fuel").unwrap(),
        2.0
    ));
    let _ = oscillator;
}

#[test]
fn a_modulator_reads_a_parameter_and_remaps_it_with_curve_and_clamp() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 5.0,
            ..ForceParams::default()
        }))
        .unwrap();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .unwrap();
    let modulator = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            source: Some(ParamTarget::new(force, "strength")),
            target_param: Some(ParamTarget::new(emitter, "fuel")),
            input_min: 0.0,
            input_max: 10.0,
            output_min: 0.0,
            output_max: 100.0,
            response: 2.0,
            range_min: 0.0,
            range_max: 80.0,
            ..ModulatorParams::default()
        }))
        .unwrap();
    // 5 of 10 is half way; squared is 0.25, mapped to 25 and under the 80 clamp.
    assert!(near(modulator_value(&graph, modulator, 0.0, 60.0), 25.0));
    apply_modulation(&mut graph, 0.0, 60.0);
    assert!(near(
        read_param(&graph.node(emitter).unwrap().kind, "fuel").unwrap(),
        25.0
    ));
    // Source above the range maps to 100, then the clamp at 80 wins.
    let force_id = force;
    if let Some(node) = graph.node_mut(force_id) {
        openember_graph::write_param(&mut node.kind, "strength", 20.0);
    }
    assert!(near(modulator_value(&graph, modulator, 0.0, 60.0), 80.0));
}

#[test]
fn a_scene_with_oscillator_modulator_links_and_overrides_round_trips() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let force = graph
        .add_node(NodeKind::Force(ForceParams::default()))
        .unwrap();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .unwrap();
    let oscillator = graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Noise, 2.0, 3.0)
                .driving(ParamTarget::new(force, "strength")),
        ))
        .unwrap();
    let modulator = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            source: Some(ParamTarget::new(force, "strength")),
            target_param: Some(ParamTarget::new(emitter, "temperature")),
            target: Some(WriteTarget {
                node: emitter,
                path: WritePath::EmitterFuel,
            }),
            ..ModulatorParams::default()
        }))
        .unwrap();
    graph
        .add_link(
            PinRef::new(oscillator, Pin::output(PinKind::Modulator)),
            PinRef::new(force, Pin::input(PinKind::Modulator)),
        )
        .unwrap();
    graph
        .add_link(
            PinRef::new(modulator, Pin::output(PinKind::Modulator)),
            PinRef::new(emitter, Pin::input(PinKind::Modulator)),
        )
        .unwrap();
    let mut document = Document::new("v040 round trip", graph);
    document.overrides.insert(
        "Temperature".to_string(),
        openember_graph::OverrideState::Pinned,
    );
    document.overrides.insert(
        "Blend weight".to_string(),
        openember_graph::OverrideState::Modulated,
    );
    document
        .pinned_values
        .insert("Temperature".to_string(), 4.5);
    let text = document.to_json().unwrap();
    let back = Document::parse_json(&text).unwrap();
    assert_eq!(back, document);
    assert!(text.contains("target_param"));
    assert!(text.contains("source"));
    assert!(text.contains("overrides"));
    assert!(text.contains("pinned_values"));
}

#[test]
fn old_oscillator_and_modulator_json_loads_with_defaults() {
    let old_osc: NodeKind = serde_json::from_str(r#"{"type":"oscillator"}"#).unwrap();
    let NodeKind::Oscillator(osc) = old_osc else {
        panic!("oscillator")
    };
    assert_eq!(osc.target, None);
    let old_mod: NodeKind =
        serde_json::from_str(r#"{"type":"modulator","kind":"constant","value":2.0}"#).unwrap();
    let NodeKind::Modulator(params) = old_mod else {
        panic!("modulator")
    };
    assert_eq!(params.source, None);
    assert_eq!(params.target_param, None);
    assert_eq!(params.response, 1.0);
    let sim: NodeKind =
        serde_json::from_str(r#"{"type":"simulation","grid_resolution":32}"#).unwrap();
    assert!(matches!(sim, NodeKind::Simulation(_)));
}
