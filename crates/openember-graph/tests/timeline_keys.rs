//! Keys on a parameter: linear, smooth and step, plus the keyed burst preset.

use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{Document, Interpolation, NodeKind, Timeline};

#[test]
fn keyframed_values_match_the_sample_at_every_key_time() {
    let mut timeline = Timeline::default();
    timeline.set_key("sim.buoyancy", 0, 0.4);
    timeline.set_key("sim.buoyancy", 20, 3.2);
    timeline.set_interpolation("sim.buoyancy", 0, Interpolation::Smooth);
    timeline.set_key("render.exposure", 5, 0.5);
    timeline.set_key("render.exposure", 35, 2.5);
    timeline.set_interpolation("render.exposure", 5, Interpolation::Step);
    timeline.set_vector("camera.position", 0, [1.0, 2.0, 3.0]);
    timeline.set_vector("camera.position", 30, [-2.0, 0.5, 1.5]);
    timeline.set_key("camera.fov", 0, 42.0);
    timeline.set_key("camera.fov", 30, 68.0);

    for key in &timeline.keys {
        let sampled = timeline
            .value(&key.path, key.frame as f32)
            .unwrap_or_else(|| panic!("no sample for {} at {}", key.path, key.frame));
        assert!(
            (sampled - key.value).abs() < 1e-6,
            "{} at frame {}: key {} but sample {sampled}",
            key.path,
            key.frame,
            key.value
        );
    }
    for (frame, expected) in [(0u32, [1.0, 2.0, 3.0]), (30, [-2.0, 0.5, 1.5])] {
        let sampled = timeline
            .value_vector("camera.position", frame as f32)
            .expect("camera position sample");
        for axis in 0..3 {
            assert!((sampled[axis] - expected[axis]).abs() < 1e-6);
        }
    }
}

fn timeline_with(interpolation: Interpolation) -> Timeline {
    let mut timeline = Timeline::default();
    timeline.keys.push(openember_graph::Key {
        path: "emitter.fuel".to_string(),
        frame: 0,
        value: 1.0,
        interpolation,
        handle_in: [0.0, 0.0],
        handle_out: [0.0, 0.0],
    });
    timeline.keys.push(openember_graph::Key {
        path: "emitter.fuel".to_string(),
        frame: 10,
        value: 3.0,
        interpolation,
        handle_in: [0.0, 0.0],
        handle_out: [0.0, 0.0],
    });
    timeline
}

#[test]
fn a_linear_key_makes_a_straight_reach() {
    let timeline = timeline_with(Interpolation::Linear);
    let mid = timeline.value("emitter.fuel", 5.0).expect("a value");
    assert!((mid - 2.0).abs() < 1.0e-6, "{mid}");
}

#[test]
fn a_smooth_key_eases_out_of_both_keys() {
    let timeline = timeline_with(Interpolation::Smooth);
    let quarter = timeline.value("emitter.fuel", 2.5).expect("a value");
    let mid = timeline.value("emitter.fuel", 5.0).expect("a value");
    assert!(
        (mid - 2.0).abs() < 1.0e-6,
        "the midpoint is the same: {mid}"
    );
    // Smooth leaves the first key slower than a straight line does.
    assert!(
        quarter < 1.5 && quarter > 1.2,
        "smooth sits under a straight line here: {quarter}"
    );
}

#[test]
fn a_step_key_holds_its_value() {
    let timeline = timeline_with(Interpolation::Step);
    assert!((timeline.value("emitter.fuel", 0.0).unwrap() - 1.0).abs() < 1.0e-6);
    assert!((timeline.value("emitter.fuel", 9.9).unwrap() - 1.0).abs() < 1.0e-6);
    assert!((timeline.value("emitter.fuel", 10.0).unwrap() - 3.0).abs() < 1.0e-6);
}

