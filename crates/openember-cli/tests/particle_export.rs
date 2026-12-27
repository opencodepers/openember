//! `export particles`: writes the emitter stream from an .ember project and
//! honours the freeze and unfreeze speed thresholds.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::params::{
    ExportParticlesParams, ParticleFileFormat, ParticleParams, ParticleSpawnShape,
    ParticleSpeedType, ShapeParams,
};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, Project, SimulationParams};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-particle-export-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn project(root: &Path, name: &str, freeze_threshold: f32, unfreeze_threshold: f32) -> PathBuf {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(ParticleParams {
            rate: 1.0,
            count: 1,
            life: 1.0,
            speed_type: ParticleSpeedType::Range,
            velocity: [0.0, 1.0, 0.0],
            velocity_rate: 1.0,
            drag: 0.0,
            gravity: 0.0,
            spread: 0.0,
            spawn_shape: ParticleSpawnShape::Point,
            shape: ShapeParams::sphere(0.01, [0.0, 0.0, 0.0]),
            freeze_threshold,
            unfreeze_threshold,
            ..ParticleParams::default()
        }))
        .expect("emitter");
    graph
        .add_link(
            PinRef::new(emitter, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .expect("link");
    let path = root.join(name);
    Project::new(Document::new("particles", graph))
        .save(&path)
        .expect("save");
    path
}

#[test]
fn export_particles_honours_freeze_thresholds_and_writes_the_stream() {
    let root = temp_root("thresholds");
    let moving_path = project(&root, "moving.ember", 0.0, 0.0);
    let frozen_path = project(&root, "frozen.ember", 2.0, 2.0);
    let moving_out = root.join("moving.json");
    let frozen_out = root.join("frozen.json");

    let moving = run(
        &root,
        &[
            "export",
            "particles",
            moving_path.to_str().unwrap(),
            "--out",
            moving_out.to_str().unwrap(),
            "--frame",
            "30",
            "--stream",
            "full",
            "--json",
        ],
    );
    assert!(moving.status.success(), "exit {:?}", moving.status.code());
    let value: Value = serde_json::from_slice(&moving.stdout).expect("json");
    assert_eq!(value["command"], "export particles");
    assert_eq!(value["ok"], true);
    assert!(value["rows"].as_u64().unwrap_or(0) > 0);
    let rows: Value = serde_json::from_str(&std::fs::read_to_string(&moving_out).expect("read"))
        .expect("rows json");
    let row = &rows.as_array().expect("array")[0];
    let y_moving = row["position"][1].as_f64().expect("y");
    assert!(y_moving > 0.4, "the free puff moved: {row}");

    let frozen = run(
        &root,
        &[
            "export",
            "particles",
            frozen_path.to_str().unwrap(),
            "--out",
            frozen_out.to_str().unwrap(),
            "--frame",
            "30",
            "--stream",
            "full",
            "--json",
        ],
    );
    assert!(frozen.status.success(), "exit {:?}", frozen.status.code());
    let rows: Value =
        serde_json::from_str(&std::fs::read_to_string(&frozen_out).expect("read")).expect("rows");
    let row = &rows.as_array().expect("array")[0];
    let y_frozen = row["position"][1].as_f64().expect("y");
    assert!(
        y_frozen.abs() < 1.0e-5,
        "the puff under the freeze speed stayed at its spawn point: {row}"
    );

    // CSV uses the same stream rows.
    let csv_out = root.join("frozen.csv");
    let csv = run(
        &root,
        &[
            "export",
            "particles",
            frozen_path.to_str().unwrap(),
            "--out",
            csv_out.to_str().unwrap(),
            "--frame",
            "30",
            "--format",
            "csv",
            "--stream",
            "points",
        ],
    );
    assert!(csv.status.success(), "exit {:?}", csv.status.code());
    let text = std::fs::read_to_string(&csv_out).expect("csv");
    assert!(text.starts_with("frame,index,spawn_frame,x,y,z,size,life\n"));
    assert!(text.lines().count() > 1);

    // The Export: Particles node format is still available unchanged.
    assert_eq!(ParticleFileFormat::Json.name(), "json");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_particles_checks_frame_bounds_range_zero_and_the_node_filename() {
    let root = temp_root("bounds");
    let path = project(&root, "moving.ember", 0.0, 0.0);
    let out = root.join("r.json");
    let out_arg = out.to_str().unwrap();

    // u32::MAX used to make frames() loop forever.
    let huge = run(
        &root,
        &[
            "export",
            "particles",
            path.to_str().unwrap(),
            "--out",
            out_arg,
            "--frame",
            "4294967295",
            "--json",
        ],
    );
    assert!(!huge.status.success());
    let value: Value = serde_json::from_slice(&huge.stdout).expect("error json");
    assert_eq!(value["ok"], false);
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains("100000")
    );

    // Frame zero is a real frame and the help shows 0-10.
    let zero = run(
        &root,
        &[
            "export",
            "particles",
            path.to_str().unwrap(),
            "--out",
            out_arg,
            "--range",
            "0-1",
            "--json",
        ],
    );
    assert!(zero.status.success(), "exit {:?}", zero.status.code());
    let value: Value = serde_json::from_slice(&zero.stdout).expect("json");
    assert_eq!(value["frames"], serde_json::json!([0, 1]));

    // A saved node filename cannot leave the working folder without --out.
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    graph
        .add_node(NodeKind::ExportParticles(ExportParticlesParams {
            filename: "../outside".to_string(),
            one_file_per_frame: false,
            ..ExportParticlesParams::default()
        }))
        .expect("export node");
    let escape = root.join("escape.ember");
    Project::new(Document::new("escape", graph))
        .save(&escape)
        .expect("save");
    let escaped = run(
        &root,
        &["export", "particles", escape.to_str().unwrap(), "--json"],
    );
    assert!(!escaped.status.success(), "the escaping name is refused");
    assert!(!root.parent().unwrap().join("outside.json").exists());
    let _ = std::fs::remove_dir_all(&root);
}
