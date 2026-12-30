//! The export inspector: settings, a progress row and a cancel button.
//!
//! The run itself happens on a thread, so the window stays alive while frames
//! are solved and written. It uses the same simulation and renderer as the
//! viewport, through [`crate::export_source::SceneSource`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use egui::{RichText, TextureHandle, Ui};
use openember_graph::Document;
use openember_io::export::{Aov, ExportSettings, Format, Outcome, Progress, export};

use crate::export_source::SceneSource;
use openember_io::export::FrameSource;

enum Message {
    Progress(Progress),
    Done(Box<Outcome>),
    Failed(String),
}

enum State {
    Idle,
    Running {
        receiver: Receiver<Message>,
        cancel: Arc<AtomicBool>,
        progress: Progress,
        started: Instant,
    },
}

/// The window, its settings and the state of the last run.
pub struct ExportPanel {
    /// True while the window is open.
    pub open: bool,
    settings: ExportSettings,
    state: State,
    note: String,
    outcome: Option<Outcome>,
    /// Cost of one frame at the last measured speed, in seconds.
    last_frame_seconds: Option<f32>,
    /// The frame the dry run last rendered, if any.
    dry: DryRun,
    /// Whether `ffmpeg` is on the PATH, checked when MP4 is selected.
    ffmpeg: Option<bool>,
}

impl ExportPanel {
    /// The settings of the next run, for the variations window.
    pub fn settings(&self) -> &ExportSettings {
        &self.settings
    }

    /// Puts the settings of a project file back in the window.
    pub fn set_settings(&mut self, settings: ExportSettings) {
        self.settings = settings;
    }

    /// The size the export writes, in pixels.
    pub fn size(&self) -> [u32; 2] {
        [self.settings.width.max(1), self.settings.height.max(1)]
    }

    /// Takes the per-pass choices of the Render tab into the next run.
    ///
    /// The choices decide what each pass shows and writes, so a Motion Vector
    /// pass writes velocity and its file carries the tag `motion_vector`.
    pub fn sync_pass_kinds(&mut self, view: &openember_library::settings::ViewSettings) {
        let choices = crate::pass_kind::export_map(view);
        if self.settings.pass_kinds != choices {
            self.settings.pass_kinds = choices;
        }
    }
}

/// What the dry run is doing.
enum DryRun {
    /// Nothing rendered yet.
    Idle,
    /// One frame is being rendered on a thread.
    Running(Receiver<Result<Previewed, String>>),
    /// One frame is in memory, as a thumbnail.
    Ready {
        texture: TextureHandle,
        bytes: usize,
        seconds: f32,
    },
    /// The render failed.
    Failed(String),
}

/// One frame rendered to memory: its picture, size and the time it took.
struct Previewed {
    width: u32,
    height: u32,
    rgba8: Vec<u8>,
    seconds: f32,
}

impl ExportPanel {
    /// Opens the window with the range of the timeline and the scene's choice
    /// of one file with all passes or beauty only.
    /// Opens the window on one format, for a shot.
    pub(crate) fn open_on(&mut self, format: Format) {
        self.open = true;
        self.settings.format = format;
    }

    /// Opens the window on EXR layers with the ten core AOVs ticked, for a shot.
    pub(crate) fn shot_aov_layers(&mut self) {
        self.open = true;
        self.settings.format = Format::ExrLayers;
        self.settings.aovs = Aov::ALL[..10]
            .iter()
            .map(|aov| aov.name().to_string())
            .collect();
    }

    pub fn open_at(&mut self, timeline: &openember_graph::Timeline, document: &Document) {
        self.open = true;
        self.settings.start = timeline.start;
        self.settings.end = timeline.end;
        self.settings.format = if document.graph.export_all_passes() {
            Format::ExrLayers
        } else {
            Format::Exr
        };
    }
}

