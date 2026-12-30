//! `queue add|list|start|status|cancel`: the headless render queue.
//!
//! Jobs live in one small JSON file shared with the desktop panel. Scene JSON
//! jobs run through the exporter directly; `.ember` projects render their look
//! frames through the headless `render` path and then go through the same
//! exporter, so PNG sequences, PNG flipbooks and MP4 files all get a manifest.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Instant;

use openember_core::SimParams;
use openember_io::export::{ExportFailure, ExportSettings, Frame, FrameSource, Progress, export};
use openember_io::queue::{
    EditLock, JobStatus, QueueFile, QueueFormat, QueueJob, RunLock, cancel_requested,
    clear_cancel_marker, default_queue_path, load_queue, remove_queue, request_cancel, save_queue,
    variation_frames, write_variation_manifest,
};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::{Parsed, parse_size};
use crate::sim;

use super::Output;

/// The queue file named by `--queue`, else the shared default.
fn queue_path(parsed: &Parsed) -> PathBuf {
    parsed
        .flag("--queue")
        .map(PathBuf::from)
        .unwrap_or_else(default_queue_path)
}

fn read_queue(parsed: &Parsed) -> Result<(PathBuf, QueueFile), CliError> {
    let path = queue_path(parsed);
    let queue = load_queue(&path).map_err(|error| CliError::io(&path, error))?;
    Ok((path, queue))
}

fn write_queue(path: &Path, queue: &QueueFile) -> Result<(), CliError> {
    save_queue(path, queue).map_err(|error| CliError::io(path, error))
}

/// Puts the final state of a job in the queue file. An error when the job is
/// no longer there: it is not put back, as someone took it out.
pub(crate) fn save_result(path: &Path, job: &QueueJob) -> std::io::Result<()> {
    let _edit = EditLock::wait(path);
    let mut latest = load_queue(path)?;
    let slot = latest.find_mut(job.id).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("job {} is no longer in it", job.id),
        )
    })?;
    *slot = job.clone();
    save_queue(path, &latest)
}

/// What to add to the message of a job whose [`save_result`] failed.
pub(crate) fn unsaved_note(path: &Path, error: &std::io::Error) -> String {
    // Without its result, the file offers the job to the next `queue start`.
    let again = match error.kind() {
        std::io::ErrorKind::NotFound => "",
        _ => ", so `queue start` may run it again",
    };
    format!("; {} was not updated ({error}){again}", path.display())
}

fn job_json(job: &QueueJob) -> Value {
    serde_json::to_value(job).unwrap_or(Value::Null)
}

fn counts_json(queue: &QueueFile) -> Value {
    let [queued, running, paused, done, failed, cancelled] = queue.counts();
    json!({
        "total": queue.jobs.len(),
        "queued": queued,
        "running": running,
        "paused": paused,
        "done": done,
        "failed": failed,
        "cancelled": cancelled,
    })
}

fn job_line(job: &QueueJob) -> String {
    let progress = if job.frames_total > 0 {
        format!("{}/{} frames", job.frames_done, job.frames_total)
    } else {
        "0 frames".to_string()
    };
    let mut line = format!(
        "#{} {} · {} · {} · [{}] · {} · {:.0}s",
        job.id,
        job.name,
        job.format.label(),
        job.scene.display(),
        job.status.label(),
        progress,
        job.elapsed_ms as f64 / 1000.0
    );
    if let Some(frame) = job.current_frame
        && job.status == JobStatus::Running
    {
        line.push_str(&format!(" · frame {frame}"));
    }
    if let Some(failed) = job.failed_frame {
        line.push_str(&format!(" · failed at frame {failed}"));
    }
    if let Some(error) = &job.error
        && job.status == JobStatus::Failed
    {
        line.push_str(&format!(" · {error}"));
    }
    line
}

