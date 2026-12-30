//! v0.58.0: flame sheets and the smoke column. The reaction-sheet term burns
//! fuel only in a tunable temperature band, the preset ships the new sheet and
//! smoke controls, and the default (reaction_sheet = 0) keeps the old front.

use std::path::PathBuf;
use std::process::Command;

use openember_core::{CpuSolver, Grid, SimParams, Volume};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-v058-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn run_solver(reaction_sheet: f32, sheet_thickness: f32) -> (f32, f32) {
    let grid = Grid {
        size: [8, 8, 8],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let mut solver = CpuSolver::new(grid).expect("solver");
    let centre = (4 + 8 * (4 + 8 * 4)) as usize;
    let mut params = SimParams::default();
    params.ignition_temperature = 1.0;
    params.reaction_sheet = reaction_sheet;
    params.sheet_thickness = sheet_thickness;
    params.substeps = 1;
    params.adaptive_substeps = false;
    params.buoyancy = 0.0;
    params.vorticity = 0.0;
    params.confinement = 0.0;
    params.turbulence = 0.0;
    params.cooling = 0.0;
    params.density_dissipation = 0.0;
    volume.temperature[centre] = 1.75; // ignition + 0.75, the sheet centre
    solver.fuel_mut()[centre] = 1.0;
    for _ in 0..4 {
        solver
            .step_with_substep_hook(&mut volume, &params, |_, _| {})
            .expect("step");
    }
    (volume.density[centre], solver.fuel()[centre])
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
        "openember-cli 0.58.0"
    );
}

#[test]
fn reaction_sheet_burns_the_band_faster_than_the_plain_front() {
    let (density_off, fuel_off) = run_solver(0.0, 0.25);
    let (density_on, fuel_on) = run_solver(12.0, 0.15);
    assert!(
        density_on > density_off,
        "sheet should make more smoke: on {density_on} vs off {density_off}"
    );
    assert!(
        fuel_on < fuel_off,
        "sheet should burn more fuel: on {fuel_on} vs off {fuel_off}"
    );
    // Zero strength ignores the thickness, so the old path stays bit-identical.
    let (density_zero_a, fuel_zero_a) = run_solver(0.0, 0.02);
    let (density_zero_b, fuel_zero_b) = run_solver(0.0, 2.0);
    assert_eq!(density_zero_a, density_zero_b);
    assert_eq!(fuel_zero_a, fuel_zero_b);
    assert_eq!(density_zero_a, density_off);
    assert_eq!(fuel_zero_a, fuel_off);
}

#[test]
fn campfire_preset_ships_the_sheet_and_smoke_controls() {
    let root = temp_root("preset");
    let output = Command::new(binary())
        .args([
            "preset",
            "load",
            "scene_campfire",
            "--out",
            "campfire.ember",
        ])
        .current_dir(&root)
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli");
    assert_eq!(
        output.status.code(),
        Some(0),
        "preset load failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let text = std::fs::read_to_string(root.join("campfire.ember")).expect("read preset");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("preset json");
    let nodes = doc["document"]["graph"]["nodes"].as_array().expect("nodes");
    let sim = nodes
        .iter()
        .find(|node| node["type"] == "simulation")
        .expect("simulation node");
    assert!(sim["reaction_sheet"].as_f64().unwrap() > 0.0);
    assert!(sim["sheet_thickness"].as_f64().unwrap() > 0.0);
    assert!(sim["smoke_dissipation"].as_f64().unwrap() <= 0.01);
    let emitter = nodes
        .iter()
        .find(|node| node["type"] == "emitter")
        .expect("emitter node");
    assert!(emitter["flame_sheet"].as_f64().unwrap() > 0.0);
    assert!(emitter["soot"].as_f64().unwrap() > 0.0);
    let render = nodes
        .iter()
        .find(|node| node["type"] == "render")
        .expect("render node");
    assert_eq!(render["smoke_coloring"], 1);
    assert!(render["smoke_colour"][0].as_f64().unwrap() < 0.3);
    assert!(render["background_top"][2].as_f64().unwrap() > 0.2);
}
