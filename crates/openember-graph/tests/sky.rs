//! The sky and ground nodes, their JSON and the preset that uses them.

use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{GroundParams, NodeKind, PinKind, SkyboxParams};

#[test]
fn the_sky_runs_from_the_bottom_through_the_horizon_to_the_top() {
    let sky = SkyboxParams {
        top: [0.0, 0.0, 0.0],
        horizon: [1.0, 0.0, 0.0],
        bottom: [0.0, 0.0, 1.0],
        strength: 1.0,
        ..SkyboxParams::default()
    };
    assert_eq!(sky.sample(0.0), [1.0, 0.0, 0.0], "the horizon");
    assert_eq!(sky.sample(1.0), [0.0, 0.0, 0.0], "the top");
    assert_eq!(sky.sample(-1.0), [0.0, 0.0, 1.0], "the bottom");
    let half = sky.sample(0.5);
    assert!((half[0] - 0.5).abs() < 1.0e-6);
}

#[test]
fn the_sky_runs_down_the_frame_from_the_top_stop_to_the_bottom_stop() {
    let sky = SkyboxParams {
        top: [1.0, 0.0, 0.0],
        horizon: [1.0, 1.0, 1.0],
        bottom: [0.0, 0.0, 1.0],
        strength: 1.0,
        ..SkyboxParams::default()
    };
    let top = sky.sample_row(0.0);
    let horizon = sky.sample_row(0.5);
    let bottom = sky.sample_row(1.0);
    assert_eq!(top, [1.0, 0.0, 0.0], "the top row");
    assert_eq!(horizon, [1.0, 1.0, 1.0], "the horizon row");
    assert_eq!(bottom, [0.0, 0.0, 1.0], "the bottom row");
    let quarter = sky.sample_row(0.25);
    assert_eq!(quarter[0], 1.0, "red stays on the way down to the horizon");
    assert!(
        quarter[1] > 0.05 && quarter[1] < 1.0,
        "it travels from red to white: {quarter:?}"
    );
    let low = sky.sample_row(0.75);
    assert!(
        low[2] > low[0],
        "below the horizon it travels towards blue: {low:?}"
    );
}

#[test]
fn the_strength_scales_the_whole_sky() {
    let sky = SkyboxParams {
        strength: 0.5,
        ..SkyboxParams::default()
    };
    let full = SkyboxParams::default().sample(0.4);
    let half = sky.sample(0.4);
    for channel in 0..3 {
        assert!((half[channel] - full[channel] * 0.5).abs() < 1.0e-6);
    }
}

#[test]
fn the_dusk_sky_is_warm_at_the_horizon_and_cool_overhead() {
    let dusk = SkyboxParams::dusk();
    assert!(dusk.horizon[0] > dusk.horizon[2], "warm at the horizon");
    assert!(dusk.top[2] > dusk.top[0], "blue overhead");
    assert_eq!(dusk.stars, 0.0, "the dusk sky is a clean gradient");
    assert!(dusk.summary().contains("gradient"));
}

#[test]
fn the_ground_defaults_to_a_soft_matte_floor() {
    let ground = GroundParams::default();
    assert!(ground.receive_shadows);
    assert!(ground.soft_edge > 0.0);
    assert!(ground.roughness > 0.5);
    assert!(ground.summary().contains("takes shadows"));
}

#[test]
fn the_two_nodes_are_in_the_catalogue_with_a_scene_pin() {
    let catalogue = NodeKind::catalogue();
    for kind in ["Skybox", "Ground"] {
        let node = catalogue
            .iter()
            .find(|other| other.label() == kind)
            .unwrap_or_else(|| panic!("{kind} is in the catalogue"));
        assert_eq!(node.outputs(), &[PinKind::Scene], "{kind} writes a scene");
    }
}

#[test]
fn the_sky_and_ground_save_and_load() {
    let document = graph_preset("dusk_plume").expect("the preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    let sky = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Skybox(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the sky is saved");
    assert!(sky.strength > 0.0);
    let ground = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Ground(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the ground is saved");
    assert!(ground.receive_shadows);
}

#[test]
fn the_preset_puts_a_plume_over_a_floor_under_a_sky() {
    let document = graph_preset("dusk_plume").expect("the preset");
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .expect("a render node")
        .id;
    let scene: Vec<_> = document
        .graph
        .links()
        .iter()
        .filter(|link| link.to.node == render && link.to.pin.kind == PinKind::Scene)
        .filter_map(|link| document.graph.node(link.from.node))
        .collect();
    assert!(
        scene
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Skybox(_)))
    );
    assert!(
        scene
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Ground(_)))
    );
    let lights: Vec<_> = scene
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::DirectionalLight(_)))
        .collect();
    assert_eq!(lights.len(), 1, "one key light from the side");
    let ground = scene
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Ground(params) => Some(params),
            _ => None,
        })
        .expect("the floor");
    assert!(ground.receive_shadows);
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
}

#[test]
fn an_old_scene_has_no_sky_and_no_ground() {
    let document = graph_preset("pulse_rate").expect("an older preset");
    assert!(
        !document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Skybox(_) | NodeKind::Ground(_)))
    );
}
