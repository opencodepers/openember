//! Headless render farm acceptance: three frames of a small `.ember` project
//! through the sequencer path, byte-for-byte PNG repeatability, and the job file
//! path. The test works with a GPU adapter and with the deterministic CPU
//! fallback (CI sets `OPENEMBER_CPU=1`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{NodeKind, Project, presets::plume_document};
use serde_json::json;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    run_command(Command::new(binary()).current_dir(cwd), args)
}

fn run_command(command: &mut Command, args: &[&str]) -> Output {
    let output = command.args(args).output().expect("spawn openember-cli");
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
        "openember-render-farm-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A tiny project: plume graph at 24^3 with a 160x90 export window.
fn write_project(root: &Path) -> PathBuf {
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
    project.export.name = "farm".to_string();
    project.export.width = 160;
    project.export.height = 90;
    project.export.start = 0;
    project.export.end = 2;
    let path = root.join("small.ember");
    project.save(&path).expect("save small project");
    path
}

fn write_sequence(root: &Path) -> PathBuf {
    let sequence = json!({
        "name": "farm",
        "frames": [0, 1, 2],
        "resolution": "160x90",
        "camera": [
            {"frame": 0, "yaw": 0.0, "pitch": 0.0, "zoom": 1.0},
            {"frame": 1, "yaw": 0.1, "pitch": 0.05, "zoom": 1.05},
            {"frame": 2, "yaw": 0.2, "pitch": 0.10, "zoom": 1.10}
        ],
        "output": {
            "name": "farm",
            "pattern": "farm_{frame:04}.{ext}"
        }
    });
    let path = root.join("seq.json");
    std::fs::write(&path, serde_json::to_string_pretty(&sequence).unwrap()).expect("write seq");
    path
}

fn png_size(path: &Path) -> (u32, u32) {
    let data = std::fs::read(path).expect("read PNG");
    assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    let width = u32::from_be_bytes(data[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(data[20..24].try_into().unwrap());
    (width, height)
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read output folder")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    list.sort();
    list
}

#[test]
fn three_frames_render_with_stable_names_sizes_and_png_bytes() {
    let root = temp_root("png");
    write_project(&root);
    write_sequence(&root);
    let first = root.join("run-a");
    let second = root.join("run-b");

    for out in [&first, &second] {
        let output = run(
            &root,
            &[
                "render",
                "--project",
                "small.ember",
                "--sequence",
                "seq.json",
                "--out",
                out.to_str().unwrap(),
                "--format",
                "png",
            ],
        );
        assert_eq!(output.status.code(), Some(0), "render should exit 0");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("frame 0/2") && stdout.contains("frame 2/2"),
            "progress lines for every frame: {stdout}"
        );
    }

    let names = ["farm_0000.png", "farm_0001.png", "farm_0002.png"];
    let listed: Vec<String> = files(&first)
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(listed, names, "sequencer output names");
    assert_eq!(files(&second).len(), 3);
    for name in names {
        let a = first.join(name);
        let b = second.join(name);
        assert_eq!(png_size(&a), (160, 90), "{name} size");
        let bytes_a = std::fs::read(&a).expect("first PNG");
        let bytes_b = std::fs::read(&b).expect("second PNG");
        assert!(bytes_a.len() > 64, "{name} is not empty");
        assert_eq!(bytes_a, bytes_b, "{name} matches byte for byte");
    }
}

#[test]
fn vdb_and_exr_outputs_and_the_job_file_path_work() {
    let root = temp_root("formats");
    write_project(&root);
    write_sequence(&root);

    let vdb_out = root.join("vdb");
    let vdb = run(
        &root,
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0..0",
            "--out",
            vdb_out.to_str().unwrap(),
            "--format",
            "vdb",
        ],
    );
    assert_eq!(vdb.status.code(), Some(0), "vdb render should exit 0");
    let vdb_file = vdb_out.join("farm_0000.vdb");
    assert!(vdb_file.is_file(), "VDB output exists");
    assert!(
        std::fs::metadata(&vdb_file).unwrap().len() > 1_000,
        "VDB is not empty"
    );

    let exr_out = root.join("exr");
    let exr = run(
        &root,
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0..0",
            "--out",
            exr_out.to_str().unwrap(),
            "--format",
            "exr",
            "--bit-depth",
            "16",
        ],
    );
    assert_eq!(exr.status.code(), Some(0), "exr render should exit 0");
    let exr_file = exr_out.join("farm_0000.exr");
    let exr_bytes = std::fs::read(&exr_file).expect("read EXR");
    assert_eq!(&exr_bytes[..4], &[0x76, 0x2f, 0x31, 0x01], "EXR magic");

    // A job file names the project, sequence, out folder and format. Relative
    // paths resolve against the job file's folder.
    let job_dir = root.join("jobs");
    std::fs::create_dir_all(&job_dir).expect("job dir");
    let job = json!({
        "project": "../small.ember",
        "sequence": "../seq.json",
        "out": "out",
        "format": "png",
        "resolution": "96x54",
        "frame": "0..1"
    });
    let job_path = job_dir.join("job.json");
    std::fs::write(&job_path, serde_json::to_string_pretty(&job).unwrap()).expect("write job");
    let job_run = run(&job_dir, &["render", "--job", "job.json"]);
    assert_eq!(job_run.status.code(), Some(0), "job render should exit 0");
    let job_files = files(&job_dir.join("out"));
    let job_names: Vec<String> = job_files
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(job_names, ["farm_0000.png", "farm_0001.png"]);
    for path in job_files {
        assert_eq!(png_size(&path), (96, 54), "job resolution override");
    }
}

