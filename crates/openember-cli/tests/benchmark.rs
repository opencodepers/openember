//! The benchmark regression record: measured CPU step times written to JSON.
//!
//! The test always runs the same seeded box at 32³, two substeps, for one, two
//! and four worker threads. It writes the measured numbers to the file named
//! by `OPENEMBER_BENCHMARK_JSON` when that is set (CI sets it and uploads the
//! file as an artifact), otherwise to a file under Cargo's test temp folder.
//! Future releases can compare the same keys without re-running the old code.

use std::process::Command;
use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use serde_json::{Value, json};

fn seeded(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    let center = [nx as f32 * 0.5, ny as f32 * 0.5, nz as f32 * 0.5];
    let radius = (0.35 / grid.cell_size).max(2.0);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let d = [
                    x as f32 - center[0],
                    y as f32 - center[1],
                    z as f32 - center[2],
                ];
                let distance = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if distance >= radius {
                    continue;
                }
                let index = (x + nx * (y + ny * z)) as usize;
                volume.density[index] = 2.5;
                volume.temperature[index] = 6.0;
                if distance > 0.0 {
                    let speed = 3.0 * (1.0 - distance / radius);
                    volume.velocity[index] = [
                        d[0] / distance * speed,
                        d[1] / distance * speed,
                        d[2] / distance * speed,
                    ];
                }
            }
        }
    }
    volume
}

fn measure(threads: usize) -> f64 {
    let grid = Grid {
        size: [32, 32, 32],
        cell_size: 2.16 / 32.0,
    };
    let mut solver = CpuSolver::with_threads(grid, threads).expect("CPU solver");
    let mut volume = seeded(grid);
    let params = SimParams {
        substeps: 2,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    };
    solver.step(&mut volume, &params).expect("warmup step");
    let steps = 3u32;
    let start = Instant::now();
    for _ in 0..steps {
        solver.step(&mut volume, &params).expect("timed step");
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1.0e3;
    elapsed_ms / f64::from(steps)
}

#[test]
fn benchmark_regression_records_measured_numbers() {
    let rows: Vec<_> = [1usize, 2, 4]
        .into_iter()
        .map(|threads| {
            let ms = measure(threads);
            assert!(
                ms.is_finite() && ms > 0.0,
                "bad timing {ms} for {threads} threads"
            );
            json!({ "threads": threads, "ms_per_step": ms })
        })
        .collect();
    let record = json!({
        "version": 1,
        "crate_version": env!("CARGO_PKG_VERSION"),
        "host": std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("COMPUTERNAME"))
            .unwrap_or_else(|_| "unknown".to_owned()),
        "solver": "cpu",
        "res": 32,
        "substeps": 2,
        "steps_timed": 3,
        "rows": rows,
    });
    let text = format!("{}\n", serde_json::to_string_pretty(&record).expect("JSON"));
    let path = std::env::var_os("OPENEMBER_BENCHMARK_JSON")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("benchmark-regression.json")
        });
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).expect("create benchmark output folder");
    }
    std::fs::write(&path, text).expect("write benchmark regression JSON");
    let read_back: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read back"))
            .expect("benchmark JSON parses");
    assert_eq!(read_back["res"], 32);
    assert_eq!(read_back["rows"].as_array().map(Vec::len), Some(3));
    println!("benchmark regression written to {}", path.display());
}

#[test]
fn benchmark_grid_and_runs_report_machine_device_median_and_range() {
    let output = Command::new(env!("CARGO_BIN_EXE_openember-cli"))
        .args([
            "benchmark",
            "--backend",
            "cpu",
            "--grid",
            "32",
            "--runs",
            "3",
            "--steps",
            "1",
            "--substeps",
            "1",
            "--threads",
            "1",
            "--json",
        ])
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli");
    assert!(
        output.status.success(),
        "benchmark failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("benchmark JSON");
    assert_eq!(value["ok"], true);
    assert_eq!(value["grid"], 32);
    assert_eq!(value["res"], 32);
    assert_eq!(value["runs"], 3);
    assert_eq!(value["threads"], 1);
    assert_eq!(value["device"], "CPU reference solver");
    for key in ["host", "machine"] {
        assert!(
            value[key].as_str().is_some_and(|name| !name.is_empty()),
            "missing {key}: {value}"
        );
    }
    let samples: Vec<f64> = value["run_ms_per_step"]
        .as_array()
        .expect("run samples")
        .iter()
        .map(|sample| sample.as_f64().expect("sample"))
        .collect();
    assert_eq!(samples.len(), 3);
    assert!(
        samples
            .iter()
            .all(|sample| sample.is_finite() && *sample > 0.0)
    );
    let mut sorted = samples.clone();
    sorted.sort_by(f64::total_cmp);
    let median = value["median_ms_per_step"].as_f64().expect("median");
    let min = value["min_ms_per_step"].as_f64().expect("min");
    let max = value["max_ms_per_step"].as_f64().expect("max");
    assert!((median - sorted[1]).abs() < 1.0e-9);
    assert!((min - sorted[0]).abs() < 1.0e-9);
    assert!((max - sorted[2]).abs() < 1.0e-9);
    assert_eq!(value["range_ms_per_step"], json!([min, max]));
    assert!((value["ms_per_step"].as_f64().expect("ms") - median).abs() < 1.0e-9);

    // --grid and --res may not disagree, and --runs has a lower bound.
    let binary = env!("CARGO_BIN_EXE_openember-cli");
    let conflict = Command::new(binary)
        .args([
            "benchmark",
            "--backend",
            "cpu",
            "--grid",
            "32",
            "--res",
            "64",
            "--json",
        ])
        .output()
        .expect("spawn openember-cli");
    assert_eq!(conflict.status.code(), Some(1));
    let conflict: Value = serde_json::from_slice(&conflict.stdout).expect("error JSON");
    assert_eq!(conflict["ok"], false);
    let zero = Command::new(binary)
        .args([
            "benchmark",
            "--backend",
            "cpu",
            "--grid",
            "32",
            "--runs",
            "0",
            "--json",
        ])
        .output()
        .expect("spawn openember-cli");
    assert_eq!(zero.status.code(), Some(1));
}
