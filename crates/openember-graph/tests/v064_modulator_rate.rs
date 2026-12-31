//! v0.64.0 item 6: generic modulator writes use the simulation rate.
//!
//! `apply_modulation` takes frame and fps; the desktop stepping path and the
//! web engine pass the project's timeline fps instead of a fixed 60. This test
//! pins that the oscillator seconds follow the supplied simulation rate.

use openember_graph::params::{EmitterParams, OscillatorParams, ParamTarget, WaveShape};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, apply_modulation, compile};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-5
}

fn rate_graph() -> Graph {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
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
            PinRef::new(emitter, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .unwrap();
    graph
        .add_node(NodeKind::Oscillator(
            OscillatorParams::new(WaveShape::Sine, 1.0, 2.0)
                .driving(ParamTarget::new(emitter, "fuel")),
        ))
        .unwrap();
    graph
}

fn fuel_at(fps: f32, frame: f32) -> f32 {
    let graph = rate_graph();
    let mut runtime = graph.clone();
    assert_eq!(apply_modulation(&mut runtime, frame, fps), 1);
    compile(&runtime).expect("compile").emitters[0].fuel
}

#[test]
fn generic_modulator_seconds_follow_the_simulation_rate() {
    // frame 5 with rate 1 sine amplitude 2:
    // 60 fps -> seconds 5/60 -> sin(pi/6) * 2 = 1.0
    // 30 fps -> seconds 5/30 -> sin(pi/3) * 2 = sqrt(3) = 1.7320508
    let at_60 = fuel_at(60.0, 5.0);
    let at_30 = fuel_at(30.0, 5.0);
    assert!(near(at_60, 1.0), "60 fps fuel {at_60}");
    assert!(near(at_30, 3.0_f32.sqrt()), "30 fps fuel {at_30}");
    assert!(
        !near(at_30, at_60),
        "30 fps must differ from the old fixed 60 fps value"
    );
    // A 24 fps project gives seconds 5/24 -> sin(5*pi/12) * 2.
    let at_24 = fuel_at(24.0, 5.0);
    let expected_24 = (5.0_f32 * std::f32::consts::PI / 12.0).sin() * 2.0;
    assert!(near(at_24, expected_24), "24 fps fuel {at_24}");
    println!("simulation rate fuel: 60 fps {at_60}; 30 fps {at_30}; 24 fps {at_24}");
}

#[test]
fn document_timeline_fps_is_the_project_simulation_rate() {
    let document = Document::new("rate", rate_graph());
    assert_eq!(document.timeline.fps, 60);
}