/// Runs `queue add`.
pub fn add(parsed: &Parsed) -> Result<Output, CliError> {
    let _edit = EditLock::wait(&queue_path(parsed));
    let (path, mut queue) = read_queue(parsed)?;
    let scene_text = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("queue add needs <scene>"))?;
    if !Path::new(scene_text).is_file() {
        return Err(CliError::io(
            Path::new(scene_text),
            std::io::Error::new(std::io::ErrorKind::NotFound, "scene file not found"),
        ));
    }
    let format_text = parsed.flag("--format").unwrap_or("png");
    let format = QueueFormat::parse(format_text).ok_or_else(|| {
        CliError::usage(format!(
            "unknown --format {format_text:?}; use png, flipbook or mp4"
        ))
    })?;
    let resolution = parsed.flag("--resolution").unwrap_or("320x180");
    let (width, height) = parse_size(resolution).ok_or_else(|| {
        CliError::usage(format!(
            "--resolution needs WIDTHxHEIGHT, not {resolution:?}"
        ))
    })?;
    let scene = PathBuf::from(scene_text);
    let name = parsed
        .flag("--name")
        .map(str::to_owned)
        .or_else(|| {
            scene
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "job".to_string());
    let job = QueueJob {
        scene,
        format,
        out: PathBuf::from(parsed.flag("--out").unwrap_or("queue_out")),
        name,
        start: parsed.number("--start"),
        end: parsed.number("--end"),
        width,
        height,
        fps: parsed.number("--fps"),
        grid_resolution: parsed.number("--res"),
        status: JobStatus::Queued,
        ..QueueJob::default()
    };
    let id = queue.add(job).map_err(CliError::usage)?;
    write_queue(&path, &queue)?;
    let job = queue.find(id).expect("added job");
    let text = format!(
        "added job {}\nqueue file: {}",
        job_line(job),
        path.display()
    );
    Ok(Output {
        text,
        value: json!({
            "queue": path,
            "job": job_json(job),
            "jobs": queue.jobs.iter().map(job_json).collect::<Vec<_>>(),
            "counts": counts_json(&queue),
        }),
    })
}

/// Runs `queue list`.
pub fn list(parsed: &Parsed) -> Result<Output, CliError> {
    let (path, queue) = read_queue(parsed)?;
    let text = if queue.jobs.is_empty() {
        format!("the queue is empty: {}", path.display())
    } else {
        let mut lines = queue.jobs.iter().map(job_line).collect::<Vec<_>>();
        lines.push(format!("queue file: {}", path.display()));
        lines.join("\n")
    };
    Ok(Output {
        text,
        value: json!({
            "queue": path,
            "jobs": queue.jobs.iter().map(job_json).collect::<Vec<_>>(),
            "counts": counts_json(&queue),
        }),
    })
}

/// Runs `queue status`.
pub fn status(parsed: &Parsed) -> Result<Output, CliError> {
    let (path, queue) = read_queue(parsed)?;
    let id = parsed
        .flag("--id")
        .and_then(|text| text.parse::<u64>().ok());
    let jobs: Vec<&QueueJob> =
        match id {
            Some(id) => vec![queue.find(id).ok_or_else(|| {
                CliError::new("not_found", format!("job {id} is not in the queue"))
            })?],
            None => queue.jobs.iter().collect(),
        };
    let text = if jobs.is_empty() {
        format!("the queue is empty: {}", path.display())
    } else {
        jobs.iter()
            .map(|job| job_line(job))
            .collect::<Vec<_>>()
            .join("\n")
    };
    Ok(Output {
        text,
        value: json!({
            "queue": path,
            "jobs": jobs.iter().map(|job| job_json(job)).collect::<Vec<_>>(),
            "counts": counts_json(&queue),
        }),
    })
}

/// Runs `queue cancel`.
pub fn cancel(parsed: &Parsed) -> Result<Output, CliError> {
    let _edit = EditLock::wait(&queue_path(parsed));
    let (path, mut queue) = read_queue(parsed)?;
    let id = parsed
        .flag("--id")
        .and_then(|text| text.parse::<u64>().ok());
    if let Some(id) = id
        && queue.find(id).is_none()
    {
        return Err(CliError::new(
            "not_found",
            format!("job {id} is not in the queue"),
        ));
    }
    let mut cancelled = Vec::new();
    let mut requested = Vec::new();
    for job in &mut queue.jobs {
        if id.is_some_and(|wanted| wanted != job.id) || !job.is_open() {
            continue;
        }
        cancelled.push(job.id);
        // Any open job may have a worker: one that the app paused has, and one
        // that is just starting still reads as queued.
        if request_cancel(&path, job.id).map_err(|error| CliError::io(&path, error))? {
            requested.push(job.id);
            continue;
        }
        job.status = JobStatus::Cancelled;
        job.error = Some("cancelled".to_string());
        job.remaining_ms = None;
    }
    write_queue(&path, &queue)?;
    let text = if cancelled.is_empty() {
        format!("nothing to cancel in {}", path.display())
    } else {
        let mut parts = Vec::new();
        for id in &cancelled {
            if requested.contains(id) {
                parts.push(format!("job #{id}: cancel requested"));
            } else {
                parts.push(format!("job #{id}: cancelled"));
            }
        }
        parts.join("\n")
    };
    Ok(Output {
        text,
        value: json!({
            "queue": path,
            "cancelled": cancelled,
            "requested": requested,
            "jobs": queue.jobs.iter().map(job_json).collect::<Vec<_>>(),
            "counts": counts_json(&queue),
        }),
    })
}

