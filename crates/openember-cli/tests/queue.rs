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

#[test]
fn queue_cancel_stops_a_running_job() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("openember-queue-stop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    let queue = |args: &[&str]| {
        let mut all = vec!["queue"];
        all.extend(args);
        all.extend(["--queue", "queue.json", "--json"]);
        let output = run(&root, &all, None);
        assert_eq!(output.status.code(), Some(0), "{all:?}");
        json(&output)
    };
    run(&root, &["new", "plume.json", "--preset", "plume"], None);
    // Far more frames than the test waits for.
    queue(&[
        "add",
        "plume.json",
        "--end",
        "20000",
        "--out",
        "out",
        "--name",
        "long",
        "--resolution",
        "16x16",
        "--res",
        "32",
    ]);
    let mut worker = Command::new(binary())
        .args(["queue", "start", "--queue", "queue.json", "--json"])
        .current_dir(&root)
        .env("OPENEMBER_CPU", "1")
        .stdout(Stdio::null())
        .spawn()
        .expect("worker");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let running = loop {
        let status = queue(&["status"]);
        if status["jobs"][0]["frames_done"].as_u64() > Some(0) {
            break status;
        }
        if std::time::Instant::now() > deadline {
            let _ = worker.kill();
            panic!("the job never started: {status}");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let asked = queue(&["cancel", "--id", "1"]);
    // Checked after the worker is gone, so a failure leaves no process behind.
    let ended = loop {
        if worker.try_wait().expect("wait").is_some() {
            break true;
        }
        if std::time::Instant::now() > deadline {
            let _ = worker.kill();
            let _ = worker.wait();
            break false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert_eq!(running["jobs"][0]["status"], "running", "{running}");
    assert_eq!(asked["requested"][0], 1, "{asked}");
    assert!(ended, "the worker went on after the cancel");
    let after = queue(&["status"]);
    assert_eq!(after["jobs"][0]["status"], "cancelled", "{after}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn queue_start_leaves_a_job_that_another_process_holds() {
    use openember_io::queue::RunLock;
    let root: PathBuf =
        std::env::temp_dir().join(format!("openember-queue-held-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    run(&root, &["new", "plume.json", "--preset", "plume"], None);
    let queue = |args: &[&str]| {
        let mut all = vec!["queue"];
        all.extend(args);
        all.extend(["--queue", "queue.json", "--json"]);
        json(&run(&root, &all, None))
    };
    for name in ["held", "free"] {
        queue(&[
            "add",
            "plume.json",
            "--end",
            "1",
            "--out",
            "out",
            "--name",
            name,
            "--resolution",
            "16x16",
            "--res",
            "32",
        ]);
    }
    let path = root.join("queue.json");
    let lock = RunLock::take(&path, 1).expect("lock").expect("free");
    let started = queue(&["start"]);
    assert_eq!(started["ran"], serde_json::json!([2]), "{started}");
    // The process that holds a job hears about the cancel, whatever the status.
    let asked = queue(&["cancel"]);
    assert_eq!(asked["requested"], serde_json::json!([1]), "{asked}");
    drop(lock);
    // The request was for that worker and not for this run.
    let started = queue(&["start"]);
    assert_eq!(started["ran"], serde_json::json!([1]), "{started}");
    assert_eq!(started["counts"]["done"], 2, "{started}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn workers_on_one_queue_run_every_job_once() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("openember-queue-race-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    run(&root, &["new", "plume.json", "--preset", "plume"], None);
    let args = |line: &str| -> Vec<String> { line.split(' ').map(str::to_string).collect() };
    let spawn = |line: &str| {
        Command::new(binary())
            .args(args(line))
            .args(["--queue", "queue.json", "--json"])
            .current_dir(&root)
            .env("OPENEMBER_CPU", "1")
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn")
    };
    // Added at the same time, so no add may drop the job of another one.
    let adds: Vec<_> = (0..8)
        .map(|index| {
            spawn(&format!(
                "queue add plume.json --end 2 --out out --name j{index} --resolution 16x16 --res 32"
            ))
        })
        .collect();
    for add in adds {
        assert!(add.wait_with_output().expect("add").status.success());
    }
    let workers: Vec<_> = (0..4).map(|_| spawn("queue start")).collect();
    let mut ran = Vec::new();
    for worker in workers {
        let value = json(&worker.wait_with_output().expect("worker"));
        ran.extend(value["ran"].as_array().expect("ran").iter().cloned());
    }
    ran.sort_by_key(|id| id.as_u64());
    assert_eq!(
        serde_json::Value::from(ran),
        serde_json::json!([1, 2, 3, 4, 5, 6, 7, 8])
    );
    let status = json(&run(
        &root,
        &["queue", "status", "--queue", "queue.json", "--json"],
        None,
    ));
    assert_eq!(status["counts"]["done"], 8, "{status}");
    let _ = std::fs::remove_dir_all(&root);
}

/// Queues one job per entry of `ends`, runs `queue start`, and calls `change`
/// while the first job runs and cannot touch the queue file.
fn start_with_change(root: &Path, ends: &[&str], change: impl FnOnce(&Path)) -> Value {
    let _ = std::fs::remove_dir_all(root);
    std::fs::create_dir_all(root).expect("root");
    let new = run(root, &["new", "plume.json", "--preset", "plume"], None);
    assert_eq!(new.status.code(), Some(0));
    for end in ends {
        let mut args = vec!["queue", "add", "plume.json", "--queue", "queue.json"];
        args.extend(["--out", "out", "--resolution", "16x16", "--res", "32"]);
        args.extend(["--end", end]);
        assert_eq!(run(root, &args, None).status.code(), Some(0));
    }
    let queue = root.join("queue.json");
    let child = Command::new(binary())
        .args(["queue", "start", "--queue", "queue.json", "--json"])
        .current_dir(root)
        .env("OPENEMBER_CPU", "1")
        .stdout(Stdio::piped())
        .spawn()
        .expect("worker");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !std::fs::read_to_string(&queue).is_ok_and(|text| text.contains("\"running\"")) {
        assert!(std::time::Instant::now() < deadline, "the job never ran");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let edit = openember_io::EditLock::wait(&queue);
    change(&queue);
    drop(edit);
    json(&child.wait_with_output().expect("wait"))
}

#[test]
fn queue_start_says_when_the_queue_file_is_gone() {
    let root = std::env::temp_dir().join(format!("openember-start-gone-{}", std::process::id()));
    let value = start_with_change(&root, &["40"], |queue| {
        std::fs::remove_file(queue).expect("remove");
    });
    assert_eq!(value["error"]["code"], "io", "{value}");
    let message = value["error"]["message"].as_str().expect("message");
    assert!(message.contains("no longer in it"), "{message}");
    assert!(!root.join("queue.json").exists(), "no empty queue is left");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn queue_start_goes_on_after_a_job_that_left_the_queue_file() {
    let root = std::env::temp_dir().join(format!("openember-start-left-{}", std::process::id()));
    let path = root.join("queue.json");
    let value = start_with_change(&root, &["40", "1"], |queue| {
        let mut file = openember_io::load_queue(queue).expect("load");
        file.jobs.retain(|job| job.id != 1);
        openember_io::save_queue(queue, &file).expect("save");
    });
    assert_eq!(value["error"]["code"], "io", "{value}");
    let file = openember_io::load_queue(&path).expect("load");
    let jobs: Vec<_> = file.jobs.iter().map(|job| (job.id, job.status)).collect();
    assert_eq!(jobs, [(2, openember_io::JobStatus::Done)]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn queue_start_says_that_a_job_failed_and_was_not_saved() {
    let root = std::env::temp_dir().join(format!("openember-start-both-{}", std::process::id()));
    let out = root.join("out");
    let value = start_with_change(&root, &["5000"], |queue| {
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
