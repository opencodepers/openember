//! The app menu bar and the path dialog for file actions.

use egui::{RichText, Ui};

use crate::app::{DialogKind, MenuState};

/// The menubar of the window: File, Edit and License, then the message line
/// and the window buttons at the far right.
#[allow(clippy::too_many_arguments)]
pub(crate) fn menu_bar(
    ui: &mut Ui,
    menu: &mut MenuState,
    library_open: &mut bool,
    shortcuts_open: &mut bool,
    preferences_open: &mut bool,
    statistics_open: &mut bool,
    render_settings_open: &mut bool,
    queue_open: &mut bool,
    variations_open: &mut bool,
    keys: &crate::shortcuts::KeyMap,
    default_project_folder: &str,
) {
    use crate::shortcuts::{Command, tip};
    ui.horizontal(|ui| {
        ui.menu_button("File", |ui| {
            if ui
                .button("New project")
                .on_hover_text(tip(keys, Command::NewProject, "start a new project"))
                .clicked()
            {
                menu.pending = Some(crate::app::MenuAction::NewProject);
                ui.close();
            }
            if ui
                .button("Open project…")
                .on_hover_text(tip(keys, Command::OpenProject, "open a .ember project"))
                .clicked()
            {
                menu.open_in(DialogKind::OpenProject, default_project_folder);
                ui.close();
            }
            if ui
                .button("Save project…")
                .on_hover_text(tip(keys, Command::SaveProject, "save the whole project"))
                .clicked()
            {
                menu.open_in(DialogKind::SaveProject, default_project_folder);
                ui.close();
            }
            if ui
                .button("Project manager…")
                .on_hover_text("recent projects and presets, in one window")
                .clicked()
            {
                menu.pending = Some(crate::app::MenuAction::OpenManager);
                ui.close();
            }
            if ui
                .button("Open scene (.json)…")
                .on_hover_text("a scene file from before 0.6.0")
                .clicked()
            {
                menu.open(DialogKind::OpenScene);
                ui.close();
            }
            if ui.button("Save as preset…").clicked() {
                menu.pending = Some(crate::app::MenuAction::SavePreset);
                ui.close();
            }
            if ui.button("Export VDB…").clicked() {
                menu.open(DialogKind::ExportVdb);
                ui.close();
            }
            if ui
                .button("Export variations…")
                .on_hover_text("a list of variations, each into its own folder")
                .clicked()
            {
                *variations_open = true;
                ui.close();
            }
            ui.menu_button("Open preset", |ui| {
                for name in openember_io::PRESET_NAMES {
                    if ui.button(name).clicked() {
                        menu.pending = Some(crate::app::MenuAction::LoadPreset(name));
                        ui.close();
                    }
                }
                ui.separator();
                for name in openember_graph::presets::GRAPH_PRESET_NAMES {
                    if ui.button(name).clicked() {
                        menu.pending = Some(crate::app::MenuAction::LoadGraphPreset(name));
                        ui.close();
                    }
                }
            });
            ui.separator();
            theme_toggle(ui);
            if ui
                .button("Quit")
                .on_hover_text(tip(keys, Command::Quit, "quit OpenEmber"))
                .clicked()
            {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edit", |ui| {
            if ui.button("Undo").clicked() {
                menu.pending = Some(crate::app::MenuAction::Undo);
                ui.close();
            }
            if ui.button("Redo").clicked() {
                menu.pending = Some(crate::app::MenuAction::Redo);
                ui.close();
            }
            ui.separator();
            if ui
                .button("Hotkeys…")
                .on_hover_text(tip(keys, Command::HotkeyHelp, "show the small hotkey list"))
                .clicked()
            {
                menu.pending = Some(crate::app::MenuAction::HotkeyHelp);
                ui.close();
            }
            if ui.button("Keybindings…").clicked() {
                *shortcuts_open = true;
                ui.close();
            }
            if ui.button("Preferences…").clicked() {
                *preferences_open = true;
                ui.close();
            }
            ui.separator();
            if ui.button("Statistics…").clicked() {
                *statistics_open = true;
                ui.close();
            }
            if ui.button("Render settings…").clicked() {
                *render_settings_open = true;
                ui.close();
            }
            if ui.button("Render queue…").clicked() {
                *queue_open = true;
                ui.close();
            }
        });
        ui.menu_button("License", |ui| {
            ui.label(
                RichText::new(
                    "Adobe Spectrum 2 interface (@adobe/spectrum-tokens 15.9.1, Apache-2.0)",
                )
                .small(),
            );
            ui.label(RichText::new(format!("OpenEmber {}", env!("CARGO_PKG_VERSION"))).small());
            ui.separator();
            if ui.button("Preset library…").clicked() {
                *library_open = true;
                ui.close();
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if window_button(ui, "x", "close the window") {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if window_button(ui, "square", "fill the screen") {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            }
            if window_button(ui, "dash", "shrink the window") {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            ui.add_space(4.0);
            theme_icon_button(ui);
            ui.add_space(2.0);
            if let Some(message) = &menu.message {
                ui.label(
                    RichText::new(message)
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::muted()),
                );
            }
        });
    });
}

/// One of the three window buttons at the top right: a real Octicon.
fn window_button(ui: &mut Ui, icon: &str, tip: &str) -> bool {
    use openember_ui::{icons, theme};
    icons::icon_button(ui, icon, 14.0, theme::muted(), tip).clicked()
}

/// Applies the light or dark Spectrum 2 palette to the whole egui context.
pub(crate) fn apply_palette(context: &egui::Context, light: bool) {
    use openember_ui::theme;
    theme::set_light_mode(light);
    let current = theme::current(context);
    context.set_theme(if light {
        egui::ThemePreference::Light
    } else {
        egui::ThemePreference::Dark
    });
    let dark_style = current.style();
    let light_style = if current.is_spectrum2() || current.is_meridian() {
        theme::light_style()
    } else {
        current.style()
    };
    context.set_style_of(egui::Theme::Dark, dark_style);
    context.set_style_of(egui::Theme::Light, light_style);
    context.request_repaint();
}

/// The sun/moon button in the top bar. A click flips the palette.
fn theme_icon_button(ui: &mut Ui) {
    use openember_ui::{icons, theme};
    let light = theme::light_mode();
    let (icon, tip) = if light {
        ("moon", "Switch to the dark theme")
    } else {
        ("sun", "Switch to the light theme")
    };
    if icons::icon_button(ui, icon, 14.0, theme::muted(), tip).clicked() {
        apply_palette(ui.ctx(), !light);
    }
}

/// The light theme switch in the File menu. It starts off, so the app opens
/// dark.
fn theme_toggle(ui: &mut Ui) {
    use openember_ui::theme;
    let light = theme::light_mode();
    let label = if light {
        "Switch to the dark theme"
    } else {
        "Switch to the light theme"
    };
    if ui
        .button(label)
        .on_hover_text("Switch the interface between the Primer dark and light palettes")
        .clicked()
    {
        apply_palette(ui.ctx(), !light);
        ui.close();
    }
}

pub(crate) fn menu_dialog(context: &egui::Context, menu: &mut MenuState) {
    let Some(kind) = menu.dialog else {
        return;
    };
    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;
    let before = menu.path.clone();
    egui::Window::new(kind.title())
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(context, |ui| {
            ui.label("Path");
            ui.text_edit_singleline(&mut menu.path);
            if menu.path != before {
                menu.dialog_error = None;
            }
            if let Some(full) = menu.full_path() {
                ui.label(
                    RichText::new(format!("Full path: {}", full.display()))
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::muted()),
                );
            }
            if let Some(error) = &menu.dialog_error {
                ui.label(
                    RichText::new(error.as_str())
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::notice()),
                );
            }
            ui.horizontal(|ui| {
                confirm = ui.button("OK").clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
    if confirm {
        // submit() refuses a missing folder and keeps the window open with
        // the message; on success it queues the action and clears the dialog.
        menu.submit();
    } else if cancel || !open {
        menu.dialog = None;
        menu.dialog_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{DialogKind, MenuAction};

    #[test]
    fn path_dialog_kinds_map_to_their_actions_and_titles() {
        for (kind, title) in [
            (DialogKind::SaveScene, "Save scene"),
            (DialogKind::OpenScene, "Open scene"),
            (DialogKind::ExportVdb, "Export VDB"),
            (DialogKind::SaveProject, "Save project"),
            (DialogKind::OpenProject, "Open project"),
        ] {
            assert_eq!(kind.title(), title);
            let path = std::path::PathBuf::from("test/out.ember");
            let action = kind.action(path.clone());
            let ok = match kind {
                DialogKind::SaveScene => matches!(action, MenuAction::SaveScene(p) if p == path),
                DialogKind::OpenScene => matches!(action, MenuAction::OpenScene(p) if p == path),
                DialogKind::ExportVdb => matches!(action, MenuAction::ExportVdb(p) if p == path),
                DialogKind::SaveProject => {
                    matches!(action, MenuAction::SaveProject(p) if p == path)
                }
                DialogKind::OpenProject => {
                    matches!(action, MenuAction::OpenProject(p) if p == path)
                }
            };
            assert!(ok, "{} maps to its action", title);
        }
    }

    #[test]
    fn path_dialog_remembers_last_folder_per_project_and_shows_full_path() {
        let root =
            std::env::temp_dir().join(format!("openember-path-dialog-{}", std::process::id()));
        let alpha = root.join("alpha");
        let beta = root.join("beta");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&alpha).unwrap();
        std::fs::create_dir_all(&beta).unwrap();

        let mut menu = MenuState::default();
        menu.set_project(alpha.join("one.ember").display().to_string());
        menu.open_in(DialogKind::SaveProject, "ignored");
        menu.path = alpha.join("one.ember").display().to_string();
        let full = menu.full_path().unwrap();
        assert!(
            full.is_absolute(),
            "dialog shows a full path: {}",
            full.display()
        );
        assert!(menu.submit(), "existing folder is accepted");
        assert!(matches!(menu.pending, Some(MenuAction::SaveProject(_))));
        assert!(menu.dialog.is_none());
        assert_eq!(
            menu.last_folders.get(&menu.project_key).map(String::as_str),
            Some(alpha.display().to_string().as_str())
        );

        // Reopening the same project starts in its last folder, not the
        // default folder argument.
        menu.pending = None;
        menu.open_in(DialogKind::OpenProject, "projects");
        assert_eq!(
            std::path::PathBuf::from(&menu.path),
            alpha.join("untitled.ember")
        );

        // A second project has its own remembered folder.
        menu.set_project(beta.join("two.ember").display().to_string());
        menu.open_in(DialogKind::SaveProject, "projects");
        assert_eq!(
            std::path::PathBuf::from(&menu.path),
            std::path::PathBuf::from("projects").join("untitled.ember")
        );
        menu.path = beta.join("two.ember").display().to_string();
        assert!(menu.submit());
        menu.open_in(DialogKind::OpenProject, "projects");
        assert_eq!(
            std::path::PathBuf::from(&menu.path),
            beta.join("untitled.ember")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn path_dialog_refuses_a_missing_folder_and_keeps_the_dialog_open() {
        let root = std::env::temp_dir().join(format!(
            "openember-path-dialog-missing-{}",
            std::process::id()
        ));
        let missing = root.join("does-not-exist");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut menu = MenuState::default();
        menu.open_in(DialogKind::SaveScene, "scenes");
        menu.path = missing.join("scene.json").display().to_string();
        assert!(!menu.submit(), "missing folder is refused");
        assert!(menu.pending.is_none());
        assert!(matches!(menu.dialog, Some(DialogKind::SaveScene)));
        let error = menu.dialog_error.as_deref().unwrap_or("");
        assert!(
            error.contains("Folder does not exist")
                && error.contains(&missing.display().to_string()),
            "clear error with the full folder path: {error}"
        );
        assert!(
            menu.full_path().unwrap().starts_with(&root),
            "full path stays visible"
        );
        // A path with no file part is refused without closing the dialog.
        menu.path = "".to_owned();
        assert!(!menu.submit());
        assert!(matches!(menu.dialog, Some(DialogKind::SaveScene)));
        assert!(
            menu.dialog_error
                .as_deref()
                .unwrap_or("")
                .contains("Enter a file path")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn menu_dialog_returns_without_a_request_and_keeps_an_open_request() {
        let context = egui::Context::default();
        let mut menu = MenuState::default();
        menu_dialog(&context, &mut menu);
        assert!(menu.dialog.is_none());
        assert!(menu.pending.is_none());

        // The desktop path dialog is an in-app egui window, not an OS dialog:
        // without a click it keeps the request and starting path in place.
        menu.open_in(DialogKind::OpenProject, "shots");
        menu_dialog(&context, &mut menu);
        assert!(matches!(menu.dialog, Some(DialogKind::OpenProject)));
        assert!(menu.pending.is_none());
        assert_eq!(
            menu.path,
            std::path::PathBuf::from("shots")
                .join("untitled.ember")
                .display()
                .to_string()
        );
    }
}
