//! Project manager operations: naming files, copying them, deleting them and
//! reading the modified date a card shows.
//!
//! These functions work on `.ember` projects and `.json` scenes. A file the
//! project parser does not know is still renamed, copied and deleted as bytes,
//! so the manager never refuses a scene it can list.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use openember_graph::Project;

use crate::recent::Recents;
use crate::save::{duplicate_title, slug};

/// One recent project or scene as the manager lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectEntry {
    /// File on disk.
    pub path: PathBuf,
    /// Title on the card.
    pub title: String,
    /// `project`, `scene` or another kind kept in the recents.
    pub kind: String,
    /// Current size in bytes, or zero when the file is gone.
    pub size_bytes: u64,
    /// Seconds since the epoch of the last write, or zero when unknown.
    pub modified_at: u64,
    /// True when the file is not on disk.
    pub missing: bool,
}

impl ProjectEntry {
    /// The size as one short line: `820 B`, `1.2 MB`.
    pub fn size_text(&self) -> String {
        if self.missing {
            "missing".to_string()
        } else {
            crate::size_text(self.size_bytes)
        }
    }

    /// The modified date as `YYYY-MM-DD`, or `missing` when the file is gone.
    pub fn modified_text(&self) -> String {
        if self.missing {
            "missing".to_string()
        } else {
            modified_text(self.modified_at)
        }
    }
}

/// True for a file the project manager can list and open.
pub fn is_project_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("ember") | Some("json") | Some("oeg")
    )
}

/// The recent entries that are project or scene files, newest first, with the
/// current size and modified date read from disk.
pub fn project_entries(recents: &Recents) -> Vec<ProjectEntry> {
    recents
        .items
        .iter()
        .filter(|entry| entry.kind != "preset" && is_project_file(&entry.path))
        .map(|entry| {
            let metadata = fs::metadata(&entry.path).ok();
            let size_bytes = metadata.as_ref().map(|meta| meta.len()).unwrap_or(0);
            let modified_at = metadata
                .as_ref()
                .and_then(|meta| meta.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|age| age.as_secs())
                .unwrap_or(0);
            ProjectEntry {
                path: entry.path.clone(),
                title: entry.title.clone(),
                kind: entry.kind.clone(),
                size_bytes,
                modified_at,
                missing: metadata.is_none(),
            }
        })
        .collect()
}

/// Seconds since the epoch when the file was last written, or zero.
pub fn file_modified(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|age| age.as_secs())
        .unwrap_or(0)
}

/// A moment as `YYYY-MM-DD` in UTC, or `unknown` for zero.
pub fn modified_text(seconds: u64) -> String {
    if seconds == 0 {
        return "unknown".to_string();
    }
    let days = (seconds / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days since 1970-01-01 to a calendar date. Howard Hinnant's algorithm.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2), m, d)
}

/// The `.ember` or `.json` extension of a file, lower case, or `ember`.
fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|ext| matches!(ext.as_str(), "ember" | "json" | "oeg"))
        .unwrap_or_else(|| "ember".to_string())
}

