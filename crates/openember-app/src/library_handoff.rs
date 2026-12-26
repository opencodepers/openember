//! The library window's requests: open, duplicate, favourite, recents and save.

use crate::app::State;
use crate::library_card::CardAction;

impl State {
    /// Carries out what the library cards asked for this frame.
    pub(crate) fn apply_library_actions(&mut self, actions: Vec<CardAction>) {
        for action in actions {
            let message = match action {
                CardAction::Open(id) => self.open_library_preset(&id),
                CardAction::Duplicate(id) => self.duplicate_library_preset(&id),
                CardAction::Favourite(id) => {
                    self.library.toggle_favourite(&id);
                    Ok(format!("favourite {id}"))
                }
                CardAction::OpenPath(path) => self.open_scene_path(&path),
            };
            self.menu.message = Some(match message {
                Ok(message) => message,
                Err(message) => message,
            });
        }
    }

    /// The save-as-preset dialog: writes the current document into the folder.
    pub(crate) fn library_save_dialog(&mut self) {
        if let Some(saved) = self.library.save.show(&self.egui_ctx) {
            let folder = self.library.folder.clone();
            // The dialog names the sub-folder; an empty one means the root.
            match openember_library::save_preset_in(
                &folder,
                &saved.folder,
                &self.document,
                &saved.title,
                &saved.description,
                &saved.tags,
            ) {
                Ok(path) => {
                    self.library.reload();
                    self.library.message = Some(format!("saved {}", path.display()));
                }
                Err(error) => self.library.message = Some(error),
            }
        }
    }
}
