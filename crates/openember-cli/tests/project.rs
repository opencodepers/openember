//! Headless project actions: open, save, recent list, load a preset by name,
//! and the proof that a preset loaded by name renders the same bytes as the
//! document the app's library opens.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::Project;
use openember_library::{Library, Settings};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-project-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn run(home: &Path, cwd: &Path, args: &[&str], cpu: bool) -> Output {
    let mut command = Command::new(binary());
    command
        .args(args)
        .current_dir(cwd)
        .env("XDG_DATA_HOME", home)
        .env("HOME", home);
    if cpu {
        command.env("OPENEMBER_CPU", "1");
    } else {
        command.env_remove("OPENEMBER_CPU");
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

fn ok(home: &Path, cwd: &Path, args: &[&str]) -> Value {
    let output = run(home, cwd, args, false);
    assert_eq!(output.status.code(), Some(0), "command failed: {args:?}");
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["ok"], true, "{value}");
    value
}

#[test]
fn open_save_and_recent_list_work_headless_with_ember_and_json_forms() {
    let root = temp_root("actions");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");

    let loaded = ok(
        &home,
        &root,
        &[
            "preset",
            "load",
            "candle",
            "--out",
            "candle.ember",
            "--json",
        ],
    );
    assert_eq!(loaded["id"], "candle");
    assert_eq!(loaded["title"], "Candle");
    assert!(root.join("candle.ember").is_file());

    let opened = ok(&home, &root, &["open", "candle.ember", "--json"]);
    assert_eq!(opened["kind"], "project");
    assert_eq!(opened["name"], "candle");
    assert!(opened["nodes"].as_u64().unwrap_or(0) > 0);

    let saved = ok(
        &home,
        &root,
        &["save", "candle.ember", "--out", "candle.json", "--json"],
    );
    assert_eq!(saved["out"], "candle.json");
    assert!(root.join("candle.json").is_file());
    let opened_json = ok(&home, &root, &["open", "candle.json", "--json"]);
    assert_eq!(opened_json["kind"], "scene");
    assert_eq!(opened_json["name"], "candle");

    // A legacy scene file still opens and saves through the same verbs.
    ok(
        &home,
        &root,
        &["new", "plume.json", "--preset", "plume", "--json"],
    );
    let legacy = ok(&home, &root, &["open", "plume.json", "--json"]);
    assert_eq!(legacy["kind"], "scene");
    let saved_scene = ok(
        &home,
        &root,
        &["save", "plume.json", "--out", "plume-copy.json", "--json"],
    );
    assert_eq!(saved_scene["out"], "plume-copy.json");

    let recent = ok(&home, &root, &["recent", "list", "--json"]);
    let items = recent["recent"].as_array().expect("recent array");
    let paths: Vec<String> = items
        .iter()
        .filter_map(|item| item["path"].as_str().map(str::to_string))
        .collect();
    assert!(
        paths.iter().any(|path| path.ends_with("plume-copy.json")),
        "{paths:?}"
    );
    assert!(
        paths.iter().any(|path| path.ends_with("candle.ember")),
        "{paths:?}"
    );
    let first = &items[0];
    assert!(first["size_bytes"].as_u64().unwrap_or(0) > 0);
    assert_ne!(first["modified"], "unknown");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_preset_loaded_by_name_renders_byte_identical_to_the_ui_path() {
    let root = temp_root("render-proof");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");

    // Path one: the headless CLI loads the preset by its name.
    let loaded = ok(
        &home,
        &root,
        &[
            "preset",
            "load",
            "candle",
            "--out",
            "by_name.ember",
            "--json",
        ],
    );
    assert_eq!(loaded["id"], "candle");

    // Path two: the same call the app's library card makes, then the project
    // is saved the way the window's save path writes it.
    let folder = home.join("openember/presets");
    let settings = Settings::load(&home.join("openember/settings.json"));
    let library = Library::load(&folder, &settings);
    let (preset, document) = library
        .document_by_name("candle")
        .expect("library opens the preset by id");
    assert_eq!(preset.id, "candle");
    let ui_path = root.join("ui_path.ember");
    Project::new(document)
        .save(&ui_path)
        .expect("save the UI document");

    // Render one frame of each on the deterministic CPU path.
    let cli_out = root.join("cli_frames");
    let ui_out = root.join("ui_frames");
    for (project, out) in [("by_name.ember", &cli_out), ("ui_path.ember", &ui_out)] {
        let output = run(
            &home,
            &root,
            &[
                "render",
                "--project",
                project,
                "--frame",
                "0..0",
                "--out",
                out.to_str().expect("path"),
                "--format",
                "png",
                "--resolution",
                "160x90",
                "--samples",
                "1",
            ],
            true,
        );
        assert_eq!(output.status.code(), Some(0), "render failed for {project}");
    }
    let first_png = |dir: &Path| -> Vec<u8> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .expect("frame folder")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("png"))
            .collect();
        files.sort();
        assert_eq!(files.len(), 1, "one frame PNG in {}", dir.display());
        std::fs::read(&files[0]).expect("read PNG")
    };
    let cli_png = first_png(&cli_out);
    let ui_png = first_png(&ui_out);
    assert!(!cli_png.is_empty());
    assert_eq!(
        cli_png, ui_png,
        "the preset loaded by name and the UI path render the same bytes"
    );
    let _ = std::fs::remove_dir_all(root);
}
