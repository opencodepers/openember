//! v0.53.0 CLI surface: the crate version, adaptive substep stats, turbulence
//! field flags and emission curve scene fields through the JSON command path.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli")
}

fn ok(cwd: &Path, args: &[&str]) -> Value {
    let output = run(cwd, args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "command failed: {args:?}\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(value["ok"], true, "{value}");
    value
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-v053-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

#[test]
fn version_prints_v0530() {
    let output = Command::new(binary())
        .arg("--version")
        .output()
        .expect("spawn openember-cli");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "openember-cli 0.53.0"
    );
}

#[test]
fn step_reports_substeps_peak_velocity_and_cfl_and_set_writes_the_controls() {
    let root = temp_root("stats");
    ok(&root, &["new", "scene.json", "--json"]);
    let set = ok(
        &root,
        &[
            "set",
            "scene.json",
            "adaptive_substeps=true",
            "cfl=0.25",
            "max_substeps=5",
            "turbulence_frequency=0.5",
            "turbulence_octaves=3",
            "turbulence_time_scale=2.0",
            "--json",
        ],
    );
    assert_eq!(set["set"].as_array().expect("list").len(), 6);
    let scene: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("scene.json")).expect("read"))
            .expect("scene json");
    assert_eq!(scene["sim"]["cfl"], 0.25);
    assert_eq!(scene["sim"]["max_substeps"], 5);
    assert_eq!(scene["sim"]["turbulence_frequency"], 0.5);
    assert_eq!(scene["sim"]["turbulence_octaves"], 3);
    assert_eq!(scene["sim"]["turbulence_time_scale"], 2.0);

    let stepped = ok(
        &root,
        &[
            "step",
            "scene.json",
            "--steps",
            "1",
            "--res",
            "16",
            "--json",
        ],
    );
    let substeps = stepped["substeps"].as_u64().expect("substeps");
    assert!(
        (1..=5).contains(&substeps),
        "{substeps} within max_substeps"
    );
    assert!(stepped["peak_velocity"].is_number(), "{stepped}");
    assert!(stepped["cfl"].is_number(), "{stepped}");

    let fixed = ok(
        &root,
        &[
            "step",
            "scene.json",
            "--steps",
            "1",
            "--res",
            "16",
            "--no-adaptive-substeps",
            "--json",
        ],
    );
    assert_eq!(fixed["substeps"], 2, "the preset's fixed substeps");
}

#[test]
fn run_accepts_the_substep_and_turbulence_field_flags() {
    let root = temp_root("flags");
    ok(&root, &["new", "scene.json", "--json"]);
    let ran = ok(
        &root,
        &[
            "run",
            "scene.json",
            "--frames",
            "1",
            "--size",
            "32",
            "--res",
            "16",
            "--out",
            "frames",
            "--cfl",
            "0.25",
            "--max-substeps",
            "5",
            "--turbulence-field-strength",
            "1.5",
            "--turbulence-field-frequency",
            "0.5",
            "--turbulence-field-octaves",
            "3",
            "--turbulence-field-seed",
            "42",
            "--turbulence-field-time-scale",
            "2.0",
            "--json",
        ],
    );
    assert!(ran["peak_velocity"].is_number(), "{ran}");
    assert!(ran["cfl"].is_number(), "{ran}");
    let substeps = ran["substeps"].as_u64().expect("substeps");
    assert!((1..=5).contains(&substeps), "{substeps}");
    let solver = &ran["solver"];
    assert_eq!(solver["adaptive_substeps"], true);
    assert_eq!(solver["max_substeps"], 5);
    assert_eq!(solver["turbulence_frequency"], 0.5);
    assert_eq!(solver["turbulence_octaves"], 3);
    assert_eq!(solver["turbulence_time_scale"], 2.0);

    let fixed = ok(
        &root,
        &[
            "run",
            "scene.json",
            "--frames",
            "1",
            "--size",
            "32",
            "--res",
            "16",
            "--out",
            "frames-fixed",
            "--no-adaptive-substeps",
            "--max-substeps",
            "5",
            "--json",
        ],
    );
    assert_eq!(fixed["substeps"], 2);
    assert_eq!(fixed["solver"]["adaptive_substeps"], false);

    let back_on = ok(
        &root,
        &[
            "run",
            "scene.json",
            "--frames",
            "1",
            "--size",
            "32",
            "--res",
            "16",
            "--out",
            "frames-adaptive",
            "--adaptive-substeps",
            "--cfl",
            "0.25",
            "--max-substeps",
            "5",
            "--json",
        ],
    );
    assert_eq!(back_on["solver"]["adaptive_substeps"], true);
    assert!((1..=5).contains(&back_on["substeps"].as_u64().expect("substeps")));

    let both = run(
        &root,
        &[
            "step",
            "scene.json",
            "--adaptive-substeps",
            "--no-adaptive-substeps",
            "--json",
        ],
    );
    assert_eq!(both.status.code(), Some(1));

    let bad = run(&root, &["step", "scene.json", "--cfl", "9", "--json"]);
    assert_eq!(bad.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&bad.stdout).expect("error json");
    assert_eq!(value["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}
