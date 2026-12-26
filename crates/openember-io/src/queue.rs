//! The render queue job model, its small job file and its cancel markers.
//!
//! The CLI, the MCP server and the desktop app share this file. A job names a
//! scene, one output format (PNG sequence, PNG flipbook or MP4), an output
//! folder, a frame range, an image size and a simulation grid. Progress and
//! the last failure are stored in the same file, so jobs survive a restart.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::export::{ExportSettings, Format};

/// Version written into the queue file.
pub const QUEUE_VERSION: u32 = 1;

/// Frames one variation writes: its `frames` value when present, else the
/// batch fallback.
pub fn variation_frames(row: &QueueVariation, fallback: u32) -> u32 {
    row.values
        .get("frames")
        .map(|value| value.round().clamp(1.0, 240.0) as u32)
        .unwrap_or(fallback)
        .max(1)
}

/// Environment variable that overrides the queue file path.
pub const QUEUE_FILE_ENV: &str = "OPENEMBER_QUEUE_FILE";

/// The queue file path: `$OPENEMBER_QUEUE_FILE`, else
/// `$XDG_DATA_HOME/openember/queue.json`, else `~/.local/share/openember/queue.json`.
pub fn default_queue_path() -> PathBuf {
    if let Some(path) = std::env::var_os(QUEUE_FILE_ENV)
        && !path.is_empty()
    {
        return PathBuf::from(path);
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME")
        && !dir.is_empty()
    {
        return PathBuf::from(dir).join("openember").join("queue.json");
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join(".local/share/openember")
        .join("queue.json")
}

/// What one job writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueFormat {
    /// One PNG per frame.
    #[default]
    Png,
    /// One PNG atlas of every frame.
    Flipbook,
    /// One H.264 MP4 through `ffmpeg`.
    Mp4,
    /// One PNG per frame plus an H.264 MP4 when ffmpeg is available.
    Animation,
}

impl QueueFormat {
    /// Stable name used in JSON and the CLI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Flipbook => "flipbook",
            Self::Mp4 => "mp4",
            Self::Animation => "animation",
        }
    }

    /// Human label for the panel and the CLI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG sequence",
            Self::Flipbook => "PNG flipbook",
            Self::Mp4 => "MP4 video",
            Self::Animation => "PNG + MP4",
        }
    }

    /// Parses [`QueueFormat::name`].
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "png" | "sequence" | "png-sequence" => Some(Self::Png),
            "flipbook" | "flip" => Some(Self::Flipbook),
            "mp4" | "video" => Some(Self::Mp4),
            "animation" | "animated" | "anim" => Some(Self::Animation),
            _ => None,
        }
    }

    /// The exporter format behind this job format.
    pub fn export_format(self) -> Format {
        match self {
            Self::Png => Format::Png,
            Self::Flipbook => Format::Flipbook,
            Self::Mp4 => Format::Mp4,
            Self::Animation => Format::Animation,
        }
    }
}

/// Life of one job in the queue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    /// Waiting to run.
    #[default]
    Queued,
    /// Running now.
    Running,
    /// Paused by the user or interrupted by a restart.
    Paused,
    /// Finished with every file written.
    Done,
    /// Stopped with an error.
    Failed,
    /// Stopped by the user.
    Cancelled,
}

impl JobStatus {
    /// Human label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    /// True when the job is waiting, running or paused.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Queued | Self::Running | Self::Paused)
    }
}

/// One concrete variation inside a batch queue job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueueVariation {
    /// Zero based position in the batch.
    pub index: u32,
    /// Label in the queue and the manifest.
    pub name: String,
    /// Subfolder under the batch folder.
    pub folder: String,
    /// Seed of this variation.
    pub seed: u32,
    /// Parameter values by key.
    pub values: BTreeMap<String, f32>,
}

impl Default for QueueVariation {
    fn default() -> Self {
        Self {
            index: 0,
            name: "Variation 01".to_string(),
            folder: "variation-01".to_string(),
            seed: 0,
            values: BTreeMap::new(),
        }
    }
}

