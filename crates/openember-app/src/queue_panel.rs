//! The render queue window: jobs, live progress and the job file shared with
//! the CLI and the MCP server.
//!
//! Jobs run on one worker thread at a time, through the same `SceneSource`
//! exporter the Export window uses. The queue file is written after every
//! status change and every finished frame, so jobs survive a restart.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use egui::{RichText, Ui};
use openember_graph::{Document, VariationPlan};
use openember_io::export::{
    ExportFailure, ExportSettings, Format, Frame, FrameSource, Outcome, Progress, export,
};
use openember_io::queue::{
    JobStatus, QueueFile, QueueFormat, QueueJob, QueueVariation, default_queue_path, load_queue,
    save_queue, write_variation_manifest,
};
use openember_ui::{icons, theme};

use crate::export_source::SceneSource;

/// One worker event sent back to the window.
enum Event {
    Progress {
        id: u64,
        progress: Progress,
    },
    Done {
        id: u64,
        outcome: Box<Outcome>,
        elapsed_ms: u64,
    },
    Failed {
        id: u64,
        frame: u32,
        message: String,
        elapsed_ms: u64,
    },
    Cancelled {
        id: u64,
        elapsed_ms: u64,
    },
}

/// The job the worker thread is running now.
struct Active {
    id: u64,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    receiver: Receiver<Event>,
    finished: bool,
}

/// What the Add job form holds.
#[derive(Clone, Debug)]
struct Form {
    scene: String,
    format: QueueFormat,
    out: String,
    name: String,
    start: u32,
    end: u32,
    width: u32,
    height: u32,
    fps: u32,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            scene: String::new(),
            format: QueueFormat::Png,
            out: "assets/exports".to_string(),
            name: String::new(),
            start: 0,
            end: 7,
            width: 320,
            height: 180,
            fps: 30,
        }
    }
}

/// The window, its job file and the running worker.
pub struct QueueUi {
    /// True while the window is open.
    pub open: bool,
    /// The queue file path.
    pub path: PathBuf,
    /// Jobs, loaded from the queue file.
    pub queue: QueueFile,
    form: Form,
    message: String,
    active: Option<Active>,
    auto_run: bool,
}

impl Default for QueueUi {
    fn default() -> Self {
        Self::new()
    }
}

impl QueueUi {
    /// Loads the queue file and starts with a closed window.
    pub fn new() -> Self {
        let path = default_queue_path();
        let (queue, message) = match load_queue(&path) {
            Ok(queue) => (queue, String::new()),
            Err(error) => (
                QueueFile::default(),
                format!("Cannot read queue file {}: {error}", path.display()),
            ),
        };
        Self {
            open: false,
            path,
            queue,
            form: Form::default(),
            message,
            active: None,
            auto_run: false,
        }
    }

    /// Reloads the queue file (for a headless shot or after the CLI edited it).
    pub fn reload(&mut self) {
        if let Ok(queue) = load_queue(&self.path) {
            self.queue = queue;
        }
    }

