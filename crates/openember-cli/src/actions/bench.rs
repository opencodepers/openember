//! `benchmark`, and its resolution matrix.

use std::time::Instant;

use openember_core::SimParams;
use serde_json::json;

use crate::CliError;
use crate::bench_suite::{BenchOptions, report_text, run_bench};
use crate::parse::Parsed;
use crate::sim;

use super::{Output, backend_text, backend_value};

/// `bench`: the performance close-out suite. Writes `bench-report.json` and
/// `bench-report.md`, prints every measured case and, with `--compare`, checks
/// each case against a stored baseline report.
pub fn bench(parsed: &Parsed) -> Result<Output, CliError> {
    let out_dir = std::path::PathBuf::from(parsed.flag("--out-dir").unwrap_or("."));
    // Read the baseline before the run writes a new report, so comparing
    // against the same folder's stored bench-report.json still works.
    let baseline = match parsed.flag("--compare") {
        Some(path) => Some(
            openember_core::BenchReport::read_from(std::path::Path::new(path))
                .map_err(|error| CliError::new("compare", error))?,
        ),
        None => None,
    };
    let only = parsed.flag("--only").map(|text| {
        text.split(',')
            .map(|item| item.trim().to_ascii_lowercase())
            .filter(|item| !item.is_empty())
            .collect::<Vec<_>>()
    });
    let options = BenchOptions {
        out_dir,
        steps: parsed.number("--steps"),
        runs: parsed.number("--runs"),
        only,
    };
    let report = run_bench(&options)?;
    let json_path = options.out_dir.join(openember_core::BENCH_JSON_FILE);
    let md_path = options.out_dir.join(openember_core::BENCH_MD_FILE);
    let mut text = report_text(&report, &json_path, &md_path);
    let comparison = baseline.as_ref().map(|base| report.compare(base));
    if let (Some(base), Some(compare)) = (&baseline, &comparison) {
        text.push_str(&compare_text(base, compare));
    }
    let mut value =
        serde_json::to_value(&report).map_err(|error| CliError::new("io", error.to_string()))?;
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "json_file".to_owned(),
            json!(json_path.display().to_string()),
        );
        object.insert("md_file".to_owned(), json!(md_path.display().to_string()));
        if let Some(compare) = &comparison {
            object.insert("compare".to_owned(), json!(compare));
        }
    }
    Ok(Output { text, value })
}

/// Human text for the baseline comparison. The exit status follows the same
/// pass/fail result, so a script can gate on a regression past the threshold.
fn compare_text(
    baseline: &openember_core::BenchReport,
    compare: &openember_core::BenchComparison,
) -> String {
    use openember_core::CompareStatus;
    let mut out = format!(
        "compare | baseline {} {} on {} | threshold {:.1}%\n",
        baseline.app_version, baseline.date, baseline.machine, compare.threshold_percent
    );
    for case in &compare.cases {
        let name = format!("{:<28}", case.name);
        match case.status {
            CompareStatus::Faster | CompareStatus::Slower => {
                let base = case.baseline.unwrap_or(0.0);
                let now = case.current.unwrap_or(0.0);
                let delta = case.delta_percent.unwrap_or(0.0);
                out.push_str(&format!(
                    "{name} {:<7} {:>8.1}%  {:.3} -> {:.3} {}{}\n",
                    case.status.name(),
                    delta,
                    base,
                    now,
                    case.unit,
                    if case.regressed { "  REGRESSION" } else { "" }
                ));
            }
            CompareStatus::New => {
                out.push_str(&format!("{name} new\n"));
            }
            CompareStatus::Skipped => {
                out.push_str(&format!(
                    "{name} skipped  {}\n",
                    case.reason.as_deref().unwrap_or("one report skipped it")
                ));
            }
            CompareStatus::Removed => {
                out.push_str(&format!("{name} removed  not in the current report\n"));
            }
        }
    }
    out.push_str(&format!("{}\n", compare.summary()));
    out
}

