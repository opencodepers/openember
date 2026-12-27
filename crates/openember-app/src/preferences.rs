//! The Preferences window and the code that applies each row.
//!
//! Every row is saved in the small user settings file and in the project file.
//! The defaults are EmberGen's: frames, 60 fps, autosave every 5 minutes, undo
//! depth 100 and interface scale 1.0.

use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use openember_graph::{InteractiveScale, Preferences, TimelineUnit};

/// State the Preferences window keeps between frames.
#[derive(Default)]
pub struct PreferencesUi {
    /// True while the window is shown.
    pub open: bool,
    /// The values the window opened with, so Cancel can restore them.
    pub snapshot: Option<Preferences>,
}

/// What a folder row falls back to when the field is empty.
pub fn resolved_folder(text: &str, fallback: PathBuf) -> PathBuf {
    let text = text.trim();
    if text.is_empty() {
        fallback
    } else {
        PathBuf::from(text)
    }
}

/// The recovery autosave folder: the row, or the app data folder's `autosave`.
pub fn autosave_folder(prefs: &Preferences) -> PathBuf {
    resolved_folder(
        &prefs.autosave_folder,
        openember_library::data_folder().join("autosave"),
    )
}

/// The folder the project open and save dialogs start in.
#[cfg(test)]
pub fn project_folder(prefs: &Preferences) -> PathBuf {
    resolved_folder(&prefs.default_project_folder, PathBuf::from("projects"))
}

/// The path of one recovery autosave file.
pub fn autosave_path(prefs: &Preferences, unix_secs: u64) -> PathBuf {
    autosave_folder(prefs).join(format!("autosave_{unix_secs}.ember"))
}