    /// Adds one variation batch job to the queue and asks the worker to start
    /// it. The running document is saved as `source.ember` inside the batch
    /// folder, so the job is self-contained.
    pub fn enqueue_variation_batch(
        &mut self,
        document: &Document,
        base: &ExportSettings,
        plan: &VariationPlan,
    ) -> Result<u64, String> {
        let out = base.folder.clone();
        let name = if base.name.trim().is_empty() {
            "variations".to_string()
        } else {
            base.name.clone()
        };
        let folder = out.join(&name);
        std::fs::create_dir_all(&folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
        let source = folder.join("source.ember");
        openember_graph::Project::new(document.clone())
            .save(&source)
            .map_err(|error| error.to_string())?;
        let format = match base.format {
            Format::Png => QueueFormat::Png,
            Format::Flipbook => QueueFormat::Flipbook,
            Format::Mp4 => QueueFormat::Mp4,
            Format::Animation => QueueFormat::Animation,
            _ => QueueFormat::Png,
        };
        let rows = plan.rows();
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
        let fallback = base.frames().max(1);
        let job = QueueJob {
            scene: source,
            format,
            out,
            name,
            start: 0,
            end: fallback - 1,
            width: base.width.max(1),
            height: base.height.max(1),
            fps: base.fps.max(1),
            grid_resolution: 0,
            status: JobStatus::Queued,
            variation_seed: Some(plan.seed),
            variations,
            ..QueueJob::default()
        };
        job.validate()?;
        let id = self.queue.add(job)?;
        self.save();
        self.open = true;
        self.auto_run = true;
        self.message = format!("Batch job #{id} queued: {} variation(s)", rows.len());
        Ok(id)
    }

    /// Uses a chosen queue file, for tests and headless captures.
    pub fn at_path(path: PathBuf) -> Self {
        let mut ui = Self::new();
        ui.path = path;
        ui.reload();
        ui
    }

    /// Fills the panel for a headless capture. With `running`, a real job is
    /// started on the worker and the call waits for its first finished frames.
    pub fn shot_prepare(&mut self, empty: bool, running: bool, scene: &Path) {
        self.message.clear();
        self.auto_run = false;
        if empty {
            self.save();
            return;
        }
        let out = PathBuf::from("assets/exports");
        let done = QueueJob {
            scene: scene.to_path_buf(),
            format: QueueFormat::Png,
            out: out.clone(),
            name: "vortex_plume".to_string(),
            start: 0,
            end: 23,
            width: 320,
            height: 180,
            fps: 30,
            status: JobStatus::Done,
            frames_total: 24,
            frames_done: 24,
            current_frame: Some(23),
            elapsed_ms: 4820,
            remaining_ms: Some(0),
            output_files: vec![
                out.join("vortex_plume").join("vortex_plume_0023.png"),
                out.join("vortex_plume").join("manifest.json"),
            ],
            ..QueueJob::default()
        };
        let _ = self.queue.add(done);
        if !running {
            let failed = QueueJob {
                scene: PathBuf::from("assets/scenes/missing.ember"),
                format: QueueFormat::Flipbook,
                out: out.clone(),
                name: "smoke_plume".to_string(),
                start: 0,
                end: 47,
                width: 640,
                height: 360,
                fps: 30,
                status: JobStatus::Failed,
                frames_total: 48,
                frames_done: 0,
                failed_frame: Some(0),
                elapsed_ms: 40,
                error: Some(
                    "frame 0: cannot open project assets/scenes/missing.ember: No such file or directory"
                        .to_string(),
                ),
                ..QueueJob::default()
            };
            let _ = self.queue.add(failed);
        }
        if running {
            let job = QueueJob {
                scene: scene.to_path_buf(),
                format: QueueFormat::Animation,
                out: out.clone(),
                name: "campfire_night".to_string(),
                start: 0,
                end: 71,
                width: 320,
                height: 180,
                fps: 30,
                status: JobStatus::Queued,
                ..QueueJob::default()
            };
            if let Ok(id) = self.queue.add(job) {
                self.start_job(id);
                self.wait_for_shot(2, std::time::Duration::from_secs(30));
            }
        }
        let queued = QueueJob {
            scene: scene.to_path_buf(),
            format: QueueFormat::Mp4,
            out: out.clone(),
            name: "campfire_turntable".to_string(),
            start: 0,
            end: 71,
            width: 640,
            height: 360,
            fps: 30,
            status: JobStatus::Queued,
            frames_total: 72,
            ..QueueJob::default()
        };
        let _ = self.queue.add(queued);
        self.save();
    }

    /// Pumps worker events until a running job has finished `frames` frames.
    fn wait_for_shot(&mut self, frames: u32, timeout: std::time::Duration) {
        let started = Instant::now();
        while started.elapsed() < timeout {
            let mut events = Vec::new();
            if let Some(active) = &self.active {
                while let Ok(event) = active.receiver.try_recv() {
                    events.push(event);
                }
            }
            for event in events {
                self.apply_event(event);
            }
            let done = self
                .queue
                .jobs
                .iter()
                .any(|job| job.status == JobStatus::Running && job.frames_done >= frames);
            if done {
                return;
            }
            let still_running = self
                .queue
                .jobs
                .iter()
                .any(|job| job.status == JobStatus::Running);
            if !still_running && self.active.as_ref().is_none_or(|active| active.finished) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Saves the job file, keeping the window usable if the disk refuses.
    fn save(&mut self) {
        if let Err(error) = save_queue(&self.path, &self.queue) {
            self.message = format!("Cannot write queue file {}: {error}", self.path.display());
        }
    }

    /// Draws the window. `current` is the open project file, offered as the
    /// scene of a new job.
    pub fn show(&mut self, ctx: &egui::Context, current: Option<&Path>) {
        self.poll(ctx);
        if self.form.scene.trim().is_empty()
            && let Some(path) = current
        {
            self.form.scene = path.display().to_string();
        }
        if !self.open {
            return;
        }
        let mut open = self.open;
        let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
            .fill(theme::surface())
            .stroke(egui::Stroke::new(1.0, theme::line()));
        egui::Window::new("Render queue")
            .open(&mut open)
            .fade_in(false)
            .order(egui::Order::Foreground)
            .frame(frame)
            .default_pos([250.0, 12.0])
            .default_size([660.0, 860.0])
            .min_width(600.0)
            .resizable(false)
            .show(ctx, |ui| {
                self.contents(ui);
            });
        self.open = open;
    }

    fn contents(&mut self, ui: &mut Ui) {
        self.header(ui);
        ui.add_space(8.0);
        self.add_form(ui);
        ui.add_space(8.0);
        theme::section_header(ui, "Jobs");
        ui.add_space(6.0);
        if self.queue.jobs.is_empty() {
            self.empty_state(ui);
        } else {
            let mut actions: Vec<Action> = Vec::new();
            egui::ScrollArea::vertical()
                .max_height(494.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for job in &self.queue.jobs {
                        let action = job_card(ui, job, self.active.as_ref().map(|a| a.id));
                        if let Some(action) = action {
                            actions.push(action);
                        }
                        ui.add_space(6.0);
                    }
                });
            for action in actions {
                self.apply(action);
            }
        }
        ui.add_space(4.0);
        if !self.message.is_empty() {
            ui.label(
                RichText::new(&self.message)
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Queue file: {}", self.path.display()))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            icons::icon(ui, "list-unordered", 20.0, theme::accent());
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Render queue")
                        .size(theme::FONT_TITLE)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new(
                        "Jobs run headless and survive a restart. One job runs at a time.",
                    )
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let queued = self
                    .queue
                    .jobs
                    .iter()
                    .filter(|job| job.status == JobStatus::Queued)
                    .count();
                let can_start = queued > 0 && self.active.is_none();
                if ui
                    .add_enabled(
                        can_start,
                        egui::Button::new(RichText::new("Start queue").size(theme::FONT_LABEL)),
                    )
                    .on_hover_text("Run every queued job in order")
                    .clicked()
                {
                    self.auto_run = true;
                    self.message = format!("Starting {queued} queued job(s)");
                    self.start_next();
                }
                if self.active.is_some() {
                    theme::accent_badge(ui, "running");
                }
            });
        });
    }

