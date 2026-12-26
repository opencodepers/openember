//! The Project manager: recent `.ember` projects and `.json` scenes.
//!
//! Each row shows a rendered thumbnail, the name, the size and the day the
//! file last changed. The toolbar can start a project, open a file, save the
//! open project or save it under a new name. Every row can be renamed,
//! duplicated or deleted; a delete asks first. The recent list lives in
//! `recents.json`, so the window shows the same cards on the next run.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use egui::{Align, Layout, RichText, Sense, Stroke, TextureHandle, Ui, Vec2};
use openember_library::{ProjectEntry, Recents};
use openember_ui::theme;

use crate::library_thumbs::{Thumb, Worker};

/// Width of one project card.
const CARD_WIDTH: f32 = 440.0;
/// Height of one project card.
const CARD_HEIGHT: f32 = 112.0;
/// Width of the picture in a card; a rendered thumbnail is 16:9.
const PICTURE_WIDTH: f32 = 160.0;

/// What the user asked for in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Open this project or scene file.
    OpenProject(PathBuf),
    /// Show the path dialog for an open file.
    OpenDialog,
    /// Start a new project.
    NewProject,
    /// Save the open project.
    Save,
    /// Save the open project under another path.
    SaveAs,
    /// Rename a project file.
    Rename { path: PathBuf, title: String },
    /// Copy a project file beside itself.
    Duplicate(PathBuf),
    /// Delete a project file after the confirm.
    Delete(PathBuf),
    /// Take one missing entry out of the recent list.
    RemoveRecent(PathBuf),
}

/// The window and its state.
#[derive(Default)]
pub struct ProjectManager {
    /// True while the window is shown.
    pub open: bool,
    /// Search text that filters the cards.
    search: String,
    /// The entry waiting for a delete confirmation.
    confirm: Option<PathBuf>,
    /// Title of that entry, for the question.
    confirm_title: String,
    /// The entry waiting for a new name.
    rename: Option<PathBuf>,
    /// The new name typed for that entry.
    rename_text: String,
    /// One line under the toolbar.
    note: String,
    /// Rendered thumbnails by file path.
    thumbs: HashMap<PathBuf, TextureHandle>,
    /// Cache key of each file path.
    keys: HashMap<PathBuf, String>,
    /// Keys already sent to the worker.
    requested: HashSet<String>,
    /// The thumbnail worker, started on first use.
    worker: Option<Worker>,
}

impl ProjectManager {
    /// True while a delete is waiting for an answer.
    pub fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    /// True while a rename is waiting for a name.
    pub fn renaming(&self) -> bool {
        self.rename.is_some()
    }

    /// Sets the window state for a capture: the search text, note and open flag.
    pub fn shot_state(&mut self, search: &str, note: &str) {
        self.open = true;
        self.search = search.to_string();
        self.note = note.to_string();
        self.confirm = None;
        self.rename = None;
    }