/// The sibling file stems of a file, for picking a name no copy uses yet.
fn sibling_titles(path: &Path) -> Vec<String> {
    let Some(parent) = path.parent() else {
        return Vec::new();
    };
    fs::read_dir(parent)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| {
                    let other = entry.path();
                    if other.extension() != path.extension() {
                        return None;
                    }
                    Some(
                        other
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .unwrap_or_default()
                            .to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The project title and optional parsed project of a file.
fn read_title(path: &Path) -> (String, Option<Project>) {
    let title = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("project")
        .to_string();
    let project = fs::read_to_string(path)
        .ok()
        .and_then(|text| Project::parse_json(&text).ok());
    let title = project
        .as_ref()
        .map(|project| project.document.name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(title);
    (title, project)
}

/// Writes a project with a new name into `target`, or copies the bytes when
/// the file is not a project or document.
fn write_named(
    project: Option<Project>,
    source: &Path,
    target: &Path,
    title: &str,
) -> Result<(), String> {
    if let Some(mut project) = project {
        project.document.name = title.to_string();
        project.save(target).map_err(|error| error.to_string())
    } else {
        let text = fs::read_to_string(source).map_err(|error| error.to_string())?;
        fs::write(target, text).map_err(|error| error.to_string())
    }
}

/// Renames a project file to `new_title`. The extension stays the same and
/// the document name inside moves with the file. Refuses a name already used
/// by another file in the folder.
pub fn rename_file(path: &Path, new_title: &str) -> Result<PathBuf, String> {
    let title = new_title.trim();
    if title.is_empty() {
        return Err("a project needs a name".to_string());
    }
    if !path.is_file() {
        return Err(format!("{} is missing", path.display()));
    }
    let extension = extension(path);
    let target = path.with_file_name(format!("{}.{extension}", slug(title)));
    if target == path {
        let (_, project) = read_title(path);
        write_named(project, path, &target, title)?;
        return Ok(target);
    }
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    let (_, project) = read_title(path);
    write_named(project, path, &target, title)?;
    fs::remove_file(path).map_err(|error| error.to_string())?;
    Ok(target)
}

/// Copies a project file beside itself with the next free `copy` title.
pub fn duplicate_file(path: &Path) -> Result<(PathBuf, String), String> {
    if !path.is_file() {
        return Err(format!("{} is missing", path.display()));
    }
    let (title, project) = read_title(path);
    let copy_title = duplicate_title(&title, &sibling_titles(path));
    let extension = extension(path);
    let target = path.with_file_name(format!("{}.{extension}", slug(&copy_title)));
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    write_named(project, path, &target, &copy_title)?;
    Ok((target, copy_title))
}

/// Deletes a project file. The caller has already asked the user.
pub fn delete_file(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("{} is missing", path.display()));
    }
    fs::remove_file(path).map_err(|error| error.to_string())?;
    Ok(())
}

/// Seconds since the start of the day, for a test to make a fresh time.
pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::presets::plume_document;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("openember-projects-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp folder");
        dir
    }

    fn save(path: &Path, name: &str) {
        let mut document = plume_document();
        document.name = name.to_string();
        Project::new(document).save(path).expect("save project");
    }

    #[test]
    fn the_modified_date_reads_as_a_calendar_day() {
        assert_eq!(modified_text(0), "unknown");
        assert_eq!(modified_text(1_700_000_000), "2023-11-14");
    }

    #[test]
    fn recent_entries_keep_projects_and_scenes_and_show_current_size() {
        let dir = temp("entries");
        let project = dir.join("fire.ember");
        let scene = dir.join("smoke.json");
        save(&project, "fire");
        save(&scene, "smoke");
        let mut recents = Recents::default();
        recents.touch(&project, "fire", "project");
        recents.touch(&scene, "smoke", "scene");
        recents.touch(&dir.join("gone.ember"), "gone", "project");
        let entries = project_entries(&recents);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].title, "gone");
        assert!(entries[0].missing);
        assert_eq!(entries[0].size_text(), "missing");
        assert!(entries[1].size_bytes > 0);
        assert_eq!(entries[1].title, "smoke");
        assert!(entries[2].size_bytes > 0);
        assert_eq!(entries[2].title, "fire");
        assert!(!entries[2].modified_text().contains("unknown"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rename_duplicate_and_delete_work_on_ember_and_json_files() {
        let dir = temp("actions");
        for extension in ["ember", "json"] {
            let path = dir.join(format!("first.{extension}"));
            save(&path, "First");
            let renamed = rename_file(&path, "Second Flame").expect("rename");
            assert_eq!(renamed, dir.join(format!("second_flame.{extension}")));
            assert!(!path.exists());
            let (title, project) = read_title(&renamed);
            assert_eq!(title, "Second Flame");
            assert!(project.is_some());
            let other = dir.join(format!("other.{extension}"));
            save(&other, "Other");
            assert!(
                rename_file(&renamed, "Other")
                    .expect_err("collision")
                    .contains("already exists")
            );
            let (copy, title) = duplicate_file(&renamed).expect("duplicate");
            assert_eq!(title, "Second Flame copy");
            assert_eq!(copy, dir.join(format!("second_flame_copy.{extension}")));
            let (copy_title, _) = read_title(&copy);
            assert_eq!(copy_title, "Second Flame copy");
            delete_file(&copy).expect("delete");
            assert!(!copy.exists());
            assert!(delete_file(&copy).expect_err("missing").contains("missing"));
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recent_list_persists_between_runs() {
        let dir = temp("recents");
        let store = dir.join("recents.json");
        let project = dir.join("saved.ember");
        save(&project, "Saved");
        let mut recents = Recents::default();
        recents.touch(&project, "Saved", "project");
        recents.save(&store).expect("save recents");
        let back = Recents::load(&store);
        assert_eq!(back, recents);
        assert_eq!(back.items[0].path, project);
        let entries = project_entries(&back);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Saved");
        assert!(!entries[0].missing);
        let _ = fs::remove_dir_all(dir);
    }
}
