//! `profile`: a headless captured profile with per-pass aggregates.

use std::time::Instant;

use openember_core::{FrameRecord, ProfilePass, Profiler};
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;
use crate::sim;

use super::Output;

/// Parses a finite non-negative float flag.
fn float_flag(parsed: &Parsed, name: &str) -> Result<f32, CliError> {
    let text = parsed.flag(name).unwrap_or("0");
    let value: f32 = text
        .parse()
        .map_err(|_| CliError::usage(format!("{name} must be a number, got {text:?}")))?;
    if !value.is_finite() || value < 0.0 {
        return Err(CliError::usage(format!(
            "{name} must be a finite number of zero or more"
        )));
    }
    Ok(value)
}

/// Captures a fixed number of frames on the chosen backend and reports the
/// per-pass aggregates.
pub fn profile(parsed: &Parsed) -> Result<Output, CliError> {
    let requested = parsed.number("--res");
    let allow_large = parsed.switch("--allow-large");
    let backend_kind = parsed.flag("--backend").unwrap_or("auto");
    let (mut backend, res) = match backend_kind {
        "auto" => sim::select(requested, allow_large)?,
        "cpu" => sim::cpu_select(requested, allow_large)?,
        "gpu" => {
            let selected = sim::select(requested, allow_large)?;
            if selected.0.name != "gpu" {
                return Err(CliError::new(
                    "sim",
                    "no GPU adapter is available for --backend gpu",
                ));
            }
            selected
        }
        other => {
            return Err(CliError::usage(format!(
                "--backend must be auto, cpu or gpu, got {other:?}"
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
    let frames = parsed.number("--frames").max(1);
    let warmup = parsed.number("--warmup");
    let budget_ms = float_flag(parsed, "--budget")?;
    let budget_ms = if budget_ms > 0.0 { budget_ms } else { 16.0 };
    let tolerance = float_flag(parsed, "--pressure-tolerance")?;
    let max_cycles = parsed.number("--pressure-cycles").max(1);
    let warm_start = parsed.switch("--pressure-warm-start");
    if backend.name == "gpu" && tolerance > 0.0 {
        return Err(CliError::usage(
            "--pressure-tolerance needs --backend cpu; the GPU path uses the projection preset sweeps",
        ));
    }
    if backend.name == "gpu" && max_cycles > 1 {
        return Err(CliError::usage(
            "--pressure-cycles needs --backend cpu; the GPU path uses the projection preset sweeps",
        ));
    }
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    engine.set_pressure_warm_start(warm_start);
    engine.set_pressure_convergence(tolerance, max_cycles);
    let mut params = openember_core::SimParams {
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..openember_core::SimParams::default()
    };
    params.substeps = parsed.number("--substeps").max(1);
    params.adaptive_substeps = false;
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);

    // The GPU solver takes its state from the uploaded volume once, then the
    // capture runs device-only steps like `benchmark --device`.
    let gpu = backend.name == "gpu";
    if gpu {
        engine.step(&mut volume, &params)?;
    } else {
        for _ in 0..warmup {
            engine.step(&mut volume, &params)?;
        }
    }
    if gpu {
        for _ in 0..warmup {
            engine.step_device(&params)?;
        }
    }

    let mut profiler = Profiler::new();
    profiler.set_budget_ms(budget_ms);
    profiler.set_pressure_settings(warm_start, tolerance, max_cycles);
    profiler.start_capture();
    for index in 0..frames {
        let started = Instant::now();
        if gpu {
            engine.step_device(&params)?;
        } else {
            engine.step(&mut volume, &params)?;
        }
        let sim_ms = started.elapsed().as_secs_f32() * 1000.0;
        let mut record = FrameRecord::new(
            u64::from(warmup + index),
            grid.size,
            engine.threads(),
            &backend.device,
            engine.last_substeps(),
        );
        for pass in ProfilePass::ALL {
            record.set(pass, engine.profile_times()[pass.index()]);
        }
        record.total_sim_ms = sim_ms;
        record.total_render_ms = 0.0;
        record.pressure_cycles = engine.pressure_cycles();
        record.pressure_residual = engine.pressure_residual();
        profiler.push_frame(record);
    }
    profiler.stop_capture();
    let report = profiler.report();
    let value =
        serde_json::to_value(&report).map_err(|error| CliError::new("io", error.to_string()))?;
    if let Some(path) = parsed.flag("--export") {
        let text = report.to_json();
        std::fs::write(path, text)
            .map_err(|error| CliError::new("io", format!("{path}: {error}")))?;
    }
    let text = text_report(
        &report,
        &backend.device,
        backend.name,
        res,
        warmup,
        frames,
        parsed.flag("--export"),
    );
    let _ = json!(null);
    Ok(Output { text, value })
}

fn text_report(
    report: &openember_core::ProfileReport,
    device: &str,
    backend: &str,
    res: u32,
    warmup: u32,
    frames: u32,
    export: Option<&str>,
) -> String {
    let mut text = format!(
        "profile {res}^3 {backend} ({device}) | {frames} captured frames after {warmup} warm-up | budget {:.1} ms | steady skips {} frames\n",
        report.budget_ms, report.warmup_skip
    );
    let Some(aggregate) = report.display_aggregate() else {
        text.push_str("no steady frames captured\n");
        return text;
    };
    text.push_str("pass                     min     median    mean     p95      max    over\n");
    for pass in ProfilePass::ALL {
        let summary = aggregate
            .passes
            .get(pass.key())
            .copied()
            .unwrap_or_default();
        text.push_str(&format!(
            "{:<22} {:>7} {:>9} {:>8} {:>8} {:>8}  {}\n",
            pass.label(),
            summary.min_ms,
            summary.median_ms,
            summary.mean_ms,
            summary.p95_ms,
            summary.max_ms,
            if summary.over_budget { "yes" } else { "no" }
        ));
    }
    let total = aggregate.total;
    text.push_str(&format!(
        "total frame            {:>7} {:>9} {:>8} {:>8} {:>8}  {}\n",
        total.min_ms,
        total.median_ms,
        total.mean_ms,
        total.p95_ms,
        total.max_ms,
        if total.over_budget { "yes" } else { "no" }
    ));
    if report.pressure_warm_start || report.pressure_tolerance > 0.0 {
        let last = report.frames.last();
        if let Some(last) = last {
            text.push_str(&format!(
                "pressure: warm_start={} tolerance={} max_cycles={} cycles={} residual={}\n",
                report.pressure_warm_start,
                report.pressure_tolerance,
                report.pressure_max_cycles,
                last.pressure_cycles,
                last.pressure_residual
            ));
        }
    }
    if let Some(path) = export {
        text.push_str(&format!("exported {path}\n"));
    }
    text
}
