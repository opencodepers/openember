//! `export particles`: writes the particle stream of an `.ember` project to
//! JSON or CSV files with the same rows the Export: Particles node writes.

use std::path::PathBuf;

use openember_graph::{
    ExportParticlesParams, NodeKind, ParticleFileFormat, ParticleStreamType, Project,
};
use serde_json::json;

use crate::CliError;
use crate::parse::{Parsed, parse_range};

use super::Output;

/// Largest frame number and range end an export accepts, the same bound as
/// `--range`.
const MAX_EXPORT_FRAME: u32 = 100_000;

/// True when a relative output name has no absolute path and no `..` part.
fn stays_inside_folder(name: &str) -> bool {
    let path = std::path::Path::new(name);
    !name.is_empty()
        && !path.is_absolute()
        && path.components().all(|part| {
            matches!(
                part,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

/// Runs the `export particles` command.
pub fn export_particles(parsed: &Parsed) -> Result<Output, CliError> {
    let project_path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("export particles needs <project>"))?,
    );
    if !project_path.is_file() {
        return Err(CliError::io(
            &project_path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "project file not found"),
        ));
    }
    let project = Project::load(&project_path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;
    let graph = &project.document.graph;
    let wanted = parsed.flag("--node");
    let found = graph.nodes().iter().find_map(|node| {
        let NodeKind::ExportParticles(params) = &node.kind else {
            return None;
        };
        let by_id = wanted.is_some_and(|wanted| {
            wanted.trim_start_matches('#') == node.id.0.to_string() || wanted == node.name
        });
        if wanted.is_none() || by_id {
            Some(params.clone())
        } else {
            None
        }
    });
    if let Some(wanted) = wanted
        && found.is_none()
    {
        return Err(CliError::usage(format!(
            "no Export: Particles node named {wanted:?} in {}",
            project_path.display()
        )));
    }
    let mut params = match found {
        Some(params) => params,
        None => {
            // A project without an Export: Particles node writes one CLI file
            // by default, not a numbered frame per default node range.
            ExportParticlesParams {
                one_file_per_frame: false,
                ..ExportParticlesParams::default()
            }
        }
    };
    let explicit_out = parsed.flag("--out");
    if let Some(out) = explicit_out {
        params.filename = out.to_string();
    }
    if let Some(format) = parsed.flag("--format") {
        params.format = match format.to_ascii_lowercase().as_str() {
            "json" => ParticleFileFormat::Json,
            "csv" => ParticleFileFormat::Csv,
            other => {
                return Err(CliError::usage(format!(
                    "--format must be json or csv, got {other:?}"
                )));
            }
        };
    }
    if let Some(stream) = parsed.flag("--stream") {
        params.stream_type = match stream.to_ascii_lowercase().as_str() {
            "points" => ParticleStreamType::Points,
            "full" => ParticleStreamType::Full,
            other => {
                return Err(CliError::usage(format!(
                    "--stream must be points or full, got {other:?}"
                )));
            }
        };
    }
    if let Some(frame) = parsed.flag("--frame") {
        let frame: u32 = frame
            .parse()
            .map_err(|_| CliError::usage(format!("--frame needs a frame number, got {frame:?}")))?;
        if frame > MAX_EXPORT_FRAME {
            return Err(CliError::usage(format!(
                "--frame must be {MAX_EXPORT_FRAME} or lower, got {frame}"
            )));
        }
        params.frame_range = [frame, frame];
    }
    if let Some(range) = parsed.flag("--range") {
        let (start, end) = parse_range(range)
            .ok_or_else(|| CliError::usage(format!("invalid --range {range:?}")))?;
        params.frame_range = [start, end];
    }

    let base = PathBuf::from(&params.filename);
    // Without --out the file name comes from the project's Export: Particles
    // node. Keep that name inside the working folder, and its frames too, so
    // an MCP caller cannot write outside the folder through a saved node.
    if explicit_out.is_none() && !stays_inside_folder(&params.filename) {
        return Err(CliError::usage(format!(
            "the Export: Particles node filename {:?} leaves the working folder; pass --out with a file inside it",
            params.filename
        )));
    }
    if let Some(parent) = base.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|error| CliError::io(parent, error))?;
    }
    // An explicit --out is the exact file for a single file export, with or
    // without its extension. Without --out the node name gets the extension.
    let single = if explicit_out.is_some() {
        base.clone()
    } else {
        PathBuf::from(format!("{}.{}", base.display(), params.format.name()))
    };
    let per_frame = |frame: u32| format!("{}.{}.{}", base.display(), frame, params.format.name());
    let ext = params.format.name();
    let frames = params.frames();
    let mut files = Vec::new();
    let mut row_count = 0usize;
    if params.one_file_per_frame {
        for frame in &frames {
            let rows = openember_graph::rows_for_frame(graph, &params, *frame);
            row_count += rows.len();
            let text = match params.format {
                ParticleFileFormat::Json => openember_graph::json_for(&rows, params.stream_type),
                ParticleFileFormat::Csv => openember_graph::csv_for(&rows, params.stream_type),
            };
            let path = PathBuf::from(per_frame(*frame));
            std::fs::write(&path, text).map_err(|error| CliError::io(&path, error))?;
            files.push(path);
        }
    } else {
        let mut rows = Vec::new();
        for frame in &frames {
            rows.extend(openember_graph::rows_for_frame(graph, &params, *frame));
        }
        row_count = rows.len();
        let text = match params.format {
            ParticleFileFormat::Json => openember_graph::json_for(&rows, params.stream_type),
            ParticleFileFormat::Csv => openember_graph::csv_for(&rows, params.stream_type),
        };
        std::fs::write(&single, text).map_err(|error| CliError::io(&single, error))?;
        files.push(single);
    }

    let first = files
        .first()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();
    let text = format!(
        "wrote {} file(s), {} particle row(s) for frame(s) {:?} from {} to {}",
        files.len(),
        row_count,
        frames,
        project_path.display(),
        first
    );
    let value = json!({
        "project": project_path.to_string_lossy().to_string(),
        "format": ext,
        "frames": frames,
        "files": files.iter().map(|path| path.to_string_lossy().to_string()).collect::<Vec<_>>(),
        "rows": row_count,
        "first_file": first,
    });
    Ok(Output { text, value })
}
