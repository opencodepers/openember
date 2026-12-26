//! The library: files, search, favourites, copies and the thumbnail cache.

use std::path::PathBuf;

use openember_graph::presets;
use openember_library::{
    Filter, Kind, Library, Settings, Sort, duplicate_title, save_preset, thumbnail_key,
};

/// A fresh folder under the temp dir, named after the test.
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("openember-lib-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("folder");
    path
}

#[test]
fn the_catalogue_has_24_distinct_presets() {
    let catalogue = presets::catalogue();
    assert!(catalogue.len() >= 24, "only {}", catalogue.len());
    let mut names: Vec<&str> = catalogue.iter().map(|meta| meta.name).collect();
    names.sort();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "a name repeats");
    for meta in catalogue {
        assert!(
            !meta.description.is_empty(),
            "{} has no description",
            meta.name
        );
        assert!(!meta.tags.is_empty(), "{} has no tags", meta.name);
        assert!(
            meta.tags
                .iter()
                .any(|tag| ["fire", "smoke", "explosion", "particles"].contains(tag)),
            "{} has no kind tag",
            meta.name
        );
        assert!(
            presets::graph_preset(meta.name).is_some(),
            "{} has no document",
            meta.name
        );
    }
}

#[test]
fn the_library_lists_the_catalogue_and_every_saved_file() {
    let dir = folder("files");
    let settings = Settings::default();
    let before = Library::load(&dir, &settings);
    assert_eq!(
        before
            .presets
            .iter()
            .filter(|preset| preset.builtin)
            .count(),
        presets::catalogue().len()
    );
    assert!(before.presets.iter().any(|preset| preset.example));

    let document = presets::candle_document();
    let tags = vec!["fire".to_string(), "test".to_string()];
    save_preset(&dir, &document, "My Candle", "A saved candle", &tags).expect("save");

    let after = Library::load(&dir, &settings);
    assert_eq!(after.presets.len(), before.presets.len() + 1);
    let saved = after
        .presets
        .iter()
        .find(|preset| preset.title == "My Candle")
        .expect("the saved preset is listed");
    assert!(!saved.builtin);
    assert_eq!(saved.description, "A saved candle");
    assert_eq!(saved.tags, tags);
    assert!(saved.path.is_some());
    assert!(after.document(&saved.id).is_ok());
}

#[test]
fn search_matches_the_title_the_description_and_a_tag() {
    let library = Library::load(&folder("search"), &Settings::default());
    let find = |query: &str| {
        let filter = Filter {
            query: query.to_string(),
            ..Filter::default()
        };
        library
            .filtered(&filter)
            .iter()
            .map(|preset| preset.id.clone())
            .collect::<Vec<_>>()
    };
    assert!(find("tornado").contains(&"fire_tornado".to_string()));
    assert!(
        find("wick").contains(&"candle".to_string()),
        "description word"
    );
    assert!(find("spin").contains(&"dust_devil".to_string()), "tag word");
    assert!(find("zzzz").is_empty());
}

#[test]
fn a_tag_and_a_size_filter_combine() {
    let library = Library::load(&folder("filters"), &Settings::default());
    let fire = Filter {
        tags: vec!["fire".to_string()],
        ..Filter::default()
    };
    let all_fire = library.filtered(&fire);
    assert!(!all_fire.is_empty());
    assert!(
        all_fire
            .iter()
            .all(|preset| preset.tags.iter().any(|tag| tag == "fire"))
    );

    let wrong_size = Filter {
        tags: vec!["fire".to_string()],
        size: Some(32),
        ..Filter::default()
    };
    assert!(library.filtered(&wrong_size).is_empty());

    let explosions = Filter {
        kind: Some(Kind::Explosion),
        ..Filter::default()
    };
    let found = library.filtered(&explosions);
    assert!(found.iter().any(|preset| preset.id == "explosion_box"));
    assert!(
        found
            .iter()
            .all(|preset| preset.tags.iter().any(|tag| tag == "explosion"))
    );
}

#[test]
fn sorting_puts_the_most_used_first() {
    let mut settings = Settings::default();
    settings.bump_use("candle");
    settings.bump_use("candle");
    settings.bump_use("dry_ice");
    let library = Library::load(&folder("sort"), &settings);
    let filter = Filter {
        sort: Sort::MostUsed,
        ..Filter::default()
    };
    let list = library.filtered(&filter);
    assert_eq!(list[0].id, "candle");
    assert_eq!(list[1].id, "dry_ice");
}

