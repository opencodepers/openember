//! `run`, `step` and `set`.

use std::path::PathBuf;
use std::time::Instant;

use openember_core::SimParams;
use openember_io::{Scene, SceneRender, density_front, save_scene, write_rgba_png};
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;
use crate::sim;

use super::export::write_sheet;
use super::{Output, backend_text, backend_value, export_error, read_scene};

/// Runs a scene and writes a PNG per frame plus a contact sheet.
pub fn run(parsed: &Parsed) -> Result<Output, CliError> {
    let (mut scene, scene_path) = read_scene(parsed.arg(0))?;
    let mut sim = scene.sim.to_params();
    super::apply_solver_flags(parsed, &mut sim)?;
    scene.sim = openember_io::SceneSim::from(&sim);
    let frames = parsed.number("--frames");
    let size = parsed.number("--size");
    if frames == 0 {
        return Err(CliError::usage("--frames must be at least 1"));
    }
    if size == 0 {
        return Err(CliError::usage("--size must be at least 1"));
    }
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("frames"));
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;

    std::fs::create_dir_all(&out).map_err(|error| CliError::io(&out, error))?;
    let mut tiles = Vec::with_capacity(frames as usize);
    let mut bytes = 0u64;
    let start = Instant::now();
    sim::simulate(&scene, grid, &mut engine, 20, frames, |frame, volume| {
        let rgba = density_front(&grid, volume, size, size).map_err(export_error)?;
        let path = out.join(format!("frame_{frame:04}.png"));
        write_rgba_png(&path, size, size, &rgba).map_err(export_error)?;
        bytes += std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
        tiles.push(rgba);
        Ok(())
    })?;
    let sheet = out.join("sheet.png");
    write_sheet(&sheet, &tiles, size)?;
    let sheet_bytes = std::fs::metadata(&sheet)
        .map(|meta| meta.len())
        .unwrap_or(0);
    let substeps = engine.last_substeps();
    let peak_velocity = engine.last_peak_velocity();
    let cfl = engine.last_cfl();
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;

    let text = format!(
        "ran {frames} frames from {} at {} in {elapsed:.0} ms; {substeps} substeps; peak velocity {peak_velocity:.3} m/s; cfl {cfl:.3}; {bytes} bytes of PNGs and {} bytes of sheet in {}",
        scene_path.display(),
        backend_text(&backend, res),
        sheet_bytes,
        out.display()
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("scene".to_owned(), json!(scene_path));
    fields.insert("frames".to_owned(), json!(frames));
    fields.insert("substeps".to_owned(), json!(substeps));
    fields.insert("peak_velocity".to_owned(), json!(peak_velocity));
    fields.insert("cfl".to_owned(), json!(cfl));
    fields.insert("out".to_owned(), json!(out));
    fields.insert("frame_bytes".to_owned(), json!(bytes));
    fields.insert("sheet".to_owned(), json!(sheet));
    fields.insert("sheet_bytes".to_owned(), json!(sheet_bytes));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert(
        "solver".to_owned(),
        json!({
            "projection": openember_core::ProjectionPreset::from_settings(scene.sim.pressure_iterations, scene.sim.projection_relax).map(|preset| preset.key()),
            "pressure_iterations": scene.sim.pressure_iterations,
            "projection_relax": scene.sim.projection_relax,
            "advection": openember_core::AdvectionScheme::from_flags(scene.sim.mac_cormack, scene.sim.rk4).key(),
            "mac_cormack": scene.sim.mac_cormack,
            "subgrid_strength": scene.sim.subgrid_strength,
            "subgrid_scale": scene.sim.subgrid_scale,
            "subgrid_octaves": scene.sim.subgrid_octaves,
            "adaptive_substeps": scene.sim.adaptive_substeps,
            "substeps": substeps,
            "peak_velocity": peak_velocity,
            "cfl": scene.sim.cfl,
            "max_substeps": scene.sim.max_substeps,
            "substeps_used": substeps,
            "reached_cfl": cfl,
            "turbulence_frequency": scene.sim.turbulence_frequency,
            "turbulence_octaves": scene.sim.turbulence_octaves,
            "turbulence_time_scale": scene.sim.turbulence_time_scale,
        }),
    );
    Ok(Output { text, value })
}

