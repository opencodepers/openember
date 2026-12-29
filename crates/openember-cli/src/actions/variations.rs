//! `variations plan` and `variations run`: seeded export variation lists and
//! one batch render job through the shared render queue.

use std::path::{Path, PathBuf};
use std::time::Instant;

use openember_graph::{
    Project, VARIATION_PARAMS, VariationAxis, VariationMode, VariationPlan, variation_param,
};
use openember_io::queue::{
    EditLock, JobStatus, QueueFile, QueueFormat, QueueJob, QueueVariation, RunLock, load_queue,
    remove_queue, save_queue,
};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::{Parsed, parse_size};

use super::Output;

/// Reads the plan of a project, or the default plan for a Scene JSON file.
fn plan_for(scene: &Path) -> Result<VariationPlan, CliError> {
    let is_project = scene
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ember"));
    if is_project {
        let project =
            Project::load(scene).map_err(|error| CliError::new("io", error.to_string()))?;
        Ok(project.document.variation_plan.normalized())
    } else {
        // A Scene JSON has no variation plan, so the window defaults apply.
        openember_io::load_scene(scene)
            .map_err(|error| CliError::new("scene", error.to_string()))?;
        Ok(VariationPlan::default())
    }
}

/// Applies `--seed`, `--count` and `--params` to a plan.
fn plan_from(parsed: &Parsed, scene: &Path) -> Result<VariationPlan, CliError> {
    let mut plan = plan_for(scene)?;
    if let Some(text) = parsed.flag("--seed") {
        plan.seed = text
            .parse()
            .map_err(|_| CliError::usage("--seed needs a whole number"))?;
    }
    if let Some(text) = parsed.flag("--count") {
        let count: u32 = text
            .parse()
            .map_err(|_| CliError::usage("--count needs a whole number from 1 to 64"))?;
        if !(1..=64).contains(&count) {
            return Err(CliError::usage("--count must be from 1 to 64"));
        }
        plan.count = count;
    }
    if let Some(text) = parsed.flag("--params") {
        plan.axes = parse_axes(text)?;
    }
    Ok(plan.normalized())
}

/// Parses `key=min:max:step[:range|step], ...` into the enabled axes.
fn parse_axes(text: &str) -> Result<Vec<VariationAxis>, CliError> {
    let mut listed = Vec::new();
    for part in text
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        let (key, rest) = part.split_once('=').ok_or_else(|| {
            CliError::usage(format!(
                "variation axis {part:?} needs key=min:max:step[:range|step]"
            ))
        })?;
        let key = key.trim();
        let param = variation_param(key).ok_or_else(|| {
            let keys: Vec<&str> = VARIATION_PARAMS.iter().map(|p| p.key).collect();
            CliError::usage(format!(
                "unknown variation parameter {key:?}; use one of {}",
                keys.join(", ")
            ))
        })?;
        let fields: Vec<&str> = rest.split(':').map(str::trim).collect();
        if fields.len() < 3 || fields.len() > 4 {
            return Err(CliError::usage(format!(
                "variation axis {key} needs min:max:step[:range|step]"
            )));
        }
        let number = |name: &str, value: &str| -> Result<f32, CliError> {
            let value: f32 = value.parse().map_err(|_| {
                CliError::usage(format!("{key} {name} needs a number, got {value:?}"))
            })?;
            if !value.is_finite() {
                return Err(CliError::usage(format!("{key} {name} must be finite")));
            }
            Ok(value)
        };
        let min = number("min", fields[0])?;
        let max = number("max", fields[1])?;
        let step = number("step", fields[2])?;
        if max < min {
            return Err(CliError::usage(format!("{key}: max must be at least min")));
        }
        if step < 0.0 {
            return Err(CliError::usage(format!("{key}: step must be zero or more")));
        }
        let mode = match fields.get(3) {
            Some(mode) => VariationMode::parse(mode).ok_or_else(|| {
                CliError::usage(format!("{key}: mode must be range or step, got {mode:?}"))
            })?,
            None => VariationMode::Range,
        };
        listed.push(VariationAxis {
            key: param.key.to_string(),
            enabled: true,
            mode,
            min,
            max,
            step,
        });
    }
    if listed.is_empty() {
        return Err(CliError::usage(
            "--params needs at least one key=min:max:step axis",
        ));
    }
    // Every other known axis stays present but off, so normalization does not
    // turn its default on again.
    let mut axes: Vec<VariationAxis> = VARIATION_PARAMS
        .iter()
        .map(|param| {
            let mut axis = VariationAxis::for_param(param);
            axis.enabled = false;
            axis
        })
        .collect();
    for axis in listed {
        if let Some(slot) = axes.iter_mut().find(|slot| slot.key == axis.key) {
            *slot = axis;
        }
    }
    Ok(axes)
}

fn rows_json(plan: &VariationPlan) -> Value {
    json!({
        "seed": plan.seed,
        "count": plan.count,
        "rows": plan.rows(),
    })
}

fn rows_text(plan: &VariationPlan) -> String {
    let mut out = format!("{} variation(s) from seed {}:\n", plan.count, plan.seed);
    for row in plan.rows() {
        let values: Vec<String> = row
            .values
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect();
        out.push_str(&format!(
            "  {} · {} · seed {} · {}\n",
            row.name,
            row.folder,
            row.seed,
            values.join(" ")
        ));
    }
    out.trim_end().to_string()
}

