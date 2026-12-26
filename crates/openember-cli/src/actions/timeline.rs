//! `timeline show` and `timeline edit`: read and change the playback range,
//! loop area, snapping and the frames/seconds clock of an `.ember` project.

use std::path::PathBuf;

use openember_graph::{Project, TimelineUnit};
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;

use super::Output;
use super::keys::timeline_json;

fn load(parsed: &Parsed) -> Result<(Project, PathBuf), CliError> {
    let raw = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("a project path is required"))?;
    let path = PathBuf::from(raw);
    let project = Project::load(&path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", path.display()),
        )
    })?;
    Ok((project, path))
}

fn on_off(text: &str, field: &str) -> Result<bool, CliError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Ok(true),
        "off" | "false" | "0" | "no" => Ok(false),
        _ => Err(CliError::usage(format!(
            "{field} needs on or off, got {:?}",
            text.trim()
        ))),
    }
}

fn frame_or_off(text: &str, field: &str) -> Result<Option<u32>, CliError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "off" | "none" | "clear" => Ok(None),
        _ => text.trim().parse::<u32>().map(Some).map_err(|_| {
            CliError::usage(format!(
                "{field} needs a frame or off, got {:?}",
                text.trim()
            ))
        }),
    }
}

fn whole(text: &str, field: &str) -> Result<u32, CliError> {
    text.trim().parse::<u32>().map_err(|_| {
        CliError::usage(format!(
            "{field} needs a whole number, got {:?}",
            text.trim()
        ))
    })
}

/// Runs `timeline show`.
pub fn show(parsed: &Parsed) -> Result<Output, CliError> {
    let (project, path) = load(parsed)?;
    let timeline = &project.document.timeline;
    let (lo, hi) = timeline.loop_range();
    let text = format!(
        "{}: frames {} to {}, {} fps, looping {}, snap {} step {}, loop {lo}–{hi}, clock {}, {} key(s) on {} path(s)",
        path.display(),
        timeline.start,
        timeline.end,
        timeline.fps,
        timeline.looping,
        timeline.snap,
        timeline.snap_step,
        match project.preferences.timeline_unit {
            TimelineUnit::Frames => "frames",
            TimelineUnit::Seconds => "seconds",
        },
        timeline.keys.len(),
        timeline.keyed_paths().len()
    );
    Ok(Output {
        text,
        value: json!({
            "project": path,
            "timeline": timeline_json(&project, &path),
        }),
    })
}

/// Runs `timeline edit`.
pub fn edit(parsed: &Parsed) -> Result<Output, CliError> {
    let (mut project, path) = load(parsed)?;
    let has_any = [
        "--start",
        "--end",
        "--fps",
        "--loop",
        "--loop-in",
        "--loop-out",
        "--snap",
        "--snap-step",
        "--time-display",
    ]
    .iter()
    .any(|flag| parsed.flag(flag).is_some());
    if !has_any {
        return Err(CliError::usage(
            "timeline edit needs at least one of --start, --end, --fps, --loop, --loop-in, --loop-out, --snap, --snap-step or --time-display",
        ));
    }
    let start = parsed
        .flag("--start")
        .map(|text| whole(text, "--start"))
        .transpose()?;
    let end = parsed
        .flag("--end")
        .map(|text| whole(text, "--end"))
        .transpose()?;
    let fps = parsed
        .flag("--fps")
        .map(|text| whole(text, "--fps"))
        .transpose()?;
    if fps == Some(0) {
        return Err(CliError::usage("--fps must be at least 1"));
    }
    let snap_step = parsed
        .flag("--snap-step")
        .map(|text| whole(text, "--snap-step"))
        .transpose()?;
    if snap_step == Some(0) {
        return Err(CliError::usage("--snap-step must be at least 1"));
    }
    let snap = parsed
        .flag("--snap")
        .map(|text| on_off(text, "--snap"))
        .transpose()?;
    let looping = parsed
        .flag("--loop")
        .map(|text| on_off(text, "--loop"))
        .transpose()?;
    let unit = parsed
        .flag("--time-display")
        .map(|text| match text.trim().to_ascii_lowercase().as_str() {
            "frames" | "frame" => Ok(TimelineUnit::Frames),
            "seconds" | "second" | "time" => Ok(TimelineUnit::Seconds),
            _ => Err(CliError::usage(format!(
                "--time-display needs frames or seconds, got {:?}",
                text.trim()
            ))),
        })
        .transpose()?;
    let loop_in = parsed
        .flag("--loop-in")
        .map(|text| frame_or_off(text, "--loop-in"))
        .transpose()?;
    let loop_out = parsed
        .flag("--loop-out")
        .map(|text| frame_or_off(text, "--loop-out"))
        .transpose()?;

    let timeline = &mut project.document.timeline;
    let next_start = start.unwrap_or(timeline.start);
    let next_end = end.unwrap_or(timeline.end);
    if next_start > next_end {
        return Err(CliError::usage(format!(
            "the range start ({next_start}) must not be after the end ({next_end})"
        )));
    }
    timeline.start = next_start;
    timeline.end = next_end;
    if let Some(fps) = fps {
        timeline.fps = fps;
    }
    if let Some(looping) = looping {
        timeline.looping = looping;
    }
    if let Some(snap) = snap {
        timeline.snap = snap;
    }
    if let Some(step) = snap_step {
        timeline.snap_step = step;
    }
    if loop_in.is_some() || loop_out.is_some() {
        // Setting one edge keeps the other; setting both replaces the area.
        if let Some(value) = loop_in {
            timeline.loop_in = value;
        }
        if let Some(value) = loop_out {
            timeline.loop_out = value;
        }
        timeline.set_loop_area(timeline.loop_in, timeline.loop_out);
    }
    if let Some(unit) = unit {
        project.preferences.timeline_unit = unit;
    }
    let value = timeline_json(&project, &path);
    project.save(&path).map_err(|error| {
        CliError::new(
            "io",
            format!("cannot write project {}: {error}", path.display()),
        )
    })?;
    let timeline = &project.document.timeline;
    let (lo, hi) = timeline.loop_range();
    let text = format!(
        "timeline saved {}: frames {} to {}, {} fps, looping {}, snap {} step {}, loop {lo}–{hi}",
        path.display(),
        timeline.start,
        timeline.end,
        timeline.fps,
        timeline.looping,
        timeline.snap,
        timeline.snap_step
    );
    Ok(Output {
        text,
        value: json!({
            "project": path,
            "timeline": value,
        }),
    })
}
