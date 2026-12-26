//! Key curves and the timeline section of the scene JSON.

use openember_graph::document::Document;
use openember_graph::presets;
use openember_graph::{Interpolation, Timeline};

fn curve(kind: Interpolation) -> Timeline {
    let mut timeline = Timeline::default();
    timeline.set_key("sim.buoyancy", 0, 0.0);
    timeline.set_key("sim.buoyancy", 10, 10.0);
    timeline.set_interpolation("sim.buoyancy", 0, kind);
    timeline
}

#[test]
fn a_linear_curve_is_straight_between_keys() {
    let timeline = curve(Interpolation::Linear);
    assert_eq!(timeline.value("sim.buoyancy", 0.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 10.0), Some(10.0));
    assert!((timeline.value("sim.buoyancy", 5.0).unwrap() - 5.0).abs() < 1e-6);
    assert!((timeline.value("sim.buoyancy", 2.5).unwrap() - 2.5).abs() < 1e-6);
}

#[test]
fn a_smooth_curve_eases_at_both_ends() {
    let timeline = curve(Interpolation::Smooth);
    assert!((timeline.value("sim.buoyancy", 5.0).unwrap() - 5.0).abs() < 1e-6);
    // A quarter of the way is below the straight line, three quarters above it.
    let quarter = timeline.value("sim.buoyancy", 2.5).unwrap();
    let three = timeline.value("sim.buoyancy", 7.5).unwrap();
    assert!(quarter < 2.5, "eases in: {quarter}");
    assert!(three > 7.5, "eases out: {three}");
}

#[test]
fn a_step_curve_holds_until_the_next_key() {
    let timeline = curve(Interpolation::Step);
    assert_eq!(timeline.value("sim.buoyancy", 0.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 9.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 10.0), Some(10.0));
    // Outside the keys the nearest value holds.
    assert_eq!(timeline.value("sim.buoyancy", 99.0), Some(10.0));
    assert_eq!(timeline.value("other.path", 3.0), None);
}

#[test]
fn a_scrub_past_the_end_is_clamped() {
    let timeline = Timeline {
        start: 10,
        end: 20,
        ..Timeline::default()
    };
    assert_eq!(timeline.clamp(0.0), 10);
    assert_eq!(timeline.clamp(15.4), 15);
    assert_eq!(timeline.clamp(400.0), 20);
    assert_eq!(timeline.frame_count(), 11);
}

#[test]
fn keys_round_trip_through_scene_json() {
    let mut document = presets::plume_document();
    document.timeline.start = 0;
    document.timeline.end = 47;
    document.timeline.fps = 30;
    document.timeline.looping = true;
    document.timeline.snap = false;
    document.timeline.snap_step = 5;
    document.timeline.set_loop_area(Some(6), Some(40));
    document.timeline.set_key("sim.buoyancy", 0, 0.2);
    document.timeline.set_key("sim.buoyancy", 24, 2.4);
    document
        .timeline
        .set_interpolation("sim.buoyancy", 0, Interpolation::Bezier);
    document
        .timeline
        .set_handle("sim.buoyancy", 0, true, [8.0, 0.9]);
    document.timeline.set_key("render.exposure", 12, 2.5);
    document
        .timeline
        .set_interpolation("render.exposure", 12, Interpolation::Step);

    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back, document);
    assert_eq!(
        back.timeline.keyed_paths(),
        vec!["render.exposure", "sim.buoyancy"]
    );
    assert_eq!(
        back.timeline.keys_of("sim.buoyancy")[0].interpolation,
        Interpolation::Bezier
    );
    assert_eq!(
        back.timeline.keys_of("sim.buoyancy")[0].handle_out,
        [8.0, 0.9]
    );
    assert!(!back.timeline.snap);
    assert_eq!(back.timeline.snap_step, 5);
    assert_eq!(back.timeline.loop_range(), (6, 40));
    assert!(back.timeline.has_key_at("sim.buoyancy", 24));
}

#[test]
fn an_old_scene_without_a_timeline_loads_unchanged() {
    let document = presets::plume_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    json.as_object_mut().expect("object").remove("timeline");
    let back = Document::parse_json(&json.to_string()).expect("parse");
    assert_eq!(back.timeline, Timeline::default());
    assert!(back.timeline.keys.is_empty());
}

#[test]
fn a_bezier_curve_uses_its_handles_deterministically() {
    let mut timeline = curve(Interpolation::Bezier);
    // Two keys with automatic handles lie along the straight segment.
    let auto = timeline.value("sim.buoyancy", 5.0).expect("value");
    assert!((auto - 5.0).abs() < 1.0e-3, "automatic midpoint: {auto}");
    assert_eq!(
        timeline.value("sim.buoyancy", 5.0),
        Some(auto),
        "the same input always gives the same value"
    );
    assert!((timeline.value("sim.buoyancy", 0.0).unwrap()).abs() < 1e-5);
    assert!((timeline.value("sim.buoyancy", 10.0).unwrap() - 10.0).abs() < 1e-5);

    // An explicit out-handle that rises early bends the curve above the line.
    assert!(timeline.set_handle("sim.buoyancy", 0, true, [3.0, 4.0]));
    let high = timeline.value("sim.buoyancy", 5.0).expect("value");
    assert!(high > 5.2, "a raised out-handle bends the curve: {high}");
    assert!(timeline.value("sim.buoyancy", 5.0).unwrap() == high);

    // A flat out-handle eases the start, so the midpoint falls below the line.
    assert!(timeline.set_handle("sim.buoyancy", 0, true, [4.0, 0.0]));
    let flat = timeline.value("sim.buoyancy", 5.0).expect("value");
    assert!(flat < auto, "a flat out-handle eases the start: {flat}");

    // Handles are stored on the key and reported by handles_of.
    let (_, out) = timeline.handles_of("sim.buoyancy", 0);
    assert_eq!(out, [4.0, 0.0]);
    assert!(timeline.set_handle("sim.buoyancy", 0, true, [0.0, 0.0]));
    let (_, reset) = timeline.handles_of("sim.buoyancy", 0);
    assert!(reset[0] > 0.0, "a zero handle means automatic again");
}

#[test]
fn snapping_and_loop_area_come_from_the_timeline() {
    let mut timeline = Timeline {
        start: 10,
        end: 50,
        ..Timeline::default()
    };
    assert_eq!(timeline.snap_frame(12.4), 12);
    timeline.snap_step = 5;
    assert_eq!(timeline.snap_frame(12.4), 10);
    assert_eq!(timeline.snap_frame(13.0), 15);
    timeline.snap = false;
    assert_eq!(timeline.snap_frame(12.4), 12);
    timeline.set_loop_area(Some(30), Some(20));
    assert_eq!(timeline.loop_range(), (20, 30));
    let text = serde_json::to_string(&timeline).expect("json");
    let back: Timeline = serde_json::from_str(&text).expect("parse");
    assert_eq!(back, timeline);
}