impl Default for ExportPanel {
    fn default() -> Self {
        let mut settings = ExportSettings {
            name: "plume".to_string(),
            folder: "assets/exports".into(),
            width: 512,
            height: 288,
            ..Default::default()
        };
        // A headless capture can open the panel on one format.
        let mut open = false;
        if let Ok(name) = std::env::var("OPENEMBER_EXPORT")
            && let Some(format) = Format::from_name(&name)
        {
            settings.format = format;
            open = true;
        }
        Self {
            open,
            settings,
            state: State::Idle,
            note: "The exporter runs the solver from frame 0 when the scene is not simulated yet. A run resumes after frames already in the folder with a matching manifest and checksum."
                .into(),
            outcome: None,
            last_frame_seconds: None,
            dry: DryRun::Idle,
            ffmpeg: None,
        }
    }
}

impl ExportPanel {
    /// Draws the window. `document` is what a new run exports. True when the
    /// panel changed the scene, so the graph is saved with the new choice.
    pub fn show(&mut self, ui: &Ui, document: &mut Document) -> bool {
        self.poll();
        if !self.open {
            return false;
        }
        let mut open = self.open;
        let mut changed = false;
        egui::Window::new("Export")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .show(ui.ctx(), |ui| {
                let before = self.settings.format;
                let sim_size = simulation_size(document);
                let extras = extra_grids(document, sim_size);
                crate::export_fields::draw(ui, &mut self.settings, sim_size, &extras);
                // One setting behind both: a change in the format combo writes
                // the scene, and the row below is the saved value.
                if self.settings.format != before
                    && matches!(self.settings.format, Format::Exr | Format::ExrLayers)
                {
                    document
                        .graph
                        .set_export_all_passes(self.settings.format == Format::ExrLayers);
                    changed = true;
                }
                self.sync_format(document);
                // The pass choice only means something for an EXR file.
                if matches!(self.settings.format, Format::Exr | Format::ExrLayers) {
                    changed |= self.layers_row(ui, document);
                }
                self.estimate_row(ui, sim_size);
                self.ffmpeg_row(ui);
                self.dry_row(ui, document);
                ui.separator();
                if let Err(error) = self.settings.validate() {
                    ui.horizontal(|ui| {
                        openember_ui::icons::icon(ui, "alert", 14.0, openember_ui::theme::danger());
                        ui.label(
                            RichText::new(error.to_string())
                                .small()
                                .color(openember_ui::theme::danger()),
                        );
                    });
                }
                ui.label(RichText::new(&self.note).small());
                let kind =
                    crate::pass_kind::from_settings(&self.settings.pass_kinds, &self.settings.pass);
                ui.label(
                    RichText::new(format!(
                        "{} frame(s), {}x{}, {} → {}",
                        self.settings.frames(),
                        self.settings.width,
                        self.settings.height,
                        self.settings.pass,
                        kind.label()
                    ))
                    .small(),
                );
                ui.separator();
                self.buttons(ui, document);
                self.progress_row(ui);
                self.result_rows(ui);
            });
        self.open = open;
        changed
    }

    /// Keeps the format combo on the scene's saved choice, so the combo and the
    /// EXR passes row can never disagree.
    fn sync_format(&mut self, document: &Document) {
        let all = document.graph.export_all_passes();
        match self.settings.format {
            Format::ExrLayers if !all => self.settings.format = Format::Exr,
            Format::Exr if all => self.settings.format = Format::ExrLayers,
            _ => {}
        }
    }