/// Steps the solver and reports the volume summary.
pub fn step(parsed: &Parsed) -> Result<Output, CliError> {
    let (mut scene, _) = match parsed.arg(0) {
        Some(path) => read_scene(Some(path))?,
        None => (
            Scene::new("plume", &SimParams::default(), SceneRender::default()),
            PathBuf::new(),
        ),
    };
    let mut sim = scene.sim.to_params();
    super::apply_solver_flags(parsed, &mut sim)?;
    scene.sim = openember_io::SceneSim::from(&sim);
    let steps = parsed.number("--steps");
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    let start = Instant::now();
    let mut last = None;
    sim::simulate(&scene, grid, &mut engine, 0, steps, |_, volume| {
        last = Some(volume.clone());
        Ok(())
    })?;
    let volume = last.unwrap_or_else(|| sim::empty(grid));
    let summary = sim::summary(&volume);
    let substeps = engine.last_substeps();
    let peak_velocity = engine.last_peak_velocity();
    let cfl = engine.last_cfl();
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
    let text = format!(
        "stepped {steps} times at {} in {elapsed:.0} ms; {substeps} substeps; peak velocity {peak_velocity:.3} m/s; cfl {cfl:.3}; density max {:.3}, mean {:.3}, nonzero {}, temperature max {:.3}",
        backend_text(&backend, res),
        summary.density_max,
        summary.density_mean,
        summary.nonzero,
        summary.temperature_max
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("steps".to_owned(), json!(steps));
    fields.insert("substeps".to_owned(), json!(substeps));
    fields.insert("peak_velocity".to_owned(), json!(peak_velocity));
    fields.insert("cfl".to_owned(), json!(cfl));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert(
        "volume".to_owned(),
        json!({
            "cells": summary.cells,
            "nonzero": summary.nonzero,
            "density_max": summary.density_max,
            "density_min": summary.density_min,
            "density_mean": summary.density_mean,
            "temperature_max": summary.temperature_max,
        }),
    );
    Ok(Output { text, value })
}

/// Applies `key=value` pairs to a scene file.
pub fn set(parsed: &Parsed) -> Result<Output, CliError> {
    let (mut scene, path) = read_scene(parsed.arg(0))?;
    let assignments: Vec<&str> = parsed.args.iter().skip(1).map(String::as_str).collect();
    let mut applied = Vec::new();
    for assignment in assignments {
        let (key, value) = assignment
            .split_once('=')
            .ok_or_else(|| CliError::usage(format!("{assignment:?} is not key=value")))?;
        apply(&mut scene, key.trim(), value.trim())?;
        applied.push(key.trim().to_owned());
    }
    validate(&scene)?;
    save_scene(&path, &scene).map_err(export_error)?;
    let text = format!(
        "set {} on {} and saved it",
        applied.join(", "),
        path.display()
    );
    Ok(Output {
        text,
        value: json!({
            "path": path,
            "set": applied,
            "preset": scene.preset,
        }),
    })
}

/// Sets one field by name.
fn apply(scene: &mut Scene, key: &str, value: &str) -> Result<(), CliError> {
    match key {
        "dt" => scene.sim.dt = parse_f32(key, value)?,
        "substeps" => scene.sim.substeps = parse_u32(key, value)?,
        "adaptive_substeps" => scene.sim.adaptive_substeps = parse_bool(key, value)?,
        "cfl" => scene.sim.cfl = parse_f32(key, value)?.clamp(0.01, 2.0),
        "max_substeps" => scene.sim.max_substeps = parse_u32(key, value)?.clamp(1, 64),
        "turbulence_frequency" => {
            scene.sim.turbulence_frequency = parse_f32(key, value)?.clamp(0.01, 4.0);
        }
        "turbulence_octaves" => {
            scene.sim.turbulence_octaves = parse_u32(key, value)?.clamp(1, 4);
        }
        "turbulence_time_scale" => {
            scene.sim.turbulence_time_scale = parse_f32(key, value)?.clamp(0.0, 100.0);
        }
        "buoyancy" => scene.sim.buoyancy = parse_f32(key, value)?,
        "vorticity" => scene.sim.vorticity = parse_f32(key, value)?,
        "cooling" => scene.sim.cooling = parse_f32(key, value)?,
        "ambient_temperature" => scene.sim.ambient_temperature = parse_f32(key, value)?,
        "density_dissipation" => scene.sim.density_dissipation = parse_f32(key, value)?,
        "gravity" => scene.sim.gravity = parse_vec3(key, value)?,
        "wind" => scene.sim.wind = parse_vec3(key, value)?,
        "ignition_temperature" => scene.sim.ignition_temperature = parse_f32(key, value)?,
        "turbulence" => scene.sim.turbulence = parse_f32(key, value)?,
        "velocity_damping" => scene.sim.velocity_damping = parse_f32(key, value)?,
        "pressure_iterations" => {
            scene.sim.pressure_iterations =
                openember_core::clamp_pressure_iterations(parse_u32(key, value)?);
        }
        "mac_cormack" => scene.sim.mac_cormack = parse_bool(key, value)?,
        "rk4" => scene.sim.rk4 = parse_bool(key, value)?,
        "advection" => {
            let scheme = openember_core::AdvectionScheme::parse(value).ok_or_else(|| {
                CliError::usage(format!(
                    "{key} needs semi-lagrangian, mac-cormack or rk4, got {value:?}"
                ))
            })?;
            scene.sim.mac_cormack = scheme.mac_cormack();
            scene.sim.rk4 = scheme.rk4();
        }
        "subgrid_octaves" => {
            scene.sim.subgrid_octaves = parse_u32(key, value)?.clamp(1, 4);
        }
        "projection" | "projection_preset" => {
            let preset = openember_core::ProjectionPreset::parse(value).ok_or_else(|| {
                CliError::usage(format!(
                    "{key} needs fast, balanced or quality, got {value:?}"
                ))
            })?;
            scene.sim.pressure_iterations = preset.iterations();
            scene.sim.projection_relax = preset.relax();
        }
        "turbulence_seed" => scene.sim.turbulence_seed = parse_u32(key, value)?,
        "projection_relax" => scene.sim.projection_relax = parse_f32(key, value)?,
        "subgrid_strength" => {
            scene.sim.subgrid_strength = parse_f32(key, value)?.clamp(0.0, 2.0);
        }
        "subgrid_scale" => {
            scene.sim.subgrid_scale = parse_f32(key, value)?.clamp(0.1, 4.0);
        }
        "exposure" => scene.render.exposure = parse_f32(key, value)?,
        "smoke_sigma" => scene.render.smoke_sigma = parse_f32(key, value)?,
        "emission" => scene.render.emission = parse_f32(key, value)?,
        "fire_threshold" => scene.render.fire_threshold = parse_f32(key, value)?,
        "zoom" => scene.render.zoom = parse_f32(key, value)?,
        _ => {
            return Err(CliError::usage(format!(
                "unknown field {key:?}; run openember-cli params"
            )));
        }
    }
    Ok(())
}

fn parse_f32(key: &str, value: &str) -> Result<f32, CliError> {
    let number: f32 = value
        .parse()
        .map_err(|_| CliError::usage(format!("{key} needs a number, got {value:?}")))?;
    if !number.is_finite() {
        return Err(CliError::usage(format!("{key} must be finite")));
    }
    Ok(number)
}

fn parse_u32(key: &str, value: &str) -> Result<u32, CliError> {
    value
        .parse()
        .map_err(|_| CliError::usage(format!("{key} needs a whole number, got {value:?}")))
}

fn parse_bool(key: &str, value: &str) -> Result<bool, CliError> {
    match value {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err(CliError::usage(format!(
            "{key} needs true or false, got {value:?}"
        ))),
    }
}

fn parse_vec3(key: &str, value: &str) -> Result<[f32; 3], CliError> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != 3 {
        return Err(CliError::usage(format!("{key} needs x,y,z, got {value:?}")));
    }
    Ok([
        parse_f32(key, parts[0])?,
        parse_f32(key, parts[1])?,
        parse_f32(key, parts[2])?,
    ])
}