/// One render job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueueJob {
    /// Stable id, never reused in this queue file.
    pub id: u64,
    /// Scene file: `.ember` project or Scene JSON.
    pub scene: PathBuf,
    /// What to write.
    pub format: QueueFormat,
    /// Parent output folder; the exporter writes `<out>/<name>/`.
    pub out: PathBuf,
    /// Run folder and file stem.
    pub name: String,
    /// First frame.
    pub start: u32,
    /// Last frame, inclusive.
    pub end: u32,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Frame rate recorded in the manifest and used by MP4.
    pub fps: u32,
    /// Simulation grid resolution; 0 keeps the scene's own grid.
    pub grid_resolution: u32,
    /// Current state.
    pub status: JobStatus,
    /// Frames the job writes.
    pub frames_total: u32,
    /// Frames written so far.
    pub frames_done: u32,
    /// Frame number last written or being rendered.
    pub current_frame: Option<u32>,
    /// Frame that failed, when the job failed.
    pub failed_frame: Option<u32>,
    /// Clear failure message or note.
    pub error: Option<String>,
    /// Wall time of the current or last run, in milliseconds.
    pub elapsed_ms: u64,
    /// Estimated time left, in milliseconds.
    pub remaining_ms: Option<u64>,
    /// Files the last run wrote.
    pub output_files: Vec<PathBuf>,
    /// Creation order, seconds since the Unix epoch in milliseconds.
    pub created_ms: u64,
    /// Plan seed of a variation batch. `Some` turns the job into one batch
    /// job: every row runs into its own subfolder with a shared manifest.
    pub variation_seed: Option<u32>,
    /// Concrete variation rows of a batch, in list order.
    pub variations: Vec<QueueVariation>,
}

impl QueueJob {
    /// True when the job is a variation batch.
    pub fn is_variation_batch(&self) -> bool {
        self.variation_seed.is_some() && !self.variations.is_empty()
    }

    /// The fallback frame count of one variation when its `frames` value is
    /// not set.
    pub fn variation_fallback_frames(&self) -> u32 {
        self.end.saturating_sub(self.start) + 1
    }

    /// Folder and file stem of one variation inside the batch.
    pub fn variation_folder(&self, variation: &QueueVariation) -> PathBuf {
        self.run_folder().join(&variation.folder)
    }
}

impl Default for QueueJob {
    fn default() -> Self {
        Self {
            id: 0,
            scene: PathBuf::new(),
            format: QueueFormat::Png,
            out: PathBuf::from("queue_out"),
            name: "job".to_string(),
            start: 0,
            end: 0,
            width: 320,
            height: 180,
            fps: 30,
            grid_resolution: 32,
            status: JobStatus::Queued,
            frames_total: 0,
            frames_done: 0,
            current_frame: None,
            failed_frame: None,
            error: None,
            elapsed_ms: 0,
            remaining_ms: None,
            output_files: Vec::new(),
            created_ms: 0,
            variation_seed: None,
            variations: Vec::new(),
        }
    }
}

impl QueueJob {
    /// Number of frames this job writes. A variation batch counts every row.
    pub fn frame_count(&self) -> u32 {
        if self.is_variation_batch() {
            let fallback = self.end.saturating_sub(self.start) + 1;
            return self
                .variations
                .iter()
                .map(|row| variation_frames(row, fallback))
                .sum();
        }
        if self.end < self.start {
            0
        } else {
            self.end - self.start + 1
        }
    }

