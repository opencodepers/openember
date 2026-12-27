//! The one exporter: a request becomes a folder of files.
//!
//! Both the environment variables and the `--export` flags end here, and the
//! CLI crate calls [`openember_io::export::export`] with the same settings, so
//! there is one implementation and one output layout.

use std::path::PathBuf;

use openember_graph::Document;
use openember_io::export::{ExportSettings, Format, export};

/// One export to run.
pub struct Request {
    /// Scene and every file setting.
    pub settings: ExportSettings,
    /// Solver grid to use, for small VDB files.
    pub resolution: Option<u32>,
    /// The scene to render.
    pub document: Document,
}

impl Request {
    /// The defaults of one format, before any flag or variable.
    pub fn defaults(kind: &str) -> Result<Self, String> {
        let mut settings = ExportSettings {
            folder: PathBuf::from("assets/exports"),
            width: 512,
            height: 288,
            pass: "beauty".to_string(),
            ..Default::default()
        };
        settings.format = match kind {
            "png" | "sequence" => {
                settings.name = "plume_8".to_string();
                settings.end = 7;
                settings.quality = "high".to_string();
                Format::Png
            }
            "exr" => {
                settings.name = "plume_exr".to_string();
                settings.width = 160;
                settings.height = 90;
                Format::Exr
            }
            "exr-layers" => {
                settings.name = "plume_layers".to_string();
                settings.width = 160;
                settings.height = 90;
                Format::ExrLayers
            }
            "vdb" => {
                settings.name = "plume_vdb".to_string();
                Format::Vdb
            }
            "gif" => {
                settings.name = "plume_gif".to_string();
                settings.start = 0;
                settings.end = 23;
                settings.width = 320;
                settings.height = 180;
                settings.fps = 30;
                settings.pattern = "{name}.{ext}".to_string();
                settings.quality = "high".to_string();
                Format::Gif
            }
            "mp4" => {
                settings.name = "plume_mp4".to_string();
                settings.width = 320;
                settings.height = 180;
                settings.end = 23;
                settings.fps = 30;
                settings.pattern = "{name}.{ext}".to_string();
                Format::Mp4
            }
            "animation" => {
                settings.name = "plume_animation".to_string();
                settings.start = 0;
                settings.end = 23;
                settings.width = 320;
                settings.height = 180;
                settings.fps = 30;
                Format::Animation
            }
            "flipbook" => {
                settings.name = "plume_4x4".to_string();
                settings.end = 15;
                settings.columns = 4;
                settings.rows = 4;
                settings.quality = "low".to_string();
                Format::Flipbook
            }
            other => {
                return Err(format!(
                    "unknown export kind {other}, use sequence, gif, mp4, animation, exr, exr-layers, vdb or flipbook"
                ));
            }
        };
        Ok(Self {
            settings,
            resolution: None,
            document: openember_graph::presets::plume_document(),
        })
    }