    fn add_form(&mut self, ui: &mut Ui) {
        egui::Frame::new()
            .fill(theme::surface_2())
            .stroke(egui::Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                theme::section_header(ui, "Add a job");
                ui.add_space(4.0);
                egui::Grid::new("openember_queue_form")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        field_label(ui, "Project");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.form.scene)
                                    .desired_width(360.0)
                                    .hint_text("path to an .ember project"),
                            );
                        });
                        ui.end_row();

                        field_label(ui, "Format");
                        ui.horizontal(|ui| {
                            for format in
                                [
                                    QueueFormat::Png,
                                    QueueFormat::Flipbook,
                                    QueueFormat::Mp4,
                                    QueueFormat::Animation,
                                ]
                            {
                                let selected = self.form.format == format;
                                if ui
                                    .selectable_label(selected, format.label())
                                    .on_hover_text(match format {
                                        QueueFormat::Png => "One PNG per frame with a manifest",
                                        QueueFormat::Flipbook => {
                                            "One PNG atlas, its JSON sidecar and a manifest"
                                        }
                                        QueueFormat::Mp4 => "One H.264 MP4 through ffmpeg",
                                        QueueFormat::Animation => {
                                            "One PNG per frame plus an MP4; the MP4 is skipped cleanly when ffmpeg is missing"
                                        }
                                    })
                                    .clicked()
                                {
                                    self.form.format = format;
                                }
                            }
                        });
                        ui.end_row();

                        field_label(ui, "Output folder");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.form.out)
                                .desired_width(260.0)
                                .hint_text("parent folder for <name>/"),
                        );
                        ui.end_row();

                        field_label(ui, "Name");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.form.name)
                                .desired_width(260.0)
                                .hint_text("run folder and file stem; default from the project"),
                        );
                        ui.end_row();

                        field_label(ui, "Frame range");
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Start")
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                            ui.add(egui::DragValue::new(&mut self.form.start).range(0..=100_000));
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("End")
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                            ui.add(egui::DragValue::new(&mut self.form.end).range(0..=100_000));
                        });
                        ui.end_row();

                        field_label(ui, "Resolution");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.form.width)
                                    .range(1..=16_384)
                                    .speed(1),
                            );
                            ui.label(
                                RichText::new("x")
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                            ui.add(
                                egui::DragValue::new(&mut self.form.height)
                                    .range(1..=16_384)
                                    .speed(1),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("FPS")
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                            ui.add(egui::DragValue::new(&mut self.form.fps).range(1..=240));
                        });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, "Add job")
                        .on_hover_text("Add this job to the queue")
                        .clicked()
                    {
                        self.add_from_form();
                    }
                    let frames = self.form.end.saturating_sub(self.form.start) + 1;
                    ui.label(
                        RichText::new(format!(
                            "{} · {} frame(s) · {}x{} · {} fps",
                            self.form.format.label(),
                            frames,
                            self.form.width,
                            self.form.height,
                            self.form.fps
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                });
            });
    }

    fn empty_state(&mut self, ui: &mut Ui) {
        egui::Frame::new()
            .fill(theme::surface_2())
            .stroke(egui::Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    icons::icon(ui, "list-unordered", 28.0, theme::muted());
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("No jobs in the queue")
                            .size(theme::FONT_LABEL)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(
                            "Fill in the form above and add a PNG sequence, PNG flipbook, MP4 or PNG + MP4 animation job.",
                        )
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                });
            });
    }

    fn add_from_form(&mut self) {
        let scene = PathBuf::from(self.form.scene.trim());
        if scene.as_os_str().is_empty() {
            self.message =
                "The job needs a project file. Save the project or type its path.".to_string();
            return;
        }
        let name = if self.form.name.trim().is_empty() {
            scene
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_else(|| "job".to_string())
        } else {
            self.form.name.trim().to_string()
        };
        let job = QueueJob {
            scene,
            format: self.form.format,
            out: PathBuf::from(self.form.out.trim()),
            name,
            start: self.form.start,
            end: self.form.end,
            width: self.form.width,
            height: self.form.height,
            fps: self.form.fps,
            grid_resolution: 0,
            status: JobStatus::Queued,
            ..QueueJob::default()
        };
        match self.queue.add(job) {
            Ok(id) => {
                self.save();
                self.form.name.clear();
                self.message = format!("Added job #{id}");
            }
            Err(error) => self.message = error,
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Pause(id) => {
                if let Some(active) = &self.active
                    && active.id == id
                {
                    active.pause.store(true, Ordering::Relaxed);
                }
                if let Some(job) = self.queue.find_mut(id)
                    && job.status == JobStatus::Running
                {
                    job.status = JobStatus::Paused;
                    job.error = Some("paused by the user".to_string());
                    self.save();
                    self.message = format!("Paused job #{id}");
                }
            }
            Action::Resume(id) => {
                if let Some(active) = &self.active
                    && active.id == id
                {
                    active.pause.store(false, Ordering::Relaxed);
                    if let Some(job) = self.queue.find_mut(id) {
                        job.status = JobStatus::Running;
                        job.error = None;
                        self.save();
                        self.message = format!("Resumed job #{id}");
                    }
                } else {
                    if let Some(job) = self.queue.find_mut(id) {
                        job.reset_for_run();
                        self.save();
                    }
                    self.start_job(id);
                    self.message = format!("Resumed job #{id}");
                }
            }
            Action::Cancel(id) => {
                if let Some(active) = &self.active
                    && active.id == id
                {
                    active.cancel.store(true, Ordering::Relaxed);
                    active.pause.store(false, Ordering::Relaxed);
                    self.message = format!("Cancelling job #{id}");
                } else if let Some(job) = self.queue.find_mut(id)
                    && job.is_open()
                {
                    job.status = JobStatus::Cancelled;
                    job.error = Some("cancelled".to_string());
                    job.remaining_ms = None;
                    self.save();
                    self.message = format!("Cancelled job #{id}");
                }
            }
            Action::Retry(id) => {
                if let Some(job) = self.queue.find_mut(id) {
                    job.reset_for_run();
                    self.save();
                }
                self.auto_run = true;
                self.message = format!("Retrying job #{id}");
                self.start_next();
            }
            Action::Remove(id) => {
                self.queue.jobs.retain(|job| job.id != id);
                self.save();
                self.message = format!("Removed job #{id}");
            }
            Action::Open(id) => {
                if let Some(job) = self.queue.find(id) {
                    crate::export_panel::open_folder(&job.run_folder());
                }
            }
        }
    }

    /// Drains worker events, updates the queue and starts the next queued job.
    pub fn poll(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(active) = &self.active {
            loop {
                match active.receiver.try_recv() {
                    Ok(event) => events.push(event),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => break,
                }
            }
        }
        for event in events {
            self.apply_event(event);
        }
        if let Some(active) = &mut self.active
            && active.finished
        {
            self.active = None;
        }
        if self.active.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.auto_run && self.active.is_none() {
            self.start_next();
        }
    }

    fn apply_event(&mut self, event: Event) {
        match event {
            Event::Progress { id, progress } => {
                if let Some(job) = self.queue.find_mut(id)
                    && job.status == JobStatus::Running
                {
                    job.frames_done = progress.done;
                    job.frames_total = progress.total;
                    job.current_frame = Some(progress.current);
                    job.elapsed_ms = progress.elapsed.as_millis() as u64;
                    job.remaining_ms = progress.remaining.map(|left| left.as_millis() as u64);
                    self.save();
                }
            }
            Event::Done {
                id,
                outcome,
                elapsed_ms,
            } => {
                if let Some(job) = self.queue.find_mut(id) {
                    job.status = JobStatus::Done;
                    job.frames_done = job.frames_total;
                    job.current_frame = Some(job.end);
                    job.elapsed_ms = elapsed_ms;
                    job.remaining_ms = Some(0);
                    job.error = None;
                    job.failed_frame = None;
                    job.output_files = outcome.files.clone();
                    if !job.output_files.contains(&outcome.manifest) {
                        job.output_files.push(outcome.manifest.clone());
                    }
                    let skipped = outcome.mp4_skipped
                        || (job.format == QueueFormat::Animation
                            && !outcome
                                .files
                                .iter()
                                .any(|file| file.extension().is_some_and(|ext| ext == "mp4")));
                    self.message = format!(
                        "Job #{id} done: {} file(s) in {:.1}s to {}{}",
                        outcome.files.len(),
                        elapsed_ms as f64 / 1000.0,
                        outcome.folder.display(),
                        if skipped {
                            " · MP4 skipped (ffmpeg not found)"
                        } else {
                            ""
                        }
                    );
                    self.save();
                }
                if let Some(active) = &mut self.active {
                    active.finished = true;
                }
            }
            Event::Failed {
                id,
                frame,
                message,
                elapsed_ms,
            } => {
                if let Some(job) = self.queue.find_mut(id) {
                    job.status = JobStatus::Failed;
                    job.failed_frame = Some(frame);
                    job.elapsed_ms = elapsed_ms;
                    job.remaining_ms = None;
                    job.error = Some(format!("frame {frame}: {message}"));
                    self.message = format!("Job #{id} failed at frame {frame}: {message}");
                    self.save();
                }
                if let Some(active) = &mut self.active {
                    active.finished = true;
                }
            }
            Event::Cancelled { id, elapsed_ms } => {
                if let Some(job) = self.queue.find_mut(id) {
                    job.status = JobStatus::Cancelled;
                    job.error = Some("cancelled".to_string());
                    job.elapsed_ms = elapsed_ms;
                    job.remaining_ms = None;
                    self.message = format!("Cancelled job #{id}");
                    self.save();
                }
                if let Some(active) = &mut self.active {
                    active.finished = true;
                }
            }
        }
    }

    fn start_next(&mut self) {
        if self.active.is_some() {
            return;
        }
        let next = self
            .queue
            .jobs
            .iter()
            .find(|job| job.status == JobStatus::Queued)
            .map(|job| job.id);
        match next {
            Some(id) => self.start_job(id),
            None => self.auto_run = false,
        }
    }

    fn start_job(&mut self, id: u64) {
        if self.active.is_some() {
            return;
        }
        let Some(job) = self.queue.find_mut(id).cloned() else {
            return;
        };
        let settings = job.export_settings();
        if settings.format == Format::Mp4 && !openember_io::export::mp4::available() {
            if let Some(slot) = self.queue.find_mut(id) {
                slot.status = JobStatus::Failed;
                slot.failed_frame = Some(job.start);
                slot.error = Some(format!(
                    "frame {}: {}",
                    job.start,
                    openember_io::export::mp4::MISSING
                ));
            }
            self.message = format!(
                "Job #{id} failed at frame {}: {}",
                job.start,
                openember_io::export::mp4::MISSING
            );
            self.save();
            return;
        }
        if let Some(slot) = self.queue.find_mut(id) {
            slot.status = JobStatus::Running;
            slot.frames_total = job.frame_count();
            slot.frames_done = 0;
            slot.current_frame = Some(job.start);
            slot.failed_frame = None;
            slot.error = None;
            slot.elapsed_ms = 0;
            slot.remaining_ms = None;
            slot.output_files.clear();
        }
        self.save();
        let cancel = Arc::new(AtomicBool::new(false));
        let pause = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = channel();
        {
            let cancel = Arc::clone(&cancel);
            let pause = Arc::clone(&pause);
            std::thread::spawn(move || {
                run_job(job, settings, sender, cancel, pause);
            });
        }
        self.active = Some(Active {
            id,
            cancel,
            pause,
            receiver,
            finished: false,
        });
    }
}

