//! The `render settings` command: read every 0.37.0 render quality field with
//! `--json`, set it, and add and edit the Volumetric Light node. No simulation
//! or GPU is needed for this test.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{Document, Graph, NodeKind, Project, RenderParams};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(root)
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-render-settings-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn project(root: &Path) -> PathBuf {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("render");
    let mut document = Document::new("render_settings", graph);
    document.timeline.end = 2;
    let project = Project::new(document);
    let path = root.join("settings.ember");
    project.save(&path).expect("save");
    path
}

fn json(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON ({error}): {text}\nstderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[test]
fn render_settings_reads_and_writes_every_new_field() {
    let root = temp_root("all");
    let path = project(&root);
    let text = path.to_str().expect("path");

    let empty = run(&root, &["render", "settings", text, "--json"]);
    assert!(empty.status.success(), "exit {:?}", empty.status.code());
    let before = json(&empty);
    assert_eq!(before["command"], "render settings");
    assert_eq!(before["render"]["tonemap"], "aces");
    assert_eq!(before["render"]["self_shadow_steps"], 8);
    assert_eq!(before["render"]["motion_shutter"], 180.0);
    assert_eq!(before["render"]["motion_samples"], 4);
    assert!(before["volume_light"].is_null());

    let set = run(
        &root,
        &[
            "render",
            "settings",
            text,
            "render_resolution=128",
            "render_samples=32",
            "render_quality=balanced",
            "tonemap=reinhard",
            "exposure=1.75",
            "gamma=2.2",
            "bloom_strength=0.4",
            "bloom_threshold=0.9",
            "bloom_radius=1.5",
            "shadows=true",
            "shadow_strength=0.8",
            "self_shadow=true",
            "self_shadow_strength=0.9",
            "self_shadow_distance=1.2",
            "shadow_softness=0.6",
            "light_azimuth=12",
            "light_elevation=30",
            "ambient_light=0.2",
            "shadow_steps=32",
            "self_shadow_steps=12",
            "scattering=true",
            "scatter_amount=0.75",
            "scatter_albedo=0.8,0.7,0.6",
            "multiple_scattering=0.7",
            "emission_temperature_ramp=1,0.2,0.05,0,0.25;0.9,0.95,1,1,1.5",
            "emission_density_ramp=1,1,1,0,0.5;1,1,1,1,1",
            "motion_blur=1.5",
            "motion_shutter=90",
            "motion_samples=8",
            "volume_light.kind=directional",
            "volume_light.color=1.0,0.5,0.25",
            "volume_light.intensity=4.5",
            "volume_light.position=0.1,0.2,0.3",
            "volume_light.direction=0,-1,0.5",
            "volume_light.falloff=3.5",
            "volume_light.angle=22",
            "volume_light.shadow_density=1.4",
            "volume_light.enabled=true",
            "--json",
        ],
    );
    assert!(set.status.success(), "exit {:?}", set.status.code());
    let changed = json(&set);
    let close = |value: &Value, want: f64| {
        assert!(
            (value.as_f64().expect("a number") - want).abs() < 1e-5,
            "{value} vs {want}"
        );
    };
    assert_eq!(changed["render"]["tonemap"], "reinhard");
    assert_eq!(changed["render"]["render_resolution"], 128);
    assert_eq!(changed["render"]["render_samples"], 32);
    assert_eq!(changed["render"]["render_quality"], "balanced");
    close(&changed["render"]["self_shadow_distance"], 1.2);
    close(&changed["render"]["shadow_softness"], 0.6);
    close(&changed["render"]["multiple_scattering"], 0.7);
    assert_eq!(changed["render"]["self_shadow_steps"], 12);
    assert_eq!(changed["render"]["motion_samples"], 8);
    assert_eq!(changed["render"]["motion_shutter"], 90.0);
    assert!((changed["render"]["motion_blur"].as_f64().unwrap() - 1.5).abs() < 1e-5);
    assert_eq!(changed["volume_light"]["kind"], "directional");
    close(&changed["volume_light"]["intensity"], 4.5);
    close(&changed["volume_light"]["shadow_density"], 1.4);
    close(&changed["volume_light"]["angle"], 22.0);

    let read = run(&root, &["render", "settings", text, "--json"]);
    assert!(read.status.success(), "exit {:?}", read.status.code());
    let after = json(&read);
    close(&after["render"]["exposure"], 1.75);
    close(&after["render"]["self_shadow_strength"], 0.9);
    close(&after["render"]["scatter_amount"], 0.75);
    assert_eq!(after["volume_light"]["kind"], "directional");
    assert_eq!(
        after["volume_light"]["color"],
        serde_json::json!([1.0, 0.5, 0.25])
    );
    close(&after["volume_light"]["falloff"], 3.5);
    assert_eq!(after["volume_light"]["enabled"], true);

    let loaded = Project::load(&path).expect("reload");
    let render = loaded
        .document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Render(params) => Some(params.clone()),
            _ => None,
        })
        .expect("render");
    assert_eq!(render.tonemap, "reinhard");
    assert_eq!(render.render_resolution, 128);
    assert_eq!(render.render_samples, 32);
    assert_eq!(render.render_quality, "balanced");
    assert_eq!(render.self_shadow_distance, 1.2);
    assert_eq!(render.shadow_softness, 0.6);
    assert_eq!(render.scatter_albedo, [0.8, 0.7, 0.6]);
    assert_eq!(render.multiple_scattering, 0.7);
    assert_eq!(render.emission_temperature_ramp.len(), 2);
    assert_eq!(render.emission_density_ramp.len(), 2);
    assert_eq!(render.self_shadow_steps, 12);
    assert_eq!(render.motion_shutter, 90.0);
    assert_eq!(render.motion_samples, 8);
    let light = loaded
        .document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeLight(params) => Some(params.clone()),
            _ => None,
        })
        .expect("volumetric light node was added and saved");
    assert!(light.directional());
    assert_eq!(light.intensity, 4.5);
    assert_eq!(light.direction, [0.0, -1.0, 0.5]);
    assert_eq!(light.angle, 22.0);
    assert_eq!(light.shadow_density, 1.4);
    assert!(loaded.document.graph.links().iter().any(|link| {
        link.from.node
            == loaded
                .document
                .graph
                .nodes()
                .iter()
                .find(|node| matches!(node.kind, NodeKind::VolumeLight(_)))
                .expect("light")
                .id
            && link.to.pin.kind == openember_graph::PinKind::Scene
    }));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn bad_render_settings_are_refused() {
    let root = temp_root("bad");
    let path = project(&root);
    let text = path.to_str().expect("path");
    let bad = run(
        &root,
        &["render", "settings", text, "tonemap=sepia", "--json"],
    );
    assert!(!bad.status.success());
    let value = json(&bad);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "usage");
    let bad = run(&root, &["render", "settings", text, "nonsense=1", "--json"]);
    assert!(!bad.status.success());
    let value = json(&bad);
    assert_eq!(value["error"]["code"], "usage");
    let bad = run(
        &root,
        &[
            "render",
            "settings",
            text,
            "volume_light.intensity=2",
            "--json",
        ],
    );
    assert!(
        bad.status.success(),
        "a first volume_light assignment creates the node: {}",
        String::from_utf8_lossy(&bad.stdout)
    );
    let _ = std::fs::remove_dir_all(root);
}
