//! The `vdb` command: write a volume JSON file to OpenVDB, read it back,
//! decode both fields, and reject bad input with stable error codes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::Project;
use serde_json::{Value, json};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn openember-cli")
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

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-vdb-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A tiny exact volume: values chosen so JSON and float round-trips are exact.
fn volume(size: [u32; 3], cell_size: f32) -> Value {
    let cells = (size[0] * size[1] * size[2]) as usize;
    let mut density = vec![0.0f32; cells];
    let mut temperature = vec![0.0f32; cells];
    let index = (1 + size[0] * (1 + size[1] * 2)) as usize;
    density[index] = 1.25;
    density[index + 1] = 0.5;
    temperature[index] = 4.0;
    temperature[index + 1] = 2.5;
    json!({
        "size": size,
        "cell_size": cell_size,
        "density": density,
        "temperature": temperature,
    })
}

#[test]
fn vdb_write_then_read_round_trips_both_fields() {
    let root = temp_root("roundtrip");
    let source = volume([4, 4, 4], 0.25);
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");

    let out = root.join("plume.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    let value = json(&written);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "vdb");
    assert_eq!(value["grid"]["size"], json!([4, 4, 4]));
    assert_eq!(value["grid"]["cell_size"], 0.25);
    assert_eq!(value["grids"], json!(["density", "temperature"]));
    assert_eq!(value["density"]["max"], 1.25);
    assert_eq!(value["density"]["nonzero"], 2);
    assert_eq!(value["temperature"]["max"], 4.0);
    assert!(value["bytes"].as_u64().unwrap() > 100);

    let decoded_path = root.join("decoded.json");
    let read = run(
        &root,
        &[
            "vdb",
            "read",
            out.to_str().unwrap(),
            "--out",
            decoded_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(read.status.success(), "read failed: {read:?}");
    let value = json(&read);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "vdb");
    assert_eq!(value["grid"]["size"], json!([4, 4, 4]));
    assert_eq!(value["grid"]["cell_size"], 0.25);
    let grids = value["grids"].as_array().expect("grids");
    assert_eq!(grids.len(), 2);
    assert_eq!(grids[0]["name"], "density");
    assert_eq!(grids[0]["class"], "fog volume");
    assert_eq!(grids[0]["type"], "Tree_float_5_4_3");
    assert_eq!(grids[0]["background"], 0.0);
    assert_eq!(grids[1]["name"], "temperature");
    assert_eq!(value["density"]["max"], 1.25);
    assert_eq!(value["density"]["nonzero"], 2);
    assert_eq!(value["temperature"]["max"], 4.0);
    assert_eq!(value["other_grids"], json!([]));
    assert_eq!(value["out"], json!(decoded_path));

    let decoded: Value =
        serde_json::from_str(&std::fs::read_to_string(&decoded_path).unwrap()).unwrap();
    assert_eq!(decoded, source, "density and temperature survive exactly");

    // Writing the decoded JSON again produces a VDB that reads the same.
    let copy = root.join("copy.vdb");
    let second = run(
        &root,
        &[
            "vdb",
            "write",
            decoded_path.to_str().unwrap(),
            "--out",
            copy.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(second.status.success(), "second write failed: {second:?}");
    let reread = run(&root, &["vdb", "read", copy.to_str().unwrap(), "--json"]);
    assert!(reread.status.success(), "reread failed: {reread:?}");
    let reread = json(&reread);
    assert_eq!(reread["density"]["min"], 0.0);
    assert_eq!(reread["density"]["max"], 1.25);
    assert_eq!(reread["density"]["nonzero"], 2);
    assert_eq!(reread["temperature"]["max"], 4.0);
    assert_eq!(reread["bytes"], value["bytes"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_read_prints_a_plain_text_line() {
    let root = temp_root("text");
    let input = root.join("volume.json");
    std::fs::write(
        &input,
        serde_json::to_string(&volume([4, 4, 4], 0.25)).unwrap(),
    )
    .unwrap();
    let out = root.join("plume.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    let text = String::from_utf8_lossy(&written.stdout);
    assert!(text.contains("4x4x4"), "{text}");
    assert!(text.contains("density"), "{text}");
    let read = run(&root, &["vdb", "read", out.to_str().unwrap()]);
    assert!(read.status.success(), "read failed: {read:?}");
    let text = String::from_utf8_lossy(&read.stdout);
    assert!(text.contains("4x4x4 cells"), "{text}");
    assert!(text.contains("density (fog volume"), "{text}");
    assert!(text.contains("temperature (fog volume"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_errors_have_stable_codes() {
    let root = temp_root("errors");
    let missing = root.join("missing.vdb");
    let out = run(&root, &["vdb", "read", missing.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "io");

    let bad = root.join("bad.json");
    std::fs::write(&bad, "{not json").unwrap();
    let target = root.join("target.vdb");
    let out = run(
        &root,
        &[
            "vdb",
            "write",
            bad.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("invalid")
    );

    let wrong_size = root.join("wrong-size.json");
    std::fs::write(
        &wrong_size,
        json!({"size":[2,2,2],"cell_size":0.1,"density":[1.0],"temperature":[1.0]}).to_string(),
    )
    .unwrap();
    let out = run(
        &root,
        &[
            "vdb",
            "write",
            wrong_size.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("needs 8")
    );

    let out = run(
        &root,
        &["vdb", "write", wrong_size.to_str().unwrap(), "--json"],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "usage");

    let out = run(
        &root,
        &["vdb", "convert", missing.to_str().unwrap(), "--json"],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "usage");

    let not_vdb = root.join("not-vdb.txt");
    std::fs::write(&not_vdb, "hello").unwrap();
    let out = run(&root, &["vdb", "read", not_vdb.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_write_velocity_and_compression_round_trips() {
    let root = temp_root("velocity-compression");
    let size = [4u32, 4, 4];
    let cells = 64usize;
    let mut density = vec![0.0f32; cells];
    let mut temperature = vec![0.0f32; cells];
    let mut velocity = vec![[0.0f32; 3]; cells];
    density[21] = 1.25;
    temperature[21] = 4.0;
    velocity[21] = [0.5, -1.5, 2.25];
    velocity[22] = [-0.25, 0.75, 0.0];
    let source = json!({
        "size": size,
        "cell_size": 0.25,
        "density": density,
        "temperature": temperature,
        "velocity": velocity,
    });
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");

    for name in ["zip", "blosc"] {
        let out = root.join(format!("plume-{name}.vdb"));
        let written = run(
            &root,
            &[
                "vdb",
                "write",
                input.to_str().unwrap(),
                "--out",
                out.to_str().unwrap(),
                "--compression",
                name,
                "--json",
            ],
        );
        assert!(written.status.success(), "write {name} failed: {written:?}");
        let value = json(&written);
        assert_eq!(value["ok"], true);
        assert_eq!(value["compression"], name);
        assert_eq!(
            value["grids"],
            json!(["density", "temperature", "velocity"])
        );
        assert_eq!(value["velocity"]["nonzero"], 2);
        assert_eq!(value["velocity"]["cells"], 64);

        let decoded_path = root.join(format!("decoded-{name}.json"));
        let read = run(
            &root,
            &[
                "vdb",
                "read",
                out.to_str().unwrap(),
                "--out",
                decoded_path.to_str().unwrap(),
                "--json",
            ],
        );
        assert!(read.status.success(), "read {name} failed: {read:?}");
        let value = json(&read);
        assert_eq!(value["grids"].as_array().expect("grids").len(), 3);
        assert_eq!(value["grids"][2]["name"], "velocity");
        assert_eq!(value["grids"][2]["type"], "Tree_vec3s_5_4_3");
        assert_eq!(value["velocity"]["nonzero"], 2);
        assert_eq!(value["velocity"]["min"], json!([-0.25, -1.5, 0.0]));
        assert_eq!(value["velocity"]["max"], json!([0.5, 0.75, 2.25]));
        assert!((value["velocity"]["max_speed"].as_f64().unwrap() - 2.75).abs() < 1.0e-3);
        assert_eq!(value["level_set"], Value::Null);
        let decoded: Value =
            serde_json::from_str(&std::fs::read_to_string(&decoded_path).unwrap()).unwrap();
        assert_eq!(
            decoded, source,
            "density, temperature and velocity survive exactly"
        );
    }

    let out = root.join("bad.vdb");
    let out_arg = out.to_str().unwrap();
    let bad = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out_arg,
            "--compression",
            "lz4",
            "--json",
        ],
    );
    assert!(!bad.status.success());
    assert_eq!(json(&bad)["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_vdb_flags_choose_range_fields_and_folder() {
    let root = temp_root("export-flags");
    let created = run(&root, &["new", "scene.json", "--json"]);
    assert!(created.status.success(), "new failed: {created:?}");

    let exported = run(
        &root,
        &[
            "export",
            "vdb",
            "scene.json",
            "--frames",
            "0..1",
            "--fields",
            "density,temperature,fuel",
            "--out",
            "out/",
            "--res",
            "32",
            "--json",
        ],
    );
    assert!(exported.status.success(), "export failed: {exported:?}");
    let value = json(&exported);
    assert_eq!(value["ok"], true);
    assert_eq!(value["frame_range"], json!([0, 1]));
    assert_eq!(value["frames"], 2);
    assert_eq!(value["fields"], json!(["density", "temperature", "fuel"]));
    assert_eq!(value["grids"], json!(["density", "temperature", "fuel"]));
    assert_eq!(value["grid"]["size"], json!([32, 32, 32]));
    let files = value["files"].as_array().expect("files");
    assert_eq!(files.len(), 2);
    assert_eq!(files[0], json!("out/scene_0000.vdb"));
    assert_eq!(files[1], json!("out/scene_0001.vdb"));
    assert!(root.join("out/scene_0000.vdb").is_file());
    assert!(root.join("out/scene_0001.vdb").is_file());
    assert_ne!(
        std::fs::read(root.join("out/scene_0000.vdb")).unwrap(),
        std::fs::read(root.join("out/scene_0001.vdb")).unwrap(),
        "frame 0 and frame 1 are different simulation states"
    );

    let read = run(&root, &["vdb", "read", "out/scene_0001.vdb", "--json"]);
    assert!(read.status.success(), "read failed: {read:?}");
    let read = json(&read);
    let names: Vec<&str> = read["grids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|grid| grid["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["density", "temperature", "fuel"]);
    assert_eq!(read["fuel"]["cells"], 32 * 32 * 32);
    assert!(read["fuel"]["max"].as_f64().unwrap() >= 0.0);
    assert!(read["fuel"]["nonzero"].as_u64().is_some());
    assert_eq!(
        read["velocity"],
        Value::Null,
        "unticked velocity grid is absent"
    );

    // The single-file legacy form still writes the last frame only.
    let single = run(
        &root,
        &[
            "export",
            "vdb",
            "scene.json",
            "--frames",
            "0-1",
            "--fields",
            "density,fuel",
            "--out",
            "single.vdb",
            "--res",
            "32",
            "--json",
        ],
    );
    assert!(single.status.success(), "single export failed: {single:?}");
    let single = json(&single);
    assert_eq!(single["frames"], 1);
    assert_eq!(single["grids"], json!(["density", "fuel"]));
    assert!(root.join("single.vdb").is_file());

    let bad_fields = run(
        &root,
        &[
            "export",
            "vdb",
            "scene.json",
            "--fields",
            "density,smoke",
            "--out",
            "out/",
            "--json",
        ],
    );
    assert!(!bad_fields.status.success());
    assert_eq!(json(&bad_fields)["error"]["code"], "usage");

    let bad_frames = run(
        &root,
        &[
            "export",
            "vdb",
            "scene.json",
            "--frames",
            "4..2",
            "--out",
            "out/",
            "--json",
        ],
    );
    assert!(!bad_frames.status.success());
    assert_eq!(json(&bad_frames)["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn import_vdb_reads_grids_and_adds_a_source_node() {
    let root = temp_root("import");
    let source = volume([4, 4, 4], 0.25);
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");
    let out = root.join("plume.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");

    let inspected = run(
        &root,
        &[
            "import",
            "vdb",
            out.to_str().unwrap(),
            "--source",
            "temperature",
            "--json",
        ],
    );
    assert!(inspected.status.success(), "import failed: {inspected:?}");
    let value = json(&inspected);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "import vdb");
    assert_eq!(value["source"], "temperature");
    assert_eq!(value["grid"]["size"], json!([4, 4, 4]));
    assert_eq!(value["stats"]["max"], 4.0);
    assert_eq!(value["project"], Value::Null);

    let project = root.join("scene.ember");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/samples/candle-flame.ember"),
        &project,
    )
    .expect("copy sample project");
    let added = run(
        &root,
        &[
            "import",
            "vdb",
            out.to_str().unwrap(),
            "--project",
            project.to_str().unwrap(),
            "--source",
            "density",
            "--scale",
            "1.5",
            "--threshold",
            "0.1",
            "--offset",
            "0,0.25,0",
            "--json",
        ],
    );
    assert!(added.status.success(), "add node failed: {added:?}");
    let added = json(&added);
    assert_eq!(added["source"], "density");
    assert!(added["node_id"].as_u64().is_some());
    let saved = std::fs::read_to_string(&project).expect("saved project");
    assert!(
        saved.contains("\"type\": \"vdb_import\""),
        "the project carries a VDB Import node"
    );
    assert!(saved.contains("\"source\": \"density\""), "{saved}");
    assert!(saved.contains("\"scale\": 1.5"), "{saved}");
    assert!(
        saved.contains("\"offset\": [\n"),
        "the offset is stored as three numbers"
    );

    let missing_temp = run(
        &root,
        &[
            "import",
            "vdb",
            out.to_str().unwrap(),
            "--source",
            "velocity",
            "--json",
        ],
    );
    assert!(!missing_temp.status.success());
    assert_eq!(json(&missing_temp)["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_read_decodes_the_level_set_sample() {
    let root = temp_root("levelset");
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/levelset.vdb");
    let out = run(&root, &["vdb", "read", sample.to_str().unwrap(), "--json"]);
    assert!(out.status.success(), "read level set failed: {out:?}");
    let value = json(&out);
    assert_eq!(value["ok"], true);
    assert_eq!(value["grid"]["size"], json!([32, 32, 32]));
    assert_eq!(value["grids"][0]["name"], "levelset");
    assert_eq!(value["grids"][0]["class"], "level set");
    assert_eq!(value["temperature"], Value::Null);
    assert_eq!(value["velocity"], Value::Null);
    assert_eq!(value["level_set"], Value::Null);
    assert!(value["density"]["min"].as_f64().unwrap() < 0.0);
    assert!(value["density"]["max"].as_f64().unwrap() > 0.0);
    assert!(value["other_grids"].as_array().unwrap().is_empty());

    let text = run(&root, &["vdb", "read", sample.to_str().unwrap()]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains("levelset (level set"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn import_vdb_sequence_remap_and_composite_flags_work() {
    let root = temp_root("import-sequence");
    let source = json!({
        "size": [4, 4, 4],
        "cell_size": 0.25,
        "density": vec![1.0f32; 64],
        "temperature": vec![4.0f32; 64],
        "fuel": vec![9.0f32; 64],
    });
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");
    let first = root.join("fireball_0002.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            first.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    for frame in 3..=4u32 {
        std::fs::copy(&first, root.join(format!("fireball_{frame:04}.vdb"))).expect("copy frame");
    }

    // Named range, fuel source, mapped grids, trilinear resampling and max.
    let inspected = run(
        &root,
        &[
            "import",
            "vdb",
            first.to_str().unwrap(),
            "--sequence",
            "--frames",
            "2..4",
            "--source",
            "fuel",
            "--remap",
            "density=temperature,fuel=temperature,resample=trilinear",
            "--composite",
            "max",
            "--json",
        ],
    );
    assert!(inspected.status.success(), "import failed: {inspected:?}");
    let value = json(&inspected);
    assert_eq!(value["source"], "fuel");
    assert_eq!(value["source_grid"], "temperature");
    assert_eq!(value["resample"], "trilinear");
    assert_eq!(value["composite"], "max");
    assert_eq!(value["field_map"]["density"], "temperature");
    assert_eq!(value["field_map"]["temperature"], "temperature");
    assert_eq!(value["field_map"]["fuel"], "temperature");
    assert_eq!(value["stats"]["max"], 4.0);
    assert_eq!(value["sequence"]["first_frame"], 2);
    assert_eq!(value["sequence"]["last_frame"], 4);
    assert_eq!(value["sequence"]["frames"], 3);
    let detail = value["sequence"]["detail"].as_array().expect("detail");
    assert_eq!(detail.len(), 3);
    for (at, frame) in detail.iter().enumerate() {
        assert_eq!(frame["frame"], json!(2 + at as u64));
        assert_eq!(frame["source_grid"], "temperature");
        assert_eq!(frame["stats"]["max"], 4.0);
        assert_eq!(frame["grid"]["size"], json!([4, 4, 4]));
    }

    // Without --frames the numbered file is scanned for its contiguous range.
    let detected = run(
        &root,
        &[
            "import",
            "vdb",
            &root.join("fireball_0003.vdb").to_string_lossy(),
            "--sequence",
            "--source",
            "density",
            "--remap",
            "nearest",
            "--json",
        ],
    );
    assert!(detected.status.success(), "detect failed: {detected:?}");
    let value = json(&detected);
    assert_eq!(value["sequence"]["first_frame"], 2);
    assert_eq!(value["sequence"]["last_frame"], 4);
    assert_eq!(value["sequence"]["frames"], 3);
    assert_eq!(value["resample"], "nearest");

    // Saving the node into a project keeps every new setting.
    let project = root.join("scene.ember");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/samples/candle-flame.ember"),
        &project,
    )
    .expect("copy sample project");
    let added = run(
        &root,
        &[
            "import",
            "vdb",
            first.to_str().unwrap(),
            "--project",
            project.to_str().unwrap(),
            "--sequence",
            "--frames",
            "2..4",
            "--source",
            "fuel",
            "--remap",
            "density=temperature,fuel=temperature,resample=trilinear",
            "--composite",
            "max",
            "--scale",
            "0.75",
            "--json",
        ],
    );
    assert!(added.status.success(), "project add failed: {added:?}");
    let added = json(&added);
    assert!(added["node_id"].as_u64().is_some());
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&project).expect("saved"))
        .expect("saved project is JSON");
    let nodes = saved["document"]["graph"]["nodes"]
        .as_array()
        .expect("graph nodes");
    let node = nodes
        .iter()
        .find(|node| node["type"] == "vdb_import")
        .expect("vdb import node in the saved project");
    let kind = node;
    assert_eq!(kind["source"], "fuel");
    assert_eq!(kind["field_map"]["density"], "temperature");
    assert_eq!(kind["field_map"]["fuel"], "temperature");
    assert_eq!(kind["resample"], "trilinear");
    assert_eq!(kind["composite"], "max");
    assert_eq!(kind["sequence"], true);
    assert_eq!(kind["first_frame"], 2);
    assert_eq!(kind["last_frame"], 4);
    assert_eq!(kind["frame_padding"], 4);
    assert_eq!(kind["playback"], "loop");
    assert_eq!(kind["scale"], 0.75);
    assert!(
        kind["path"].as_str().unwrap().contains("{frame}"),
        "the saved path is a frame template: {}",
        kind["path"]
    );

    // Bad remap text and a mapped grid missing from the file give plain errors.
    let bad_field = run(
        &root,
        &[
            "import",
            "vdb",
            first.to_str().unwrap(),
            "--remap",
            "smoke=density",
            "--json",
        ],
    );
    assert!(!bad_field.status.success());
    let message = json(&bad_field)["error"]["message"].to_string();
    assert!(message.contains("unknown --remap field"), "{message}");
    let bad_grid = run(
        &root,
        &[
            "import",
            "vdb",
            first.to_str().unwrap(),
            "--remap",
            "density=smoke",
            "--json",
        ],
    );
    assert!(!bad_grid.status.success());
    let message = json(&bad_grid)["error"]["message"].to_string();
    assert!(message.contains("no smoke scalar grid"), "{message}");
    assert!(message.contains("density, temperature, fuel"), "{message}");
    let bad_frames = run(
        &root,
        &[
            "import",
            "vdb",
            first.to_str().unwrap(),
            "--frames",
            "2..4",
            "--json",
        ],
    );
    assert!(!bad_frames.status.success());
    let message = json(&bad_frames)["error"]["message"].to_string();
    assert!(message.contains("--frames needs --sequence"), "{message}");
}

#[test]
fn vdb_unit_scale_and_z_up_round_trip_through_the_cli() {
    let root = temp_root("zup");
    let source = volume([4, 3, 5], 0.125);
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");
    let out = root.join("zup.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--unit-scale",
            "0.01",
            "--up-axis",
            "z",
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    let value = json(&written);
    assert_eq!(value["ok"], true);
    assert!((value["unit_scale"].as_f64().unwrap() - 0.01).abs() < 1.0e-6);
    assert_eq!(value["up_axis"], "z");
    assert_eq!(value["grid"]["size"], json!([4, 3, 5]));
    assert!((value["grid"]["cell_size"].as_f64().unwrap() - 0.125).abs() < 1.0e-6);

    // Without the transform the raw file has swapped axes and a 100x voxel.
    let raw_read = run(&root, &["vdb", "read", out.to_str().unwrap(), "--json"]);
    assert!(raw_read.status.success(), "raw read failed: {raw_read:?}");
    let raw = json(&raw_read);
    assert_eq!(raw["grid"]["size"], json!([4, 5, 3]));
    assert!((raw["grid"]["cell_size"].as_f64().unwrap() - 12.5).abs() < 1.0e-3);

    let decoded_path = root.join("decoded.json");
    let read = run(
        &root,
        &[
            "vdb",
            "read",
            out.to_str().unwrap(),
            "--out",
            decoded_path.to_str().unwrap(),
            "--unit-scale",
            "0.01",
            "--up-axis",
            "z",
            "--json",
        ],
    );
    assert!(read.status.success(), "read failed: {read:?}");
    let value = json(&read);
    assert_eq!(value["ok"], true);
    assert!((value["unit_scale"].as_f64().unwrap() - 0.01).abs() < 1.0e-6);
    assert_eq!(value["up_axis"], "z");
    assert_eq!(value["grid"]["size"], json!([4, 3, 5]));
    assert!((value["grid"]["cell_size"].as_f64().unwrap() - 0.125).abs() < 1.0e-6);
    let decoded: Value =
        serde_json::from_str(&std::fs::read_to_string(&decoded_path).unwrap()).unwrap();
    assert_eq!(decoded["size"], json!([4, 3, 5]));
    assert!((decoded["cell_size"].as_f64().unwrap() - 0.125).abs() < 1.0e-6);
    assert_eq!(decoded["density"], source["density"]);
    assert_eq!(decoded["temperature"], source["temperature"]);

    // A bad unit scale and a bad up axis are plain usage errors.
    let bad_scale = run(
        &root,
        &[
            "vdb",
            "read",
            out.to_str().unwrap(),
            "--unit-scale",
            "0",
            "--json",
        ],
    );
    assert!(!bad_scale.status.success());
    assert!(
        json(&bad_scale)["error"]["message"]
            .to_string()
            .contains("--unit-scale")
    );
    let bad_axis = run(
        &root,
        &[
            "vdb",
            "read",
            out.to_str().unwrap(),
            "--up-axis",
            "x",
            "--json",
        ],
    );
    assert!(!bad_axis.status.success());
    assert!(
        json(&bad_axis)["error"]["message"]
            .to_string()
            .contains("--up-axis")
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn import_vdb_honours_unit_scale_and_up_axis() {
    let root = temp_root("import-transform");
    let source = volume([4, 3, 5], 0.125);
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");
    let out = root.join("zup.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--unit-scale",
            "0.01",
            "--up-axis",
            "z",
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");

    // Without the transform the file reads back as 4 x 5 x 3 at 12.5 m cells.
    let raw = run(&root, &["import", "vdb", out.to_str().unwrap(), "--json"]);
    assert!(raw.status.success(), "raw import failed: {raw:?}");
    assert_eq!(json(&raw)["grid"]["size"], json!([4, 5, 3]));

    // With the scene unit scale and Z up it comes back as the original volume.
    let scene = root.join("scene.ember");
    std::fs::write(&scene, serde_json::to_string(&Project::default()).unwrap()).unwrap();
    let import = run(
        &root,
        &[
            "import",
            "vdb",
            out.to_str().unwrap(),
            "--project",
            scene.to_str().unwrap(),
            "--unit-scale",
            "0.01",
            "--up-axis",
            "z",
            "--json",
        ],
    );
    assert!(import.status.success(), "import failed: {import:?}");
    let value = json(&import);
    assert_eq!(value["grid"]["size"], json!([4, 3, 5]));
    assert!((value["grid"]["cell_size"].as_f64().unwrap() - 0.125).abs() < 1.0e-6);
    assert!((value["unit_scale"].as_f64().unwrap() - 0.01).abs() < 1.0e-6);
    assert_eq!(value["up_axis"], "z");
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let node = saved["document"]["graph"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["kind"]["type"] == "vdb_import" || node["kind"]["vdb_import"].is_object())
        .cloned();
    let text = saved.to_string();
    assert!(
        text.contains("\"unit_scale\":0.01"),
        "saved node keeps unit scale: {node:?}"
    );
    assert!(
        text.contains("\"up_axis\":\"z\""),
        "saved node keeps up axis"
    );

    let bad = run(
        &root,
        &[
            "import",
            "vdb",
            out.to_str().unwrap(),
            "--unit-scale",
            "0",
            "--json",
        ],
    );
    assert!(!bad.status.success());
    assert!(
        json(&bad)["error"]["message"]
            .to_string()
            .contains("--unit-scale")
    );
    let _ = std::fs::remove_dir_all(root);
}