/// One thing the user asked the panel to do.
enum Action {
    Pause(u64),
    Resume(u64),
    Cancel(u64),
    Retry(u64),
    Remove(u64),
    Open(u64),
}

/// Draws one job card and returns the action its buttons asked for.
fn job_card(ui: &mut Ui, job: &QueueJob, active_id: Option<u64>) -> Option<Action> {
    let mut action = None;
    let border = match job.status {
        JobStatus::Running => theme::accent(),
        JobStatus::Failed => theme::negative(),
        _ => theme::line(),
    };
    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon, colour) = status_icon(job.status);
                icons::icon(ui, icon, 16.0, colour);
                ui.add_space(2.0);
                ui.label(
                    RichText::new(&job.name)
                        .size(theme::FONT_LABEL)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new(format!(
                        "#{} · {} · {:.0}s{}",
                        job.id,
                        job.format.label(),
                        job.elapsed_ms as f64 / 1000.0,
                        if job.is_variation_batch() {
                            format!(" · {} variations (batch)", job.variations.len())
                        } else {
                            String::new()
                        }
                    ))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, job.status);
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} → {} · frames {}-{} · {}x{} · {} fps",
                    job.scene.display(),
                    job.run_folder().display(),
                    job.start,
                    job.end,
                    job.width,
                    job.height,
                    job.fps
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
            let total = job.frames_total.max(1);
            let fraction = (job.frames_done as f32 / total as f32).clamp(0.0, 1.0);
            let bar_text = match job.status {
                JobStatus::Running | JobStatus::Paused => {
                    let frame = job.current_frame.unwrap_or(job.start);
                    let left = job
                        .remaining_ms
                        .map(|ms| format!("{:.1}s left", ms as f64 / 1000.0))
                        .unwrap_or_else(|| "estimating".to_string());
                    format!(
                        "frame {frame} · {}/{} frames done · {:.1}s elapsed · {left}",
                        job.frames_done,
                        job.frames_total,
                        job.elapsed_ms as f64 / 1000.0
                    )
                }
                JobStatus::Done => {
                    let skipped = job.format == QueueFormat::Animation
                        && !job
                            .output_files
                            .iter()
                            .any(|file| file.extension().is_some_and(|ext| ext == "mp4"));
                    format!(
                        "{}/{} frames done · {:.1}s elapsed{}",
                        job.frames_done,
                        job.frames_total,
                        job.elapsed_ms as f64 / 1000.0,
                        if skipped { " · MP4 skipped" } else { "" }
                    )
                }
                JobStatus::Failed => format!(
                    "failed at frame {} · {}/{} frames done",
                    job.failed_frame.unwrap_or(job.start),
                    job.frames_done,
                    job.frames_total
                ),
                JobStatus::Cancelled => "cancelled".to_string(),
                JobStatus::Queued => format!("{} frame(s) waiting", job.frames_total),
            };
            ui.add(
                egui::ProgressBar::new(fraction)
                    .show_percentage()
                    .text(RichText::new(bar_text).size(theme::FONT_SMALL)),
            );
            if let Some(error) = &job.error
                && job.status == JobStatus::Failed
            {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(error)
                        .size(theme::FONT_SMALL)
                        .color(theme::negative()),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                match job.status {
                    JobStatus::Running => {
                        if theme::button(ui, "Pause")
                            .on_hover_text("Pause this job")
                            .clicked()
                        {
                            action = Some(Action::Pause(job.id));
                        }
                        if theme::button(ui, "Cancel")
                            .on_hover_text("Stop this job")
                            .clicked()
                        {
                            action = Some(Action::Cancel(job.id));
                        }
                    }
                    JobStatus::Paused => {
                        if theme::primary_button(ui, "Resume")
                            .on_hover_text("Resume this job")
                            .clicked()
                        {
                            action = Some(Action::Resume(job.id));
                        }
                        if theme::button(ui, "Cancel")
                            .on_hover_text("Stop this job")
                            .clicked()
                        {
                            action = Some(Action::Cancel(job.id));
                        }
                    }
                    JobStatus::Queued => {
                        if theme::button(ui, "Cancel")
                            .on_hover_text("Remove this job from the queue")
                            .clicked()
                        {
                            action = Some(Action::Cancel(job.id));
                        }
                    }
                    JobStatus::Failed | JobStatus::Cancelled => {
                        if theme::primary_button(ui, "Retry")
                            .on_hover_text("Run this job again")
                            .clicked()
                        {
                            action = Some(Action::Retry(job.id));
                        }
                        if theme::button(ui, "Remove").clicked() {
                            action = Some(Action::Remove(job.id));
                        }
                    }
                    JobStatus::Done => {
                        if theme::button(ui, "Open folder").clicked() {
                            action = Some(Action::Open(job.id));
                        }
                        if theme::button(ui, "Remove").clicked() {
                            action = Some(Action::Remove(job.id));
                        }
                    }
                }
                if active_id == Some(job.id) && job.status == JobStatus::Running {
                    ui.label(
                        RichText::new("worker active")
                            .size(theme::FONT_SMALL)
                            .color(theme::accent()),
                    );
                }
            });
        });
    action
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme::FONT_LABEL)
            .color(theme::muted()),
    );
}

