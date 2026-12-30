//! Fixed-input comparison for the two node kinds evaluated in the web graph:
//! Modulator: Constant and Oscillator. The same fixtures and expected values
//! are asserted by web/scripts/check-node-kinds.mjs.

use openember_graph::params::{ModulatorParams, OscillatorParams, WaveShape};
use openember_graph::{
    Document, Graph, NodeKind, Pin, PinKind, PinRef, modulator_value, wave,
};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn wave_fixtures_match_the_web_check() {
    assert!(near(wave(WaveShape::Sine, 0.125), 0.70710677));
    assert!(near(wave(WaveShape::Triangle, 0.125), 0.5));
    assert!(near(wave(WaveShape::Saw, 0.125), -0.75));
    assert!(near(wave(WaveShape::Square, 0.125), 1.0));
    assert!(near(wave(WaveShape::Square, 0.875), -1.0));
    assert!(near(wave(WaveShape::Constant, 0.37), 1.0));
    let noise3 = wave(WaveShape::Noise, 3.0);
    assert!(near(noise3, 0.72539854), "noise at cycle 3 was {noise3}");
}

#[test]
fn oscillator_fixture_matches_the_web_check() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::Oscillator(OscillatorParams {
            shape: WaveShape::Triangle,
            rate: 2.5,
            amplitude: 3.0,
            phase: 0.1,
            offset: 0.25,
            target: None,
        }))
        .expect("an oscillator always fits");
    // frame 18 at 60 fps = 0.3 s; t = 0.3 * 2.5 + 0.1 = 0.85 cycles.
    assert!(near(modulator_value(&graph, id, 18.0, 60.0), 1.45));
    let sine = graph
        .add_node(NodeKind::Oscillator(OscillatorParams {
            shape: WaveShape::Sine,
            rate: 0.5,
            amplitude: 2.0,
            phase: 0.0,
            offset: 0.5,
            target: None,
        }))
        .expect("an oscillator always fits");
    // frame 15 at 60 fps = 0.25 s; t = 0.125 cycles.
    assert!(near(
        modulator_value(&graph, sine, 15.0, 60.0),
        0.5 + 2.0 * 0.70710677
    ));
}

#[test]
fn constant_fixtures_match_the_web_check() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            value: 2.75,
            ..ModulatorParams::default()
        }))
        .expect("one constant");
    assert!(near(modulator_value(&graph, id, 0.0, 60.0), 2.75));
    assert!(near(modulator_value(&graph, id, 42.0, 60.0), 2.75));
    let high = graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            value: 250.0,
            ..ModulatorParams::default()
        }))
        .expect("one constant");
    assert!(near(modulator_value(&graph, high, 0.0, 60.0), 100.0));
    let clamped = graph
        .add_node(NodeKind::ModConstant(ModulatorParams {
            value: -5.0,
            range_min: -2.0,
            range_max: 3.0,
            ..ModulatorParams::default()
        }))
        .expect("one constant");
    assert!(near(modulator_value(&graph, clamped, 0.0, 60.0), -2.0));
    let _ = (
        Document::default(),
        Pin::input(PinKind::Modulator),
        PinRef::new(id, Pin::output(PinKind::Modulator)),
    );
}
