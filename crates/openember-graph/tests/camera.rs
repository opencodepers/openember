//! The camera in the scene JSON.

use openember_graph::document::Document;
use openember_graph::{CameraParams, presets};

#[test]
fn the_camera_round_trips_through_the_scene_json() {
    let mut document = presets::plume_document();
    document.camera = CameraParams {
        yaw: 0.62,
        pitch: -0.31,
        zoom: 1.8,
        focal_length: 28.0,
        aperture: 0.8,
        orthographic: true,
        position: [1.5, 0.9, 2.2],
        target: [0.5, 0.5, 0.5],
    };
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back.camera, document.camera);
    assert_eq!(back, document);
}

#[test]
fn an_old_scene_without_a_camera_gets_the_default_look() {
    let document = presets::plume_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    json.as_object_mut().expect("object").remove("camera");
    let back = Document::parse_json(&json.to_string()).expect("parse");
    assert_eq!(back.camera, CameraParams::default());
    assert_eq!(back.camera.focal_length, 50.0);
    assert!(!back.camera.orthographic);
}

#[test]
fn the_saved_eye_follows_the_orbit() {
    let camera = CameraParams {
        yaw: 0.4,
        pitch: 0.2,
        ..CameraParams::default()
    }
    .with_eye([0.0, 0.0, 0.0], 3.0);
    let direction = camera.direction();
    for (position, dir) in camera.position.iter().zip(direction.iter()) {
        assert!((position - dir * 3.0).abs() < 1e-5);
    }
    assert_eq!(camera.target, [0.0, 0.0, 0.0]);
}