fn status_icon(status: JobStatus) -> (&'static str, egui::Color32) {
    match status {
        JobStatus::Queued => ("clock", theme::muted()),
        JobStatus::Running => ("sync", theme::accent()),
        JobStatus::Paused => ("pause", theme::notice()),
        JobStatus::Done => ("check-circle", theme::positive()),
        JobStatus::Failed => ("alert", theme::negative()),
        JobStatus::Cancelled => ("x-circle", theme::muted()),
    }
}

fn status_badge(ui: &mut Ui, status: JobStatus) {
    match status {
        JobStatus::Done => {
            theme::badge(
                ui,
                status.label(),
                theme::success_muted(),
                theme::positive(),
            );
        }
        JobStatus::Failed => {
            theme::badge(ui, status.label(), theme::danger_muted(), theme::negative());
        }
        JobStatus::Running => {
            theme::accent_badge(ui, status.label());
        }
        JobStatus::Paused => {
            theme::badge(
                ui,
                status.label(),
                theme::attention_muted(),
                theme::notice(),
            );
        }
        JobStatus::Queued | JobStatus::Cancelled => {
            theme::badge(ui, status.label(), theme::surface_3(), theme::muted());
        }
    }
}

/// Blocks in `frame` while the job is paused, and stops when it is cancelled.
struct PausableSource<'a> {
    inner: &'a mut SceneSource,
    pause: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    current: Arc<AtomicU32>,
}

