//! The `--export` flags: the same exporter, driven from the command line.
//!
//! Flags win over the `OPENEMBER_EXPORT_*` variables, and the variables win
//! over the defaults, so a script can set the common parts once and override
//! one thing per run.

use crate::export_run::Request;

/// Reads `--export <kind> [flags]`. None when the arguments do not ask for an
/// export; Some(Err(_)) when they ask for one that cannot be built.
pub fn parse(args: &[String]) -> Option<Result<Request, String>> {
    let kind = args
        .iter()
        .position(|arg| arg == "--export")
        .and_then(|index| args.get(index + 1))?;
    let mut request = match Request::from_env(kind) {
        Ok(request) => request,
        Err(error) => return Some(Err(error)),
    };
    match apply_flags(&mut request, args) {
        Ok(()) => Some(Ok(request)),
        Err(error) => Some(Err(error)),
    }
}

/// Applies every flag on top of a request.
pub(crate) fn apply_flags(request: &mut Request, args: &[String]) -> Result<(), String> {
    let value = |name: &str| {
        args.iter()
            .position(|arg| arg == name)
            .and_then(|index| args.get(index + 1))
            .cloned()
    };
    let number = |name: &str| -> Result<Option<u32>, String> {
        match value(name) {
            Some(text) => text
                .parse::<u32>()
                .map(Some)
                .map_err(|_| format!("{name} needs a whole number, not {text:?}")),
            None => Ok(None),
        }
    };
    if let Some(path) = value("--project") {
        let project = openember_graph::Project::load(std::path::Path::new(&path))
            .map_err(|error| format!("cannot open project {path:?}: {error}"))?;
        request.document = project.document;
        request.settings.name = request
            .document
            .name
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        if request.settings.name.is_empty() {
            request.settings.name = "openember_export".to_string();
        }
    }
    if let Some(name) = value("--preset") {
        request.document = openember_graph::presets::graph_preset(&name)
            .ok_or_else(|| format!("unknown preset {name:?}"))?;
    }
    if let Some(out) = value("--out") {
        request.aim_at(&out);
    }
    if let Some(pass) = value("--pass") {
        request.settings.pass = pass;
        request
            .document
            .graph
            .set_render_pass(&request.settings.pass);
    }
    let settings = &mut request.settings;
    if let Some(columns) = number("--columns")? {
        settings.columns = columns.max(1);
    }
    if let Some(rows) = number("--rows")? {
        settings.rows = rows.max(1);
    }
    if let Some(start) = number("--start")? {
        settings.start = start;
    }
    if let Some(end) = number("--end")? {
        settings.end = end;
    }
    if let Some(fit) = value("--fit") {
        settings.fit_subject = match fit.as_str() {
            "subject" => true,
            "none" | "volume" => false,
            other => return Err(format!("--fit needs subject or none, not {other:?}")),
        };
    }
    if let Some(step) = number("--step")? {
        settings.step = step.max(1);
    }
    if let Some(name) = value("--compression") {
        settings.vdb_compression = openember_io::VdbCompression::from_name(&name)
            .ok_or_else(|| format!("--compression needs none, zip or blosc, not {name:?}"))?;
    }
    if let Some(text) = value("--vdb-background") {
        settings.vdb_background = text
            .parse::<f32>()
            .map_err(|_| format!("--vdb-background needs a number, not {text:?}"))?;
    }
    if let Some(text) = value("--fields") {
        settings.vdb_fields = openember_io::parse_vdb_fields(&text)?;
    }
    if let Some(text) = value("--unit-scale") {
        let scale = text
            .parse::<f32>()
            .map_err(|_| format!("--unit-scale needs a number, not {text:?}"))?;
        if !scale.is_finite() || scale <= 0.0 {
            return Err(
                "--unit-scale must be a positive number of metres per VDB unit".to_string(),
            );
        }
        settings.vdb_unit_scale = scale;
    }
    if let Some(text) = value("--up-axis") {
        settings.vdb_up_axis = openember_io::VdbUpAxis::from_name(&text)
            .ok_or_else(|| format!("--up-axis needs y or z, not {text:?}"))?;
    }
    if let Some(fps) = number("--fps")?.or(number("--frames-per-second")?) {
        settings.fps = fps.max(1);
    }
    if let Some(resolution) = number("--resolution")? {
        request.resolution = Some(resolution.max(2));
    }
    if let Some(size) = value("--size") {
        let (width, height) = size
            .split_once(['x', 'X'])
            .ok_or_else(|| format!("--size needs WxH, not {size:?}"))?;
        settings.width = width
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("--size width is not a number: {size:?}"))?
            .max(1);
        settings.height = height
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("--size height is not a number: {size:?}"))?
            .max(1);
    }
    for (name, field) in [
        ("--pattern", &mut settings.pattern),
        ("--pass", &mut settings.pass),
        ("--quality", &mut settings.quality),
    ] {
        if let Some(text) = value(name) {
            *field = text;
        }
    }
    // `--aov` repeats: collect every value and expand `all` in place.
    let mut aovs = Vec::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--aov" {
            let text = args
                .get(index + 1)
                .ok_or_else(|| "--aov needs a name or all".to_string())?;
            aovs.push(text.clone());
            index += 2;
        } else {
            index += 1;
        }
    }
    if !aovs.is_empty() {
        settings.aovs = openember_io::export::expand_aovs(&aovs)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "export_cli_tests.rs"]
mod tests;
