//! Modulators: the value each kind gives, the round trip, and the links that
//! carry a number into a Force, an Emitter or a Shape.

use openember_graph::params::{
    BlendKind, MathOp, ModulatorKind, ModulatorParams, ShapeParams, WaveShape,
};
use openember_graph::{
    Document, Graph, NodeKind, Pin, PinKind, PinRef, modulator_curve, modulator_value,
};

const FPS: f32 = 60.0;

fn link(
    graph: &mut Graph,
    from: openember_graph::NodeId,
    kind: PinKind,
    to: openember_graph::NodeId,
) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("the link is valid");
}

fn graph_with(params: ModulatorParams) -> (Graph, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::Modulator(params))
        .expect("a modulator");
    (graph, id)
}

#[test]
fn a_constant_gives_the_same_number_every_frame() {
    let (graph, id) = graph_with(ModulatorParams::constant(2.5));
    assert!((modulator_value(&graph, id, 0.0, FPS) - 2.5).abs() < 1.0e-6);
    assert!((modulator_value(&graph, id, 90.0, FPS) - 2.5).abs() < 1.0e-6);
}

#[test]
fn an_oscillator_walks_the_wave_it_is_given() {
    for (shape, at_zero, at_quarter) in [
        (WaveShape::Sine, 0.0, 1.0),
        (WaveShape::Triangle, 1.0, 0.0),
        (WaveShape::Saw, -1.0, -0.5),
        (WaveShape::Square, 1.0, 1.0),
    ] {
        let params = ModulatorParams::oscillator(shape, 1.0, 0.0, 1.0);
        let (graph, id) = graph_with(params);
        assert!(
            (modulator_value(&graph, id, 0.0, FPS) - at_zero).abs() < 1.0e-4,
            "{} at zero, got {}",
            shape.label(),
            modulator_value(&graph, id, 0.0, FPS)
        );
        let quarter = FPS * 0.25;
        assert!(
            (modulator_value(&graph, id, quarter, FPS) - at_quarter).abs() < 1.0e-4,
            "{} at a quarter, got {}",
            shape.label(),
            modulator_value(&graph, id, quarter, FPS)
        );
    }
}

#[test]
fn a_cycle_restarts_every_period() {
    let params = ModulatorParams {
        kind: ModulatorKind::Cycle,
        period: 30.0,
        value: 1.0,
        ..ModulatorParams::default()
    };
    let (graph, id) = graph_with(params);
    let start = modulator_value(&graph, id, 0.0, FPS);
    let middle = modulator_value(&graph, id, 15.0, FPS);
    let again = modulator_value(&graph, id, 30.0, FPS);
    assert!((start + 1.0).abs() < 1.0e-4, "starts at the bottom");
    assert!(middle.abs() < 1.0e-4, "half way up");
    assert!((again - start).abs() < 1.0e-4, "restarts after one period");
}

#[test]
fn math_reads_its_two_inputs_in_node_order() {
    let mut graph = Graph::default();
    let math = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Math,
            operation: MathOp::Multiply,
            ..ModulatorParams::default()
        }))
        .expect("a math node");
    let a = graph
        .add_node(NodeKind::Modulator(ModulatorParams::constant(3.0)))
        .expect("a");
    let b = graph
        .add_node(NodeKind::Modulator(ModulatorParams::constant(4.0)))
        .expect("b");
    link(&mut graph, a, PinKind::Modulator, math);
    link(&mut graph, b, PinKind::Modulator, math);
    assert!((modulator_value(&graph, math, 10.0, FPS) - 12.0).abs() < 1.0e-4);
}

#[test]
fn math_operations_give_the_numbers_they_promise() {
    let cases = [
        (MathOp::Add, 7.0),
        (MathOp::Subtract, -1.0),
        (MathOp::Multiply, 12.0),
        (MathOp::Divide, 0.75),
        (MathOp::Min, 3.0),
        (MathOp::Max, 4.0),
    ];
    for (operation, expected) in cases {
        assert!(
            (operation.apply(3.0, 4.0) - expected).abs() < 1.0e-4,
            "{} gave {}",
            operation.label(),
            operation.apply(3.0, 4.0)
        );
    }
}

#[test]
fn a_time_shift_reads_its_input_later() {
    let mut graph = Graph::default();
    let shift = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::TimeShift,
            offset: 30.0,
            ..ModulatorParams::default()
        }))
        .expect("a shift");
    let osc = graph
        .add_node(NodeKind::Modulator(ModulatorParams::oscillator(
            WaveShape::Saw,
            1.0,
            0.0,
            1.0,
        )))
        .expect("an oscillator");
    link(&mut graph, osc, PinKind::Modulator, shift);
    let shifted = modulator_value(&graph, shift, 30.0, FPS);
    let plain = modulator_value(&graph, osc, 0.0, FPS);
    assert!(
        (shifted - plain).abs() < 1.0e-4,
        "30 frames back is frame 0"
    );
}