    /// The EXR choice: one file with every pass, or the beauty pass alone.
    ///
    /// The choice lives in the scene, so a saved document opens with the same
    /// answer, and it sets the export format to match.
    fn layers_row(&mut self, ui: &mut Ui, document: &mut Document) -> bool {
        let all = document.graph.export_all_passes();
        let mut changed = false;
        ui.label(RichText::new("EXR passes").strong());
        ui.horizontal(|ui| {
            if ui
                .selectable_label(all, "One file, all passes")
                .on_hover_text("every pass as its own layer in one EXR")
                .clicked()
                && !all
            {
                document.graph.set_export_all_passes(true);
                self.settings.format = Format::ExrLayers;
                changed = true;
            }
            if ui
                .selectable_label(!all, "Beauty only")
                .on_hover_text("one layer, the graded look")
                .clicked()
                && all
            {
                document.graph.set_export_all_passes(false);
                if self.settings.format == Format::ExrLayers {
                    self.settings.format = Format::Exr;
                }
                changed = true;
            }
        });
        let layers = document.graph.export_layers().join(", ");
        ui.label(RichText::new(format!("layers: {layers}")).small());
        if all {
            ui.label(
                RichText::new("All passes renders the beauty pass plus every ticked AOV as its own EXR layer.")
                    .small(),
            );
        }
        changed
    }

    /// The real state of `ffmpeg`, checked once when MP4 is chosen and
    /// rechecked on request. The row is plain text and stays visible before a
    /// run starts, so a missing `ffmpeg` is known before any frame is solved.
    fn ffmpeg_row(&mut self, ui: &mut Ui) {
        if self.settings.format != Format::Mp4 {
            self.ffmpeg = None;
            return;
        }
        let ready = *self
            .ffmpeg
            .get_or_insert_with(openember_io::export::mp4::available);
        ui.horizontal(|ui| {
            if ready {
                ui.label(
                    RichText::new("ffmpeg: found on PATH. MP4 is encoded with ffmpeg after the frames are rendered.")
                        .small()
                        .color(openember_ui::theme::muted()),
                );
            } else {
                ui.label(
                    RichText::new(openember_io::export::mp4::MISSING)
                        .small()
                        .strong(),
                );
                if ui.button("Check again").clicked() {
                    self.ffmpeg = Some(openember_io::export::mp4::available());
                }
            }
        });
    }

    fn buttons(&mut self, ui: &mut Ui, document: &Document) {
        let running = matches!(self.state, State::Running { .. });
        let blocked = self.settings.format == Format::Mp4 && self.ffmpeg == Some(false);
        let invalid = self.settings.validate().is_err();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!running && !blocked && !invalid, egui::Button::new("Start"))
                .clicked()
            {
                self.start(document);
            }
            let cancelled = ui
                .add_enabled(running, egui::Button::new("Cancel"))
                .clicked();
            if cancelled && let State::Running { cancel, .. } = &self.state {
                cancel.store(true, Ordering::Relaxed);
            }
            if let Some(outcome) = &self.outcome {
                ui.label(
                    RichText::new(format!(
                        "{} file(s){}",
                        outcome.files.len(),
                        if outcome.cancelled { ", cancelled" } else { "" }
                    ))
                    .small(),
                );
            }
        });
    }

    fn start(&mut self, document: &Document) {
        if let Err(error) = self.settings.validate() {
            self.note = error.to_string();
            return;
        }
        if self.settings.format == Format::Mp4 && !openember_io::export::mp4::available() {
            self.ffmpeg = Some(false);
            self.note = openember_io::export::mp4::MISSING.to_string();
            return;
        }
        self.outcome = None;
        self.note =
            "Exporting: the solver runs from frame 0 unless the scene is already simulated."
                .to_string();
        let mut settings = self.settings.clone();
        // The file name says which output the pass writes. The panel keeps the
        // base name, so a second run does not stack the tags.
        let kind = crate::pass_kind::from_settings(&settings.pass_kinds, &settings.pass);
        if kind != crate::pass_kind::PassKind::Combined {
            settings.name = format!("{}_{}", settings.name, kind.tag());
        }
        let document = document.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let mut source = match SceneSource::new(&document, &settings) {
                Ok(source) => source,
                Err(error) => {
                    let _ = sender.send(Message::Failed(error));
                    return;
                }
            };
            let report = sender.clone();
            let result = export(&settings, &mut source, &flag, &mut |progress| {
                let _ = report.send(Message::Progress(progress));
            });
            let message = match result {
                Ok(outcome) => Message::Done(Box::new(outcome)),
                Err(error) => Message::Failed(error.to_string()),
            };
            let _ = sender.send(message);
        });
        self.state = State::Running {
            receiver,
            cancel,
            progress: Progress::default(),
            started: Instant::now(),
        };
    }

    fn poll(&mut self) {
        let State::Running {
            receiver, progress, ..
        } = &mut self.state
        else {
            return;
        };
        let mut done = None;
        loop {
            match receiver.try_recv() {
                Ok(Message::Progress(next)) => *progress = next,
                Ok(Message::Done(outcome)) => {
                    done = Some(Ok(*outcome));
                    break;
                }
                Ok(Message::Failed(error)) => {
                    done = Some(Err(error));
                    break;
                }
                Err(_) => break,
            }
        }
        if let Some(result) = done {
            match result {
                Ok(outcome) => {
                    let written = outcome.files.len() as f32;
                    let rendered = (outcome.files.len() as u32).saturating_sub(outcome.resumed);
                    if rendered > 0 {
                        self.last_frame_seconds =
                            Some(outcome.elapsed.as_secs_f32() / rendered as f32);
                    }
                    self.note = format!(
                        "Wrote {} file(s) to {}{}",
                        written as usize,
                        outcome.folder.display(),
                        if outcome.resumed > 0 {
                            format!(", resumed after {} kept frame(s)", outcome.resumed)
                        } else {
                            String::new()
                        }
                    );
                    self.outcome = Some(outcome);
                }
                Err(error) => self.note = format!("Export failed: {error}"),
            }
            self.state = State::Idle;
        }
    }

    fn progress_row(&mut self, ui: &mut Ui) {
        let State::Running {
            progress, started, ..
        } = &self.state
        else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f32();
        let left = progress
            .remaining
            .map(|left| format!("{:.1}s left", left.as_secs_f32()))
            .unwrap_or_else(|| "estimating".to_string());
        ui.add(
            egui::ProgressBar::new(progress.fraction())
                .text(format!("frame {} of {}", progress.done, progress.total)),
        );
        ui.label(
            RichText::new(format!(
                "Frame {} · {:.1}s elapsed · {left}",
                progress.current, elapsed
            ))
            .small(),
        );
    }
}