/// Runs `render animation <job>`: an animated job from a JSON file.
///
/// The job uses the shared queue runner, so an `.ember` project renders its
/// keyed frames with the headless GPU renderer and the result is one PNG per
/// frame plus an MP4 when ffmpeg is available. Without ffmpeg the PNG
/// sequence is still written and the MP4 is skipped cleanly.
pub fn render_animation(parsed: &Parsed) -> Result<Output, CliError> {
    let raw = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("render animation needs a job JSON file"))?;
    let job_path = PathBuf::from(raw);
    let job_dir = job_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let text =
        std::fs::read_to_string(&job_path).map_err(|error| CliError::io(&job_path, error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        CliError::new(
            "job",
            format!("invalid animation job JSON {}: {error}", job_path.display()),
        )
    })?;
    let object = value.as_object().ok_or_else(|| {
        CliError::new(
            "job",
            format!("animation job {} is not a JSON object", job_path.display()),
        )
    })?;
    let resolve = |text: &str| {
        let path = PathBuf::from(text);
        if path.is_absolute() {
            path
        } else {
            job_dir.join(path)
        }
    };
    let project = parsed
        .flag("--project")
        .map(str::to_owned)
        .or_else(|| {
            object
                .get("project")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .ok_or_else(|| {
            CliError::new(
                "job",
                "animation job needs a project path (or pass --project)",
            )
        })?;
    let scene = resolve(&project);
    if !scene.is_file() {
        return Err(CliError::io(
            &scene,
            std::io::Error::new(std::io::ErrorKind::NotFound, "project file not found"),
        ));
    }
    let out = parsed
        .flag("--out")
        .map(str::to_owned)
        .or_else(|| object.get("out").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| "queue_out".to_string());
    let name = object
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            scene
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "animation".to_string());
    let number = |key: &str, default: u32| {
        object
            .get(key)
            .and_then(Value::as_u64)
            .map(|value| value as u32)
            .unwrap_or(default)
    };
    let start = number("start", 0);
    let end = number("end", 23);
    let fps = parsed
        .flag("--fps")
        .and_then(|text| text.parse::<u32>().ok())
        .unwrap_or_else(|| number("fps", 30));
    let (mut width, mut height) = (number("width", 320), number("height", 180));
    let resolution_text = parsed.flag("--resolution").map(str::to_owned).or_else(|| {
        object
            .get("resolution")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if let Some(text) = resolution_text {
        let (w, h) = parse_size(&text).ok_or_else(|| {
            CliError::usage(format!("resolution needs WIDTHxHEIGHT, got {text:?}"))
        })?;
        width = w;
        height = h;
    } else if let Some(values) = object.get("resolution").and_then(Value::as_array)
        && values.len() == 2
        && let (Some(w), Some(h)) = (values[0].as_u64(), values[1].as_u64())
    {
        width = w as u32;
        height = h as u32;
    }
    let job = QueueJob {
        scene,
        format: QueueFormat::Animation,
        out: resolve(&out),
        name,
        start,
        end,
        width,
        height,
        fps,
        status: JobStatus::Queued,
        ..QueueJob::default()
    };
    job.validate().map_err(CliError::usage)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let queue_path = std::env::temp_dir().join(format!(
        "openember-animation-{}-{stamp}.json",
        std::process::id()
    ));
    let mut queue = QueueFile::default();
    let id = queue.add(job.clone()).map_err(CliError::usage)?;
    if let Err(error) = save_queue(&queue_path, &queue) {
        let _ = std::fs::remove_file(&queue_path);
        return Err(CliError::io(&queue_path, error));
    }
    let mut running = queue.find(id).cloned().unwrap_or(job);
    let result = run_job(&queue_path, &mut running);
    remove_queue(&queue_path, id);
    result?;
    let mp4 = running
        .output_files
        .iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "mp4"))
        .cloned();
    let skipped = running.status == JobStatus::Done && mp4.is_none();
    let text = format!(
        "rendered {} frame(s) of {} to {} in {:.1}s; {} file(s){}; {}",
        running.frame_count(),
        running.scene.display(),
        running.run_folder().display(),
        running.elapsed_ms as f64 / 1000.0,
        running.output_files.len(),
        if skipped {
            "; MP4 skipped (ffmpeg not found)"
        } else {
            ""
        },
        if mp4.is_some() {
            "MP4 written"
        } else {
            "PNG sequence only"
        }
    );
    Ok(Output {
        text,
        value: json!({
            "job": job_json(&running),
            "out": running.run_folder(),
            "frames": {
                "start": running.start,
                "end": running.end,
                "count": running.frame_count(),
                "width": running.width,
                "height": running.height,
                "fps": running.fps,
            },
            "files": running.output_files,
            "mp4": mp4,
            "mp4_skipped": skipped,
            "ffmpeg": openember_io::export::mp4::available(),
        }),
    })
}