    /// Draws the window. Returns the action the user asked for.
    pub fn show(&mut self, ui: &Ui, recents: &mut Recents) -> Option<Action> {
        if !self.open {
            return None;
        }
        self.poll(ui.ctx());
        self.prepare(ui.ctx(), recents);
        let mut action = None;
        let mut open = self.open;
        let frame = egui::Frame::window(ui.style())
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::line()));
        egui::Window::new("Project manager")
            .open(&mut open)
            .collapsible(false)
            .fade_in(false)
            .order(egui::Order::Foreground)
            .frame(frame)
            .resizable(false)
            .fixed_size(egui::vec2(1020.0, 700.0))
            .default_pos(egui::pos2(210.0, 72.0))
            .show(ui.ctx(), |ui| {
                self.toolbar(ui, &mut action);
                ui.separator();
                if let Some(picked) = self.rename_row(ui) {
                    action = Some(picked);
                }
                if let Some(picked) = self.confirm_row(ui, recents) {
                    action = Some(picked);
                }
                let entries: Vec<ProjectEntry> = openember_library::project_entries(recents)
                    .into_iter()
                    .filter(|entry| matches(&entry.title, &self.search))
                    .collect();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Recent projects and scenes ({} of {})",
                            entries.len(),
                            openember_library::project_entries(recents).len()
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted())
                        .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.note.is_empty() {
                            ui.label(
                                RichText::new(&self.note)
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                        }
                    });
                });
                ui.add_space(theme::SPACE_8);
                if entries.is_empty() {
                    empty_state(ui, recents.items.is_empty(), &self.search);
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt("project_manager_grid")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let gap = 12.0;
                        let available = ui.available_width();
                        let columns =
                            (((available + gap) / (CARD_WIDTH + gap)).floor() as usize).clamp(1, 3);
                        let card_width = ((available - gap * (columns.saturating_sub(1)) as f32)
                            / columns as f32)
                            .max(300.0);
                        for row in entries.chunks(columns) {
                            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                            ui.horizontal(|ui| {
                                for entry in row {
                                    let texture = self.thumbs.get(&entry.path);
                                    let response = project_card(ui, entry, texture, card_width);
                                    apply_card_click(self, entry, response, &mut action);
                                }
                            });
                            ui.add_space(gap);
                        }
                    });
            });
        self.open = open;
        action
    }

    /// Search, New, Open, Save and Save As.
    fn toolbar(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "repo", 16.0, theme::accent());
            ui.label(
                RichText::new("Projects")
                    .size(theme::FONT_LABEL)
                    .color(theme::text())
                    .strong(),
            );
            ui.add_space(theme::SPACE_8);
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search projects and scenes")
                    .desired_width(240.0),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::primary_button(ui, "New project").clicked() {
                    *action = Some(Action::NewProject);
                }
                if openember_ui::icons::icon_text_button(
                    ui,
                    "file",
                    12.0,
                    "Open",
                    theme::FONT_LABEL,
                    theme::text(),
                    "Open a .ember project or .json scene",
                )
                .clicked()
                {
                    *action = Some(Action::OpenDialog);
                }
                if openember_ui::icons::icon_text_button(
                    ui,
                    "check",
                    12.0,
                    "Save",
                    theme::FONT_LABEL,
                    theme::text(),
                    "Save the open project",
                )
                .clicked()
                {
                    *action = Some(Action::Save);
                }
                if openember_ui::icons::icon_text_button(
                    ui,
                    "copy",
                    12.0,
                    "Save as",
                    theme::FONT_LABEL,
                    theme::text(),
                    "Save the open project under a new name",
                )
                .clicked()
                {
                    *action = Some(Action::SaveAs);
                }
            });
        });
    }

    /// The rename row: file name field and two buttons.
    fn rename_row(&mut self, ui: &mut Ui) -> Option<Action> {
        let path = self.rename.clone()?;
        let mut answer = None;
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "pencil", 12.0, theme::muted());
            ui.label(
                RichText::new("New name")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.rename_text)
                    .desired_width(220.0)
                    .hint_text("project name"),
            );
            if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                answer = Some(Action::Rename {
                    path: path.clone(),
                    title: self.rename_text.trim().to_string(),
                });
                self.rename = None;
            }
            if ui.small_button("Rename").clicked() {
                answer = Some(Action::Rename {
                    path: path.clone(),
                    title: self.rename_text.trim().to_string(),
                });
                self.rename = None;
            }
            if ui.small_button("Cancel").clicked() {
                self.rename = None;
            }
        });
        answer
    }

    /// The question a delete or a missing entry shows first.
    fn confirm_row(&mut self, ui: &mut Ui, recents: &mut Recents) -> Option<Action> {
        let path = self.confirm.clone()?;
        let missing = !path.exists();
        let mut answer = None;
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "alert", 12.0, theme::negative());
            ui.label(
                RichText::new(if missing {
                    format!(
                        "Remove missing {} from the recent list?",
                        self.confirm_title
                    )
                } else {
                    format!(
                        "Delete {}? This removes the file from disk.",
                        self.confirm_title
                    )
                })
                .size(theme::FONT_SMALL)
                .color(theme::text()),
            );
            if ui
                .small_button(if missing { "Remove" } else { "Delete" })
                .clicked()
            {
                if missing {
                    recents.remove(&path);
                    answer = Some(Action::RemoveRecent(path.clone()));
                } else {
                    answer = Some(Action::Delete(path.clone()));
                }
                self.confirm = None;
            }
            if ui.small_button("Cancel").clicked() {
                self.confirm = None;
            }
        });
        answer
    }

    /// Takes finished thumbnails from the worker and makes textures of them.
    fn poll(&mut self, context: &egui::Context) {
        let Some(worker) = &self.worker else {
            return;
        };
        for Thumb {
            key,
            width,
            height,
            rgba,
        } in worker.poll()
        {
            let image =
                egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
            let texture = context.load_texture(&key, image, egui::TextureOptions::LINEAR);
            if let Some(path) = self
                .keys
                .iter()
                .find(|(_, known)| **known == key)
                .map(|(path, _)| path.clone())
            {
                self.thumbs.insert(path, texture);
            }
        }
    }

    /// Reads cached thumbnails and asks the worker for the rest.
    fn prepare(&mut self, context: &egui::Context, recents: &Recents) {
        let entries = openember_library::project_entries(recents);
        let mut jobs: Vec<(PathBuf, String, openember_graph::Document)> = Vec::new();
        for entry in entries {
            if entry.missing || self.keys.contains_key(&entry.path) {
                continue;
            }
            let Some(document) = load_document(&entry.path) else {
                continue;
            };
            let key = openember_library::thumbnail_key(&document);
            self.keys.insert(entry.path.clone(), key.clone());
            if self.thumbs.contains_key(&entry.path) || self.requested.contains(&key) {
                continue;
            }
            let cached = openember_library::thumbnail_path(&key);
            if let Some((rgba, width, height)) = crate::library_thumbs::read_cached(&cached) {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [width as usize, height as usize],
                    &rgba,
                );
                let texture = context.load_texture(&key, image, egui::TextureOptions::LINEAR);
                self.thumbs.insert(entry.path.clone(), texture);
                continue;
            }
            self.requested.insert(key.clone());
            jobs.push((entry.path.clone(), key, document));
        }
        if jobs.is_empty() {
            return;
        }
        if self.worker.is_none() {
            self.worker = Some(Worker::spawn());
        }
        if let Some(worker) = &self.worker {
            for (_, key, document) in jobs {
                worker.queue(key, document);
            }
        }
    }

    /// Renders the thumbnails the window needs into the cache before a shot.
    pub fn warm(&self, recents: &Recents) -> Result<(), String> {
        let mut pending: Vec<(String, openember_graph::Document)> = Vec::new();
        for entry in openember_library::project_entries(recents) {
            if entry.missing {
                continue;
            }
            let Some(document) = load_document(&entry.path) else {
                continue;
            };
            let key = openember_library::thumbnail_key(&document);
            if !openember_library::thumbnail_path(&key).exists() {
                pending.push((key, document));
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        openember_library::render_thumbnails(&pending, 320, |key, rgba| {
            let path = openember_library::thumbnail_path(key);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = openember_io::write_rgba_png(&path, 320, 180, &rgba);
        })
    }
}

/// Reads the document of a `.ember` project or `.json` scene, when it has one.
fn load_document(path: &Path) -> Option<openember_graph::Document> {
    let text = std::fs::read_to_string(path).ok()?;
    openember_graph::Project::parse_json(&text)
        .map(|project| project.document)
        .ok()
}

/// What the user clicked on a card.
enum CardClick {
    None,
    Open,
    Rename,
    Duplicate,
    Delete,
}

/// Draws one project card and returns the click.
fn apply_card_click(
    manager: &mut ProjectManager,
    entry: &ProjectEntry,
    response: CardClick,
    action: &mut Option<Action>,
) {
    match response {
        CardClick::Open => {
            if entry.missing {
                manager.confirm = Some(entry.path.clone());
                manager.confirm_title = entry.title.clone();
            } else {
                *action = Some(Action::OpenProject(entry.path.clone()));
            }
        }
        CardClick::Rename => {
            manager.rename = Some(entry.path.clone());
            manager.rename_text = entry.title.clone();
            manager.confirm = None;
        }
        CardClick::Duplicate => {
            *action = Some(Action::Duplicate(entry.path.clone()));
        }
        CardClick::Delete => {
            manager.confirm = Some(entry.path.clone());
            manager.confirm_title = entry.title.clone();
            manager.rename = None;
        }
        CardClick::None => {}
    }
}

fn project_card(
    ui: &mut Ui,
    entry: &ProjectEntry,
    texture: Option<&TextureHandle>,
    width: f32,
) -> CardClick {
    let mut click = CardClick::None;
    let size = Vec2::new(width, CARD_HEIGHT);
    let frame = egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::card_edge()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(theme::SPACE_8 as i8));
    let response = frame
        .show(ui, |ui| {
            ui.set_width(size.x - 16.0);
            ui.set_height(size.y - 16.0);
            ui.horizontal(|ui| {
                let (rect, image_response) = ui.allocate_exact_size(
                    Vec2::new(PICTURE_WIDTH, CARD_HEIGHT - 16.0),
                    Sense::click(),
                );
                match texture {
                    Some(texture) => {
                        ui.painter().image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            theme::text(),
                        );
                        ui.painter().rect_stroke(
                            rect,
                            theme::RADIUS_CONTROL,
                            Stroke::new(1.0, theme::card_edge()),
                            egui::StrokeKind::Inside,
                        );
                    }
                    None => {
                        ui.painter()
                            .rect_filled(rect, theme::RADIUS_CONTROL, theme::bg());
                        openember_ui::icons::paint_icon(
                            ui.ctx(),
                            ui.painter(),
                            "image",
                            egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0)),
                            theme::faint(),
                        );
                    }
                }
                if image_response.clicked() {
                    click = CardClick::Open;
                }
                ui.add_space(theme::SPACE_8);
                ui.vertical(|ui| {
                    ui.set_width(size.x - PICTURE_WIDTH - 40.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&entry.title)
                                .size(theme::FONT_LABEL)
                                .color(theme::text())
                                .strong(),
                        )
                        .on_hover_text(entry.path.display().to_string());
                        if entry.missing {
                            ui.label(
                                RichText::new("missing")
                                    .size(theme::FONT_SMALL)
                                    .color(theme::negative()),
                            );
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "{} · {} · modified {}",
                            entry.size_text(),
                            entry.kind,
                            entry.modified_text()
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if openember_ui::icons::icon_text_button(
                            ui,
                            "file",
                            11.0,
                            "Open",
                            theme::FONT_SMALL,
                            theme::accent(),
                            "Open this project",
                        )
                        .clicked()
                        {
                            click = CardClick::Open;
                        }
                        if !entry.missing {
                            if openember_ui::icons::icon_text_button(
                                ui,
                                "pencil",
                                11.0,
                                "Rename",
                                theme::FONT_SMALL,
                                theme::muted(),
                                "Rename this project file",
                            )
                            .clicked()
                            {
                                click = CardClick::Rename;
                            }
                            if openember_ui::icons::icon_text_button(
                                ui,
                                "copy",
                                11.0,
                                "Duplicate",
                                theme::FONT_SMALL,
                                theme::muted(),
                                "Copy this project beside itself",
                            )
                            .clicked()
                            {
                                click = CardClick::Duplicate;
                            }
                            if openember_ui::icons::small_icon_button(
                                ui,
                                "trash",
                                12.0,
                                theme::muted(),
                                "Delete this project file",
                            )
                            .clicked()
                            {
                                click = CardClick::Delete;
                            }
                        } else if openember_ui::icons::small_icon_button(
                            ui,
                            "x",
                            12.0,
                            theme::muted(),
                            "Remove this missing entry from the recent list",
                        )
                        .clicked()
                        {
                            click = CardClick::Delete;
                        }
                    });
                });
            });
        })
        .response;
    if matches!(click, CardClick::None) && response.interact(Sense::click()).clicked() {
        click = CardClick::Open;
    }
    click
}

