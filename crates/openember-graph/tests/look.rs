//! The look settings on the Render node.

use openember_graph::params::{LightParams, RenderParams};
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset, look_preset};
use openember_graph::{Document, NodeKind};

fn light(x: f32) -> LightParams {
    LightParams {
        position: [x, 0.0, 0.0],
        radius: 0.5,
        color: [1.0, 0.5, 0.2],
        strength: 2.0,
    }
}

#[test]
fn the_defaults_are_the_expected_look() {
    let render = RenderParams::default();
    assert_eq!(render.ramp, "blackbody");
    assert_eq!(render.tonemap, "aces");
    assert_eq!(render.gamma, 2.2);
    assert!(render.lights.is_empty());
    assert_eq!(render.background, "gradient");
    assert_eq!(render.bloom_threshold, 1.2);
    assert!((0.15..=0.4).contains(&render.bloom_strength));
    assert!(render.stage_on && render.stage_ground && render.rim_on);
    assert!((2200.0..=3200.0).contains(&render.key_temperature));
    assert!((6500.0..=8000.0).contains(&render.rim_temperature));
    assert!((0.25..=0.40).contains(&render.rim_ratio));
    assert!(render.camera_on);
    assert!((24.0..=30.0).contains(&render.camera_fov));
    assert!((0.0..=15.0).contains(&render.camera_pitch));
}

#[test]
fn two_lights_survive_a_save_and_a_load() {
    let mut document = graph_preset("look_fire").expect("preset");
    let id = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id)
        .expect("render node");
    if let Some(node) = document.graph.node_mut(id) {
        node.kind = NodeKind::Render(RenderParams {
            lights: vec![light(-0.3), light(0.4)],
            ramp: "ember".to_string(),
            dof_focus: 1.7,
            ..RenderParams::default()
        });
    }

    let text = serde_json::to_string(&document).expect("write json");
    let loaded = Document::parse_json(&text).expect("read json");
    assert_eq!(loaded, document);
    let render = loaded.compile().expect("compile").render;
    assert_eq!(render.ramp, "ember");
    assert_eq!(render.dof_focus, 1.7);
    assert_eq!(render.used_lights().len(), 2);
    assert_eq!(render.used_lights()[1].position[0], 0.4);
}

#[test]
fn nine_lights_are_clamped_to_eight() {
    let render = RenderParams {
        lights: (0..9).map(|index| light(index as f32 * 0.1)).collect(),
        ..RenderParams::default()
    };
    let used = render.used_lights();
    assert_eq!(used.len(), 8);
    assert_eq!(used[3].position[0], 0.3);
    assert_eq!(used[7].position[0], 0.7);
}

#[test]
fn a_light_with_no_radius_is_skipped() {
    let mut broken = light(0.9);
    broken.radius = 0.0;
    let render = RenderParams {
        lights: vec![light(0.1), broken],
        ..RenderParams::default()
    };
    assert_eq!(render.used_lights().len(), 1);
}

#[test]
fn an_old_render_node_still_loads_and_keeps_the_new_defaults() {
    let text = r#"{"type": "render", "blackbody_ramp_position": 2.0,
        "emission_strength": 0.0, "ambient_light": 0.0, "exposure": 2.4}"#;
    let node: NodeKind = serde_json::from_str(text).expect("old render node loads");
    let NodeKind::Render(render) = node else {
        panic!("expected a render node");
    };
    assert_eq!(render.exposure, 2.4);
    assert_eq!(render.ramp, "blackbody");
    assert_eq!(render.tonemap, "aces");
    assert_eq!(render.gamma, 2.2);
    assert!(render.used_lights().is_empty());
}

#[test]
fn the_look_fire_preset_carries_a_light() {
    let document = graph_preset("look_fire").expect("preset");
    let compiled = document.compile().expect("compile");
    assert_eq!(compiled.render.ramp, "blackbody");
    assert_eq!(compiled.render.tonemap, "aces");
    assert!(compiled.render.bloom_strength > 0.0);
    let lights = compiled.render.used_lights();
    assert_eq!(lights.len(), 1);
    assert_eq!(lights[0].strength, 2.5);
    assert!(
        compiled.render.emission_strength > 0.0,
        "fire needs emission"
    );
}

#[test]
fn the_look_presets_are_reachable_by_name() {
    for name in ["fire", "smoke", "ember"] {
        let render = look_preset(name).unwrap_or_else(|| panic!("{name} exists"));
        assert_eq!(render.ramp, name);
        assert!(render.bloom_strength > 0.0);
    }
    assert!(look_preset("nope").is_none());
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
    assert_eq!(GRAPH_PRESET_NAMES[11], "look_fire");
    assert_eq!(GRAPH_PRESET_NAMES[12], "look_fire_legacy");
}