/// Simulator grid size of the scene, or the default 128 when there is none.
/// Every extra grid of the Simulation node, by name and grid, finest first.
fn extra_grids(document: &Document, sim_size: u32) -> Vec<(String, openember_core::Grid)> {
    let main = crate::export_util::resolution_grid(sim_size);
    let specs = document
        .graph
        .simulation()
        .and_then(|node| match &node.kind {
            openember_graph::NodeKind::Simulation(params) => Some(params.grids.specs()),
            _ => None,
        })
        .unwrap_or_default();
    openember_core::GridPlan::build(main, &specs)
        .extra
        .iter()
        .map(|(spec, grid)| (spec.role.slug().to_string(), *grid))
        .collect()
}

fn simulation_size(document: &Document) -> u32 {
    document
        .graph
        .simulation()
        .and_then(|node| match &node.kind {
            openember_graph::NodeKind::Simulation(params) => Some(params.grid_resolution),
            _ => None,
        })
        .unwrap_or(128)
}

impl ExportPanel {
    /// The estimate line: file size a frame, the total, the frames and the
    /// time at the last measured speed.
    fn estimate_row(&mut self, ui: &mut Ui, sim_size: u32) {
        use crate::export_estimate::{estimate, size_text, time_text};
        let estimate = estimate(&self.settings, sim_size, self.last_frame_seconds);
        let when = if estimate.guessed {
            "a guess until one frame has been rendered"
        } else {
            "at the last measured speed"
        };
        ui.label(
            RichText::new(format!(
                "About {} a frame, about {} in all for {} frame(s)",
                size_text(estimate.bytes_per_frame),
                size_text(estimate.total_bytes),
                self.settings.frames()
            ))
            .small(),
        );
        ui.label(
            RichText::new(format!(
                "About {} of rendering {when}",
                time_text(estimate.seconds)
            ))
            .small()
            .color(openember_ui::theme::muted()),
        );
    }