impl FrameSource for PausableSource<'_> {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        while self.pause.load(Ordering::Relaxed) && !self.cancel.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if self.cancel.load(Ordering::Relaxed) {
            return Err(ExportFailure::Frames("cancelled".to_string()));
        }
        self.current.store(index, Ordering::Relaxed);
        self.inner.frame(index)
    }
}

/// Runs one job on the worker thread and sends its events back.
fn run_job(
    job: QueueJob,
    settings: ExportSettings,
    sender: std::sync::mpsc::Sender<Event>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
) {
    let started = Instant::now();
    let current = Arc::new(AtomicU32::new(job.start));
    let id = job.id;
    let result = (|| -> Result<Outcome, ExportFailure> {
        if job.is_variation_batch() {
            return run_variation_batch(
                &job,
                &settings,
                sender.clone(),
                cancel.clone(),
                pause.clone(),
                started,
            );
        }
        let project = openember_graph::Project::load(&job.scene).map_err(|error| {
            ExportFailure::Frames(format!(
                "cannot open project {}: {error}",
                job.scene.display()
            ))
        })?;
        let mut document = project.document;
        if job.grid_resolution > 0
            && let Some(patched) =
                crate::export_util::with_grid_resolution(&document, job.grid_resolution)
        {
            document = patched;
        }
        let mut source = SceneSource::new(&document, &settings).map_err(ExportFailure::Frames)?;
        let mut pausable = PausableSource {
            inner: &mut source,
            pause: Arc::clone(&pause),
            cancel: Arc::clone(&cancel),
            current: Arc::clone(&current),
        };
        let report = sender.clone();
        export(&settings, &mut pausable, &cancel, &mut |progress| {
            let _ = report.send(Event::Progress { id, progress });
        })
    })();
    let elapsed_ms = started.elapsed().as_millis() as u64;
    let done = match result {
        Ok(outcome) if outcome.cancelled || cancel.load(Ordering::Relaxed) => {
            Event::Cancelled { id, elapsed_ms }
        }
        Ok(outcome) => Event::Done {
            id,
            outcome: Box::new(outcome),
            elapsed_ms,
        },
        Err(_) if cancel.load(Ordering::Relaxed) => Event::Cancelled { id, elapsed_ms },
        Err(error) => Event::Failed {
            id,
            frame: current.load(Ordering::Relaxed),
            message: error.to_string(),
            elapsed_ms,
        },
    };
    let _ = sender.send(done);
}