/// Draws the Preferences window. Returns true when a row changed or Reset was
/// clicked, so the caller saves the settings file and applies the values.
pub fn window(ctx: &egui::Context, state: &mut PreferencesUi, prefs: &mut Preferences) -> bool {
    let mut changed = false;
    let mut open = state.open;
    if open && state.snapshot.is_none() {
        state.snapshot = Some(prefs.clone());
    }
    let mut confirm = false;
    let mut cancel = false;
    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(openember_ui::theme::surface())
        .stroke(egui::Stroke::new(1.0, openember_ui::theme::line()));
    egui::Window::new("Preferences")
        .open(&mut open)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .default_pos([30.0, 70.0])
        .default_size([680.0, 540.0])
        .min_width(640.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new("Editor preferences")
                    .size(openember_ui::theme::FONT_LABEL)
                    .strong()
                    .color(openember_ui::theme::muted()),
            );
            ui.add_space(6.0);
            egui::Grid::new("openember_preferences_grid")
                .num_columns(2)
                .spacing([18.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Timeline unit");
                    ui.horizontal(|ui| {
                        for unit in TimelineUnit::ALL {
                            if ui
                                .radio_value(&mut prefs.timeline_unit, unit, unit.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    ui.label("Timeline frame rate");
                    if ui
                        .add(
                            egui::DragValue::new(&mut prefs.frame_rate)
                                .range(1..=240)
                                .speed(1.0)
                                .suffix(" fps"),
                        )
                        .on_hover_text("the frame rate the timeline simulates at")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("Autosave interval");
                    if ui
                        .add(
                            egui::DragValue::new(&mut prefs.autosave_interval)
                                .range(0..=240)
                                .speed(1.0)
                                .suffix(" minutes"),
                        )
                        .on_hover_text("minutes between recovery autosaves; 0 turns autosave off")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("Autosave folder");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut prefs.autosave_folder)
                                .hint_text("autosave")
                                .desired_width(320.0),
                        )
                        .on_hover_text("where recovery .ember files are written")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("Default project folder");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut prefs.default_project_folder)
                                .hint_text("projects")
                                .desired_width(320.0),
                        )
                        .on_hover_text("where the Open and Save project dialogs start")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("Undo depth");
                    if ui
                        .add(
                            egui::DragValue::new(&mut prefs.undo_depth)
                                .range(1..=500)
                                .speed(1.0)
                                .suffix(" actions"),
                        )
                        .on_hover_text("how many graph edits can be undone")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label("UI scale");
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Slider::new(
                                    &mut prefs.ui_scale,
                                    Preferences::UI_SCALE_MIN..=Preferences::UI_SCALE_MAX,
                                )
                                .step_by(0.05)
                                .fixed_decimals(2),
                            )
                            .on_hover_text("scale of all text and icons")
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label(format!("{:.2}x", prefs.ui_scale));
                    });
                    ui.end_row();
                });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Interactive performance")
                    .size(openember_ui::theme::FONT_LABEL)
                    .strong()
                    .color(openember_ui::theme::muted()),
            );
            ui.add_space(4.0);
            egui::Grid::new("openember_interactive_grid")
                .num_columns(2)
                .spacing([18.0, 10.0])
                .show(ui, |ui| {
                    ui.label("While orbiting or scrubbing");
                    ui.horizontal(|ui| {
                        for choice in InteractiveScale::ALL {
                            let tip = match choice {
                                InteractiveScale::Off => {
                                    "keep the full viewport render resolution while interacting"
                                }
                                InteractiveScale::Half => {
                                    "render the viewport at half width and height while interacting"
                                }
                                InteractiveScale::Quarter => {
                                    "render the viewport at quarter width and height while interacting"
                                }
                            };
                            if ui
                                .selectable_label(
                                    prefs.interactive_scale == choice,
                                    choice.label(),
                                )
                                .on_hover_text(tip)
                                .clicked()
                            {
                                prefs.interactive_scale = choice;
                                changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    ui.label("Node Graph minimap");
                    if ui
                        .checkbox(&mut prefs.show_minimap, "Show the minimap in the graph corner")
                        .on_hover_text("the graph toolbar toggle remembers this choice too")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(prefs.interactive_scale.caption())
                    .size(openember_ui::theme::FONT_SMALL)
                    .color(openember_ui::theme::muted()),
            );
            ui.label(
                egui::RichText::new(
                    "Only the viewport image resolution changes. The simulation grid keeps its picked size and keeps stepping during the scrub or camera move.",
                )
                .size(openember_ui::theme::FONT_SMALL)
                .color(openember_ui::theme::muted()),
            );
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .button("Reset to defaults")
                    .on_hover_text("restore EmberGen's values for every row")
                    .clicked()
                {
                    *prefs = Preferences::default();
                    changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Confirm").clicked() {
                        confirm = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
            ui.label(
                egui::RichText::new(format!(
                    "Saved automatically in {}",
                    openember_library::settings_path().display()
                ))
                .size(openember_ui::theme::FONT_SMALL)
                .color(openember_ui::theme::muted()),
            );
            ui.label(
                egui::RichText::new(
                    "Key bindings also live in Edit > Keybindings. Both are saved in this settings file and in each .ember project.",
                )
                .size(openember_ui::theme::FONT_SMALL)
                .color(openember_ui::theme::muted()),
            );
        });
    if cancel {
        if let Some(snapshot) = state.snapshot.take() {
            *prefs = snapshot;
            changed = true;
        }
        open = false;
    }
    if confirm {
        open = false;
    }
    if open && !state.open {
        state.snapshot = Some(prefs.clone());
    }
    state.open = open;
    if !open && !cancel && !confirm {
        state.snapshot = None;
    }
    if changed {
        *prefs = prefs.normalized();
    }
    changed
}

impl crate::app::State {
    /// Applies every preference row to the live app: timeline unit and rate,
    /// interface scale, undo depth and the autosave clock.
    pub(crate) fn apply_preferences(&mut self) {
        let prefs = self.library.settings.preferences.normalized();
        self.library.settings.preferences = prefs.clone();
        self.timeline_ui.show_seconds = prefs.timeline_unit == TimelineUnit::Seconds;
        self.egui_ctx.set_zoom_factor(prefs.ui_scale);
        self.canvas.undo_limit = prefs.undo_depth as usize;
        self.autosave_clock = Instant::now();
        if self.document.timeline.fps != prefs.frame_rate {
            self.document.timeline.fps = prefs.frame_rate;
        }
        self.document.graph.set_frame_rate(prefs.frame_rate as f32);
        let dt = 1.0 / prefs.frame_rate as f32;
        if (self.ui.sim.dt - dt).abs() > 1.0e-6 {
            self.ui.sim.dt = dt;
            self.ui.elapsed = self.ui.frame as f64 * dt as f64;
        }
    }

    /// Writes a recovery project into the autosave folder when its interval
    /// has passed. The open file path and scene name do not change.
    pub(crate) fn maybe_autosave(&mut self) {
        let prefs = self.library.settings.preferences.clone();
        if prefs.autosave_interval == 0 {
            return;
        }
        let interval = u64::from(prefs.autosave_interval) * 60;
        if self.autosave_clock.elapsed().as_secs() < interval {
            return;
        }
        self.autosave_clock = Instant::now();
        let unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|time| time.as_secs())
            .unwrap_or(0);
        let path = autosave_path(&prefs, unix);
        let result = self.project().save(&path);
        self.menu.message = Some(match result {
            Ok(()) => format!("autosaved {}", path.display()),
            Err(error) => format!("autosave failed: {error}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embergen_defaults_are_the_default_preferences() {
        let prefs = Preferences::default();
        assert_eq!(prefs.timeline_unit, TimelineUnit::Frames);
        assert_eq!(prefs.frame_rate, 60);
        assert_eq!(prefs.autosave_interval, 5);
        assert_eq!(prefs.undo_depth, 100);
        assert_eq!(prefs.ui_scale, 1.0);
        assert_eq!(prefs.autosave_folder, "autosave");
        assert_eq!(prefs.default_project_folder, "projects");
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let prefs = Preferences {
            frame_rate: 0,
            autosave_interval: 900,
            undo_depth: 0,
            ui_scale: 9.0,
            autosave_folder: "  recovery  ".to_string(),
            default_project_folder: " shots ".to_string(),
            ..Preferences::default()
        }
        .normalized();
        assert_eq!(prefs.frame_rate, 60);
        assert_eq!(prefs.autosave_interval, 240);
        assert_eq!(prefs.undo_depth, 1);
        assert_eq!(prefs.ui_scale, Preferences::UI_SCALE_MAX);
        assert_eq!(prefs.autosave_folder, "recovery");
        assert_eq!(prefs.default_project_folder, "shots");
        let negative = Preferences {
            ui_scale: -2.0,
            ..Preferences::default()
        }
        .normalized();
        assert_eq!(negative.ui_scale, Preferences::UI_SCALE_MIN);
        let nan = Preferences {
            ui_scale: f32::NAN,
            ..Preferences::default()
        }
        .normalized();
        assert_eq!(nan.ui_scale, 1.0);
    }

    #[test]
    fn the_autosave_path_uses_the_folder_row() {
        let prefs = Preferences {
            autosave_folder: "recovery".to_string(),
            ..Preferences::default()
        };
        assert_eq!(
            autosave_path(&prefs, 1234),
            PathBuf::from("recovery").join("autosave_1234.ember")
        );
        let empty = Preferences {
            autosave_folder: String::new(),
            ..Preferences::default()
        };
        assert!(
            autosave_path(&empty, 9).ends_with(PathBuf::from("autosave").join("autosave_9.ember"))
        );
    }

    #[test]
    fn the_project_folder_row_is_the_dialog_folder() {
        let mut menu = crate::app::MenuState::default();
        menu.open_in(crate::app::DialogKind::OpenProject, "shots");
        assert_eq!(
            menu.path,
            PathBuf::from("shots")
                .join("untitled.ember")
                .display()
                .to_string()
        );
        menu.open_in(crate::app::DialogKind::SaveProject, "");
        assert_eq!(
            menu.path,
            PathBuf::from("projects")
                .join("untitled.ember")
                .display()
                .to_string()
        );
        let prefs = Preferences {
            default_project_folder: "shots".to_string(),
            ..Preferences::default()
        };
        assert_eq!(project_folder(&prefs), PathBuf::from("shots"));
        let empty = Preferences {
            default_project_folder: String::new(),
            ..Preferences::default()
        };
        assert_eq!(project_folder(&empty), PathBuf::from("projects"));
    }

    #[test]
    fn the_interactive_scale_defaults_to_half_and_keeps_every_choice() {
        let prefs = Preferences::default();
        assert_eq!(prefs.interactive_scale, InteractiveScale::Half);
        assert_eq!(prefs.interactive_scale.scale(), 0.5);
        assert_eq!(InteractiveScale::Off.scale(), 1.0);
        assert_eq!(InteractiveScale::Quarter.scale(), 0.25);
        for choice in InteractiveScale::ALL {
            assert!(!choice.label().is_empty());
            assert!(!choice.caption().is_empty());
            assert_eq!(InteractiveScale::from_id(choice.id()), Some(choice));
        }
        assert_eq!(
            InteractiveScale::from_id("quarter"),
            Some(InteractiveScale::Quarter)
        );
        assert_eq!(InteractiveScale::from_id("nope"), None);
    }

    #[test]
    fn normalization_keeps_the_interactive_scale() {
        let prefs = Preferences {
            interactive_scale: InteractiveScale::Quarter,
            ..Preferences::default()
        }
        .normalized();
        assert_eq!(prefs.interactive_scale, InteractiveScale::Quarter);
    }
}