#[test]
fn combine_mixes_two_inputs_with_its_weight() {
    let mut graph = Graph::default();
    let combine = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Combine,
            blend: BlendKind::Mix,
            weight: 0.25,
            ..ModulatorParams::default()
        }))
        .expect("a combine");
    let a = graph
        .add_node(NodeKind::Modulator(ModulatorParams::constant(0.0)))
        .expect("a");
    let b = graph
        .add_node(NodeKind::Modulator(ModulatorParams::constant(8.0)))
        .expect("b");
    link(&mut graph, a, PinKind::Modulator, combine);
    link(&mut graph, b, PinKind::Modulator, combine);
    assert!((modulator_value(&graph, combine, 5.0, FPS) - 2.0).abs() < 1.0e-4);
}

#[test]
fn an_adsr_walks_its_four_stages() {
    let params = ModulatorParams {
        kind: ModulatorKind::Adsr,
        attack: 10.0,
        decay: 20.0,
        sustain: 0.5,
        release: 40.0,
        ..ModulatorParams::default()
    };
    let (graph, id) = graph_with(params);
    assert!(
        modulator_value(&graph, id, 0.0, FPS).abs() < 1.0e-4,
        "starts at zero"
    );
    assert!(
        (modulator_value(&graph, id, 5.0, FPS) - 0.5).abs() < 1.0e-4,
        "half way through the attack"
    );
    assert!(
        (modulator_value(&graph, id, 15.0, FPS) - 0.875).abs() < 1.0e-4,
        "part way through the decay"
    );
    assert!(
        (modulator_value(&graph, id, 45.0, FPS) - 0.5).abs() < 1.0e-4,
        "holds the sustain"
    );
    assert!(
        (modulator_value(&graph, id, 90.0, FPS) - 0.25).abs() < 1.0e-4,
        "falling through the release"
    );
    assert!(
        modulator_value(&graph, id, 115.0, FPS).abs() < 1.0e-4,
        "released"
    );
}

#[test]
fn a_modulator_survives_a_saved_scene() {
    let params = ModulatorParams {
        kind: ModulatorKind::Oscillator,
        shape: WaveShape::Square,
        rate: 2.0,
        phase: 0.3,
        value: 0.8,
        ..ModulatorParams::default()
    };
    let (graph, id) = graph_with(params.clone());
    let document = Document::new("modulator", graph);
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let node = back.graph.node(id).expect("the node is back");
    let NodeKind::Modulator(read) = &node.kind else {
        panic!("the node came back as another kind");
    };
    assert_eq!(read, &params);
}

#[test]
fn a_modulator_wires_into_a_force_an_emitter_and_a_shape() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let force = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("a force");
    let emitter = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("an emitter");
    let shape = graph
        .add_node(NodeKind::Shape(ShapeParams::default()))
        .expect("a shape");
    link(&mut graph, force, PinKind::Force, sim);
    link(&mut graph, emitter, PinKind::Emitter, sim);
    // An output pin carries one link, so each target gets its own oscillator.
    for target in [force, emitter, shape] {
        let osc = graph
            .add_node(NodeKind::Modulator(ModulatorParams::oscillator(
                WaveShape::Sine,
                1.0,
                0.25,
                1.0,
            )))
            .expect("an oscillator");
        link(&mut graph, osc, PinKind::Modulator, target);
        let pin = PinRef::new(target, Pin::input(PinKind::Modulator));
        assert_eq!(graph.links_into(pin).len(), 1, "the link is there");
        let value = modulator_value(&graph, osc, 0.0, FPS);
        assert!((value - 1.0).abs() < 1.0e-4, "the wave starts at its top");
    }
}

#[test]
fn the_curve_has_one_point_per_sample_and_moves() {
    let (graph, id) = graph_with(ModulatorParams::oscillator(WaveShape::Sine, 1.0, 0.0, 1.0));
    let curve = modulator_curve(&graph, id, 0.0, 120.0, 32);
    assert_eq!(curve.len(), 32);
    let low = curve.iter().copied().fold(f32::MAX, f32::min);
    let high = curve.iter().copied().fold(f32::MIN, f32::max);
    assert!(low < -0.9 && high > 0.9, "the curve covers the wave");
}

#[test]
fn the_modulator_is_in_the_add_node_list() {
    assert!(
        NodeKind::catalogue()
            .iter()
            .any(|kind| matches!(kind, NodeKind::Modulator(_))),
        "the add-node list offers the modulator"
    );
    assert_eq!(ModulatorKind::ALL.len(), 7);
}
