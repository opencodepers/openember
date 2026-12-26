//! v0.42.0 `graph tree` CLI proof: text and JSON list nodes, parents and
//! parameter counts, and the name filter keeps only matching nodes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(root: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(root)
        .env("OPENEMBER_CPU", "1")
        .env("XDG_DATA_HOME", home)
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-graph-tree-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    root
}

#[test]
fn graph_tree_lists_nodes_parents_and_parameter_counts() {
    let root = temp_root("all");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");

    let made = run(&root, &home, &["new", "plume.json", "--preset", "plume"]);
    assert_eq!(
        made.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&made.stdout)
    );

    let json_out = run(&root, &home, &["graph", "tree", "plume.json", "--json"]);
    assert_eq!(
        json_out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&json_out.stdout)
    );
    let value: Value = serde_json::from_slice(&json_out.stdout).expect("tree JSON");
    let nodes = value["nodes"].as_array().expect("nodes array");
    assert!(!nodes.is_empty(), "the scene graph has nodes");
    assert!(
        nodes.iter().all(|node| {
            node["id"].is_u64()
                && node["name"].is_string()
                && node["section"].is_string()
                && node["parent"].is_string()
                && node["parents"].is_array()
                && node["params"].as_u64().is_some_and(|count| count > 0)
        }),
        "every node carries its identity, parent and parameter count: {value}"
    );
    let sections = value["sections"].as_array().expect("sections");
    assert!(!sections.is_empty());
    assert!(sections.iter().any(|section| section["section"] == "Emit"));

    let text_out = run(&root, &home, &["graph", "tree", "plume.json"]);
    assert_eq!(text_out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("Emit ("), "{text}");
    assert!(text.contains("parent:"), "{text}");
    assert!(text.contains("params:"), "{text}");

    let first = nodes[0]["name"].as_str().expect("name");
    let filtered = run(
        &root,
        &home,
        &["graph", "tree", "plume.json", "--json", "--filter", first],
    );
    assert_eq!(filtered.status.code(), Some(0));
    let filtered_value: Value = serde_json::from_slice(&filtered.stdout).expect("filtered JSON");
    let filtered_nodes = filtered_value["nodes"].as_array().expect("filtered nodes");
    assert!(!filtered_nodes.is_empty());
    assert!(filtered_nodes.len() <= nodes.len());
    assert!(
        filtered_nodes
            .iter()
            .all(|node| node["name"].as_str().unwrap().contains(first))
    );

    let _ = std::fs::remove_dir_all(&root);
}
