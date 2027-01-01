//! v0.59.0: fast projection, the pressure tolerance, the column preset and the
//! CLI version envelope.

use std::path::PathBuf;
use std::process::Command;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-v059-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

#[test]
fn version_prints_the_workspace_version() {
    let output = Command::new(binary())
        .arg("--version")
        .output()
        .expect("spawn openember-cli");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "openember-cli 0.70.0"
    );
}

#[test]
fn column_preset_ships_and_keeps_the_old_pressure_path_by_default() {
    let root = temp_root("preset");
    for name in ["scene_column", "scene_campfire"] {
        let out = format!("{name}.ember");
        let output = Command::new(binary())
            .args(["preset", "load", name, "--out", &out])
            .current_dir(&root)
            .env("OPENEMBER_CPU", "1")
            .output()
            .expect("spawn openember-cli");
        assert_eq!(
            output.status.code(),
            Some(0),
            "preset load {name} failed: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        let text = std::fs::read_to_string(root.join(&out)).expect("read preset");
        let doc: serde_json::Value = serde_json::from_str(&text).expect("preset json");
        let nodes = doc["document"]["graph"]["nodes"].as_array().expect("nodes");
        let sim = nodes
            .iter()
            .find(|node| node["type"] == "simulation")
            .expect("simulation node");
        assert!(
            !sim["fast_projection"].as_bool().unwrap(),
            "{name} keeps the V-cycle by default"
        );
        assert!(sim["pressure_tolerance"].as_f64().unwrap() > 0.0);
        let render = nodes
            .iter()
            .find(|node| node["type"] == "render")
            .expect("render node");
        assert!(render["camera_fov"].as_f64().unwrap() >= 23.0);
    }
    // scene_column is a dense cylinder column that reaches the top of frame.
    let text = std::fs::read_to_string(root.join("scene_column.ember")).expect("read preset");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("preset json");
    let nodes = doc["document"]["graph"]["nodes"].as_array().expect("nodes");
    let emitter = nodes
        .iter()
        .find(|node| node["type"] == "emitter")
        .expect("emitter node");
    assert!(emitter["fuel"].as_f64().unwrap() >= 4.0);
    let sim = nodes
        .iter()
        .find(|node| node["type"] == "simulation")
        .expect("simulation node");
    assert!(sim["wind"][0].as_f64().unwrap() > 0.0);
}
