//! v0.36.0 keyframe and animated render proof through the headless CLI.
//!
//! `key set` writes scalar and vector keys on an `.ember` project, `key list`
//! reads them back, and `render animation` renders an animated job from a JSON
//! file to one PNG per frame plus an MP4 when ffmpeg is available.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{NodeKind, Project, presets::plume_document};
use serde_json::{Value, json};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(home: &Path, cwd: &Path, args: &[&str], clear_path: bool) -> Output {
    let mut command = Command::new(binary());
    command
        .args(args)
        .current_dir(cwd)
        .env("XDG_DATA_HOME", home)
        .env("HOME", home);
    if clear_path {
        let empty = home.join("empty-path");
        std::fs::create_dir_all(&empty).expect("empty path");
        command.env("PATH", empty);
    }
    let output = command.output().expect("spawn openember-cli");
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

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-animation-cli-{label}-{}",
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
fn key_set_and_key_list_work_with_json() {
    let root = temp_root("keys");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");
    let project = small_project(&root);
    let project_text = project.to_string_lossy().to_string();

    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "camera.position",
            "0",
            "0,0.4,3.0",
            "--json",
        ],
        false,
    );
    assert_eq!(output.status.code(), Some(0), "key set vector");
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["ok"], true, "{value}");
    let vector = value["key"]["vector"].as_array().expect("vector");
    assert_eq!(vector.len(), 3);
    let expected = [0.0_f64, 0.4, 3.0];
    for (got, want) in vector.iter().zip(expected) {
        assert!(
            (got.as_f64().expect("number") - want).abs() < 1e-6,
            "{got} != {want}"
        );
    }

    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "camera.position",
            "2",
            "2.0,0.4,2.0",
            "--interp",
            "smooth",
            "--json",
        ],
        false,
    );
    assert_eq!(output.status.code(), Some(0), "key set second vector key");
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["key"]["interpolation"], "smooth");

    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "sim.buoyancy",
            "1",
            "2.4",
            "--json",
        ],
        false,
    );
    assert_eq!(output.status.code(), Some(0), "key set scalar");
    let output = run(
        &home,
        &root,
        &[
            "key",
            "set",
            &project_text,
            "camera.fov",
            "2",
            "60",
            "--json",
        ],
        false,
    );
    assert_eq!(output.status.code(), Some(0), "key set fov");

    let output = run(
        &home,
        &root,
        &["key", "list", &project_text, "--json"],
        false,
    );
    assert_eq!(output.status.code(), Some(0), "key list");
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["ok"], true, "{value}");
    let keys = value["keys"].as_array().expect("keys");
    assert!(
        keys.iter()
            .any(|key| key["path"] == "camera.position.0" && key["frame"] == 2)
    );
    assert!(
        keys.iter()
            .any(|key| key["path"] == "camera.position.2" && key["value"] == 2.0)
    );
    assert!(keys.iter().any(|key| {
        key["path"] == "sim.buoyancy"
            && (key["value"].as_f64().unwrap_or(f64::NAN) - 2.4).abs() < 1e-6
    }));
    assert!(
        keys.iter()
            .any(|key| key["path"] == "camera.fov" && key["value"] == 60.0)
    );
    assert_eq!(value["timeline"]["fps"], 12);

    let output = run(
        &home,
        &root,
        &[
            "key",
            "list",
            &project_text,
            "--track",
            "camera.position",
            "--json",
        ],
        false,
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["keys"].as_array().expect("keys").len(), 6);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn render_animation_writes_png_frames_and_an_mp4_or_skips_it_cleanly() {
    let root = temp_root("render");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");
    let project = small_project(&root);
    let project_text = project.to_string_lossy().to_string();
    for args in [
        vec![
            "key",
            "set",
            &project_text,
            "sim.buoyancy",
            "0",
            "0.8",
            "--json",
        ],
        vec![
            "key",
            "set",
            &project_text,
            "sim.buoyancy",
            "2",
            "2.4",
            "--json",
        ],
        vec![
            "key",
            "set",
            &project_text,
            "camera.position",
            "0",
            "0,0.4,3.0",
            "--json",
        ],
        vec![
            "key",
            "set",
            &project_text,
            "camera.position",
            "2",
            "2.0,0.4,2.0",
            "--json",
        ],
        vec![
            "key",
            "set",
            &project_text,
            "camera.fov",
            "2",
            "56",
            "--json",
        ],
    ] {
        let output = run(&home, &root, &args, false);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
    }
    let job = root.join("clip.json");
    std::fs::write(
        &job,
        serde_json::to_string_pretty(&json!({
            "project": "small.ember",
            "out": "out",
            "name": "clip",
            "start": 0,
            "end": 2,
            "resolution": "64x36",
            "fps": 12
        }))
        .expect("job JSON"),
    )
    .expect("write job");
    let job_text = job.to_string_lossy().to_string();
    let output = run(
        &home,
        &root,
        &["render", "animation", &job_text, "--json"],
        false,
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "render animation failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["ok"], true, "{value}");
    assert_eq!(value["frames"]["count"], 3);
    let files: Vec<PathBuf> = value["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|entry| PathBuf::from(entry.as_str().expect("path")))
        .collect();
    let pngs: Vec<&PathBuf> = files
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
        .collect();
    assert_eq!(pngs.len(), 3, "one PNG per frame: {files:?}");
    for png in &pngs {
        let bytes = std::fs::read(png).expect("read PNG");
        assert!(
            bytes.starts_with(&[0x89, b'P', b'N', b'G']),
            "PNG magic in {}",
            png.display()
        );
    }
    assert!(files.iter().any(|path| path.ends_with("clip_0000.png")));
    assert!(files.iter().any(|path| path.ends_with("clip_0002.png")));
    if value["mp4_skipped"] == true {
        assert!(value["mp4"].is_null());
        assert_eq!(value["ffmpeg"], false);
        assert!(
            !files
                .iter()
                .any(|path| path.extension().is_some_and(|ext| ext == "mp4"))
        );
    } else {
        let mp4 = PathBuf::from(value["mp4"].as_str().expect("mp4 path"));
        assert!(mp4.ends_with("clip.mp4"), "{}", mp4.display());
        assert!(mp4.is_file());
        assert!(std::fs::metadata(&mp4).expect("mp4 metadata").len() > 0);
    }
    let _ = std::fs::remove_dir_all(root);
}
