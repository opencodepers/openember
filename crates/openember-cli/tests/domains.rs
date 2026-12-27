//! The `domains list` and `domains set` CLI commands and their MCP parity:
//! every domain field, the list controls, and persistence through `.ember`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{
    Document, DomainBlend, DomainProjection, Graph, NodeKind, Project, RenderParams, SimDomain,
    SimulationParams,
};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(root)
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-domains-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

fn project(root: &Path) -> PathBuf {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    graph
        .add_node(NodeKind::Render(RenderParams::default()))
        .expect("render");
    let project = Project::new(Document::new("domains_cli", graph));
    let path = root.join("domains.ember");
    project.save(&path).expect("save");
    path
}

fn json(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON ({error}): {text}\nstderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[test]
fn domains_list_prints_the_main_domain_as_json_and_text() {
    let root = temp_root("list");
    let path = project(&root);
    let text_path = path.to_str().expect("path");
    let output = run(&root, &["domains", "list", text_path, "--json"]);
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["command"], "domains list");
    assert_eq!(value["count"], 1);
    assert_eq!(value["domains"][0]["name"], "Main");
    assert_eq!(value["domains"][0]["blend"], "replace");
    assert_eq!(value["domains"][0]["projection"], "balanced");
    assert_eq!(value["domains"][0]["enabled"], true);

    let text = run(&root, &["domains", "list", text_path]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains("Main"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn domains_set_edits_every_field_and_persists_it() {
    let root = temp_root("set");
    let path = project(&root);
    let text_path = path.to_str().expect("path");
    let output = run(
        &root,
        &[
            "domains",
            "set",
            text_path,
            "0.name=Core",
            "0.resolution=24",
            "0.voxel_size=0.07",
            "0.bounds_min=0.1,0.0,0.1",
            "0.bounds_max=0.9,1.0,0.9",
            "0.step_scale=1.25",
            "0.substeps=3",
            "0.projection=accurate",
            "0.enabled=true",
            "0.blend=max",
            "0.seed=99",
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    let domain = &value["domains"][0];
    assert_eq!(domain["name"], "Core");
    assert_eq!(domain["resolution"], 24);
    assert!((domain["voxel_size"].as_f64().unwrap() - 0.07).abs() < 1e-6);
    let close = |value: &Value, want: f64| {
        assert!((value.as_f64().expect("number") - want).abs() < 1e-5);
    };
    let low = domain["bounds_min"].as_array().expect("bounds min");
    close(&low[0], 0.1);
    close(&low[1], 0.0);
    close(&low[2], 0.1);
    let high = domain["bounds_max"].as_array().expect("bounds max");
    close(&high[0], 0.9);
    close(&high[1], 1.0);
    close(&high[2], 0.9);
    assert!((domain["step_scale"].as_f64().unwrap() - 1.25).abs() < 1e-6);
    assert_eq!(domain["substeps"], 3);
    assert_eq!(domain["projection"], "accurate");
    assert_eq!(domain["enabled"], true);
    assert_eq!(domain["blend"], "max");
    assert_eq!(domain["seed"], 99);

    // Read it back from disk with the library parser.
    let project = Project::load(&path).expect("load");
    let domains = project.document.graph.domains();
    assert_eq!(domains.len(), 1);
    let domain: &SimDomain = &domains[0];
    assert_eq!(domain.name, "Core");
    assert_eq!(domain.resolution, 24);
    assert_eq!(domain.projection, DomainProjection::Accurate);
    assert_eq!(domain.blend, DomainBlend::Max);
    assert_eq!(domain.seed, 99);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn domains_set_adds_duplicates_moves_removes_and_reorders() {
    let root = temp_root("controls");
    let path = project(&root);
    let text_path = path.to_str().expect("path");
    let output = run(
        &root,
        &[
            "domains",
            "set",
            text_path,
            "add=Embers",
            "1.resolution=16",
            "1.blend=add",
            "duplicate=0",
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["count"], 3);
    let names: Vec<&str> = value["domains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|domain| domain["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Main", "Main", "Embers"]);

    let moved = run(&root, &["domains", "set", text_path, "move=2:0", "--json"]);
    assert!(moved.status.success());
    let value = json(&moved);
    assert_eq!(value["domains"][0]["name"], "Embers");
    assert_eq!(value["domains"][0]["blend"], "add");
    assert_eq!(value["domains"][0]["resolution"], 16);

    let ordered = run(
        &root,
        &["domains", "set", text_path, "order=2,0,1", "--json"],
    );
    assert!(ordered.status.success());
    let value = json(&ordered);
    assert_eq!(value["domains"][1]["name"], "Embers");

    let removed = run(
        &root,
        &[
            "domains", "set", text_path, "remove=0", "--remove", "0", "--json",
        ],
    );
    assert!(removed.status.success(), "exit {:?}", removed.status.code());
    assert_eq!(json(&removed)["count"], 1);

    // The last domain cannot be removed.
    let refused = run(&root, &["domains", "set", text_path, "remove=0"]);
    assert!(!refused.status.success());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn domains_set_accepts_flags_and_out_and_rejects_bad_input() {
    let root = temp_root("flags");
    let path = project(&root);
    let out = root.join("copy.ember");
    let text_path = path.to_str().expect("path");
    let out_path = out.to_str().expect("out");
    let output = run(
        &root,
        &[
            "domains",
            "set",
            text_path,
            "--add",
            "Embers",
            "--add",
            "Ash",
            "--duplicate",
            "1",
            "--move",
            "2:0",
            "--order",
            "0,2,1,3",
            "--out",
            out_path,
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["count"], 4);
    assert!(out.is_file(), "the --out copy was written");

    let bad_field = run(&root, &["domains", "set", text_path, "0.nope=1"]);
    assert!(!bad_field.status.success());
    let bad_blend = run(&root, &["domains", "set", text_path, "0.blend=nope"]);
    assert!(!bad_blend.status.success());
    let bad_index = run(&root, &["domains", "set", text_path, "7.name=X"]);
    assert!(!bad_index.status.success());
    let bad_projection = run(&root, &["domains", "set", text_path, "0.projection=nope"]);
    assert!(!bad_projection.status.success());
    let _ = std::fs::remove_dir_all(&root);
}
