use std::path::{Path, PathBuf};

use openember_core::SimParams;
use openember_io::{
    PRESET_NAMES, SCENE_VERSION, Scene, SceneRender, load_scene, parse_scene, save_scene,
};

fn output_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test")
}

#[test]
fn scene_round_trip_keeps_every_field() {
    let params = SimParams {
        buoyancy: 3.25,
        turbulence_seed: 42,
        gravity: [0.1, -2.5, 0.3],
        ..SimParams::default()
    };
    let render = SceneRender {
        exposure: 1.6,
        smoke_sigma: 4.5,
        emission: 0.75,
        fire_threshold: 1.1,
        zoom: 0.8,
    };
    let scene = Scene::new("candle", &params, render);
    let path = output_dir().join("roundtrip.json");
    save_scene(&path, &scene).expect("save");
    let loaded = load_scene(&path).expect("load");
    assert_eq!(loaded, scene);
    assert_eq!(loaded.version, 1);
    assert_eq!(loaded.sim.to_params(), params);
    assert_eq!(loaded.render, render);
    println!(
        "scene {} bytes, version {}, preset {}",
        std::fs::metadata(&path).expect("metadata").len(),
        loaded.version,
        loaded.preset
    );
}

#[test]
fn scene_json_keeps_the_pressure_path_controls() {
    let params = SimParams {
        fast_projection: true,
        pressure_tolerance: 0.2,
        ..SimParams::default()
    };
    let scene = Scene::new("plume", &params, SceneRender::default());
    let text = serde_json::to_string(&scene).expect("scene json");
    let parsed = parse_scene(&text).expect("parse");
    assert!(parsed.sim.fast_projection);
    assert!((parsed.sim.pressure_tolerance - 0.2).abs() < 1.0e-6);
    let back = parsed.sim.to_params();
    assert!(back.fast_projection);
    assert!((back.pressure_tolerance - 0.2).abs() < 1.0e-6);
    // An older scene without the two fields loads with the safe defaults.
    let mut value = serde_json::to_value(&scene).expect("value");
    value["sim"]
        .as_object_mut()
        .expect("sim")
        .remove("fast_projection");
    value["sim"]
        .as_object_mut()
        .expect("sim")
        .remove("pressure_tolerance");
    let old = parse_scene(&serde_json::to_string(&value).expect("text")).expect("old scene");
    assert!(!old.sim.fast_projection);
    assert!((old.sim.pressure_tolerance - 0.05).abs() < 1.0e-6);
}

#[test]
fn unknown_fields_are_ignored() {
    let scene = Scene::new("plume", &SimParams::default(), SceneRender::default());
    let mut value = serde_json::to_value(&scene).expect("value");
    value["extra_field"] = serde_json::json!({"nested": [1, 2, 3]});
    let text = serde_json::to_string(&value).expect("text");
    let parsed = parse_scene(&text).expect("parse with an unknown field");
    assert_eq!(parsed.preset, "plume");
}

#[test]
fn wrong_version_has_a_clear_error() {
    let scene = Scene::new("plume", &SimParams::default(), SceneRender::default());
    let mut value = serde_json::to_value(&scene).expect("value");
    value["version"] = serde_json::json!(2);
    let text = serde_json::to_string(&value).expect("text");
    let error = parse_scene(&text).expect_err("version 2 must fail");
    let message = error.to_string();
    assert!(message.contains("version 2"), "{message}");
    assert!(message.contains("version 1"), "{message}");
}

#[test]
fn missing_file_has_a_clear_error() {
    let path = output_dir().join("never-written.json");
    let error = load_scene(&path).expect_err("missing file must fail");
    let message = error.to_string();
    assert!(message.contains("cannot read"), "{message}");
    assert!(message.contains("never-written.json"), "{message}");
}

#[test]
fn shipped_presets_are_version_1_scenes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in PRESET_NAMES {
        let path = root.join("presets").join(format!("{name}.json"));
        let scene = load_scene(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(scene.version, SCENE_VERSION, "{name}");
        assert_eq!(scene.preset, name, "{name}");
        assert!(
            scene.sim.buoyancy.is_finite() && scene.sim.buoyancy > 0.0,
            "{name}"
        );
        assert!(scene.render.exposure > 0.0, "{name}");
        println!(
            "preset {name}: buoyancy {}, exposure {}, {} bytes",
            scene.sim.buoyancy,
            scene.render.exposure,
            std::fs::metadata(&path).expect("metadata").len()
        );
    }
}
