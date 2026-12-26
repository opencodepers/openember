//! Every node kind has a small example project under assets/examples/nodes.
//! This test checks that all 50 exist, load through `Project::parse_json`,
//! contain the node kind named by the file, and compile for the solver.

use std::path::{Path, PathBuf};

use serde_json::Value;

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/examples/nodes")
}

/// Where the app resolves a relative asset path when it opens a project.
fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const NAMES: [&str; 50] = [
    "simulation",
    "emitter",
    "particle_emitter",
    "burst",
    "export_particles",
    "modulator",
    "mod_constant",
    "mod_cycle",
    "mod_combine",
    "mod_adsr",
    "oscillator",
    "shape",
    "shape_transform",
    "shape_blend",
    "shape_modifier",
    "shape_noise",
    "force",
    "collider",
    "cylinder_collider",
    "volume_mask",
    "colour_ramp",
    "gradient_map",
    "colour_adjust",
    "colour",
    "colour_selector",
    "point_light",
    "spot_light",
    "directional_light",
    "ambient",
    "volume_light",
    "camera",
    "camera_look_at",
    "tone_curve",
    "skybox",
    "ground",
    "volume_shade",
    "blur",
    "remap",
    "transform",
    "blend",
    "volume_blur",
    "volume_remap",
    "volume_transform",
    "volume_blend",
    "import",
    "mesh_import",
    "vdb_import",
    "camera_import",
    "midi_import",
    "render",
];

#[test]
fn every_node_kind_has_an_example_that_loads_and_compiles() {
    let dir = examples_dir();
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "ember") {
                Some(path.file_stem()?.to_string_lossy().to_string())
            } else {
                None
            }
        })
        .collect();
    on_disk.sort();
    let mut expected: Vec<String> = NAMES.iter().map(|name| (*name).to_string()).collect();
    expected.sort();
    assert_eq!(on_disk, expected, "one .ember file per node kind");

    // Every node in the add menu is covered by the list above.
    let catalogue = openember_graph::NodeKind::catalogue();
    assert_eq!(catalogue.len(), 50, "50 node kinds");
    for kind in &catalogue {
        let value = serde_json::to_value(kind).expect("serialize a node kind");
        let type_name = value["type"].as_str().expect("a type tag");
        assert!(
            NAMES.contains(&type_name),
            "no example for node kind {type_name}"
        );
    }

    for name in NAMES {
        let path = dir.join(format!("{name}.ember"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let project = openember_graph::Project::parse_json(&text)
            .unwrap_or_else(|error| panic!("{} does not parse: {error}", path.display()));
        assert_eq!(project.document.name, name, "example name");

        let value: Value = serde_json::from_str(&text).expect("example JSON");
        let nodes = value["document"]["graph"]["nodes"]
            .as_array()
            .expect("nodes");
        assert!(
            nodes.iter().any(|node| node["type"] == name),
            "{} contains its {name} node",
            path.display()
        );
        assert!(
            nodes
                .iter()
                .any(|node| node["type"] == "simulation" || name == "simulation"),
            "{} has a Simulation node",
            path.display()
        );
        assert!(
            nodes
                .iter()
                .any(|node| node["type"] == "render" || name == "render"),
            "{} has a Render node",
            path.display()
        );

        // Every external asset named by an example exists beside the nodes
        // folder, relative to the folder the app uses as its root.
        for node in nodes {
            if let Some(asset) = node.get("path").and_then(Value::as_str)
                && !asset.is_empty()
            {
                let resolved = project_root().join(asset);
                assert!(
                    resolved.is_file(),
                    "{} references missing asset {}",
                    path.display(),
                    resolved.display()
                );
            }
            if let Some(asset) = node
                .get("mesh")
                .and_then(|mesh| mesh.get("path"))
                .and_then(Value::as_str)
                && !asset.is_empty()
            {
                let resolved = project_root().join(asset);
                assert!(
                    resolved.is_file(),
                    "{} references missing mesh {}",
                    path.display(),
                    resolved.display()
                );
            }
        }

        project
            .document
            .compile_with_root(&project_root())
            .unwrap_or_else(|error| panic!("{} does not compile: {error}", path.display()));
    }
}