    /// Checks the job before it is added or run.
    pub fn validate(&self) -> Result<(), String> {
        if self.scene.as_os_str().is_empty() {
            return Err("the job needs a scene file".to_string());
        }
        if self.out.as_os_str().is_empty() {
            return Err("the job needs an output folder".to_string());
        }
        if self.name.trim().is_empty()
            || self.name.contains('/')
            || self.name.contains('\\')
            || self.name.contains("..")
        {
            return Err("the job name must be one folder name without slashes".to_string());
        }
        if self.end < self.start {
            return Err(format!(
                "the end frame {} is before the start frame {}",
                self.end, self.start
            ));
        }
        if self.width == 0 || self.height == 0 || self.width > 16_384 || self.height > 16_384 {
            return Err("the image size must be between 1 and 16384 pixels a side".to_string());
        }
        if self.fps == 0 {
            return Err("the frame rate must be at least 1".to_string());
        }
        if !matches!(self.grid_resolution, 0 | 32 | 48 | 64 | 96 | 128 | 256) {
            return Err(
                "the simulation resolution must be 0 (scene), 32, 48, 64, 96, 128 or 256"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// The folder this job writes into: `<out>/<name>/`.
    pub fn run_folder(&self) -> PathBuf {
        self.out.join(&self.name)
    }

    /// The exporter settings of this job.
    pub fn export_settings(&self) -> ExportSettings {
        let frames = self.frame_count().max(1);
        let columns = (frames as f64).sqrt().ceil().max(1.0) as u32;
        let rows = frames.div_ceil(columns.max(1));
        let joins = self.format.export_format().joins_frames();
        ExportSettings {
            name: self.name.clone(),
            start: self.start,
            end: self.end,
            step: 1,
            width: self.width.max(1),
            height: self.height.max(1),
            pass: "beauty".to_string(),
            quality: "high".to_string(),
            fps: self.fps.max(1),
            format: self.format.export_format(),
            pattern: if joins {
                "{name}.{ext}".to_string()
            } else {
                "{name}_{frame:04}.{ext}".to_string()
            },
            folder: self.out.clone(),
            columns,
            rows,
            ..ExportSettings::default()
        }
    }

    /// Resets progress so the job can run again.
    pub fn reset_for_run(&mut self) {
        self.status = JobStatus::Queued;
        self.frames_total = self.frame_count();
        self.frames_done = 0;
        self.current_frame = None;
        self.failed_frame = None;
        self.error = None;
        self.elapsed_ms = 0;
        self.remaining_ms = None;
        self.output_files.clear();
    }

    /// True when the job is waiting, running or paused.
    pub fn is_open(&self) -> bool {
        self.status.is_open()
    }
}

/// The whole queue file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueueFile {
    /// File format version.
    pub version: u32,
    /// Next id handed out.
    pub next_id: u64,
    /// Jobs in queue order.
    pub jobs: Vec<QueueJob>,
}

impl Default for QueueFile {
    fn default() -> Self {
        Self {
            version: QUEUE_VERSION,
            next_id: 1,
            jobs: Vec::new(),
        }
    }
}

impl QueueFile {
    /// Adds a job, assigning its id, creation time and frame total.
    pub fn add(&mut self, mut job: QueueJob) -> Result<u64, String> {
        job.validate()?;
        job.id = self.next_id.max(1);
        self.next_id = job.id + 1;
        if job.created_ms == 0 {
            job.created_ms = now_ms();
        }
        job.frames_total = job.frame_count();
        if job.status == JobStatus::Running {
            job.status = JobStatus::Queued;
        }
        let id = job.id;
        self.jobs.push(job);
        Ok(id)
    }

    /// Finds one job.
    pub fn find(&self, id: u64) -> Option<&QueueJob> {
        self.jobs.iter().find(|job| job.id == id)
    }

    /// Finds one job for changes.
    pub fn find_mut(&mut self, id: u64) -> Option<&mut QueueJob> {
        self.jobs.iter_mut().find(|job| job.id == id)
    }

    /// Number of jobs in each state, as `(queued, running, paused, done, failed, cancelled)`.
    pub fn counts(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for job in &self.jobs {
            let slot = match job.status {
                JobStatus::Queued => 0,
                JobStatus::Running => 1,
                JobStatus::Paused => 2,
                JobStatus::Done => 3,
                JobStatus::Failed => 4,
                JobStatus::Cancelled => 5,
            };
            counts[slot] += 1;
        }
        counts
    }
}

/// One output file of one variation in the batch manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariationManifestFile {
    /// Path relative to the batch folder.
    pub path: String,
    /// Size in bytes.
    pub bytes: u64,
    /// FNV-1a 64 of the file bytes, as 16 hex characters.
    pub hash: String,
}

/// One variation of the batch manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariationManifestEntry {
    /// Label of the variation.
    pub name: String,
    /// Subfolder under the batch folder.
    pub folder: String,
    /// Seed of this variation.
    pub seed: u32,
    /// Parameter values by key.
    pub parameter_values: BTreeMap<String, f32>,
    /// Output files with their paths relative to the batch folder and hashes.
    pub outputs: Vec<VariationManifestFile>,
}

