//! The preset library: what the app browses, searches and opens.
//!
//! A library is the shipped catalogue plus every `.ember` or `.oeg` file in the
//! user's preset folder and its sub-folders. Favourites, use counts and recent
//! files live in a small settings file, and a thumbnail per scene is cached
//! under a hash of the scene, so a changed scene gets a new picture.

pub mod library;
pub mod look;
pub mod mesh_root;
pub mod meta;
pub mod projects;
pub mod recent;
pub mod save;
pub mod scene;
pub mod search;
pub mod settings;
pub mod sheet;
pub mod text;
pub mod thumb;
pub mod thumb_batch;

pub use library::Library;
pub use meta::{Filter, Kind, PresetInfo, PresetSource, Sort};
pub use projects::{
    ProjectEntry, delete_file, duplicate_file, file_modified, modified_text, project_entries,
    rename_file,
};
pub use recent::{RECENTS_LIMIT, RecentItem, Recents, recents_path, size_text};
pub use save::{duplicate_title, save_preset, save_preset_in, slug};
pub use settings::{
    Preferences, RecentFile, Settings, TimelineUnit, data_folder, presets_folder, settings_path,
};
pub use thumb::{render_thumbnail, thumbnail_key, thumbnail_path};
pub use thumb_batch::{ThumbnailRenderer, render_thumbnails};
