//! The `node` command: list every node, read one parameter by JSON path, set
//! any parameter of any node, and save the `.ember` project. No simulation
//! runs, so it is fast everywhere.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{
    CameraNodeParams, Document, EmitterParams, Graph, NodeKind, Project, ShadeParams,
};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-node-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A project with a Simulation, a Volume Shade node, a Camera and an Emitter.
fn write_project(root: &Path) -> PathBuf {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let shade = graph
        .add_node(NodeKind::VolumeShade(ShadeParams::default()))
        .expect("shade");
    graph.set_name(shade, "Shade");
    let camera = graph
        .add_node(NodeKind::Camera(CameraNodeParams::default()))
        .expect("camera");
    graph.set_name(camera, "Camera");
    let flame = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .expect("emitter");
    graph.set_name(flame, "Flame");
    let project = Project::new(Document::new("node", graph));
    let path = root.join("node.ember");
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
fn node_list_shows_every_node_and_its_key_count() {
    let root = temp_root("list");
    let path = write_project(&root);
    let text = run(&root, &["node", "list", path.to_str().unwrap()]);
    assert!(text.status.success(), "exit {:?}", text.status.code());
    let body = String::from_utf8_lossy(&text.stdout);
    assert!(body.contains("Shade"), "{body}");
    assert!(body.contains("Camera"), "{body}");
    assert!(body.contains("Flame"), "{body}");
    assert!(body.contains("key(s)"), "{body}");

    let output = run(&root, &["node", "list", path.to_str().unwrap(), "--json"]);
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "node");
    let rows = value["nodes"].as_array().expect("nodes array");
    assert!(rows.iter().any(|row| row["name"] == "Shade"));
    assert!(rows.iter().any(|row| row["name"] == "Camera"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn node_get_reads_one_parameter_as_json_and_text() {
    let root = temp_root("get");
    let path = write_project(&root);
    let text = run(
        &root,
        &[
            "node",
            "get",
            path.to_str().unwrap(),
            "Shade",
            "ao_intensity",
        ],
    );
    assert!(text.status.success(), "exit {:?}", text.status.code());
    assert!(
        String::from_utf8_lossy(&text.stdout).contains("ao_intensity ="),
        "{}",
        String::from_utf8_lossy(&text.stdout)
    );
    let output = run(
        &root,
        &[
            "node",
            "get",
            path.to_str().unwrap(),
            "Shade",
            "ao_intensity",
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["path"], "ao_intensity");
    assert!(value["value"].is_number(), "{value}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn node_set_writes_shade_camera_and_emitter_fields_to_the_project_file() {
    let root = temp_root("set");
    let path = write_project(&root);
    let output = run(
        &root,
        &[
            "node",
            "set",
            path.to_str().unwrap(),
            "Shade",
            "ao_intensity=0.4",
            "albedo=[0.1,0.2,0.3]",
            "--json",
        ],
    );
    assert!(
        output.status.success(),
        "exit {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let value = json(&output);
    assert_eq!(value["changed"], true);
    assert_eq!(
        value["assignments"].as_array().expect("assignments").len(),
        2
    );

    let output = run(
        &root,
        &[
            "node",
            "set",
            path.to_str().unwrap(),
            "Camera",
            "backplate=true",
            "backplate_top=[0.1,0.2,0.3]",
            "position=[1.5,2.0,-4.0]",
            "target=[0.0,1.0,0.0]",
        ],
    );
    assert!(
        output.status.success(),
        "exit {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let output = run(
        &root,
        &[
            "node",
            "set",
            path.to_str().unwrap(),
            "Flame",
            "pressure=2.5",
            "pressure_falloff=0.25",
            "show_shape=true",
            "visual_scale=1.5",
        ],
    );
    assert!(
        output.status.success(),
        "exit {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    // The values are in the saved scene file, not only in the reply.
    let text = std::fs::read_to_string(&path).expect("read project");
    assert!(text.contains("\"ao_intensity\": 0.4"), "saved shade");
    let reloaded = Project::load(&path).expect("load project");
    let graph = &reloaded.document.graph;
    let shade = graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeShade(params) => Some(params.clone()),
            _ => None,
        })
        .expect("shade node");
    assert!((shade.ao_intensity - 0.4).abs() < 1.0e-6);
    assert_eq!(shade.albedo, [0.1, 0.2, 0.3]);

    let camera = graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Camera(params) => Some(params.clone()),
            _ => None,
        })
        .expect("camera node");
    assert!(camera.backplate);
    assert_eq!(camera.backplate_top, [0.1, 0.2, 0.3]);
    assert_eq!(camera.position, [1.5, 2.0, -4.0]);
    assert_eq!(camera.target, [0.0, 1.0, 0.0]);

    let emitter = graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some(params.clone()),
            _ => None,
        })
        .expect("emitter node");
    assert!((emitter.pressure - 2.5).abs() < 1.0e-6);
    assert!((emitter.pressure_falloff - 0.25).abs() < 1.0e-6);
    assert!(emitter.show_shape);
    assert!((emitter.visual_scale - 1.5).abs() < 1.0e-6);

    let output = run(
        &root,
        &[
            "node",
            "get",
            path.to_str().unwrap(),
            "Flame",
            "pressure",
            "--json",
        ],
    );
    assert!(output.status.success());
    assert_eq!(json(&output)["value"], 2.5);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn node_set_refuses_an_unknown_parameter_and_keeps_the_file_unchanged() {
    let root = temp_root("reject");
    let path = write_project(&root);
    let before = std::fs::read(&path).expect("read before");
    let output = run(
        &root,
        &["node", "set", path.to_str().unwrap(), "Shade", "nope=1"],
    );
    assert!(!output.status.success(), "unknown key must fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("nope"), "{stderr}");
    let after = std::fs::read(&path).expect("read after");
    assert_eq!(before, after, "a refused edit must not change the file");

    let output = run(
        &root,
        &["node", "set", path.to_str().unwrap(), "Shade", "steps=abc"],
    );
    assert!(!output.status.success(), "wrong type must fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("rejected"), "{stderr}");
    let after = std::fs::read(&path).expect("read after wrong type");
    assert_eq!(before, after);

    let output = run(
        &root,
        &["node", "set", path.to_str().unwrap(), "Missing", "steps=4"],
    );
    assert!(!output.status.success(), "unknown node must fail");
    let output = run(&root, &["node", "bogus", path.to_str().unwrap()]);
    assert!(!output.status.success(), "unknown action must fail");
    let _ = std::fs::remove_dir_all(&root);
}