/// Runs `variations plan`.
pub fn plan(parsed: &Parsed) -> Result<Output, CliError> {
    let scene = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("variations plan needs a scene file"))?;
    let scene = PathBuf::from(scene);
    let plan = plan_from(parsed, &scene)?;
    let value = rows_json(&plan);
    if let Some(path) = parsed.flag("--out") {
        let text = serde_json::to_string_pretty(&value)
            .map_err(|error| CliError::new("io", error.to_string()))?;
        std::fs::write(path, format!("{text}\n"))
            .map_err(|error| CliError::io(Path::new(path), error))?;
    }
    let mut value = value;
    value
        .as_object_mut()
        .expect("object")
        .insert("scene".to_string(), json!(scene));
    Ok(Output {
        text: rows_text(&plan),
        value,
    })
}

/// Runs `variations run`: one batch job through the shared render queue.
pub fn run(parsed: &Parsed) -> Result<Output, CliError> {
    let scene_text = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("variations run needs a scene file"))?;
    let scene = PathBuf::from(scene_text);
    if !scene.is_file() {
        return Err(CliError::io(
            &scene,
            std::io::Error::new(std::io::ErrorKind::NotFound, "scene file not found"),
        ));
    }
    let plan = plan_from(parsed, &scene)?;
    let rows = plan.rows();
    let format_text = parsed.flag("--format").unwrap_or("png");
    let format = QueueFormat::parse(format_text).ok_or_else(|| {
        CliError::usage(format!(
            "--format must be png, flipbook, mp4 or animation, got {format_text:?}"
        ))
    })?;
    let resolution = parsed.flag("--resolution").unwrap_or("320x180");
    let (width, height) = parse_size(resolution).ok_or_else(|| {
        CliError::usage(format!(
            "--resolution needs WIDTHxHEIGHT, got {resolution:?}"
        ))
    })?;
    let frames = parsed.number("--frames").max(1);
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("variations"));
    let name = parsed
        .flag("--name")
        .map(str::to_owned)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            scene
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "variations".to_string());
    let variations: Vec<QueueVariation> = rows
        .iter()
        .map(|row| QueueVariation {
            index: row.index,
            name: row.name.clone(),
            folder: row.folder.clone(),
            seed: row.seed,
            values: row.values.clone(),
        })
        .collect();
    let job = QueueJob {
        scene,
        format,
        out,
        name,
        start: 0,
        end: frames - 1,
        width,
        height,
        fps: 30,
        grid_resolution: 0,
        status: JobStatus::Queued,
        variation_seed: Some(plan.seed),
        variations,
        ..QueueJob::default()
    };
    job.validate().map_err(CliError::usage)?;
    let explicit_queue = parsed.flag("--queue").map(PathBuf::from);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let queue_path = explicit_queue.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!(
            "openember-variations-{}-{stamp}.json",
            std::process::id()
        ))
    });
    let edit = EditLock::wait(&queue_path);
    let mut queue = if explicit_queue.is_some() {
        load_queue(&queue_path).map_err(|error| CliError::io(&queue_path, error))?
    } else {
        QueueFile::default()
    };
    let id = queue.add(job.clone()).map_err(CliError::usage)?;
    // Running from the start, so a second worker does not take the job too.
    let lock = RunLock::take(&queue_path, id)
        .map_err(|error| CliError::io(&queue_path, error))?
        .ok_or_else(|| CliError::new("busy", format!("another process runs job {id}")))?;
    if let Some(job) = queue.find_mut(id) {
        job.status = JobStatus::Running;
    }
    save_queue(&queue_path, &queue).map_err(|error| CliError::io(&queue_path, error))?;
    drop(edit);
    let started = Instant::now();
    let mut running = queue.find(id).cloned().unwrap_or(job);
    let result = super::queue::run_job(&queue_path, &mut running);
    let saved = super::queue::save_result(&queue_path, &running);
    drop(lock);
    if explicit_queue.is_none() {
        remove_queue(&queue_path, id);
    }
    let unsaved = saved.err().filter(|_| explicit_queue.is_some());
    let unsaved_note = unsaved.as_ref().map_or_else(String::new, |error| {
        super::queue::unsaved_note(&queue_path, error)
    });
    if let Err(mut error) = result {
        error.message += &unsaved_note;
        return Err(error);
    }
    let batch_folder = running.run_folder();
    if running.status == JobStatus::Cancelled {
        let message = format!(
            "batch #{id} was cancelled before all {} variation(s) were done; the finished files are in {}{unsaved_note}",
            rows.len(),
            batch_folder.display()
        );
        return Err(CliError::new("cancelled", message));
    }
    if let Some(error) = unsaved {
        return Err(CliError::io(&queue_path, error));
    }
    let manifest = batch_folder.join("variations.json");
    let manifest_value: Value = std::fs::read_to_string(&manifest)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null);
    let elapsed_ms = started.elapsed().as_secs_f64() * 1.0e3;
    let text = format!(
        "ran {} variation(s) from seed {} into {} in {elapsed_ms:.0} ms; manifest {}; {} file(s)",
        rows.len(),
        plan.seed,
        batch_folder.display(),
        manifest.display(),
        running.output_files.len()
    );
    Ok(Output {
        text,
        value: json!({
            "scene": running.scene,
            "seed": plan.seed,
            "count": rows.len(),
            "batch": id,
            "folder": batch_folder,
            "manifest": manifest,
            "files": running.output_files,
            "elapsed_ms": elapsed_ms,
            "variations": rows,
            "variation_manifest": manifest_value,
            "queue": explicit_queue,
        }),
    })
}
