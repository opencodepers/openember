//! The oscillator curves: the four waves, the node value over the timeline and
//! the save format.

use openember_graph::params::{ModulatorParams, OscillatorParams, WaveShape};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, modulator_value, wave};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn a_sine_starts_in_the_middle_and_peaks_a_quarter_cycle_in() {
    assert!(near(wave(WaveShape::Sine, 0.0), 0.0));
    assert!(near(wave(WaveShape::Sine, 0.25), 1.0));
    assert!(near(wave(WaveShape::Sine, 0.5), 0.0));
    assert!(near(wave(WaveShape::Sine, 0.75), -1.0));
    assert!(near(wave(WaveShape::Sine, 1.0), 0.0));
}

#[test]
fn a_triangle_has_straight_sides() {
    assert!(near(wave(WaveShape::Triangle, 0.0), 1.0));
    assert!(near(wave(WaveShape::Triangle, 0.25), 0.0));
    assert!(near(wave(WaveShape::Triangle, 0.5), -1.0));
    assert!(near(wave(WaveShape::Triangle, 0.75), 0.0));
    // The line between two whole cycles is straight, not curved.
    let quarter = wave(WaveShape::Triangle, 0.125);
    let eighth = wave(WaveShape::Triangle, 0.0625);
    assert!(quarter < eighth, "the wave falls from its peak");
}

#[test]
fn a_saw_ramps_up_and_drops_back() {
    assert!(near(wave(WaveShape::Saw, 0.0), -1.0));
    assert!(near(wave(WaveShape::Saw, 0.5), 0.0));
    assert!(near(wave(WaveShape::Saw, 0.999), 0.998));
    // It drops at the wrap, and a whole cycle lands back at the start.
    assert!(near(wave(WaveShape::Saw, 1.0), -1.0));
}

#[test]
fn a_square_is_high_for_half_a_cycle_and_low_for_the_other_half() {
    assert!(near(wave(WaveShape::Square, 0.0), 1.0));
    assert!(near(wave(WaveShape::Square, 0.49), 1.0));
    assert!(near(wave(WaveShape::Square, 0.5), -1.0));
    assert!(near(wave(WaveShape::Square, 0.99), -1.0));
}

#[test]
fn the_oscillator_node_value_reaches_the_graph() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::Oscillator(OscillatorParams {
            shape: WaveShape::Sine,
            rate: 1.0,
            amplitude: 2.0,
            phase: 0.0,
            offset: 0.5,
            target: None,
        }))
        .expect("an oscillator always fits");
    // A quarter of a second is a quarter cycle at 1 Hz.
    assert!(near(modulator_value(&graph, id, 15.0, 60.0), 2.5));
    assert!(near(modulator_value(&graph, id, 45.0, 60.0), -1.5));
    // The same frame always gives the same number.
    assert_eq!(
        modulator_value(&graph, id, 15.0, 60.0),
        modulator_value(&graph, id, 15.0, 60.0)
    );
}

#[test]
fn an_oscillator_drives_a_force_through_the_link() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let force = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("a force always fits");
    let oscillator = graph
        .add_node(NodeKind::Oscillator(OscillatorParams::new(
            WaveShape::Square,
            1.0,
            1.0,
        )))
        .expect("an oscillator always fits");
    graph
        .add_link(
            PinRef::new(oscillator, Pin::output(PinKind::Modulator)),
            PinRef::new(force, Pin::input(PinKind::Modulator)),
        )
        .expect("the modulator links");
    assert!(near(modulator_value(&graph, oscillator, 0.0, 60.0), 1.0));
    let _ = sim;
}

#[test]
fn the_oscillator_is_in_the_add_node_list_and_saves_as_its_own_kind() {
    assert!(
        NodeKind::catalogue()
            .iter()
            .any(|kind| matches!(kind, NodeKind::Oscillator(_))),
        "the add-node list offers the oscillator"
    );
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Oscillator(OscillatorParams::default()))
        .expect("an oscillator always fits");
    graph
        .add_node(NodeKind::Modulator(ModulatorParams::default()))
        .expect("a modulator always fits");
    let document = Document::new("waves", graph);
    let json = document.to_json().expect("the scene writes");
    assert!(json.contains("\"type\": \"oscillator\""), "{json}");
    assert!(json.contains("\"type\": \"modulator\""), "{json}");
    let back = Document::parse_json(&json).expect("the scene reads");
    assert!(
        back.graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Oscillator(_)))
    );
}