/// Times a fixed workload on the chosen backend.
pub fn benchmark(parsed: &Parsed) -> Result<Output, CliError> {
    if parsed.switch("--matrix") {
        return benchmark_matrix();
    }
    // --grid is the documented alias for --res. Both may not disagree.
    let explicit_grid = parsed
        .repeated("--grid")
        .last()
        .and_then(|value| value.parse::<u32>().ok());
    let explicit_res = parsed
        .repeated("--res")
        .last()
        .and_then(|value| value.parse::<u32>().ok());
    if let (Some(grid), Some(res)) = (explicit_grid, explicit_res)
        && grid != res
    {
        return Err(CliError::usage(format!(
            "--grid {grid} and --res {res} disagree; pass one cubic grid size"
        )));
    }
    let requested = explicit_grid
        .or(explicit_res)
        .unwrap_or_else(|| parsed.number("--res"));
    if requested == 0 {
        return Err(CliError::usage("--grid must be at least 1"));
    }
    let runs = parsed.number("--runs") as usize;
    if !(1..=100).contains(&runs) {
        return Err(CliError::usage("--runs must be from 1 to 100"));
    }
    let allow_large = parsed.switch("--allow-large");
    let (mut backend, res) = match parsed.flag("--backend").unwrap_or("auto") {
        "auto" => sim::select(requested, allow_large)?,
        "cpu" => sim::cpu_select(requested, allow_large)?,
        "gpu" => sim::select(requested, allow_large)?,
        other => {
            return Err(CliError::usage(format!(
                "--backend must be auto, gpu or cpu, got {other:?}"
            )));
        }
    };
    if let Some(threads) = parsed.flag("--threads") {
        let threads: usize = threads
            .parse()
            .map_err(|_| CliError::usage("--threads must be a whole number from 1 to 64"))?;
        if !(1..=64).contains(&threads) {
            return Err(CliError::usage("--threads must be from 1 to 64"));
        }
        if backend.name == "gpu" {
            return Err(CliError::usage(
                "--threads applies to the CPU solver; add --backend cpu",
            ));
        }
        backend.threads = Some(threads);
    }
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    let steps = parsed.number("--steps").max(1);
    let mut params = SimParams {
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    };
    super::apply_solver_flags(parsed, &mut params)?;
    // A fixed substep count gives a repeatable timing without the adaptive CFL
    // reduction choosing a different count for each run.
    if let Some(substeps) = parsed
        .flag("--substeps")
        .and_then(|text| text.parse::<u32>().ok())
    {
        params.substeps = substeps.max(1);
        params.adaptive_substeps = false;
    }
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    engine.step(&mut volume, &params)?;
    let device_only = parsed.switch("--device");
    let host = host_name();
    let mut elapsed = 0.0f64;
    let mut samples = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        for _ in 0..steps {
            if device_only {
                engine.step_device(&params)?;
            } else {
                engine.step(&mut volume, &params)?;
            }
        }
        let run_elapsed = start.elapsed().as_secs_f64() * 1.0e3;
        elapsed += run_elapsed;
        samples.push(run_elapsed / f64::from(steps));
    }
    let mut sorted = samples.clone();
    sorted.sort_by(f64::total_cmp);
    let per_step = if sorted.len() % 2 == 1 {
        sorted[sorted.len() / 2]
    } else {
        0.5 * (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2])
    };
    let min_per_step = sorted[0];
    let max_per_step = sorted[sorted.len() - 1];
    let mean_per_step = sorted.iter().sum::<f64>() / sorted.len() as f64;
    let rate = 1000.0 / per_step;
    let adapter_line = match &backend.adapter {
        Some(adapter) => format!(
            " | adapter {} | driver {} {} | {} {}",
            adapter.name, adapter.driver, adapter.driver_info, adapter.backend, adapter.device_type
        ),
        None => String::new(),
    };
    let run_word = if runs == 1 { "run" } else { "runs" };
    let text = format!(
        "{runs} {run_word}, {steps} steps at {}: median {per_step:.2} ms/step (min {min_per_step:.2}, max {max_per_step:.2}, range {:.2}) | machine {host}{adapter_line}",
        backend_text(&backend, res),
        max_per_step - min_per_step
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("steps".to_owned(), json!(steps));
    fields.insert("runs".to_owned(), json!(runs));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert("ms_per_step".to_owned(), json!(per_step));
    fields.insert("median_ms_per_step".to_owned(), json!(per_step));
    fields.insert("min_ms_per_step".to_owned(), json!(min_per_step));
    fields.insert("max_ms_per_step".to_owned(), json!(max_per_step));
    fields.insert("mean_ms_per_step".to_owned(), json!(mean_per_step));
    fields.insert(
        "range_ms_per_step".to_owned(),
        json!([min_per_step, max_per_step]),
    );
    fields.insert("run_ms_per_step".to_owned(), json!(samples));
    fields.insert("steps_per_second".to_owned(), json!(rate));
    fields.insert("grid".to_owned(), json!(res));
    fields.insert("substeps".to_owned(), json!(params.substeps));
    fields.insert("substeps_used".to_owned(), json!(engine.last_substeps()));
    fields.insert(
        "peak_velocity".to_owned(),
        json!(engine.last_peak_velocity()),
    );
    fields.insert("cfl".to_owned(), json!(engine.last_cfl()));
    fields.insert(
        "adaptive_substeps".to_owned(),
        json!(params.adaptive_substeps),
    );
    fields.insert(
        "solver".to_owned(),
        json!({
            "projection": openember_core::ProjectionPreset::from_settings(params.pressure_iterations, params.projection_relax).map(|preset| preset.key()),
            "pressure_iterations": params.pressure_iterations,
            "projection_relax": params.projection_relax,
            "advection": openember_core::AdvectionScheme::from_flags(params.mac_cormack, params.rk4).key(),
            "mac_cormack": params.mac_cormack,
            "subgrid_strength": params.subgrid_strength,
            "subgrid_scale": params.subgrid_scale,
            "subgrid_octaves": params.subgrid_octaves,
            "adaptive_substeps": params.adaptive_substeps,
            "cfl": params.cfl,
            "max_substeps": params.max_substeps,
            "turbulence_frequency": params.turbulence_frequency,
            "turbulence_octaves": params.turbulence_octaves,
            "turbulence_time_scale": params.turbulence_time_scale,
        }),
    );
    fields.insert("device_only".to_owned(), json!(device_only));
    fields.insert("threads".to_owned(), json!(engine.threads()));
    fields.insert("host".to_owned(), json!(host));
    fields.insert("machine".to_owned(), json!(host));
    fields.insert(
        "hardware_gpu".to_owned(),
        json!(
            backend
                .adapter
                .as_ref()
                .is_some_and(|adapter| adapter.device_type != "Cpu")
        ),
    );
    if let Some(path) = parsed.flag("--out") {
        let text = serde_json::to_string_pretty(&value)
            .map_err(|error| CliError::new("io", error.to_string()))?;
        std::fs::write(path, format!("{text}\n"))
            .map_err(|error| CliError::new("io", format!("{path}: {error}")))?;
    }
    Ok(Output { text, value })
}

