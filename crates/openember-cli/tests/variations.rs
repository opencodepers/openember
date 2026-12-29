//! v0.41.0 variation plan, batch render, determinism and solver tuning proof.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-variations-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    root
}

/// Every file under a folder, relative path to bytes.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read dir")
            .map(|entry| entry.expect("entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let relative = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(relative, std::fs::read(&path).expect("read file"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn base_scene(root: &Path) -> PathBuf {
    let scene = root.join("plume.json");
    let output = run(root, &["new", "plume.json", "--preset", "plume"]);
    assert_eq!(output.status.code(), Some(0));
    scene
}

#[test]
fn variations_plan_is_deterministic_and_has_json_fields() {
    let root = temp_root("plan");
    let scene = base_scene(&root);
    let scene_text = scene.display().to_string();
    let plan_out = root.join("plan.json").display().to_string();
    let args = [
        "variations",
        "plan",
        &scene_text,
        "--seed",
        "42",
        "--count",
        "5",
        "--params",
        "pressure_iterations=8:16:4:step,subgrid_strength=0:0.4:0.1",
        "--out",
        &plan_out,
        "--json",
    ];
    let a = run(&root, &args);
    let b = run(&root, &args);
    assert_eq!(a.status.code(), Some(0));
    assert_eq!(b.status.code(), Some(0));
    assert_eq!(
        a.stdout, b.stdout,
        "same seed must give byte-identical plan output"
    );
    let value = json(&a);
    assert_eq!(value["seed"], 42);
    assert_eq!(value["count"], 5);
    let rows = value["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 5);
    let pressure: Vec<i64> = rows
        .iter()
        .map(|row| row["values"]["pressure_iterations"].as_f64().unwrap() as i64)
        .collect();
    assert_eq!(pressure, vec![8, 12, 16, 16, 16]);
    for row in rows {
        assert!(row["values"]["subgrid_strength"].is_number());
        assert_eq!(
            row["seed"].as_u64().unwrap() as u32,
            42 + row["index"].as_u64().unwrap() as u32
        );
    }
    // Another seed gives another sub-grid list.
    let other = run(
        &root,
        &[
            "variations",
            "plan",
            &scene_text,
            "--seed",
            "43",
            "--count",
            "5",
            "--params",
            "pressure_iterations=8:16:4:step,subgrid_strength=0:0.4:0.1",
            "--json",
        ],
    );
    assert_ne!(a.stdout, other.stdout);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn variations_run_writes_one_batch_with_manifest_and_byte_identical_output() {
    let root = temp_root("run");
    let scene = base_scene(&root);
    let scene_text = scene.display().to_string();
    let params = "pressure_iterations=8:12:4:step,subgrid_strength=0:0.2:0.1,frames=2:3:1:step";
    let mut first = None;
    for out_name in ["out-a", "out-b"] {
        let out = root.join(out_name);
        let out_text = out.display().to_string();
        let output = run(
            &root,
            &[
                "variations",
                "run",
                &scene_text,
                "--out",
                &out_text,
                "--name",
                "batch",
                "--format",
                "png",
                "--resolution",
                "64x64",
                "--frames",
                "2",
                "--seed",
                "42",
                "--count",
                "2",
                "--params",
                params,
                "--json",
            ],
        );
        assert_eq!(
            output.status.code(),
            Some(0),
            "variations run failed: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        let value = json(&output);
        assert_eq!(value["ok"], true);
        assert_eq!(value["seed"], 42);
        assert_eq!(value["count"], 2);
        let manifest_path = root.join(out_name).join("batch").join("variations.json");
        assert!(
            manifest_path.is_file(),
            "{} missing",
            manifest_path.display()
        );
        let manifest: Value =
            serde_json::from_slice(&std::fs::read(&manifest_path).expect("read manifest"))
                .expect("manifest json");
        assert_eq!(manifest["version"], 1);
        assert_eq!(manifest["seed"], 42);
        assert_eq!(manifest["count"], 2);
        let variations = manifest["variations"].as_array().expect("variations");
        assert_eq!(variations.len(), 2);
        for (index, entry) in variations.iter().enumerate() {
            assert_eq!(entry["folder"], format!("variation-{:02}", index + 1));
            assert!(entry["seed"].is_number());
            assert_eq!(
                entry["parameter_values"]["pressure_iterations"]
                    .as_f64()
                    .unwrap() as i64,
                8 + 4 * index as i64
            );
            assert!(entry["parameter_values"]["subgrid_strength"].is_number());
            assert!(entry["parameter_values"]["frames"].is_number());
            let outputs = entry["outputs"].as_array().expect("outputs");
            assert!(outputs.len() >= 3, "frames plus manifest: {outputs:?}");
            for file in outputs {
                let relative = file["path"].as_str().expect("path");
                let path = root.join(out_name).join("batch").join(relative);
                assert!(path.is_file(), "{} missing", path.display());
                assert!(file["bytes"].as_u64().unwrap() > 0);
                assert_eq!(file["hash"].as_str().unwrap().len(), 16);
            }
        }
        let bytes = tree(&root.join(out_name));
        if let Some(before) = &first {
            assert_eq!(
                before, &bytes,
                "same seed must give byte-identical variation output and manifest"
            );
        } else {
            first = Some(bytes);
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn solver_flags_work_on_run_and_benchmark() {
    let root = temp_root("solver");
    let scene = base_scene(&root);
    let scene_text = scene.display().to_string();
    let run_out = root.join("frames").display().to_string();
    let output = run(
        &root,
        &[
            "run",
            &scene_text,
            "--frames",
            "1",
            "--size",
            "32",
            "--res",
            "24",
            "--out",
            &run_out,
            "--projection",
            "accurate",
            "--pressure-iterations",
            "12",
            "--mac-cormack",
            "--subgrid-strength",
            "0.4",
            "--json",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "run failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = json(&output);
    assert_eq!(value["solver"]["pressure_iterations"], 12);
    assert_eq!(value["solver"]["mac_cormack"], true);
    assert!((value["solver"]["subgrid_strength"].as_f64().unwrap() - 0.4).abs() < 1.0e-5);
    assert_eq!(value["solver"]["projection"], Value::Null);

    let output = run(
        &root,
        &[
            "benchmark",
            "--backend",
            "cpu",
            "--res",
            "24",
            "--steps",
            "1",
            "--projection",
            "fast",
            "--no-mac-cormack",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value = json(&output);
    assert_eq!(value["solver"]["projection"], "fast");
    assert_eq!(value["solver"]["pressure_iterations"], 6);
    assert_eq!(value["solver"]["mac_cormack"], false);
    assert_eq!(value["solver"]["subgrid_strength"], 0.0);

    let output = run(
        &root,
        &[
            "benchmark",
            "--backend",
            "cpu",
            "--res",
            "24",
            "--steps",
            "1",
            "--projection",
            "balanced",
            "--mac-cormack",
            "--subgrid-strength",
            "0.3",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value = json(&output);
    assert_eq!(value["solver"]["projection"], "balanced");
    assert_eq!(value["solver"]["pressure_iterations"], 20);
    assert_eq!(value["solver"]["mac_cormack"], true);
    assert!((value["solver"]["subgrid_strength"].as_f64().unwrap() - 0.3).abs() < 1.0e-5);

    let bad = run(&root, &["benchmark", "--projection", "warp", "--json"]);
    assert_ne!(bad.status.code(), Some(0));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn quality_preset_advection_scheme_and_subgrid_octaves_are_in_run_and_benchmark() {
    let root = temp_root("solver_v045");
    let scene = base_scene(&root);
    let scene_text = scene.display().to_string();
    let run_out = root.join("frames45").display().to_string();
    let output = run(
        &root,
        &[
            "run",
            &scene_text,
            "--frames",
            "1",
            "--size",
            "32",
            "--res",
            "24",
            "--out",
            &run_out,
            "--projection",
            "quality",
            "--pressure-iterations",
            "14",
            "--projection-relax",
            "0.8",
            "--advection",
            "mac-cormack",
            "--subgrid-strength",
            "0.5",
            "--subgrid-scale",
            "2.5",
            "--subgrid-octaves",
            "3",
            "--json",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "run failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = json(&output);
    let solver = &value["solver"];
    assert_eq!(solver["projection"], Value::Null);
    assert_eq!(solver["pressure_iterations"], 14);
    assert!((solver["projection_relax"].as_f64().unwrap() - 0.8).abs() < 1.0e-5);
    assert_eq!(solver["advection"], "mac-cormack");
    assert_eq!(solver["mac_cormack"], true);
    assert!((solver["subgrid_scale"].as_f64().unwrap() - 2.5).abs() < 1.0e-5);
    assert_eq!(solver["subgrid_octaves"], 3);

    let output = run(
        &root,
        &[
            "benchmark",
            "--backend",
            "cpu",
            "--res",
            "24",
            "--steps",
            "1",
            "--projection",
            "quality",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value = json(&output);
    assert_eq!(value["solver"]["projection"], "quality");
    assert_eq!(value["solver"]["pressure_iterations"], 64);
    assert_eq!(value["solver"]["advection"], "semi-lagrangian");
    assert_eq!(value["solver"]["subgrid_octaves"], 1);

    // Clamps and range errors on the new flags.
    let output = run(
        &root,
        &[
            "benchmark",
            "--backend",
            "cpu",
            "--res",
            "24",
            "--steps",
            "1",
            "--pressure-iterations",
            "999",
            "--advection",
            "mac-cormack",
            "--subgrid-octaves",
            "4",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value = json(&output);
    assert_eq!(value["solver"]["pressure_iterations"], 128);
    assert_eq!(value["solver"]["advection"], "mac-cormack");
    assert_eq!(value["solver"]["subgrid_octaves"], 4);

    for args in [
        vec!["benchmark", "--advection", "warp", "--json"],
        vec!["benchmark", "--subgrid-octaves", "9", "--json"],
        vec!["benchmark", "--subgrid-scale", "99", "--json"],
    ] {
        let bad = run(&root, &args);
        assert_ne!(bad.status.code(), Some(0), "{args:?} must fail");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_cancelled_batch_is_not_a_success() {
    let root = temp_root("cancel");
    let scene = base_scene(&root).display().to_string();
    let child = Command::new(binary())
        .args(["variations", "run", &scene, "--out", "out", "--name", "b"])
        .args(["--resolution", "16x16", "--frames", "5000", "--count", "4"])
        .args(["--params", "subgrid_strength=0:0.2:0.1"])
        .args(["--queue", "queue.json", "--json"])
        .current_dir(&root)
        .env("OPENEMBER_CPU", "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("batch");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let args = ["queue", "cancel", "--queue", "queue.json", "--json"];
        let asked = json(&run(&root, &args));
        if asked["requested"][0] == 1 || std::time::Instant::now() > deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let output = child.wait_with_output().expect("wait");
    let value = json(&output);
    assert_ne!(output.status.code(), Some(0), "{value}");
    assert_eq!(value["ok"], false, "{value}");
    assert_eq!(value["error"]["code"], "cancelled", "{value}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_batch_whose_result_cannot_be_saved_says_so() {
    let root = temp_root("unsaved");
    let scene = base_scene(&root).display().to_string();
    let queue = root.join("queue.json");
    let child = Command::new(binary())
        .args(["variations", "run", &scene, "--out", "out", "--name", "b"])
        .args(["--resolution", "16x16", "--frames", "5000", "--count", "4"])
        .args(["--params", "subgrid_strength=0:0.2:0.1"])
        .args(["--queue", "queue.json", "--json"])
        .current_dir(&root)
        .env("OPENEMBER_CPU", "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("batch");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let wait = || {
        assert!(std::time::Instant::now() < deadline, "the batch never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    while !std::fs::read_to_string(&queue).is_ok_and(|text| text.contains("running")) {
        wait();
    }
    // A folder in place of the file; the worker may just be writing it back.
    while std::fs::create_dir_all(queue.join("full")).is_err() {
        let _ = std::fs::remove_file(&queue);
        wait();
    }
    std::fs::write(root.join("queue.json.cancel-1"), "cancel").expect("marker");
    let output = child.wait_with_output().expect("wait");
    let value = json(&output);
    assert_eq!(value["error"]["code"], "cancelled", "{value}");
    let message = value["error"]["message"].as_str().expect("message");
    assert!(message.contains("was not updated"), "{message}");
    let _ = std::fs::remove_dir_all(&root);
}

/// Starts a batch on `queue.json` and calls `change` while it runs and cannot
/// touch the queue file.
fn batch_with_change(root: &Path, frames: &str, change: impl FnOnce(&Path)) -> Value {
    let scene = base_scene(root).display().to_string();
    let queue = root.join("queue.json");
    let child = Command::new(binary())
        .args(["variations", "run", &scene, "--out", "out", "--name", "b"])
        .args(["--resolution", "16x16", "--frames", frames, "--count", "4"])
        .args(["--params", "subgrid_strength=0:0.2:0.1"])
        .args(["--queue", "queue.json", "--json"])
        .current_dir(root)
        .env("OPENEMBER_CPU", "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("batch");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !std::fs::read_to_string(&queue).is_ok_and(|text| text.contains("running")) {
        assert!(std::time::Instant::now() < deadline, "the batch never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let edit = openember_io::EditLock::wait(&queue);
    change(&queue);
    drop(edit);
    json(&child.wait_with_output().expect("wait"))
}

#[test]
fn a_finished_batch_that_left_the_queue_file_says_so() {
    let root = temp_root("gone");
    let value = batch_with_change(&root, "20", |queue| {
        std::fs::remove_file(queue).expect("remove");
    });
    assert_eq!(value["error"]["code"], "io", "{value}");
    let message = value["error"]["message"].as_str().expect("message");
    assert!(message.contains("no longer in it"), "{message}");
    assert!(!root.join("queue.json").exists(), "the job is not put back");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_failed_batch_whose_result_cannot_be_saved_says_both() {
    let root = temp_root("failed-unsaved");
    let out = root.join("out");
    let value = batch_with_change(&root, "5000", |queue| {
        std::fs::remove_file(queue).expect("remove");
        std::fs::create_dir_all(queue.join("full")).expect("block");
        // A file in place of the output folder, so the next frame fails.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !out.is_file() {
            assert!(std::time::Instant::now() < deadline, "out stays a folder");
            let _ = std::fs::remove_dir_all(&out);
            let _ = std::fs::write(&out, "");
        }
    });
    assert_eq!(value["error"]["code"], "job_failed", "{value}");
    let message = value["error"]["message"].as_str().expect("message");
    assert!(message.contains("was not updated"), "{message}");
    let _ = std::fs::remove_dir_all(&root);
}