#[test]
fn a_key_moves_and_deletes() {
    let mut timeline = timeline_with(Interpolation::Linear);
    assert!(timeline.move_key("emitter.fuel", 10, 20, 4.0));
    assert!(timeline.has_key_at("emitter.fuel", 20));
    assert!(!timeline.has_key_at("emitter.fuel", 10));
    assert!((timeline.value("emitter.fuel", 20.0).unwrap() - 4.0).abs() < 1.0e-6);
    assert!(timeline.remove_key("emitter.fuel", 20));
    assert!(!timeline.remove_key("emitter.fuel", 20));
    assert!(timeline.keys_of("emitter.fuel").len() == 1);
}

#[test]
fn a_path_with_no_keys_has_no_value() {
    let timeline = Timeline::default();
    assert!(timeline.value("emitter.fuel", 3.0).is_none());
    assert!(timeline.keyed_paths().is_empty());
}

#[test]
fn the_rate_field_defaults_to_one_and_an_older_scene_reads() {
    let mut document = graph_preset("thin_haze").expect("preset");
    let text = document.to_json().expect("json");
    // An older file has no `rate` field on the emitter.
    assert!(text.contains("\"rate\": 1.0") || !text.contains("\"rate\""));
    let read = Document::parse_json(&text).expect("reads");
    let emitter = read
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some(params.clone()),
            _ => None,
        })
        .expect("an emitter");
    assert!((emitter.rate - 1.0).abs() < 1.0e-9);
    document.timeline.keys.clear();
}

#[test]
fn a_keyed_rate_scales_the_compiled_fuel() {
    let mut document = graph_preset("thin_haze").expect("preset");
    let before = document
        .compile()
        .expect("compiles")
        .emitters
        .first()
        .map(|emitter| emitter.fuel)
        .unwrap_or(0.0);
    // Half the rate halves the fuel the solver sees.
    let emitter = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Emitter(_)))
        .expect("an emitter")
        .id;
    if let Some(node) = document.graph.node_mut(emitter)
        && let NodeKind::Emitter(params) = &mut node.kind
    {
        params.rate = 0.5;
    }
    let after = document
        .compile()
        .expect("compiles")
        .emitters
        .first()
        .map(|emitter| emitter.fuel)
        .unwrap_or(0.0);
    assert!(
        (after - before * 0.5).abs() < 1.0e-5,
        "{before} then {after}"
    );
}

#[test]
fn the_burst_preset_holds_three_keys_that_fall_to_zero() {
    assert!(GRAPH_PRESET_NAMES.contains(&"keyed_burst"));
    let document = graph_preset("keyed_burst").expect("the preset");
    let keys = document.timeline.keys_of("emitter.fuel");
    assert_eq!(keys.len(), 3, "three keys: {keys:?}");
    assert_eq!(keys[0].frame, 0);
    assert!(
        (keys[2].value - 0.0).abs() < 1.0e-6,
        "the fuel ends at zero"
    );
    assert_eq!(keys[0].interpolation, Interpolation::Smooth);
    assert_eq!(keys[2].interpolation, Interpolation::Step);
    // The value at the end is zero, so the source stops.
    assert!(
        document
            .timeline
            .value("emitter.fuel", 60.0)
            .is_some_and(|value| value < 1.0e-6)
    );
}

#[test]
fn keys_survive_a_save_and_a_load() {
    let mut document = graph_preset("keyed_burst").expect("the preset");
    document.timeline.set_key("blur.radius", 5, 3.0);
    document
        .timeline
        .set_interpolation("blur.radius", 5, Interpolation::Smooth);
    let text = document.to_json().expect("json");
    let read = Document::parse_json(&text).expect("reads back");
    assert_eq!(read.timeline.keys_of("emitter.fuel").len(), 3);
    let blur = read.timeline.keys_of("blur.radius");
    assert_eq!(blur.len(), 1);
    assert_eq!(blur[0].interpolation, Interpolation::Smooth);
    assert!((blur[0].value - 3.0).abs() < 1.0e-6);
}

#[test]
fn a_scene_with_no_keys_saves_no_keys() {
    let mut document = graph_preset("thin_haze").expect("preset");
    document.timeline.keys.clear();
    let text = document.to_json().expect("json");
    assert!(!text.contains("emitter.fuel"), "no keys expected");
    let read = Document::parse_json(&text).expect("reads");
    assert!(read.timeline.keys.is_empty());
}
