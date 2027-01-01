//! v0.55.4 CLI surface, kept in v0.59.0: the crate version, falloff shape and
//! curve editing through the JSON command path, plus the v0.53.0 controls.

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
fn version_prints_the_workspace_version() {
    let output = Command::new(binary())
        .arg("--version")
        .output()
        .expect("spawn openember-cli");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "openember-cli 0.68.0"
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

#[test]
fn curves_sets_presets_mirror_reverse_and_copies_between_emitters() {
    let root = temp_root("curves");
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/examples/nodes/emitter.ember");
    let project = root.join("emitter.ember");
    let mut value: Value =
        serde_json::from_str(&std::fs::read_to_string(&source).expect("example"))
            .expect("example json");
    // Add a second Emitter so the copy path can be tested.
    let graph = value["document"]["graph"].as_object_mut().expect("graph");
    let nodes = graph["nodes"].as_array_mut().expect("nodes");
    let mut second = nodes
        .iter()
        .find(|node| node["type"] == "emitter")
        .expect("emitter node")
        .clone();
    second["id"] = json_u64(20);
    second["name"] = Value::String("Emitter B".to_owned());
    nodes.push(second);
    std::fs::write(
        &project,
        serde_json::to_string_pretty(&value).expect("project json"),
    )
    .expect("write project");

    let listed = ok(&root, &["curves", "emitter.ember", "Emitter", "--json"]);
    assert_eq!(listed["changed"], false);
    assert!(listed["saved"].is_null());

    let edited = ok(
        &root,
        &[
            "curves",
            "emitter.ember",
            "Emitter",
            "--density-preset",
            "pulse",
            "--temperature-preset",
            "linear",
            "--mirror-temperature",
            "--json",
        ],
    );
    assert_eq!(edited["changed"], true);
    let density = edited["density"]["points"].as_array().expect("points");
    assert_eq!(density.len(), 5, "pulse has five points");
    assert_eq!(density[2]["value"], 1.0);
    let temperature = edited["temperature"]["points"].as_array().expect("points");
    assert_eq!(temperature.len(), 2);
    assert_eq!(temperature[0]["value"], 2.0, "linear 0 -> 1 becomes 2 -> 1");
    assert_eq!(temperature[1]["value"], 1.0);
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&project).expect("read saved project"))
            .expect("saved json");
    let node = saved["document"]["graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .find(|node| node["name"] == "Emitter")
        .expect("emitter node");
    assert_eq!(node["density_curve"]["points"].as_array().unwrap().len(), 5);

    let copied = ok(
        &root,
        &[
            "curves",
            "emitter.ember",
            "Emitter B",
            "--copy-density-from",
            "Emitter",
            "--reverse-density",
            "--copy-temperature-from",
            "Emitter",
            "--json",
        ],
    );
    let reversed = copied["density"]["points"].as_array().expect("points");
    assert_eq!(reversed.len(), 5);
    let ages: Vec<f64> = reversed
        .iter()
        .map(|point| point["age"].as_f64().unwrap())
        .collect();
    assert!(ages.windows(2).all(|pair| pair[0] <= pair[1]), "{ages:?}");
    assert_eq!(ages[0], 0.0);
    assert_eq!(ages[4], 1.0);
    assert_eq!(reversed[0]["value"], 0.0, "the pulse end is now at age 0");
    let copied_temperature = copied["temperature"]["points"].as_array().expect("points");
    assert_eq!(copied_temperature[0]["value"], 2.0);

    let bad = run(
        &root,
        &[
            "curves",
            "emitter.ember",
            "Emitter",
            "--density-preset",
            "bogus",
            "--json",
        ],
    );
    assert_eq!(bad.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&bad.stdout).expect("error json");
    assert_eq!(error["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn node_set_edits_the_force_falloff_shape_and_saves_it() {
    let root = temp_root("shape");
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/examples/nodes/force.ember");
    std::fs::copy(&source, root.join("force.ember")).expect("copy force example");
    let set = ok(
        &root,
        &[
            "node",
            "set",
            "force.ember",
            "Force",
            "falloff_shape=sphere",
            "--json",
        ],
    );
    assert_eq!(set["changed"], true);
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("force.ember")).expect("read saved"),
    )
    .expect("saved json");
    let node = saved["document"]["graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .find(|node| node["type"] == "force")
        .expect("force node");
    assert_eq!(node["falloff_shape"], "sphere");
    let get = ok(
        &root,
        &[
            "node",
            "get",
            "force.ember",
            "Force",
            "falloff_shape",
            "--json",
        ],
    );
    assert_eq!(get["value"], "sphere");
    let _ = std::fs::remove_dir_all(&root);
}

fn json_u64(value: u64) -> Value {
    serde_json::to_value(value).expect("number")
}
