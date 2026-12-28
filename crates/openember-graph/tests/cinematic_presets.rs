//! The three 0.27.0 cinematic presets: named graph presets with a saved
//! showcase camera, sample project files and rendered preview frames.

use std::path::PathBuf;

use openember_graph::presets::{
    CATALOGUE, GRAPH_PRESET_NAMES, graph_preset, sample, sample_document,
};
use openember_graph::{NodeKind, Project};

const CINEMATIC: [(&str, &str, &str, f32, f32, f32); 3] = [
    (
        "rolling_smoke",
        "rolling-smoke.ember",
        "rolling_smoke.png",
        0.0,
        3.9,
        -0.04,
    ),
    (
        "fireball",
        "fireball.ember",
        "fireball.png",
        0.46,
        4.8,
        0.12,
    ),
    (
        "candle_flame",
        "candle-flame.ember",
        "candle_flame.png",
        1.15,
        2.35,
        -0.66,
    ),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_cinematic_presets_are_named_catalogued_and_loadable() {
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
    assert_eq!(CATALOGUE.len(), 66);
    for (name, file, _, emission, radius, target_y) in CINEMATIC {
        assert!(
            GRAPH_PRESET_NAMES.contains(&name),
            "{name} is missing from the menu"
        );
        assert!(
            CATALOGUE.iter().any(|meta| meta.name == name),
            "{name} is missing from the catalogue"
        );
        let document = graph_preset(name).unwrap_or_else(|| panic!("{name} does not load"));
        let compiled = document
            .compile()
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(
            (compiled.render.emission_strength - emission).abs() < 1.0e-4,
            "{name} emission"
        );
        assert!(
            (compiled.render.camera_radius - radius).abs() < 1.0e-4,
            "{name} radius"
        );
        assert!(
            (compiled.render.camera_target[1] - target_y).abs() < 1.0e-4,
            "{name} target"
        );
        let render = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Render(params) => Some(params),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{name} has no Render node"));
        assert!(render.camera_on, "{name}: saved camera is off");
        assert!((23.0..=28.0).contains(&render.camera_fov), "{name}: fov");
        assert!(
            render.camera_pitch > 3.0 && render.camera_pitch < 30.0,
            "{name}: pitch"
        );
        assert!(render.camera_yaw > 10.0, "{name}: yaw");

        let sample = sample(file).unwrap_or_else(|| panic!("{name}: sample card missing"));
        let sample_doc =
            sample_document(sample).unwrap_or_else(|| panic!("{name}: sample missing"));
        assert_eq!(sample_doc.name, file.trim_end_matches(".ember"));
        let project = Project::load(&root().join("assets/samples").join(file))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(project.document.camera.yaw != 0.0);
        assert_eq!(project.document.name, sample_doc.name);
    }
}

#[test]
fn the_cinematic_presets_are_distinct_and_have_rendered_previews() {
    let looks: Vec<_> = CINEMATIC
        .iter()
        .map(|(name, ..)| {
            let document = graph_preset(name).expect("preset");
            let render = document
                .graph
                .nodes()
                .iter()
                .find_map(|node| match &node.kind {
                    NodeKind::Render(params) => Some(params),
                    _ => None,
                })
                .expect("Render node");
            (
                render.camera_radius,
                render.camera_fov,
                render.exposure,
                render.emission_strength,
                render.background_top,
            )
        })
        .collect();
    for (index, first) in looks.iter().enumerate() {
        for (offset, second) in looks[index + 1..].iter().enumerate() {
            assert!(
                first.2 != second.2 || first.3 != second.3 || first.0 != second.0,
                "presets {} and {} share the same look",
                CINEMATIC[index].0,
                CINEMATIC[index + 1 + offset].0
            );
            assert!(first.4 != second.4, "presets share the same backdrop");
        }
    }
    for (name, _, preview, ..) in CINEMATIC {
        let path = root().join("assets/previews").join(preview);
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(
            &bytes[..8],
            b"\x89PNG\r\n\x1a\n",
            "{name}: preview is not a PNG"
        );
        assert!(
            bytes.len() > 50_000,
            "{name}: preview is too small to be a real render"
        );
    }
}
