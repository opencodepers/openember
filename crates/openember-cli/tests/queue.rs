//! The v0.34.0 queue proof: three jobs are queued, run headless, and every
//! expected output file exists with a valid size.
//!
//! PNG sequence, PNG flipbook and MP4 all run through the shared exporter.
//! If the machine has no ffmpeg, a small stand-in on PATH proves the queue and
//! exporter plumbing for the MP4 job; with ffmpeg installed the result is a
//! real playable MP4.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str], path_env: Option<&str>) -> Output {
    let mut command = Command::new(binary());
    command
        .args(args)
        .current_dir(cwd)
        .env("OPENEMBER_CPU", "1");
    if let Some(path) = path_env {
        command.env("PATH", path);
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

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON: {error}\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// A stand-in `ffmpeg` for machines without it. It succeeds for `-version`
/// and writes a small file at the output path (the last argument).
fn fake_ffmpeg(root: &Path) -> Option<String> {
    let bin = root.join("fake-ffmpeg");
    std::fs::create_dir_all(&bin).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = bin.join("ffmpeg");
        std::fs::write(
            &script,
            "#!/bin/sh\ncase \"$1\" in -version) echo 'ffmpeg version fake'; exit 0;; esac\nfor last; do :; done\ncat >/dev/null\ni=0\nwhile [ $i -lt 600 ]; do printf f; i=$((i+1)); done > \"$last\"\nexit 0\n",
        )
        .ok()?;
        let mut permissions = std::fs::metadata(&script).ok()?.permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).ok()?;
        let old = std::env::var("PATH").unwrap_or_default();
        Some(format!("{}:{old}", bin.display()))
    }
    #[cfg(not(unix))]
    {
        let _ = bin;
        None
    }
}

fn check_file(path: &Path, min_bytes: u64) {
    let meta = std::fs::metadata(path)
        .unwrap_or_else(|error| panic!("expected output {}: {error}", path.display()));
    assert!(meta.is_file(), "{} is not a file", path.display());
    assert!(
        meta.len() >= min_bytes,
        "{} is too small: {} bytes (expected at least {min_bytes})",
        path.display(),
        meta.len()
    );
}