    /// The same request, with the environment variables applied over the
    /// defaults. Flags are applied on top of this by the command line.
    pub fn from_env(kind: &str) -> Result<Self, String> {
        let mut request = Self::defaults(kind)?;
        let number = |name: &str| {
            std::env::var(name)
                .ok()
                .and_then(|value| value.parse::<u32>().ok())
        };
        let settings = &mut request.settings;
        if let Some(start) = number("OPENEMBER_EXPORT_START") {
            settings.start = start;
            settings.name = format!("{}_{start}", settings.name);
        }
        if let Some(end) = number("OPENEMBER_EXPORT_END") {
            settings.end = end;
        }
        for (var, field) in [
            ("OPENEMBER_EXPORT_STEP", &mut settings.step),
            ("OPENEMBER_EXPORT_COLUMNS", &mut settings.columns),
            ("OPENEMBER_EXPORT_ROWS", &mut settings.rows),
            ("OPENEMBER_EXPORT_FPS", &mut settings.fps),
        ] {
            if let Some(value) = number(var) {
                *field = value.max(1);
            }
        }
        if let Some(width) = number("OPENEMBER_EXPORT_WIDTH") {
            settings.width = width.max(1);
        }
        if let Some(height) = number("OPENEMBER_EXPORT_HEIGHT") {
            settings.height = height.max(1);
        }
        for (var, field) in [
            ("OPENEMBER_EXPORT_NAME", &mut settings.name),
            ("OPENEMBER_EXPORT_PATTERN", &mut settings.pattern),
            ("OPENEMBER_EXPORT_QUALITY", &mut settings.quality),
            ("OPENEMBER_EXPORT_PASS", &mut settings.pass),
        ] {
            if let Ok(value) = std::env::var(var)
                && !value.is_empty()
            {
                *field = value;
            }
        }
        if let Ok(fit) = std::env::var("OPENEMBER_EXPORT_FIT") {
            settings.fit_subject = fit.eq_ignore_ascii_case("subject");
        }
        if let Ok(folder) = std::env::var("OPENEMBER_EXPORT_FOLDER")
            && !folder.is_empty()
        {
            settings.folder = folder.into();
        }
        if let Some(resolution) = number("OPENEMBER_EXPORT_RESOLUTION") {
            request.resolution = Some(resolution.max(2));
        }
        if let Ok(aovs) = std::env::var("OPENEMBER_EXPORT_AOVS")
            && !aovs.trim().is_empty()
        {
            let parts: Vec<String> = aovs
                .split([',', ' ', ';'])
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect();
            settings.aovs = openember_io::export::expand_aovs(&parts)?;
        }
        if let Ok(path) = std::env::var("OPENEMBER_EXPORT_PROJECT")
            && !path.is_empty()
        {
            let project = openember_graph::Project::load(std::path::Path::new(&path))
                .map_err(|error| format!("cannot open project {path:?}: {error}"))?;
            request.document = project.document;
        }
        Ok(request)
    }

    /// Points the run at one path: a folder for a sequence, an atlas file for a
    /// flipbook. The files land exactly there.
    pub fn aim_at(&mut self, out: &str) {
        let path = PathBuf::from(out);
        let (folder, name) = match (
            path.parent()
                .filter(|parent| !parent.as_os_str().is_empty()),
            path.file_name(),
        ) {
            (Some(parent), Some(name)) => (parent.to_path_buf(), name.to_string_lossy()),
            (_, Some(name)) => (PathBuf::from("."), name.to_string_lossy()),
            _ => return,
        };
        if self.settings.format.joins_frames() {
            let stem = match name.rsplit_once('.') {
                Some((stem, _)) => stem.to_string(),
                None => name.to_string(),
            };
            self.settings.pattern = "{name}.{ext}".to_string();
            self.settings.name = stem;
            self.settings.folder = match path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
                _ => PathBuf::from("."),
            };
        } else {
            self.settings.name = name.to_string();
            self.settings.folder = folder;
        }
    }

    /// Renders and writes every frame. One line on success.
    pub fn run(&self) -> Result<String, String> {
        // Fail before a single frame is rendered: an MP4 without ffmpeg must
        // leave no folder and no empty file behind.
        if self.settings.format == Format::Mp4 && !openember_io::export::mp4::available() {
            return Err(openember_io::export::mp4::MISSING.to_string());
        }
        let mut document = self.document.clone();
        if let Some(resolution) = self.resolution {
            document = crate::export_util::with_grid_resolution(&document, resolution)
                .ok_or_else(|| format!("cannot set the grid resolution to {resolution}"))?;
        }
        let mut source = crate::export_source::SceneSource::new(&document, &self.settings)?;
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let outcome = export(&self.settings, &mut source, &cancel, &mut |_| {})
            .map_err(|error| error.to_string())?;
        Ok(format!(
            "wrote {} file(s) to {} ({} frame(s), {}x{}, {})",
            outcome.files.len(),
            outcome.folder.display(),
            self.settings.frames(),
            self.settings.width,
            self.settings.height,
            self.settings.format.label()
        ))
    }
}

/// The environment-variable path used by `OPENEMBER_EXPORT_RUN`.
pub fn run_headless_export(kind: &str) -> Result<String, String> {
    Request::from_env(kind)?.run()
}