#[test]
fn name_and_res_flags_set_the_file_name_and_the_vdb_grid() {
    let root = temp_root("name-res");
    write_project(&root);
    let out = root.join("vdb");
    let render = |extra: &[&str]| {
        let mut args = vec![
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0",
            "--format",
            "vdb",
            "--json",
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        run(&root, &args)
    };
    let output = render(&["--name", "variant_b", "--res", "16"]);
    assert_eq!(output.status.code(), Some(0));
    let file = out.join("variant_b_0000.vdb");
    assert_eq!(files(&out), std::slice::from_ref(&file));
    let volume = openember_io::read_vdb(&file).expect("read the VDB back");
    assert_eq!(volume.grid.size, [16; 3]);

    for res in ["0", "1025"] {
        let bad = render(&["--res", res]);
        assert_eq!(bad.status.code(), Some(1), "--res {res} must be refused");
    }
}

#[test]
fn a_vdb_grid_over_the_writer_limit_fails_early_and_names_the_setting() {
    if openember_gpu::test_support::skip_without_gpu() || openember_gpu::headless().is_err() {
        return;
    }
    let root = temp_root("vdb-limit");
    write_project(&root);
    // The CPU fallback caps the grid, so this test must not inherit it.
    let output = run_command(
        Command::new(binary())
            .current_dir(&root)
            .env_remove("OPENEMBER_CPU"),
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0",
            "--format",
            "vdb",
            "--out",
            "out",
            "--res",
            "520",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("--res 512"), "{message}");
    assert!(files(&root.join("out")).is_empty());
}

#[test]
fn bad_format_and_missing_project_fail_with_exit_one() {
    let root = temp_root("errors");
    write_project(&root);
    let bad_format = run(
        &root,
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0..0",
            "--out",
            "out",
            "--format",
            "tifs",
        ],
    );
    assert_eq!(bad_format.status.code(), Some(1));
    let missing = run(
        &root,
        &[
            "render",
            "--project",
            "nope.ember",
            "--frame",
            "0..0",
            "--out",
            "out",
        ],
    );
    assert_eq!(missing.status.code(), Some(1));
    let bad_frame = run(
        &root,
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "5..2",
            "--out",
            "out",
        ],
    );
    assert_eq!(bad_frame.status.code(), Some(1));
}