    /// The dry run: one frame at the chosen setting, in memory only.
    fn dry_row(&mut self, ui: &mut Ui, document: &Document) {
        self.poll_dry(ui);
        ui.horizontal(|ui| {
            let running = matches!(self.state, State::Running { .. })
                || matches!(self.dry, DryRun::Running(_));
            if ui
                .add_enabled(!running, egui::Button::new("Dry run"))
                .on_hover_text("render one frame to memory and look at it")
                .clicked()
            {
                self.start_dry_run(document);
            }
            if matches!(self.dry, DryRun::Running(_)) {
                ui.label(RichText::new("rendering one frame…").small());
            }
        });
        match &self.dry {
            DryRun::Ready {
                texture,
                bytes,
                seconds,
            } => {
                let size = texture.resolution_vec2();
                let scale = (260.0 / size.x).min(1.0);
                ui.add(
                    egui::Image::new((texture.id(), size * scale))
                        .corner_radius(openember_ui::theme::RADIUS_PANEL),
                );
                ui.label(
                    RichText::new(format!(
                        "One frame, about {} in memory, {seconds:.1}s to render. Nothing was written.",
                        crate::export_estimate::size_text(*bytes as u64)
                    ))
                    .small(),
                );
            }
            DryRun::Failed(error) => {
                ui.label(RichText::new(format!("Dry run failed: {error}")).small());
            }
            DryRun::Idle | DryRun::Running(_) => {}
        }
    }

    /// Starts one frame on a thread, with the current settings.
    fn start_dry_run(&mut self, document: &Document) {
        let settings = self.settings.clone();
        let document = document.clone();
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let started = Instant::now();
            let result = SceneSource::new(&document, &settings)
                .and_then(|mut source| source.frame(settings.start).map_err(|e| e.to_string()))
                .map(|frame| Previewed {
                    width: frame.width,
                    height: frame.height,
                    rgba8: frame.rgba8,
                    seconds: started.elapsed().as_secs_f32(),
                });
            let _ = sender.send(result);
        });
        self.dry = DryRun::Running(receiver);
    }

    /// Turns a finished dry run into a thumbnail.
    fn poll_dry(&mut self, ui: &Ui) {
        let DryRun::Running(receiver) = &self.dry else {
            return;
        };
        let Ok(result) = receiver.try_recv() else {
            return;
        };
        self.dry = match result {
            Ok(previewed) => {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [previewed.width as usize, previewed.height as usize],
                    &previewed.rgba8,
                );
                let texture =
                    ui.ctx()
                        .load_texture("openember_dry_run", image, egui::TextureOptions::LINEAR);
                DryRun::Ready {
                    texture,
                    bytes: previewed.rgba8.len(),
                    seconds: previewed.seconds,
                }
            }
            Err(error) => DryRun::Failed(error),
        };
    }

    /// What a finished run really cost, and where it went.
    fn result_rows(&mut self, ui: &mut Ui) {
        let Some(outcome) = &self.outcome else {
            return;
        };
        ui.label(
            RichText::new(format!(
                "Took {:.1}s, wrote {} in {} file(s)",
                outcome.elapsed.as_secs_f32(),
                crate::export_estimate::size_text(outcome.bytes),
                outcome.files.len()
            ))
            .small(),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new(outcome.folder.display().to_string()).small());
            if ui.button("Open folder").clicked() {
                open_folder(&outcome.folder);
            }
        });
    }
}

/// Opens a folder in the desktop's file manager. Errors are ignored: the run
/// itself is what matters, and a headless machine has no file manager.
pub fn open_folder(folder: &std::path::Path) {
    #[cfg(target_os = "linux")]
    let opener = "xdg-open";
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(target_os = "windows")]
    let opener = "explorer";
    let _ = std::process::Command::new(opener).arg(folder).spawn();
}
