//! v0.38.0 curve, key list, loop area and time display parity through the
//! headless CLI.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{NodeKind, Project, presets::plume_document};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(home: &Path, cwd: &Path, args: &[&str]) -> Output {
    let output = Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .env("XDG_DATA_HOME", home)
        .env("HOME", home)
        .output()
        .expect("spawn openember-cli");
    println!(
        "$ openember-cli {}\nexit {}\n{}",
        args.join(" "),
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout)
    );
    output
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-timeline-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn small_project(root: &Path) -> PathBuf {
    let mut document = plume_document();
    assert!(document.graph.set_resolution(24), "24^3 is a valid grid");
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id);
    if let Some(node) = render.and_then(|id| document.graph.node_mut(id))
        && let NodeKind::Render(params) = &mut node.kind
    {
        params.render_resolution = 24;
    }
    let mut project = Project::new(document);
    project.document.timeline.start = 0;
    project.document.timeline.end = 2;
    project.document.timeline.fps = 12;
    let path = root.join("small.ember");
    project.save(&path).expect("save small project");
    path
}

#[test]
fn curve_edit_list_and_remove_work_with_json() {
    let root = temp_root("curve");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");
    let project = small_project(&root);
    let project_text = project.to_string_lossy().to_string();

    // Set a key with a Bezier interpolation and both handles.
    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "sim.buoyancy",
            "0",
            "1.0",
            "--interp",
            "bezier",
            "--handle-out",
            "2,0.5",
            "--handle-in",
            "-1,-0.25",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["key"]["interpolation"], "bezier");
    assert_eq!(value["key"]["handle_out"][0], 2.0);
    assert_eq!(value["key"]["handle_in"][1], -0.25);

    // A second key on frame 2 so the Bezier reaches it.
    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "sim.buoyancy",
            "2",
            "3.0",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));

    // key list shows interpolation and handles.
    let output = run(&home, &root, &["key", "list", &project_text, "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let keys = value["keys"].as_array().expect("keys");
    let first = keys
        .iter()
        .find(|key| key["path"] == "sim.buoyancy" && key["frame"] == 0)
        .expect("frame 0 key");
    assert_eq!(first["interpolation"], "bezier");
    assert_eq!(first["handle_out"][0], 2.0);
    assert_eq!(first["handle_in"][1], -0.25);
    assert_eq!(value["timeline"]["snap"], true);
    assert_eq!(value["timeline"]["snap_step"], 1);
    assert_eq!(value["timeline"]["loop_in"], 0);
    assert_eq!(value["timeline"]["loop_out"], 2);
    assert_eq!(value["timeline"]["time_display"], "frames");
    assert_eq!(value["timeline"]["loop_custom"], false);

    // key edit moves the key, changes its value and interpolation.
    let output = run(
        &home,
        &root,
        &[
            "key",
            "edit",
            &project_text,
            "sim.buoyancy",
            "0",
            "--new-frame",
            "1",
            "--value",
            "2.5",
            "--interp",
            "bezier",
            "--handle-out",
            "1,0.75",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["key"]["frame"], 1);
    assert_eq!(value["key"]["value"], 2.5);
    assert_eq!(value["key"]["handle_out"][1], 0.75);
    assert_eq!(value["moved_from"], 0);

    // key remove deletes it and leaves the other key.
    let output = run(
        &home,
        &root,
        &[
            "key",
            "remove",
            &project_text,
            "sim.buoyancy",
            "1",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let output = run(&home, &root, &["key", "list", &project_text, "--json"]);
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let keys = value["keys"].as_array().expect("keys");
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0]["frame"], 2);

    // Removing a key that is gone is a clean JSON error.
    let output = run(
        &home,
        &root,
        &[
            "key",
            "remove",
            &project_text,
            "sim.buoyancy",
            "1",
            "--json",
        ],
    );
    assert_ne!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON error");
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "missing_key");

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn timeline_show_and_edit_cover_loop_area_snap_and_time_display() {
    let root = temp_root("timeline");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");
    let project = small_project(&root);
    let project_text = project.to_string_lossy().to_string();

    let output = run(&home, &root, &["timeline", "show", &project_text, "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["timeline"]["start"], 0);
    assert_eq!(value["timeline"]["end"], 2);
    assert_eq!(value["timeline"]["fps"], 12);
    assert_eq!(value["timeline"]["snap"], true);
    assert_eq!(value["timeline"]["time_display"], "frames");

    let output = run(
        &home,
        &root,
        &[
            "timeline",
            "edit",
            &project_text,
            "--loop",
            "on",
            "--loop-in",
            "1",
            "--loop-out",
            "2",
            "--snap",
            "off",
            "--snap-step",
            "4",
            "--time-display",
            "seconds",
            "--fps",
            "24",
            "--json",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["timeline"]["looping"], true);
    assert_eq!(value["timeline"]["loop_in"], 1);
    assert_eq!(value["timeline"]["loop_out"], 2);
    assert_eq!(value["timeline"]["loop_custom"], true);
    assert_eq!(value["timeline"]["snap"], false);
    assert_eq!(value["timeline"]["snap_step"], 4);
    assert_eq!(value["timeline"]["time_display"], "seconds");
    assert_eq!(value["timeline"]["fps"], 24);

    // Read it back from disk.
    let output = run(&home, &root, &["timeline", "show", &project_text, "--json"]);
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["timeline"]["loop_in"], 1);
    assert_eq!(value["timeline"]["snap"], false);
    assert_eq!(value["timeline"]["time_display"], "seconds");
    let project = Project::load(&project).expect("reload project");
    assert_eq!(
        project.preferences.timeline_unit,
        openember_graph::TimelineUnit::Seconds
    );

    // Clear the loop area; it falls back to the whole range.
    let output = run(
        &home,
        &root,
        &[
            "timeline",
            "edit",
            &project_text,
            "--loop-in",
            "off",
            "--loop-out",
            "off",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["timeline"]["loop_in"], 0);
    assert_eq!(value["timeline"]["loop_out"], 2);
    assert_eq!(value["timeline"]["loop_custom"], false);

    // A bad range is refused without saving.
    let output = run(
        &home,
        &root,
        &[
            "timeline",
            "edit",
            &project_text,
            "--start",
            "5",
            "--end",
            "1",
            "--json",
        ],
    );
    assert_ne!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON error");
    assert_eq!(value["ok"], false);

    let _ = std::fs::remove_dir_all(root);
}