/// The empty state: real Octicon, one clear line, and what to do next.
fn empty_state(ui: &mut Ui, no_recents: bool, search: &str) {
    ui.add_space(70.0);
    ui.vertical_centered(|ui| {
        openember_ui::icons::icon(ui, "repo", 36.0, theme::faint());
        ui.add_space(theme::SPACE_8);
        if no_recents {
            ui.label(
                RichText::new("No recent projects yet")
                    .size(theme::FONT_LABEL)
                    .color(theme::text())
                    .strong(),
            );
            ui.label(
                RichText::new(
                    "Use New project to start one, or Open to pick a .ember project or .json scene.",
                )
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
        } else if search.trim().is_empty() {
            ui.label(
                RichText::new("No project files are listed")
                    .size(theme::FONT_LABEL)
                    .color(theme::text())
                    .strong(),
            );
            ui.label(
                RichText::new("Open a .ember project or .json scene to add it here.")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        } else {
            ui.label(
                RichText::new(format!("No project matches \"{}\"", search.trim()))
                    .size(theme::FONT_LABEL)
                    .color(theme::text())
                    .strong(),
            );
            ui.label(
                RichText::new("Clear the search to see every recent project and scene.")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
    });
}

/// A title matches when the search text is in it, ignoring case.
fn matches(title: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || title.to_lowercase().contains(&query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_starts_closed_and_asks_nothing() {
        let panel = ProjectManager::default();
        assert!(!panel.open, "the window starts closed");
        assert!(!panel.confirming(), "no delete is waiting");
        assert!(!panel.renaming(), "no rename is waiting");
        assert!(panel.search.is_empty());
    }

    #[test]
    fn the_search_matches_a_title_ignoring_case() {
        assert!(matches("Fire Tornado", "tornado"));
        assert!(matches("Fire Tornado", "FIRE"));
        assert!(matches("Fire Tornado", "   "));
        assert!(!matches("Fire Tornado", "candle"));
        assert_eq!(openember_library::size_text(820), "820 B");
    }
}