fn validate(scene: &Scene) -> Result<(), CliError> {
    if scene.sim.dt <= 0.0 {
        return Err(CliError::usage("dt must be above zero"));
    }
    if scene.sim.substeps == 0 {
        return Err(CliError::usage("substeps must be at least 1"));
    }
    if !(scene.sim.cfl.is_finite() && (0.01..=2.0).contains(&scene.sim.cfl)) {
        return Err(CliError::usage("cfl must be 0.01 to 2"));
    }
    if scene.sim.max_substeps > 64 {
        return Err(CliError::usage("max_substeps must be 1 to 64"));
    }
    if scene.sim.pressure_iterations == 0 {
        return Err(CliError::usage("pressure_iterations must be at least 1"));
    }
    if !(0.1..=1.0).contains(&scene.sim.projection_relax) {
        return Err(CliError::usage("projection_relax must be 0.1 to 1"));
    }
    if scene.sim.subgrid_strength < 0.0 || !scene.sim.subgrid_strength.is_finite() {
        return Err(CliError::usage(
            "subgrid_strength must be a finite number of zero or more",
        ));
    }
    if !(scene.sim.subgrid_scale.is_finite() && scene.sim.subgrid_scale > 0.0) {
        return Err(CliError::usage(
            "subgrid_scale must be a finite number above 0",
        ));
    }
    Ok(())
}