#[test]
fn an_output_name_cannot_leave_the_output_folder() {
    let root = temp_root("inside");
    write_project(&root);
    for (name, pattern) in [("../up", "{name}.{ext}"), ("x", "../../{name}.{ext}")] {
        std::fs::write(
            root.join("job.json"),
            json!({"pattern": pattern}).to_string(),
        )
        .expect("job");
        let output = run(
            &root,
            &[
                "render",
                "--project",
                "small.ember",
                "--job",
                "job.json",
                "--frame",
                "0",
                "--name",
                name,
                "--out",
                "out",
            ],
        );
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains("leaves the output folder"), "{message}");
    }
    assert!(!root.join("up.png").exists());
}

#[test]
fn a_name_flag_that_cannot_set_the_file_name_is_refused() {
    let root = temp_root("name-flag");
    write_project(&root);
    for (name, pattern, expected) in [
        ("a", "shot_{frame:04}.{ext}", "has no {name}"),
        ("a{frame}", "{name}_{frame:04}.{ext}", "must not contain"),
    ] {
        std::fs::write(
            root.join("job.json"),
            json!({"pattern": pattern}).to_string(),
        )
        .expect("job");
        let output = run(
            &root,
            &[
                "render",
                "--project",
                "small.ember",
                "--job",
                "job.json",
                "--frame",
                "0",
                "--name",
                name,
                "--out",
                "out",
            ],
        );
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(expected), "{message}");
    }
    assert!(!root.join("out").exists());
}

#[cfg(unix)]
#[test]
fn an_output_name_cannot_follow_a_link_out_of_the_output_folder() {
    let root = temp_root("link");
    write_project(&root);
    let other = root.join("other");
    std::fs::create_dir_all(&other).expect("other");
    std::fs::create_dir_all(root.join("out")).expect("out");
    std::os::unix::fs::symlink(&other, root.join("out/link")).expect("link");
    for format in ["png", "exr", "vdb"] {
        let output = run(
            &root,
            &[
                "render",
                "--project",
                "small.ember",
                "--frame",
                "0",
                "--format",
                format,
                "--name",
                "link/a",
                "--out",
                "out",
            ],
        );
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains("leaves the output folder"), "{message}");
    }
    assert!(files(&other).is_empty());
}

#[cfg(unix)]
#[test]
fn an_aov_name_cannot_follow_a_link_out_of_the_output_folder() {
    let root = temp_root("aov-link");
    write_project(&root);
    std::fs::create_dir_all(root.join("out")).expect("out");
    let target = root.join("other.png");
    std::os::unix::fs::symlink(&target, root.join("out/a_0000_density.png")).expect("link");
    let output = run(
        &root,
        &[
            "render",
            "--project",
            "small.ember",
            "--frame",
            "0",
            "--name",
            "a",
            "--aov",
            "density",
            "--out",
            "out",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("leaves the output folder"), "{message}");
    assert!(!target.exists());
}

/// Adds a strong Wind Force wired to the simulation, so the CPU fallback has
/// to run a graph Force node to match the GPU solver.
fn write_forced_project(root: &Path) -> PathBuf {
    let mut document = plume_document();
    assert!(document.graph.set_resolution(24));
    let sim = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .expect("plume has a simulation");
    let force = document
        .graph
        .add_node(NodeKind::Force(openember_graph::ForceParams {
            kind: openember_graph::ForceKind::Wind,
            mode: openember_graph::ForceMode::Both,
            strength: 8.0,
            direction: [1.0, 0.2, 0.0],
            size: [3.0, 3.0, 3.0],
            ..Default::default()
        }))
        .expect("a force node fits");
    document
        .graph
        .add_link(
            openember_graph::PinRef::new(
                force,
                openember_graph::Pin::output(openember_graph::PinKind::Force),
            ),
            openember_graph::PinRef::new(
                sim,
                openember_graph::Pin::input(openember_graph::PinKind::Force),
            ),
        )
        .expect("force link");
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
    project.export.name = "forge".to_string();
    project.export.width = 160;
    project.export.height = 90;
    project.export.start = 0;
    project.export.end = 2;
    let path = root.join("force.ember");
    project.save(&path).expect("save forced project");
    path
}

/// A project whose only content is a particle emitter and its render, with
/// sprite drawing on or off.
fn write_sparks_project(root: &Path, particles_on: bool) -> PathBuf {
    let mut document = openember_graph::presets::sparks_document();
    assert!(document.graph.set_resolution(24));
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
    let emitter = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::ParticleEmitter(_)))
        .map(|node| node.id)
        .expect("sparks has a particle emitter");
    if let Some(node) = document.graph.node_mut(emitter)
        && let NodeKind::ParticleEmitter(params) = &mut node.kind
    {
        params.render_particles = particles_on;
    }
    let mut project = Project::new(document);
    project.export.name = "sparks".to_string();
    project.export.width = 160;
    project.export.height = 90;
    project.export.start = 0;
    project.export.end = 2;
    let file = if particles_on {
        "sparks.ember"
    } else {
        "sparks-off.ember"
    };
    let path = root.join(file);
    project.save(&path).expect("save sparks project");
    path
}

