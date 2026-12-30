//! Fixed-input comparison for the generic Math, Combine and Time shift
//! modulator kinds evaluated in the web graph. The same fixtures and expected
//! values are asserted by web/scripts/check-node-kinds.mjs.

use openember_graph::params::{BlendKind, MathOp, ModulatorKind, ModulatorParams, WaveShape};
use openember_graph::{Graph, NodeId, NodeKind, Pin, PinKind, PinRef, modulator_value};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

fn constant(graph: &mut Graph, value: f32) -> NodeId {
    graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            kind: ModulatorKind::Constant,
            value,
            ..ModulatorParams::default()
        }))
        .expect("constant")
}

fn wire(graph: &mut Graph, from: NodeId, to: NodeId) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(PinKind::Modulator)),
            PinRef::new(to, Pin::input(PinKind::Modulator)),
        )
        .expect("modulator link");
}

#[test]
fn math_fixture_matches_the_web_check() {
    // Inputs 6 and 4, added in increasing node id order (first = 6).
    let cases: [(MathOp, f32); 7] = [
        (MathOp::Add, 10.0),
        (MathOp::Subtract, 2.0),
        (MathOp::Multiply, 24.0),
        (MathOp::Divide, 1.5),
        (MathOp::Min, 4.0),
        (MathOp::Max, 6.0),
        (MathOp::Power, 1296.0),
    ];
    for (operation, expected) in cases {
        let mut graph = Graph::default();
        let a = constant(&mut graph, 6.0);
        let b = constant(&mut graph, 4.0);
        let math = graph
            .add_node(NodeKind::Modulator(ModulatorParams {
                kind: ModulatorKind::Math,
                operation,
                range_min: -2000.0,
                range_max: 2000.0,
                ..ModulatorParams::default()
            }))
            .expect("math modulator");
        wire(&mut graph, a, math);
        wire(&mut graph, b, math);
        let got = modulator_value(&graph, math, 0.0, 60.0);
        assert!(
            near(got, expected),
            "math {:?} gave {got}, wanted {expected}",
            operation
        );
    }
    // A missing second input uses the modulator's own value (default 1).
    let mut graph = Graph::default();
    let a = constant(&mut graph, 6.0);
    let math = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Math,
            operation: MathOp::Add,
            value: 1.0,
            ..ModulatorParams::default()
        }))
        .expect("math modulator");
    wire(&mut graph, a, math);
    assert!(near(modulator_value(&graph, math, 0.0, 60.0), 7.0));
}

#[test]
fn combine_fixture_matches_the_web_check() {
    // Inputs 2 and 10.
    let cases: [(BlendKind, f32, f32); 4] = [
        (BlendKind::Mix, 0.25, 4.0),
        (BlendKind::Add, 0.5, 7.0),
        (BlendKind::Multiply, 0.25, 20.0),
        (BlendKind::Max, 0.25, 10.0),
    ];
    for (blend, weight, expected) in cases {
        let mut graph = Graph::default();
        let a = constant(&mut graph, 2.0);
        let b = constant(&mut graph, 10.0);
        let combine = graph
            .add_node(NodeKind::ModCombine(ModulatorParams {
                kind: ModulatorKind::Combine,
                blend,
                weight,
                ..ModulatorParams::default()
            }))
            .expect("combine modulator");
        wire(&mut graph, a, combine);
        wire(&mut graph, b, combine);
        let got = modulator_value(&graph, combine, 0.0, 60.0);
        assert!(
            near(got, expected),
            "combine {:?} weight {weight} gave {got}, wanted {expected}",
            blend
        );
    }
}

#[test]
fn time_shift_fixture_matches_the_web_check() {
    let mut graph = Graph::default();
    let osc = graph
        .add_node(NodeKind::Oscillator(openember_graph::OscillatorParams {
            shape: WaveShape::Sine,
            rate: 1.0,
            amplitude: 2.0,
            phase: 0.0,
            offset: 1.0,
            target: None,
        }))
        .expect("oscillator");
    let shift = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::TimeShift,
            offset: 12.0,
            value: 1.0,
            ..ModulatorParams::default()
        }))
        .expect("time shift");
    wire(&mut graph, osc, shift);
    // Frame 30, shifted back 12 frames -> frame 18 = 0.3 s at 60 fps.
    // sin(0.3 * 2pi) = 0.9510565; 1 + 2 * 0.9510565 = 2.902113.
    let got = modulator_value(&graph, shift, 30.0, 60.0);
    assert!(near(got, 2.902113), "time shift gave {got}");
    // With no wired input the time shift gives its own value.
    let solo = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::TimeShift,
            offset: 12.0,
            value: 1.0,
            ..ModulatorParams::default()
        }))
        .expect("solo time shift");
    assert!(near(modulator_value(&graph, solo, 30.0, 60.0), 1.0));
}