#[test]
fn favourites_round_trip_through_the_settings_file() {
    let dir = folder("settings");
    let path = dir.join("settings.json");
    let mut settings = Settings::load(&path);
    settings.toggle_favourite("candle");
    settings.toggle_favourite("fire_tornado");
    settings.touch_recent(&dir.join("one.oeg"), "One");
    settings.save(&path).expect("save");

    let back = Settings::load(&path);
    assert_eq!(back.favourites, vec!["candle", "fire_tornado"]);
    assert!(back.is_favourite("candle"));
    assert_eq!(back.recent.len(), 1);

    let library = Library::load(&dir, &back);
    let candle = library
        .presets
        .iter()
        .find(|preset| preset.id == "candle")
        .expect("candle");
    assert!(candle.favourite);

    let mut again = back.clone();
    again.toggle_favourite("candle");
    assert!(!again.is_favourite("candle"));
}

#[test]
fn a_duplicate_gets_a_unique_title() {
    let library = Library::load(&folder("copy"), &Settings::default());
    let first = library.duplicate_title("Candle");
    assert_eq!(first, "Candle copy");
    let mut titles: Vec<String> = library
        .presets
        .iter()
        .map(|preset| preset.title.clone())
        .collect();
    titles.push(first.clone());
    assert_eq!(duplicate_title("Candle", &titles), "Candle copy 2");
}

#[test]
fn a_preset_in_a_sub_folder_is_listed_with_its_folder() {
    let dir = folder("subfolders");
    let settings = Settings::default();
    let document = presets::candle_document();
    let path = openember_library::save::save_preset_in(
        &dir,
        "fire",
        &document,
        "Nested Candle",
        "in a folder",
        &["fire".to_string()],
    )
    .expect("save");
    assert!(path.starts_with(dir.join("fire")), "{}", path.display());

    let library = Library::load(&dir, &settings);
    let saved = library
        .presets
        .iter()
        .find(|preset| preset.title == "Nested Candle")
        .expect("the nested preset is listed");
    assert_eq!(saved.folder, "fire");
    assert!(!saved.builtin);
    // A shipped preset has no folder of its own.
    let builtin = library
        .presets
        .iter()
        .find(|preset| preset.builtin)
        .expect("a shipped preset");
    assert_eq!(builtin.folder, "");
    // The document of the nested preset loads through the same call.
    let again = library.document(&saved.id).expect("read the nested preset");
    assert_eq!(again.name, "Nested Candle");
}

/// The older build wrote the bare document into a `.oeg` file. It still lists
/// and still opens.
#[test]
fn an_old_oeg_preset_still_loads() {
    let dir = folder("oldfiles");
    let document = presets::candle_document();
    let old = dir.join("old_candle.oeg");
    std::fs::write(&old, document.to_json().expect("json")).expect("write");

    let library = Library::load(&dir, &Settings::default());
    let listed = library
        .presets
        .iter()
        .find(|preset| preset.id == "old_candle")
        .expect("the old file is listed");
    assert_eq!(listed.folder, "");
    let loaded = library.document("old_candle").expect("the old file opens");
    assert_eq!(loaded.name, document.name);
    assert_eq!(loaded.graph.nodes().len(), document.graph.nodes().len());
}

/// A `.ember` file written by the project saver is a preset too.
#[test]
fn a_project_file_is_a_preset() {
    let dir = folder("projects");
    std::fs::create_dir_all(dir.join("smoke")).expect("folder");
    let mut document = presets::candle_document();
    document.name = "Project Preset".to_string();
    openember_graph::Project::new(document)
        .save(&dir.join("smoke/project_preset.ember"))
        .expect("save");

    let library = Library::load(&dir, &Settings::default());
    let listed = library
        .presets
        .iter()
        .find(|preset| preset.id == "project_preset")
        .expect("the project file is listed");
    assert_eq!(listed.folder, "smoke");
    assert_eq!(listed.title, "Project Preset");
    let loaded = library.document("project_preset").expect("read the file");
    assert_eq!(loaded.name, "Project Preset");
}

/// One broken file never hides the rest of the library.
#[test]
fn a_broken_file_is_skipped() {
    let dir = folder("broken");
    std::fs::write(dir.join("broken.ember"), "{not json").expect("write");
    let document = presets::candle_document();
    openember_library::save::save_preset(&dir, &document, "Good One", "fine", &[]).expect("save");

    let library = Library::load(&dir, &Settings::default());
    assert_eq!(
        library
            .presets
            .iter()
            .filter(|preset| !preset.example)
            .count(),
        presets::catalogue().len() + 1,
        "the broken file is not listed"
    );
    assert!(
        library
            .presets
            .iter()
            .any(|preset| preset.title == "Good One"),
        "the good file is still there"
    );
}

#[test]
fn a_thumbnail_key_changes_when_the_scene_changes() {
    let document = presets::candle_document();
    let key = thumbnail_key(&document);
    assert_eq!(key.len(), 16);

    let text = document.to_json().expect("json");
    let same = openember_graph::document::Document::parse_json(&text).expect("parse");
    assert_eq!(thumbnail_key(&same), key, "a re-parsed copy keeps the key");

    let mut changed = document.clone();
    changed.timeline.end += 1;
    assert_ne!(
        thumbnail_key(&changed),
        key,
        "a changed scene gets a new key"
    );
}