/// Runs `queue start`.
pub fn start(parsed: &Parsed) -> Result<Output, CliError> {
    let (path, queue) = read_queue(parsed)?;
    let wanted = parsed
        .flag("--id")
        .and_then(|text| text.parse::<u64>().ok());
    if let Some(id) = wanted
        && queue.find(id).is_none()
    {
        return Err(CliError::new(
            "not_found",
            format!("job {id} is not in the queue"),
        ));
    }
    let ids: Vec<u64> = queue
        .jobs
        .iter()
        .filter(|job| {
            wanted.is_none_or(|id| id == job.id)
                && matches!(job.status, JobStatus::Queued | JobStatus::Paused)
        })
        .map(|job| job.id)
        .collect();
    let mut ran: Vec<u64> = Vec::new();
    let mut first_failure: Option<CliError> = None;
    for id in &ids {
        // Held until the final state is in the file, so a reader never takes
        // the job for one that was left behind.
        let Some(_lock) = RunLock::take(&path, *id).map_err(|error| CliError::io(&path, error))?
        else {
            continue;
        };
        let edit = EditLock::wait(&path);
        // Read after the lock, so a job that another process cancelled or
        // finished is seen. Running can only mean that its worker crashed.
        let mut latest = load_queue(&path).map_err(|error| CliError::io(&path, error))?;
        if !latest.find(*id).is_some_and(|job| job.is_open()) {
            continue;
        }
        ran.push(*id);
        if let Some(job) = latest.find_mut(*id) {
            job.status = JobStatus::Running;
            job.frames_total = job.frame_count();
            job.frames_done = 0;
            job.current_frame = None;
            job.failed_frame = None;
            job.error = None;
            job.elapsed_ms = 0;
            job.remaining_ms = None;
            job.output_files.clear();
        }
        write_queue(&path, &latest)?;
        drop(edit);
        let mut job = latest
            .find(*id)
            .cloned()
            .ok_or_else(|| CliError::new("not_found", format!("job {id} is not in the queue")))?;
        let result = run_job(&path, &mut job);
        let unsaved = save_result(&path, &job).err();
        // A job that was taken out does not stop the others. A file that
        // cannot be used does.
        let stop = unsaved
            .as_ref()
            .is_some_and(|error| error.kind() != std::io::ErrorKind::NotFound);
        let failure = match (result, unsaved) {
            (Err(failed), Some(error)) => Some(CliError::new(
                "job_failed",
                failed.message + &unsaved_note(&path, &error),
            )),
            (Err(failed), None) => Some(CliError::new("job_failed", failed.message)),
            (Ok(()), Some(error)) => Some(CliError::io(&path, error)),
            (Ok(()), None) => None,
        };
        if stop && let Some(error) = failure {
            return Err(error);
        }
        first_failure = first_failure.or(failure);
    }
    let queue = load_queue(&path).map_err(|error| CliError::io(&path, error))?;
    let text = if ran.is_empty() {
        format!("no queued jobs to run in {}", path.display())
    } else {
        let mut lines = queue
            .jobs
            .iter()
            .filter(|job| ran.contains(&job.id))
            .map(job_line)
            .collect::<Vec<_>>();
        lines.push(format!("queue file: {}", path.display()));
        lines.join("\n")
    };
    if let Some(error) = first_failure {
        return Err(error);
    }
    Ok(Output {
        text,
        value: json!({
            "queue": path,
            "ran": ran,
            "jobs": queue.jobs.iter().map(job_json).collect::<Vec<_>>(),
            "counts": counts_json(&queue),
        }),
    })
}