/// 32/64/128 cubed at 1, 4 and 8 substeps, on the chosen backend.
fn benchmark_matrix() -> Result<Output, CliError> {
    let mut rows = Vec::new();
    let mut text = String::from("res  ceiling  used  backend  ms/step\n");
    for res in [32, 64, 128] {
        for substeps in [1, 4, 8] {
            let forced = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
            let (mut backend, res) = if forced {
                sim::cpu_backend(res)
            } else {
                sim::select(res, false)?
            };
            let grid = sim::grid(res);
            let mut engine = sim::engine(&mut backend, grid)?;
            let gpu = backend.name == "gpu";
            let mut volume = sim::empty(grid);
            sim::seed_explosion(&mut volume, grid);
            let params = SimParams {
                substeps,
                adaptive_substeps: false,
                buoyancy: 2.0,
                vorticity: 0.5,
                turbulence: 0.5,
                ..SimParams::default()
            };
            engine.step(&mut volume, &params)?;
            let timed = if res >= 128 { 1 } else { 2 };
            let start = Instant::now();
            for _ in 0..timed {
                if gpu {
                    engine.step_device(&params)?;
                } else {
                    engine.step(&mut volume, &params)?;
                }
            }
            let per_step = start.elapsed().as_secs_f64() * 1.0e3 / f64::from(timed);
            let used = engine.last_substeps();
            let threads = engine.threads();
            text.push_str(&format!(
                "{res:>3}  {substeps:>7}  {used:>4}  {:<7}  {per_step:.1}\n",
                backend.name
            ));
            rows.push(json!({
                "res": res,
                "substeps": substeps,
                "used_substeps": used,
                "steps": timed,
                "ms_per_step": per_step,
                "backend": backend.name,
                "device": backend.device,
                "fallback": backend.fallback,
                "threads": threads,
            }));
        }
    }
    Ok(Output {
        text,
        value: json!({ "rows": rows }),
    })
}

/// The machine name, from the environment or the kernel, without a new crate.
fn host_name() -> String {
    for key in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(value) = std::env::var(key)
            && !value.trim().is_empty()
        {
            return value.trim().to_owned();
        }
    }
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}