/// Runs every variation of a batch job into its own subfolder and writes the
/// batch manifest with seed, values, output paths and hashes.
fn run_variation_batch(
    job: &QueueJob,
    base: &ExportSettings,
    sender: std::sync::mpsc::Sender<Event>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    started: Instant,
) -> Result<Outcome, ExportFailure> {
    let batch_folder = job.run_folder();
    std::fs::create_dir_all(&batch_folder).map_err(|source| ExportFailure::Write {
        path: batch_folder.clone(),
        source,
    })?;
    let project = openember_graph::Project::load(&job.scene).map_err(|error| {
        ExportFailure::Frames(format!(
            "cannot open project {}: {error}",
            job.scene.display()
        ))
    })?;
    let fallback = job.variation_fallback_frames();
    let total: u32 = job
        .variations
        .iter()
        .map(|row| openember_io::queue::variation_frames(row, fallback))
        .sum();
    let mut done_total = 0u32;
    let mut all_files: Vec<PathBuf> = Vec::new();
    let mut written: Vec<Vec<PathBuf>> = Vec::new();
    let mut cancelled = false;
    for row in &job.variations {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let frames = openember_io::queue::variation_frames(row, fallback);
        let graph_row = openember_graph::VariationRow {
            index: row.index,
            name: row.name.clone(),
            folder: row.folder.clone(),
            seed: row.seed,
            values: row.values.clone(),
        };
        let mut document = graph_row.apply(&project.document);
        if let Some(cells) = row.values.get("resolution") {
            let cells = cells.round() as u32;
            if let Some(patched) = crate::export_util::with_grid_resolution(&document, cells) {
                document = patched;
            }
        }
        let mut row_settings = base.clone();
        row_settings.folder = batch_folder.clone();
        row_settings.name = row.folder.clone();
        row_settings.start = 0;
        row_settings.end = frames - 1;
        let mut source =
            SceneSource::new(&document, &row_settings).map_err(ExportFailure::Frames)?;
        let current = Arc::new(AtomicU32::new(row.index));
        let mut pausable = PausableSource {
            inner: &mut source,
            pause: Arc::clone(&pause),
            cancel: Arc::clone(&cancel),
            current: Arc::clone(&current),
        };
        let offset = done_total;
        let report = sender.clone();
        let id = job.id;
        let outcome = export(&row_settings, &mut pausable, &cancel, &mut |progress| {
            let done = (offset + progress.done).min(total);
            let _ = report.send(Event::Progress {
                id,
                progress: Progress {
                    total,
                    done,
                    current: row.index,
                    elapsed: started.elapsed(),
                    remaining: None,
                },
            });
        })?;
        done_total += frames;
        let mut files = outcome.files;
        files.push(outcome.manifest);
        all_files.extend(files.iter().cloned());
        written.push(files);
        if outcome.cancelled {
            cancelled = true;
            break;
        }
    }
    let seed = job.variation_seed.unwrap_or(0);
    let (manifest_path, _manifest) =
        write_variation_manifest(&batch_folder, seed, &job.variations, &written)
            .map_err(ExportFailure::Frames)?;
    all_files.push(manifest_path.clone());
    let bytes = all_files
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok())
        .map(|meta| meta.len())
        .sum();
    Ok(Outcome {
        folder: batch_folder,
        files: all_files,
        manifest: manifest_path,
        cancelled,
        elapsed: started.elapsed(),
        bytes,
        mp4_skipped: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_uses_real_octicons_for_every_status() {
        for status in [
            JobStatus::Queued,
            JobStatus::Running,
            JobStatus::Paused,
            JobStatus::Done,
            JobStatus::Failed,
            JobStatus::Cancelled,
        ] {
            let (icon, _) = status_icon(status);
            assert!(icons::has(icon), "{icon} is not an Octicon");
        }
    }

    #[test]
    fn an_added_job_is_written_to_the_queue_file() {
        let root =
            std::env::temp_dir().join(format!("openember-panel-queue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let path = root.join("queue.json");
        let mut ui = QueueUi::at_path(path.clone());
        ui.form.scene = "shots/plume.ember".to_string();
        ui.form.format = QueueFormat::Mp4;
        ui.form.out = root.join("out").display().to_string();
        ui.form.name = "shot".to_string();
        ui.form.end = 9;
        ui.add_from_form();
        assert_eq!(ui.queue.jobs.len(), 1);
        let back = load_queue(&path).expect("load");
        assert_eq!(back.jobs.len(), 1);
        assert_eq!(back.jobs[0].frame_count(), 10);
        assert_eq!(back.jobs[0].format, QueueFormat::Mp4);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cancel_marks_a_queued_job_and_keeps_terminal_jobs() {
        let root =
            std::env::temp_dir().join(format!("openember-panel-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let path = root.join("queue.json");
        let mut ui = QueueUi::at_path(path);
        let mut job = QueueJob {
            scene: PathBuf::from("scene.ember"),
            out: PathBuf::from("out"),
            name: "shot".to_string(),
            start: 0,
            end: 3,
            ..QueueJob::default()
        };
        job.frames_total = 4;
        let id = ui.queue.add(job).expect("add");
        ui.apply(Action::Cancel(id));
        assert_eq!(ui.queue.find(id).expect("job").status, JobStatus::Cancelled);
        ui.apply(Action::Retry(id));
        // Retry starts the job; without a real project the worker will fail,
        // so only the queued state before the worker event is asserted here.
        assert_eq!(ui.queue.find(id).expect("job").status, JobStatus::Running);
        ui.apply(Action::Cancel(id));
        let _ = std::fs::remove_dir_all(&root);
    }
}