/// Runs one job synchronously and fills in its final status and progress. The
/// caller holds the [`RunLock`] when other processes know the queue file.
pub(crate) fn run_job(queue_path: &Path, job: &mut QueueJob) -> Result<(), CliError> {
    let started = Instant::now();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop_watch = Arc::new(AtomicBool::new(false));
    let watcher = {
        let queue_path = queue_path.to_path_buf();
        let cancel = Arc::clone(&cancel);
        let stop_watch = Arc::clone(&stop_watch);
        let id = job.id;
        std::thread::spawn(move || {
            while !stop_watch.load(Ordering::Relaxed) {
                if cancel_requested(&queue_path, id) {
                    cancel.store(true, Ordering::Relaxed);
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        })
    };
    let settings = job.export_settings();
    if settings.format == openember_io::export::Format::Mp4
        && !openember_io::export::mp4::available()
    {
        stop_watch.store(true, Ordering::Relaxed);
        let _ = watcher.join();
        return finish_failure(
            queue_path,
            job,
            started,
            openember_io::export::mp4::MISSING.to_string(),
        );
    }
    let current_frame = Arc::new(AtomicU32::new(job.start));
    let is_ember = job
        .scene
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ember"));
    let progress_frame = Arc::clone(&current_frame);

    let outcome = if job.is_variation_batch() {
        run_variation_batch(
            queue_path,
            job,
            &progress_frame,
            &cancel,
            &settings,
            started,
        )
    } else if is_ember {
        let mut source = match EmberFrames::prepare(job, &progress_frame) {
            Ok(source) => source,
            Err(message) => {
                stop_watch.store(true, Ordering::Relaxed);
                let _ = watcher.join();
                return finish_failure(queue_path, job, started, message);
            }
        };
        let mut progress_cb = |progress: Progress| {
            record_progress(queue_path, job, progress);
        };
        export(&settings, &mut source, &cancel, &mut progress_cb)
    } else {
        let mut source = match SceneFrames::new(job, &progress_frame) {
            Ok(source) => source,
            Err(message) => {
                stop_watch.store(true, Ordering::Relaxed);
                let _ = watcher.join();
                return finish_failure(queue_path, job, started, message);
            }
        };
        let mut progress_cb = |progress: Progress| {
            record_progress(queue_path, job, progress);
        };
        export(&settings, &mut source, &cancel, &mut progress_cb)
    };
    stop_watch.store(true, Ordering::Relaxed);
    let _ = watcher.join();
    clear_cancel_marker(queue_path, job.id);
    let elapsed_ms = started.elapsed().as_millis() as u64;
    match outcome {
        Ok(outcome) => {
            job.elapsed_ms = elapsed_ms;
            job.remaining_ms = Some(0);
            job.output_files = outcome.files.clone();
            if !job.output_files.contains(&outcome.manifest) {
                job.output_files.push(outcome.manifest.clone());
            }
            if outcome.cancelled {
                job.status = JobStatus::Cancelled;
                job.error = Some("cancelled".to_string());
            } else {
                job.status = JobStatus::Done;
                job.frames_done = job.frames_total;
                job.current_frame = Some(job.end);
                job.error = None;
            }
            Ok(())
        }
        Err(error) => {
            let frame = current_frame.load(Ordering::Relaxed);
            finish_failure_with_frame(queue_path, job, started, frame, error.to_string())
        }
    }
}

/// Applies the varied solver and look values to one Scene JSON.
fn apply_scene_values(
    scene: &mut openember_io::Scene,
    values: &std::collections::BTreeMap<String, f32>,
) {
    for (key, value) in values {
        if !value.is_finite() {
            continue;
        }
        match key.as_str() {
            "pressure_iterations" => {
                scene.sim.pressure_iterations = value.round().clamp(1.0, 128.0) as u32
            }
            "projection_relax" => scene.sim.projection_relax = value.clamp(0.1, 1.0),
            "mac_cormack" => scene.sim.mac_cormack = *value >= 0.5,
            "subgrid_strength" => scene.sim.subgrid_strength = value.clamp(0.0, 2.0),
            "subgrid_scale" => scene.sim.subgrid_scale = value.clamp(0.1, 16.0),
            "buoyancy" => scene.sim.buoyancy = *value,
            "vorticity" => scene.sim.vorticity = *value,
            "turbulence" => scene.sim.turbulence = *value,
            "fuel" => scene.sim.buoyancy *= *value,
            "colour" => scene.render.fire_threshold = 0.4 + value.clamp(0.0, 1.0) * 2.0,
            _ => {}
        }
    }
}

/// Runs every row of a variation batch into its own subfolder and writes the
/// batch manifest.
fn run_variation_batch(
    queue_path: &Path,
    job: &QueueJob,
    current: &Arc<AtomicU32>,
    cancel: &Arc<AtomicBool>,
    _settings: &ExportSettings,
    started: Instant,
) -> Result<openember_io::export::Outcome, ExportFailure> {
    let batch_folder = job.run_folder();
    std::fs::create_dir_all(&batch_folder).map_err(|source| ExportFailure::Write {
        path: batch_folder.clone(),
        source,
    })?;
    let is_ember = job
        .scene
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ember"));
    let fallback = job.variation_fallback_frames();
    let total: u32 = job
        .variations
        .iter()
        .map(|row| variation_frames(row, fallback))
        .sum();
    let mut done_total = 0u32;
    let mut resumed_total = 0u32;
    let mut all_files: Vec<PathBuf> = Vec::new();
    let mut written: Vec<Vec<PathBuf>> = Vec::new();
    for row in &job.variations {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let frames = variation_frames(row, fallback);
        let mut subjob = job.clone();
        subjob.start = 0;
        subjob.end = frames - 1;
        subjob.name = row.folder.clone();
        subjob.variation_seed = None;
        subjob.variations.clear();
        if let Some(cells) = row.values.get("resolution") {
            let cells = cells.round() as u32;
            if matches!(cells, 32 | 48 | 64 | 96 | 128 | 256) {
                subjob.grid_resolution = cells;
            }
        }
        let mut row_settings = subjob.export_settings();
        row_settings.folder = batch_folder.clone();
        row_settings.name = row.folder.clone();
        current.store(row.index, Ordering::Relaxed);
        let offset = done_total;
        let mut progress_cb = |progress: Progress| {
            let done = (offset + progress.done).min(total);
            update_batch_progress(
                queue_path,
                job.id,
                done,
                total,
                row.index,
                started.elapsed(),
            );
        };
        let outcome = if is_ember {
            let project = openember_graph::Project::load(&job.scene)
                .map_err(|error| ExportFailure::Frames(format!("cannot open project: {error}")))?;
            let graph_row = openember_graph::VariationRow {
                index: row.index,
                name: row.name.clone(),
                folder: row.folder.clone(),
                seed: row.seed,
                values: row.values.clone(),
            };
            let mut patched = project;
            patched.document = graph_row.apply(&patched.document);
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let temp = std::env::temp_dir().join(format!(
                "openember-batch-{}-{}-{stamp}.ember",
                std::process::id(),
                row.index
            ));
            patched.save(&temp).map_err(|error| {
                ExportFailure::Frames(format!("cannot write temp project: {error}"))
            })?;
            subjob.scene = temp.clone();
            let result = (|| {
                let mut source =
                    EmberFrames::prepare(&subjob, current).map_err(ExportFailure::Frames)?;
                export(&row_settings, &mut source, cancel, &mut progress_cb)
            })();
            let _ = std::fs::remove_file(&temp);
            result
        } else {
            let mut scene = openember_io::load_scene(&job.scene)
                .map_err(|error| ExportFailure::Frames(format!("cannot read scene: {error}")))?;
            apply_scene_values(&mut scene, &row.values);
            let mut source =
                SceneFrames::from_scene(scene, &subjob, current).map_err(ExportFailure::Frames)?;
            export(&row_settings, &mut source, cancel, &mut progress_cb)
        }?;
        if outcome.cancelled || cancel.load(Ordering::Relaxed) {
            let mut files = outcome.files;
            files.push(outcome.manifest);
            written.push(files);
            break;
        }
        done_total += frames;
        resumed_total += outcome.resumed;
        let mut files = outcome.files;
        files.push(outcome.manifest);
        all_files.extend(files.iter().cloned());
        written.push(files);
    }
    let seed = job.variation_seed.unwrap_or(0);
    let (manifest_path, manifest) =
        write_variation_manifest(&batch_folder, seed, &job.variations, &written)
            .map_err(ExportFailure::Frames)?;
    all_files.push(manifest_path.clone());
    let bytes = all_files
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok())
        .map(|meta| meta.len())
        .sum();
    let _ = manifest;
    Ok(openember_io::export::Outcome {
        resumed: resumed_total,
        folder: batch_folder,
        files: all_files,
        manifest: manifest_path,
        cancelled: cancel.load(Ordering::Relaxed),
        elapsed: started.elapsed(),
        bytes,
        mp4_skipped: false,
    })
}

fn update_batch_progress(
    queue_path: &Path,
    id: u64,
    done: u32,
    total: u32,
    current: u32,
    elapsed: std::time::Duration,
) {
    let _edit = EditLock::wait(queue_path);
    if let Ok(mut latest) = load_queue(queue_path)
        && let Some(slot) = latest.find_mut(id)
    {
        slot.frames_done = done;
        slot.frames_total = total;
        slot.current_frame = Some(current);
        slot.elapsed_ms = elapsed.as_millis() as u64;
        let _ = save_queue(queue_path, &latest);
    }
}

/// Updates the job and the queue file after one frame.
fn record_progress(queue_path: &Path, job: &mut QueueJob, progress: Progress) {
    job.frames_done = progress.done;
    job.frames_total = progress.total;
    job.current_frame = Some(progress.current);
    job.elapsed_ms = progress.elapsed.as_millis() as u64;
    job.remaining_ms = progress.remaining.map(|left| left.as_millis() as u64);
    let _edit = EditLock::wait(queue_path);
    if let Ok(mut latest) = load_queue(queue_path)
        && let Some(slot) = latest.find_mut(job.id)
    {
        slot.frames_done = progress.done;
        slot.frames_total = progress.total;
        slot.current_frame = Some(progress.current);
        slot.elapsed_ms = progress.elapsed.as_millis() as u64;
        slot.remaining_ms = progress.remaining.map(|left| left.as_millis() as u64);
        let _ = save_queue(queue_path, &latest);
    }
}

fn finish_failure(
    queue_path: &Path,
    job: &mut QueueJob,
    started: Instant,
    message: String,
) -> Result<(), CliError> {
    let frame = job.current_frame.unwrap_or(job.start);
    finish_failure_with_frame(queue_path, job, started, frame, message)
}

fn finish_failure_with_frame(
    queue_path: &Path,
    job: &mut QueueJob,
    started: Instant,
    frame: u32,
    message: String,
) -> Result<(), CliError> {
    clear_cancel_marker(queue_path, job.id);
    job.status = JobStatus::Failed;
    job.failed_frame = Some(frame);
    job.elapsed_ms = started.elapsed().as_millis() as u64;
    job.remaining_ms = None;
    let text = if message.starts_with(&format!("frame {frame}")) {
        message.clone()
    } else {
        format!("frame {frame}: {message}")
    };
    job.error = Some(text.clone());
    Err(CliError::new(
        "job_failed",
        format!("job #{} failed at frame {frame}: {message}", job.id),
    ))
}

/// A scene JSON job: steps the command-line solver and renders each frame on demand.
struct SceneFrames {
    grid: openember_core::Grid,
    engine: sim::Engine,
    volume: openember_core::Volume,
    params: SimParams,
    explosion: bool,
    width: u32,
    height: u32,
    frame: u32,
    seeded: bool,
    current: Arc<AtomicU32>,
}

impl SceneFrames {
    fn new(job: &QueueJob, current: &Arc<AtomicU32>) -> Result<Self, String> {
        let scene = openember_io::load_scene(&job.scene)
            .map_err(|error| format!("cannot read scene {}: {error}", job.scene.display()))?;
        Self::from_scene(scene, job, current)
    }

    fn from_scene(
        scene: openember_io::Scene,
        job: &QueueJob,
        current: &Arc<AtomicU32>,
    ) -> Result<Self, String> {
        let res = if job.grid_resolution == 0 {
            64
        } else {
            job.grid_resolution
        };
        let (mut backend, res) =
            sim::select(res, true).map_err(|error| error.message.to_string())?;
        let grid = sim::grid(res);
        let engine = sim::engine(&mut backend, grid).map_err(|error| error.message.to_string())?;
        Ok(Self {
            grid,
            engine,
            volume: sim::empty(grid),
            params: scene.sim.to_params(),
            explosion: scene.preset == "explosion",
            width: job.width.max(1),
            height: job.height.max(1),
            frame: 0,
            seeded: false,
            current: Arc::clone(current),
        })
    }
}

impl FrameSource for SceneFrames {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        self.current.store(index, Ordering::Relaxed);
        frame_at(
            &mut self.volume,
            self.grid,
            &mut self.engine,
            &self.params,
            self.explosion,
            &mut self.frame,
            &mut self.seeded,
            index,
            self.width,
            self.height,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn frame_at(
    volume: &mut openember_core::Volume,
    grid: openember_core::Grid,
    engine: &mut sim::Engine,
    params: &SimParams,
    explosion: bool,
    frame: &mut u32,
    seeded: &mut bool,
    index: u32,
    width: u32,
    height: u32,
) -> Result<Frame, ExportFailure> {
    if !*seeded {
        if explosion {
            sim::seed_explosion(volume, grid);
        }
        for _ in 0..20 {
            if !explosion {
                sim::inject_plume(volume, grid, params);
            }
            engine
                .step(volume, params)
                .map_err(|error| ExportFailure::Frames(error.message))?;
        }
        *seeded = true;
    }
    while *frame < index {
        if !explosion {
            sim::inject_plume(volume, grid, params);
        }
        engine
            .step(volume, params)
            .map_err(|error| ExportFailure::Frames(error.message))?;
        *frame += 1;
    }
    let rgba = openember_io::density_front(&grid, volume, width, height)
        .map_err(|error| ExportFailure::Frames(error.to_string()))?;
    Ok(Frame {
        width,
        height,
        rgba8: rgba,
        ..Frame::default()
    })
}

/// An `.ember` project job: `render` writes the look frames to a temp folder,
/// then those frames are decoded and fed to the shared exporter.
struct EmberFrames {
    tiles: std::collections::BTreeMap<u32, (u32, u32, Vec<u8>)>,
    temp: PathBuf,
    current: Arc<AtomicU32>,
}

impl EmberFrames {
    fn prepare(job: &QueueJob, current: &Arc<AtomicU32>) -> Result<Self, String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let temp = std::env::temp_dir().join(format!(
            "openember-queue-{}-{}-{stamp}",
            std::process::id(),
            job.id
        ));
        std::fs::create_dir_all(&temp)
            .map_err(|error| format!("cannot make temp folder: {error}"))?;
        let tokens: Vec<String> = vec![
            "render".to_string(),
            "--project".to_string(),
            job.scene.display().to_string(),
            "--frame".to_string(),
            format!("{}..{}", job.start, job.end),
            "--out".to_string(),
            temp.display().to_string(),
            "--format".to_string(),
            "png".to_string(),
            "--resolution".to_string(),
            format!("{}x{}", job.width, job.height),
            "--json".to_string(),
        ];
        let output = match crate::execute(&tokens) {
            Ok(output) => output,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&temp);
                return Err(error.message);
            }
        };
        let files = output
            .value
            .get("files")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut tiles = std::collections::BTreeMap::new();
        for entry in &files {
            let frame = entry.get("frame").and_then(Value::as_u64).unwrap_or(0) as u32;
            let path = entry
                .get("path")
                .and_then(Value::as_str)
                .map(PathBuf::from)
                .ok_or_else(|| "render returned no file path".to_string())?;
            let decoded = decode_png(&path)?;
            tiles.insert(frame, decoded);
        }
        if tiles.is_empty() {
            let _ = std::fs::remove_dir_all(&temp);
            return Err("render wrote no frames".to_string());
        }
        Ok(Self {
            tiles,
            temp,
            current: Arc::clone(current),
        })
    }
}