/// The JSON manifest of one variation batch job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariationManifest {
    /// Manifest format version.
    pub version: u32,
    /// Seed of the whole plan.
    pub seed: u32,
    /// Number of variations.
    pub count: usize,
    /// Every variation in list order.
    pub variations: Vec<VariationManifestEntry>,
}

/// Writes `<batch folder>/variations.json` from the files each variation wrote.
/// The bytes are deterministic: no timestamps and sorted keys.
pub fn write_variation_manifest(
    batch_folder: &Path,
    seed: u32,
    rows: &[QueueVariation],
    written: &[Vec<PathBuf>],
) -> Result<(PathBuf, VariationManifest), String> {
    let mut variations = Vec::new();
    for (row, files) in rows.iter().zip(written.iter()) {
        let mut outputs = Vec::new();
        for path in files {
            let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
            let relative = path
                .strip_prefix(batch_folder)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            outputs.push(VariationManifestFile {
                path: relative,
                bytes: bytes.len() as u64,
                hash: crate::export::manifest::checksum(&bytes),
            });
        }
        variations.push(VariationManifestEntry {
            name: row.name.clone(),
            folder: row.folder.clone(),
            seed: row.seed,
            parameter_values: row.values.clone(),
            outputs,
        });
    }
    let manifest = VariationManifest {
        version: 1,
        seed,
        count: variations.len(),
        variations,
    };
    let path = batch_folder.join("variations.json");
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| format!("variations manifest: {error}"))?;
    fs::write(&path, format!("{text}\n"))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok((path, manifest))
}

/// Reads the queue file. A missing file is an empty queue; a running job is
/// loaded as paused with a note that the last session closed.
pub fn load_queue(path: &Path) -> std::io::Result<QueueFile> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(QueueFile::default());
        }
        Err(error) => return Err(error),
    };
    let mut queue: QueueFile = serde_json::from_str(&text)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    if queue.version == 0 {
        queue.version = QUEUE_VERSION;
    }
    if queue.next_id == 0 {
        queue.next_id = queue.jobs.iter().map(|job| job.id).max().unwrap_or(0) + 1;
    }
    for job in &mut queue.jobs {
        if job.status == JobStatus::Running {
            job.status = JobStatus::Paused;
            job.error = Some("interrupted when OpenEmber closed; resume or retry".to_string());
        }
    }
    Ok(queue)
}

/// Writes the queue file atomically through a temporary file in the same folder.
pub fn save_queue(path: &Path, queue: &QueueFile) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(queue)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, format!("{text}\n"))?;
    fs::rename(&temporary, path)
}

/// The marker a running job polls for a cancel request from another process.
pub fn cancel_marker(queue_path: &Path, id: u64) -> PathBuf {
    let stem = queue_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "queue.json".to_string());
    queue_path.with_file_name(format!("{stem}.cancel-{id}"))
}

/// Asks a running job to stop at the next frame boundary.
pub fn request_cancel(queue_path: &Path, id: u64) -> std::io::Result<PathBuf> {
    let marker = cancel_marker(queue_path, id);
    if let Some(parent) = marker.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&marker, b"cancel\n")?;
    Ok(marker)
}