#[test]
fn three_queue_jobs_run_headless_and_write_every_expected_file() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("openember-queue-proof-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");

    let path_env = if ffmpeg_available() {
        None
    } else {
        fake_ffmpeg(&root)
    };
    let path_env = path_env.as_deref();
    if path_env.is_none() && !ffmpeg_available() {
        // Windows CI has no ffmpeg and no POSIX shell for the stand-in. The
        // PNG and flipbook jobs and the MP4 failure path still run on Windows
        // in the other queue tests; the three-job MP4 proof runs on Linux and
        // macOS and on any Windows machine with ffmpeg on PATH.
        eprintln!("skipping three-job MP4 proof: no ffmpeg and no POSIX shell stand-in here");
        let _ = std::fs::remove_dir_all(&root);
        return;
    }

    let scene = root.join("plume.json");
    let output = run(&root, &["new", "plume.json", "--preset", "plume"], path_env);
    assert_eq!(output.status.code(), Some(0), "new scene failed");
    assert!(scene.exists(), "{} was not created", scene.display());

    let queue = root.join("queue.json");
    let queue_text = queue.display().to_string();
    let out_text = root.join("out").display().to_string();
    let scene_text = scene.display().to_string();
    for (format, name) in [("png", "seq"), ("flipbook", "flip"), ("mp4", "movie")] {
        let output = run(
            &root,
            &[
                "queue",
                "add",
                &scene_text,
                "--format",
                format,
                "--start",
                "0",
                "--end",
                "2",
                "--out",
                &out_text,
                "--name",
                name,
                "--resolution",
                "160x90",
                "--res",
                "32",
                "--queue",
                &queue_text,
                "--json",
            ],
            path_env,
        );
        assert_eq!(
            output.status.code(),
            Some(0),
            "queue add {format} failed: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        let value = json(&output);
        assert_eq!(value["ok"], true, "add {format}: {value}");
        assert_eq!(value["job"]["format"], format, "add {format}: {value}");
        assert_eq!(value["job"]["status"], "queued", "add {format}: {value}");
    }

    let output = run(
        &root,
        &["queue", "list", "--queue", &queue_text, "--json"],
        path_env,
    );
    assert_eq!(output.status.code(), Some(0), "queue list failed");
    let listed = json(&output);
    assert_eq!(listed["counts"]["queued"], 3, "list: {listed}");
    assert_eq!(listed["jobs"].as_array().map(Vec::len), Some(3));

    let output = run(
        &root,
        &["queue", "start", "--queue", &queue_text, "--json"],
        path_env,
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "queue start failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let started = json(&output);
    assert_eq!(started["ok"], true, "start: {started}");
    let jobs = started["jobs"].as_array().expect("jobs array");
    assert_eq!(jobs.len(), 3);
    for job in jobs {
        assert_eq!(job["status"], "done", "job did not finish: {job}");
        assert!(job["error"].is_null(), "job has an error: {job}");
        assert_eq!(job["frames_done"], 3, "job frames: {job}");
        assert_eq!(job["frames_total"], 3, "job frames: {job}");
        assert!(job["elapsed_ms"].as_u64().is_some(), "job elapsed: {job}");
        assert!(
            job["output_files"]
                .as_array()
                .is_some_and(|files| files.len() >= 2),
            "job output files: {job}"
        );
    }

    // Every expected file, with a valid size. PNGs start with the PNG magic.
    let out = root.join("out");
    for frame in 0..=2 {
        let file = out.join("seq").join(format!("seq_{frame:04}.png"));
        check_file(&file, 100);
        let bytes = std::fs::read(&file).expect("read png");
        assert_eq!(
            &bytes[..8],
            b"\x89PNG\r\n\x1a\n",
            "{} is not a PNG",
            file.display()
        );
    }
    check_file(&out.join("seq").join("manifest.json"), 50);
    check_file(&out.join("flip").join("flip.png"), 100);
    let flip = std::fs::read(out.join("flip").join("flip.png")).expect("read flipbook");
    assert_eq!(&flip[..8], b"\x89PNG\r\n\x1a\n", "flipbook is not a PNG");
    check_file(&out.join("flip").join("flip.json"), 20);
    check_file(&out.join("flip").join("manifest.json"), 50);
    check_file(&out.join("movie").join("movie.mp4"), 500);
    check_file(&out.join("movie").join("manifest.json"), 50);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn queue_cancel_stops_a_queued_job_before_it_runs() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("openember-queue-cancel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    let output = run(&root, &["new", "plume.json", "--preset", "plume"], None);
    assert_eq!(output.status.code(), Some(0), "new scene failed");
    let scene_text = root.join("plume.json").display().to_string();
    let out_text = root.join("out").display().to_string();
    let queue_text = root.join("queue.json").display().to_string();
    let output = run(
        &root,
        &[
            "queue",
            "add",
            &scene_text,
            "--format",
            "png",
            "--start",
            "0",
            "--end",
            "4",
            "--out",
            &out_text,
            "--name",
            "cancelled",
            "--resolution",
            "160x90",
            "--res",
            "32",
            "--queue",
            &queue_text,
            "--json",
        ],
        None,
    );
    assert_eq!(output.status.code(), Some(0), "queue add failed");
    let added = json(&output);
    let id = added["job"]["id"].as_u64().expect("job id").to_string();
    let output = run(
        &root,
        &[
            "queue",
            "cancel",
            "--id",
            &id,
            "--queue",
            &queue_text,
            "--json",
        ],
        None,
    );
    assert_eq!(output.status.code(), Some(0), "queue cancel failed");
    let cancelled = json(&output);
    assert_eq!(cancelled["jobs"][0]["status"], "cancelled", "{cancelled}");
    let output = run(
        &root,
        &["queue", "start", "--queue", &queue_text, "--json"],
        None,
    );
    assert_eq!(output.status.code(), Some(0), "queue start failed");
    let started = json(&output);
    assert_eq!(started["ok"], true, "{started}");
    assert_eq!(started["jobs"][0]["status"], "cancelled", "{started}");
    assert!(
        !root.join("out").join("cancelled").exists(),
        "a cancelled job must not write files"
    );
    let _ = std::fs::remove_dir_all(&root);
}
