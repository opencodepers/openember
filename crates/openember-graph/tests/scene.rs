//! The scene nodes: lights, the camera lens, the tone curve and the preset.

use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{
    AmbientParams, CameraNodeParams, DirectionalLightParams, NodeKind, PinKind, PointLightParams,
    ToneCurveParams, TonePreset,
};

#[test]
fn a_directional_light_turns_its_angles_into_a_direction() {
    let east = DirectionalLightParams {
        azimuth: 90.0,
        elevation: 0.0,
        ..DirectionalLightParams::default()
    };
    let direction = east.direction();
    assert!((direction[0] - 1.0).abs() < 1.0e-4);
    assert!(direction[1].abs() < 1.0e-4);
    assert!(direction[2].abs() < 1.0e-4);

    let overhead = DirectionalLightParams {
        elevation: 90.0,
        ..DirectionalLightParams::default()
    };
    assert!((overhead.direction()[1] - 1.0).abs() < 1.0e-4);
}

#[test]
fn a_long_lens_sees_a_narrower_angle() {
    let wide = CameraNodeParams {
        focal_length: 24.0,
        ..CameraNodeParams::default()
    };
    let normal = CameraNodeParams::default();
    let long = CameraNodeParams {
        focal_length: 200.0,
        ..CameraNodeParams::default()
    };
    assert!(wide.fov_degrees() > normal.fov_degrees());
    assert!(normal.fov_degrees() > long.fov_degrees());
    // The 50 mm lens on a 36 mm sensor is about 39.6 degrees.
    assert!((normal.fov_degrees() - 39.6).abs() < 0.5);
    // The long lens stands further back and so flattens the view.
    assert!(long.distance_scale() > normal.distance_scale());
    assert!(wide.distance_scale() < normal.distance_scale());
}

#[test]
fn the_camera_defaults_read_as_a_50_millimetre_lens() {
    let camera = CameraNodeParams::default();
    assert!((camera.focal_length - 50.0).abs() < 1.0e-6);
    assert!(camera.enabled);
    assert!(camera.summary().contains("50 mm"));
}

#[test]
fn a_linear_tone_curve_is_the_straight_line() {
    let curve = ToneCurveParams::from_preset(TonePreset::Linear);
    for step in 0..=10 {
        let x = step as f32 / 10.0;
        assert!((curve.sample(x) - x).abs() < 1.0e-5, "at {x}");
    }
    assert!(curve.is_identity());
}

#[test]
fn a_filmic_tone_curve_lifts_the_shadows() {
    let curve = ToneCurveParams::from_preset(TonePreset::Filmic);
    assert!(curve.sample(0.25) > 0.25);
    assert!(curve.sample(0.0) < 1.0e-6);
    assert!((curve.sample(1.0) - 1.0).abs() < 1.0e-6);
    // The curve never goes backwards.
    let mut previous = 0.0;
    for step in 0..=50 {
        let value = curve.sample(step as f32 / 50.0);
        assert!(value >= previous - 1.0e-6);
        previous = value;
    }
}

#[test]
fn a_moved_curve_point_changes_the_curve() {
    let mut curve = ToneCurveParams::from_preset(TonePreset::Aces);
    let before = curve.sample(0.3);
    curve.points[1] = [0.3, 0.9];
    assert!(curve.sample(0.3) > before);
    // The points are held in x order even when they are typed out of order.
    let sorted = curve.sorted();
    assert!(sorted.windows(2).all(|pair| pair[0][0] <= pair[1][0]));
}

#[test]
fn the_presets_round_trip_their_names() {
    for preset in TonePreset::ALL {
        assert_eq!(TonePreset::from_name(preset.name()), preset);
    }
    assert_eq!(TonePreset::from_name("nonsense"), TonePreset::Filmic);
    assert_eq!(TonePreset::Aces.code(), 2);
}

#[test]
fn the_five_nodes_are_in_the_catalogue_with_a_scene_pin() {
    let catalogue = NodeKind::catalogue();
    for kind in [
        "Point Light",
        "Directional Light",
        "Ambient",
        "Camera",
        "Tone Curve",
    ] {
        let node = catalogue
            .iter()
            .find(|other| other.label() == kind)
            .unwrap_or_else(|| panic!("{kind} is in the catalogue"));
        assert_eq!(node.outputs(), &[PinKind::Scene], "{kind} writes a scene");
    }
    let render = NodeKind::Render(Default::default());
    assert!(render.inputs().contains(&PinKind::Scene));
}

#[test]
fn the_scene_nodes_save_and_load() {
    let document = graph_preset("single_light").expect("the preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    let lights = back
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::PointLight(_)))
        .count();
    assert_eq!(lights, 1);
    assert!(
        back.graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Camera(_)))
    );
    assert!(
        back.graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::ToneCurve(_)))
    );
}

#[test]
fn the_preset_lights_the_render_once() {
    let document = graph_preset("single_light").expect("the preset");
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .expect("a render node")
        .id;
    let scene_links: Vec<_> = document
        .graph
        .links()
        .iter()
        .filter(|link| link.to.node == render && link.to.pin.kind == PinKind::Scene)
        .collect();
    assert_eq!(scene_links.len(), 4, "light, ambient, camera and tone");
    let point_lights = scene_links
        .iter()
        .filter_map(|link| document.graph.node(link.from.node))
        .filter(|node| {
            matches!(
                &node.kind,
                NodeKind::PointLight(PointLightParams { position, .. }) if position[0] < -0.4
            )
        })
        .count();
    assert_eq!(point_lights, 1, "one light low at the left side");
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
}

#[test]
fn an_old_scene_without_scene_nodes_still_loads() {
    let document = graph_preset("pulse_rate").expect("an older preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    assert!(!back.graph.nodes().iter().any(|node| matches!(
        node.kind,
        NodeKind::PointLight(_) | NodeKind::DirectionalLight(_) | NodeKind::Ambient(_)
    )));
    // The default ambient and key are the ones the look always used.
    let ambient = AmbientParams::default();
    assert!((ambient.intensity - 0.14).abs() < 1.0e-6);
    let key = DirectionalLightParams::default();
    assert!((key.intensity - 1.05).abs() < 1.0e-6);
}