fn render_cpu(root: &Path, project: &str, frame: &str, out: &str) -> Output {
    run_command(
        Command::new(binary())
            .current_dir(root)
            .env("OPENEMBER_CPU", "1"),
        &[
            "render",
            "--project",
            project,
            "--frame",
            frame,
            "--out",
            out,
            "--format",
            "png",
        ],
    )
}

#[test]
fn the_cpu_fallback_applies_graph_force_nodes() {
    let root = temp_root("cpu-force");
    write_project(&root);
    write_forced_project(&root);
    // Frame 15: with the corrected v0.59.0 pressure projection the 24^3 plume
    // has not reached the frame by frame 2, so both frames were empty there.
    let plain = render_cpu(&root, "small.ember", "15", "plain");
    let forced = render_cpu(&root, "force.ember", "15", "forced");
    assert_eq!(plain.status.code(), Some(0), "plain render");
    assert_eq!(forced.status.code(), Some(0), "forced render");
    let plain_png = std::fs::read(root.join("plain/farm_0015.png")).expect("plain png");
    let forced_png = std::fs::read(root.join("forced/forge_0015.png")).expect("forced png");
    assert!(
        plain_png != forced_png,
        "a Wind Force node must change the CPU fallback frame"
    );
}

#[test]
fn the_cpu_fallback_draws_particle_sprites() {
    let root = temp_root("cpu-sprites");
    write_sparks_project(&root, true);
    write_sparks_project(&root, false);
    let with = render_cpu(&root, "sparks.ember", "2", "with");
    let without = render_cpu(&root, "sparks-off.ember", "2", "without");
    assert_eq!(with.status.code(), Some(0), "particle render");
    assert_eq!(without.status.code(), Some(0), "plain render");
    let with_png = std::fs::read(root.join("with/sparks_0002.png")).expect("with png");
    let without_png = std::fs::read(root.join("without/sparks_0002.png")).expect("without png");
    assert!(
        with_png != without_png,
        "particle sprites must change the CPU fallback frame"
    );
    // The sprite frame has warm pixels above the dark background.
    let decoder = png::Decoder::new(std::io::Cursor::new(with_png));
    let mut reader = decoder.read_info().expect("png info");
    let mut buffer = vec![0u8; reader.output_buffer_size().expect("png buffer")];
    let info = reader.next_frame(&mut buffer).expect("png frame");
    let pixels = &buffer[..info.buffer_size()];
    let bright = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[3] > 0 && (pixel[0] > 110 || pixel[1] > 70))
        .count();
    assert!(bright > 0, "the particle frame has no bright sprite pixels");
}