impl Drop for EmberFrames {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.temp);
    }
}

impl FrameSource for EmberFrames {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        self.current.store(index, Ordering::Relaxed);
        let (width, height, rgba8) = self
            .tiles
            .get(&index)
            .cloned()
            .ok_or_else(|| ExportFailure::Frames(format!("frame {index} was not rendered")))?;
        Ok(Frame {
            width,
            height,
            rgba8,
            ..Frame::default()
        })
    }
}

/// Decodes an 8-bit PNG into RGBA pixels.
fn decode_png(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = std::fs::File::open(path)
        .map_err(|error| format!("cannot open rendered frame {}: {error}", path.display()))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|error| format!("cannot read rendered frame {}: {error}", path.display()))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| format!("rendered frame {} is too large to decode", path.display()))?;
    let mut buffer = vec![0u8; size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| format!("cannot decode rendered frame {}: {error}", path.display()))?;
    let bytes = &buffer[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(bytes.len() / 3 * 4);
            for pixel in bytes.as_chunks::<3>().0 {
                out.extend_from_slice(pixel);
                out.push(255);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(bytes.len() * 4);
            for &value in bytes {
                out.extend_from_slice(&[value, value, value, 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(bytes.len() * 2);
            for &[first, second] in bytes.as_chunks::<2>().0 {
                out.extend_from_slice(&[first, first, first, second]);
            }
            out
        }
        other => {
            return Err(format!(
                "rendered frame {} has unsupported colour type {other:?}",
                path.display()
            ));
        }
    };
    Ok((info.width, info.height, rgba))
}
