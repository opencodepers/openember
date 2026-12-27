//! `benchmark`, and its resolution matrix.

use std::time::Instant;

use openember_core::SimParams;
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;
use crate::sim;

use super::{Output, backend_text, backend_value};

/// Times a fixed workload on the chosen backend.
pub fn benchmark(parsed: &Parsed) -> Result<Output, CliError> {
    if parsed.switch("--matrix") {
        return benchmark_matrix();
    }
    let requested = parsed.number("--res");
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
    let start = Instant::now();
    for _ in 0..steps {
        if device_only {
            engine.step_device(&params)?;
        } else {
            engine.step(&mut volume, &params)?;
        }
    }
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
    let per_step = elapsed / f64::from(steps);
    let rate = 1000.0 / per_step;
    let adapter_line = match &backend.adapter {
        Some(adapter) => format!(
            " | adapter {} | driver {} {} | {} {}",
            adapter.name, adapter.driver, adapter.driver_info, adapter.backend, adapter.device_type
        ),
        None => String::new(),
    };
    let text = format!(
        "{steps} steps at {} in {elapsed:.1} ms ({per_step:.2} ms/step, {rate:.1} steps/s){adapter_line}",
        backend_text(&backend, res)
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("steps".to_owned(), json!(steps));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert("ms_per_step".to_owned(), json!(per_step));
    fields.insert("steps_per_second".to_owned(), json!(rate));
    fields.insert("substeps".to_owned(), json!(params.substeps));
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
            "advection": openember_core::AdvectionScheme::from_mac_cormack(params.mac_cormack).key(),
            "mac_cormack": params.mac_cormack,
            "subgrid_strength": params.subgrid_strength,
            "subgrid_scale": params.subgrid_scale,
            "subgrid_octaves": params.subgrid_octaves,
        }),
    );
    fields.insert("device_only".to_owned(), json!(device_only));
    fields.insert("threads".to_owned(), json!(engine.threads()));
    fields.insert("host".to_owned(), json!(host_name()));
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