/// True when another process asked this job to stop.
pub fn cancel_requested(queue_path: &Path, id: u64) -> bool {
    cancel_marker(queue_path, id).exists()
}

/// Removes a cancel marker after the job stopped.
pub fn clear_cancel_marker(queue_path: &Path, id: u64) {
    let _ = fs::remove_file(cancel_marker(queue_path, id));
}

/// Milliseconds since the Unix epoch, or zero on a clock error.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(format: QueueFormat) -> QueueJob {
        QueueJob {
            scene: PathBuf::from("scene.ember"),
            format,
            out: PathBuf::from("out"),
            name: "shot".to_string(),
            start: 0,
            end: 3,
            width: 320,
            height: 180,
            fps: 30,
            grid_resolution: 32,
            ..QueueJob::default()
        }
    }

    #[test]
    fn the_queue_round_trips_through_disk_and_assigns_ids() {
        let root =
            std::env::temp_dir().join(format!("openember-queue-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = root.join("queue.json");
        let mut queue = QueueFile::default();
        let a = queue.add(job(QueueFormat::Png)).expect("add");
        let b = queue.add(job(QueueFormat::Flipbook)).expect("add");
        let c = queue.add(job(QueueFormat::Mp4)).expect("add");
        assert_eq!((a, b, c), (1, 2, 3));
        save_queue(&path, &queue).expect("save");
        let back = load_queue(&path).expect("load");
        assert_eq!(back, queue);
        assert_eq!(back.jobs[0].frames_total, 4);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_running_job_loads_as_paused_after_a_restart() {
        let root =
            std::env::temp_dir().join(format!("openember-queue-restart-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = root.join("queue.json");
        let mut queue = QueueFile::default();
        let id = queue.add(job(QueueFormat::Png)).expect("add");
        let running = queue.find_mut(id).expect("job");
        running.status = JobStatus::Running;
        running.frames_done = 2;
        save_queue(&path, &queue).expect("save");
        let back = load_queue(&path).expect("load");
        let job = back.find(id).expect("job");
        assert_eq!(job.status, JobStatus::Paused);
        assert_eq!(job.frames_done, 2);
        assert!(job.error.as_deref().unwrap_or("").contains("interrupted"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn export_settings_follow_the_job_format() {
        let png = job(QueueFormat::Png).export_settings();
        assert_eq!(png.format, Format::Png);
        assert_eq!(png.pattern, "{name}_{frame:04}.{ext}");
        let flip = job(QueueFormat::Flipbook).export_settings();
        assert_eq!(flip.format, Format::Flipbook);
        assert_eq!(flip.pattern, "{name}.{ext}");
        assert!(flip.columns * flip.rows >= 4);
        let mp4 = job(QueueFormat::Mp4).export_settings();
        assert_eq!(mp4.format, Format::Mp4);
        assert_eq!(mp4.fps, 30);
    }

    #[test]
    fn a_bad_job_is_refused_with_a_plain_message() {
        let mut bad = job(QueueFormat::Png);
        bad.end = 0;
        bad.start = 5;
        assert!(bad.validate().unwrap_err().contains("before the start"));
        let mut bad = job(QueueFormat::Png);
        bad.name = "../escape".to_string();
        assert!(bad.validate().unwrap_err().contains("one folder name"));
    }

    #[test]
    fn cancel_markers_are_per_job() {
        let root =
            std::env::temp_dir().join(format!("openember-queue-cancel-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = root.join("queue.json");
        let marker = request_cancel(&path, 7).expect("marker");
        assert!(cancel_requested(&path, 7));
        assert!(!cancel_requested(&path, 8));
        assert_eq!(marker.file_name().unwrap(), "queue.json.cancel-7");
        clear_cancel_marker(&path, 7);
        assert!(!cancel_requested(&path, 7));
        let _ = fs::remove_dir_all(&root);
    }
}
