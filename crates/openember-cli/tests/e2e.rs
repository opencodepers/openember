//! The acceptance job, end to end, with no display and no GPU.
//!
//! A cold start creates a scene, runs 120 frames, changes two parameters,
//! exports a VDB and renders a 1920x1080 still. Every command prints JSON and
//! the test checks exit codes, the version field, the files and their sizes.
//! The binary is forced onto the CPU fallback so the test also runs headless in
//! CI on Linux, macOS and Windows.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    let output = Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli");
    println!(
        "$ openember-cli {}\nexit {}\n{}",
        args.join(" "),
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout)
    );
    if !output.stderr.is_empty() {
        println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
    }
    output
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON: {error}\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn ok(cwd: &Path, args: &[&str]) -> Value {
    let output = run(cwd, args);
    assert_eq!(output.status.code(), Some(0), "command failed: {args:?}");
    let value = json(&output);
    assert_eq!(value["version"], 1, "missing version: {value}");
    assert_eq!(value["ok"], true, "not ok: {value}");
    value
}

fn fail(cwd: &Path, args: &[&str], code: &str) -> Value {
    let output = run(cwd, args);
    assert_eq!(
        output.status.code(),
        Some(1),
        "command should fail: {args:?}"
    );
    let value = json(&output);
    assert_eq!(value["version"], 1, "missing version: {value}");
    assert_eq!(value["ok"], false, "not an error: {value}");
    assert_eq!(value["error"]["code"], code, "wrong code: {value}");
    assert!(
        value["error"]["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty())
    );
    value
}

fn bytes(path: &Path) -> u64 {
    std::fs::metadata(path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .len()
}

fn dir_bytes(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .expect("read dir")
        .filter_map(Result::ok)
        .map(|entry| entry.metadata().map(|meta| meta.len()).unwrap_or(0))
        .sum()
}

fn png_size(path: &Path) -> (u32, u32) {
    let data = std::fs::read(path).expect("read PNG");
    assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    let width = u32::from_be_bytes(data[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(data[20..24].try_into().unwrap());
    (width, height)
}

#[test]
fn a_cold_agent_can_make_run_tune_export_and_render() {
    let root = std::env::temp_dir().join(format!("openember-cli-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    let scene = root.join("scene.json");
    let frames = root.join("frames");
    let vdb = root.join("plume.vdb");
    let still = root.join("still.png");

    let doctor = ok(&root, &["doctor", "--json"]);
    assert_eq!(doctor["fallback"], true, "the CPU path is forced");
    assert_eq!(doctor["solver"], "cpu");
    println!("doctor: {}", doctor["note"]);

    let created = ok(&root, &["new", "scene.json", "--json"]);
    assert_eq!(created["preset"], "plume");
    assert!(scene.is_file());

    let ran = ok(
        &root,
        &[
            "run",
            "scene.json",
            "--frames",
            "120",
            "--out",
            "frames",
            "--json",
        ],
    );
    assert_eq!(ran["backend"], "cpu");
    assert_eq!(ran["fallback"], true);
    assert_eq!(ran["frames"], 120);
    assert!(
        ran["note"]
            .as_str()
            .is_some_and(|note| note.contains("CPU")),
        "fallback is stated: {ran}"
    );
    assert!(frames.join("frame_0001.png").is_file());
    assert!(frames.join("frame_0120.png").is_file());
    assert!(frames.join("sheet.png").is_file());
    let count = std::fs::read_dir(&frames)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))
        .count();
    assert_eq!(count, 121, "120 frames and one sheet");

    let tuned = ok(
        &root,
        &[
            "set",
            "scene.json",
            "buoyancy=2.4",
            "vorticity=0.8",
            "--json",
        ],
    );
    assert_eq!(tuned["set"], serde_json::json!(["buoyancy", "vorticity"]));
    let saved: Value =
        serde_json::from_slice(&std::fs::read(&scene).expect("scene")).expect("scene JSON");
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["sim"]["buoyancy"], 2.4);
    assert_eq!(saved["sim"]["vorticity"], 0.8);

    let exported = ok(
        &root,
        &[
            "export",
            "vdb",
            "scene.json",
            "--out",
            "plume.vdb",
            "--frames",
            "120",
            "--json",
        ],
    );
    assert_eq!(
        exported["grids"],
        serde_json::json!(["density", "temperature", "fuel", "age", "velocity"])
    );
    assert_eq!(exported["bytes"], bytes(&vdb));
    assert!(bytes(&vdb) > 10_000, "VDB is not empty");

    let rendered = ok(
        &root,
        &[
            "render",
            "still",
            "scene.json",
            "--frame",
            "60",
            "--out",
            "still.png",
            "--size",
            "1920x1080",
            "--json",
        ],
    );
    assert_eq!(
        (rendered["width"].as_u64(), rendered["height"].as_u64()),
        (Some(1920), Some(1080))
    );
    assert_eq!(rendered["bytes"], bytes(&still));
    assert_eq!(png_size(&still), (1920, 1080));

    let flipped = ok(
        &root,
        &[
            "export",
            "flipbook",
            "scene.json",
            "--range",
            "1-12",
            "--out",
            "flip",
            "--json",
        ],
    );
    assert_eq!(flipped["frames"], 12);
    assert_eq!(flipped["files"], 2, "one atlas and one sidecar");
    assert_eq!(flipped["columns"], 4);
    assert_eq!(flipped["rows"], 3);
    let atlas = root.join("flip/flip.png");
    assert!(
        atlas.is_file(),
        "the atlas is written by the shared exporter"
    );
    assert!(root.join("flip/flip.json").is_file());
    assert!(root.join("flip/manifest.json").is_file());
    let sidecar: Value =
        serde_json::from_slice(&std::fs::read(root.join("flip/flip.json")).expect("sidecar"))
            .expect("sidecar JSON");
    assert_eq!(sidecar["count"], 12);
    assert_eq!(sidecar["columns"], 4);
    assert_eq!(sidecar["rows"], 3);
    assert_eq!(png_size(&atlas), (192 * 4, 192 * 3), "a 4x3 grid of 192 px");

    let listed = ok(&root, &["preset", "list", "--json"]);
    assert_eq!(listed["count"], 4);
    let applied = ok(
        &root,
        &[
            "preset",
            "apply",
            "candle",
            "--out",
            "candle.json",
            "--json",
        ],
    );
    assert_eq!(applied["preset"], "candle");

    let params = ok(&root, &["params", "--json"]);
    assert_eq!(params["count"], 34);

    let stepped = ok(
        &root,
        &["step", "--steps", "1", "--print", "volume", "--json"],
    );
    assert!(stepped["volume"]["cells"].as_u64().unwrap() > 0);

    let bench = ok(
        &root,
        &["benchmark", "--res", "32", "--steps", "2", "--json"],
    );
    assert!(bench["ms_per_step"].as_f64().unwrap() > 0.0);

    fail(&root, &["benchmark", "--res", "256", "--json"], "budget");
    fail(&root, &["export", "vdb", "missing.json", "--json"], "io");
    fail(&root, &["nonsense", "--json"], "usage");

    println!(
        "files: scene {} B, 120 frames + sheet {} B, vdb {} B, still {} B, candle {} B",
        bytes(&scene),
        dir_bytes(&frames),
        bytes(&vdb),
        bytes(&still),
        bytes(&root.join("candle.json"))
    );
    println!("artifacts: {}", root.display());
}
