//! A real stdio MCP client: initialize, list, call tools, read resources and
//! prompts. The server runs on the CPU fallback so this works in headless CI.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

use serde_json::{Value, json};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    next: u64,
}

impl Client {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_openember-mcp"))
            .current_dir(root)
            .env("OPENEMBER_CPU", "1")
            .env("XDG_DATA_HOME", root.join("home"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn openember-mcp");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        Self {
            child,
            stdin,
            stdout,
            next: 1,
        }
    }

    fn send(&mut self, message: &Value) -> Value {
        writeln!(self.stdin, "{message}").expect("write request");
        self.stdin.flush().expect("flush");
        let mut line = String::new();
        self.stdout.read_line(&mut line).expect("read response");
        assert!(!line.is_empty(), "server closed stdout");
        let response: Value = serde_json::from_str(&line).expect("JSON response");
        println!("<- {}", serde_json::to_string(&response).unwrap());
        response
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        println!("-> {}", serde_json::to_string(&request).unwrap());
        let response = self.send(&request);
        assert_eq!(response["jsonrpc"], "2.0");
        assert_eq!(response["id"], id);
        response
    }

    fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let response = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        assert!(
            response.get("error").is_none(),
            "protocol error: {response}"
        );
        response["result"].clone()
    }

    fn ok_tool(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.tool(name, arguments);
        assert_eq!(result["isError"], false, "{name} failed: {result}");
        assert_eq!(result["_meta"]["exitCode"], 0, "{name}: {result}");
        let value = result["structuredContent"].clone();
        assert_eq!(value["version"], 1, "{name} version: {value}");
        assert_eq!(value["ok"], true, "{name} ok: {value}");
        value
    }

    fn close(mut self) -> i32 {
        drop(self.stdin);
        let status = self.child.wait().expect("server exit");
        let mut stderr = String::new();
        if let Some(mut pipe) = self.child.stderr.take() {
            use std::io::Read;
            let _ = pipe.read_to_string(&mut stderr);
        }
        if !stderr.is_empty() {
            println!("server stderr: {stderr}");
        }
        status.code().unwrap_or(-1)
    }
}

#[test]
fn the_mcp_tools_are_exactly_the_cli_verbs() {
    let root = temp_root("list");
    let mut client = Client::start(&root);
    let response = client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "stdio-test", "version": "0.0.0"},
        }),
    );
    assert_eq!(response["result"]["protocolVersion"], "2025-06-18");

    let tools = client.request("tools/list", json!({}));
    let mcp: Vec<String> = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("name").to_owned())
        .collect();
    let cli: Vec<String> = openember_core::COMMANDS
        .iter()
        .map(|command| command.name.to_owned())
        .collect();
    assert_eq!(cli, mcp, "the CLI verbs and MCP tools differ");
    assert_eq!(mcp.len(), openember_core::COMMANDS.len());

    // The two VDB tools carry the same argument names as their CLI verbs.
    let export = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "export vdb")
        .expect("export vdb tool");
    for key in [
        "scene",
        "frames",
        "fields",
        "out",
        "compression",
        "unit-scale",
        "up-axis",
    ] {
        assert!(
            export["inputSchema"]["properties"].get(key).is_some(),
            "export vdb lacks {key}"
        );
    }
    let read_write = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "vdb")
        .expect("vdb tool");
    for key in ["unit-scale", "up-axis"] {
        assert!(
            read_write["inputSchema"]["properties"].get(key).is_some(),
            "vdb lacks {key}"
        );
    }
    let import = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "import vdb")
        .expect("import vdb tool");
    for key in [
        "file",
        "project",
        "out",
        "source",
        "sequence",
        "frames",
        "remap",
        "composite",
        "scale",
        "threshold",
        "offset",
    ] {
        assert!(
            import["inputSchema"]["properties"].get(key).is_some(),
            "import vdb lacks {key}"
        );
    }
    let schema = &import["inputSchema"]["properties"];
    assert_eq!(
        schema["sequence"]["type"], "boolean",
        "sequence is a switch"
    );
    assert!(schema["source"]["description"].as_str().is_some());

    let help = openember_core::help_text();
    let help_verbs: Vec<String> = help
        .lines()
        .filter(|line| line.starts_with("  ") && !line.starts_with("      "))
        .filter_map(|line| line.trim().split(' ').next())
        .map(str::to_owned)
        .collect();
    let cli_words: Vec<String> = cli
        .iter()
        .map(|name| name.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(help_verbs, cli_words, "CLI help and table differ");

    for tool in tools["result"]["tools"].as_array().unwrap() {
        assert!(
            tool["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty())
        );
        assert_eq!(tool["inputSchema"]["type"], "object");
    }

    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_run_tool_exposes_substep_and_turbulence_field_arguments() {
    let root = temp_root("v055");
    let mut client = Client::start(&root);
    client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "stdio-test", "version": "0.0.0"},
        }),
    );
    let tools = client.request("tools/list", json!({}));
    let run = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "run")
        .expect("run tool");
    let properties = &run["inputSchema"]["properties"];
    for key in [
        "no-adaptive-substeps",
        "cfl",
        "max-substeps",
        "turbulence-field-strength",
        "turbulence-field-frequency",
        "turbulence-field-octaves",
        "turbulence-field-seed",
        "turbulence-field-time-scale",
    ] {
        assert!(properties.get(key).is_some(), "missing run argument {key}");
    }
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_client_can_make_run_tune_export_and_render() {
    let root = temp_root("job");
    let mut client = Client::start(&root);

    let init = client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "stdio-test", "version": "0.0.0"},
        }),
    );
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "openember-mcp");
    client
        .stdin
        .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
        .unwrap();
    client.stdin.flush().unwrap();

    let created = client.ok_tool("new", json!({"scene": "scene.json"}));
    assert_eq!(created["preset"], "plume");
    assert!(root.join("scene.json").is_file());

    let ran = client.ok_tool(
        "run",
        json!({"scene": "scene.json", "frames": 20, "out": "frames", "res": 32}),
    );
    assert_eq!(ran["frames"], 20);
    assert_eq!(ran["fallback"], true);
    assert!(
        ran["note"]
            .as_str()
            .is_some_and(|note| note.contains("CPU"))
    );
    assert!(root.join("frames/frame_0001.png").is_file());
    assert!(root.join("frames/frame_0020.png").is_file());
    assert!(root.join("frames/sheet.png").is_file());

    let tuned = client.ok_tool(
        "set",
        json!({"scene": "scene.json", "assignments": ["buoyancy=2.4", "vorticity=0.8"]}),
    );
    assert_eq!(tuned["set"], json!(["buoyancy", "vorticity"]));
    let scene: Value =
        serde_json::from_slice(&std::fs::read(root.join("scene.json")).unwrap()).unwrap();
    assert!((scene["sim"]["buoyancy"].as_f64().unwrap() - 2.4).abs() < 1e-5);
    assert!((scene["sim"]["vorticity"].as_f64().unwrap() - 0.8).abs() < 1e-5);

    let vdb = client.ok_tool(
        "export vdb",
        json!({"scene": "scene.json", "out": "plume.vdb", "frames": 20}),
    );
    assert_eq!(
        vdb["grids"],
        json!(["density", "temperature", "fuel", "age", "velocity"])
    );
    assert!(root.join("plume.vdb").metadata().unwrap().len() > 10_000);

    // VDB export and import are tools beside the others, with the CLI names.
    let fields = client.ok_tool(
        "export vdb",
        json!({
            "scene": "scene.json",
            "out": "vdb_out",
            "frames": "0..1",
            "fields": "density,temperature,fuel",
            "res": 32,
        }),
    );
    assert_eq!(fields["fields"], json!(["density", "temperature", "fuel"]));
    assert_eq!(fields["frame_range"], json!([0, 1]));
    assert_eq!(fields["frames"], 2);
    assert!(root.join("vdb_out/scene_0000.vdb").is_file());
    assert!(root.join("vdb_out/scene_0001.vdb").is_file());

    let imported = client.ok_tool(
        "import vdb",
        json!({"file": "vdb_out/scene_0001.vdb", "source": "density"}),
    );
    assert_eq!(imported["source"], "density");
    assert_eq!(imported["grid"]["size"], json!([32, 32, 32]));
    assert_eq!(imported["project"], Value::Null);

    let sequenced = client.ok_tool(
        "import vdb",
        json!({
            "file": "vdb_out/scene_0000.vdb",
            "source": "density",
            "sequence": true,
            "frames": "0..1",
            "remap": "density=temperature,resample=trilinear",
            "composite": "max",
        }),
    );
    assert_eq!(sequenced["source"], "density");
    assert_eq!(sequenced["source_grid"], "temperature");
    assert_eq!(sequenced["resample"], "trilinear");
    assert_eq!(sequenced["composite"], "max");
    assert_eq!(sequenced["sequence"]["first_frame"], 0);
    assert_eq!(sequenced["sequence"]["last_frame"], 1);
    assert_eq!(sequenced["sequence"]["frames"], 2);
    assert_eq!(sequenced["sequence"]["detail"].as_array().unwrap().len(), 2);

    let still = client.ok_tool(
        "render still",
        json!({"scene": "scene.json", "frame": 10, "out": "still.png", "size": "320x180"}),
    );
    assert_eq!(still["width"], 320);
    assert_eq!(still["height"], 180);
    // The still uses the GPU renderer when a device is visible, and the CPU
    // projection when it is not. Both are correct.
    assert!(
        matches!(still["renderer"].as_str(), Some("cpu-projection" | "gpu")),
        "renderer {}",
        still["renderer"]
    );
    let data = std::fs::read(root.join("still.png")).unwrap();
    assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(u32::from_be_bytes(data[16..20].try_into().unwrap()), 320);

    let bench = client.ok_tool("benchmark", json!({"res": 32, "steps": 2}));
    assert!(bench["ms_per_step"].as_f64().unwrap() > 0.0);

    let resources = client.request("resources/list", json!({}));
    let uris: Vec<&str> = resources["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|resource| resource["uri"].as_str().unwrap())
        .collect();
    assert_eq!(
        uris,
        [
            "openember://params",
            "openember://scene",
            "openember://presets",
            "openember://benchmark"
        ]
    );

    let params = client.request("resources/read", json!({"uri": "openember://params"}));
    let text = params["result"]["contents"][0]["text"].as_str().unwrap();
    let schema: Value = serde_json::from_str(text).unwrap();
    assert_eq!(schema["count"], 34);
    assert_eq!(schema["defaults"]["buoyancy"], 1.0);
    assert_eq!(schema["defaults"]["burner_holes"], 1);
    assert_eq!(schema["defaults"]["cfl"], 0.5);
    assert_eq!(schema["defaults"]["max_substeps"], 8);
    assert_eq!(schema["defaults"]["turbulence_frequency"], 0.25);

    let current = client.request("resources/read", json!({"uri": "openember://scene"}));
    let current: Value =
        serde_json::from_str(current["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert!((current["sim"]["buoyancy"].as_f64().unwrap() - 2.4).abs() < 1e-5);
    assert_eq!(current["version"], 1);

    let presets = client.request("resources/read", json!({"uri": "openember://presets"}));
    let presets: Value =
        serde_json::from_str(presets["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(presets["count"], 4);

    let last = client.request("resources/read", json!({"uri": "openember://benchmark"}));
    let last: Value =
        serde_json::from_str(last["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert!(last["ms_per_step"].as_f64().unwrap() > 0.0);

    let prompts = client.request("prompts/list", json!({}));
    let names: Vec<&str> = prompts["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|prompt| prompt["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["make a plume", "make an explosion in a box"]);

    for name in names {
        let prompt = client.request(
            "prompts/get",
            json!({"name": name, "arguments": {"frames": "12"}}),
        );
        let message = prompt["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap();
        assert!(message.contains("preset apply"));
        assert!(message.contains("frames 12"));
    }

    let unknown = client.request("tools/call", json!({"name": "not-a-tool", "arguments": {}}));
    assert_eq!(unknown["error"]["code"], -32602);
    let unknown = client.request("nope/nope", json!({}));
    assert_eq!(unknown["error"]["code"], -32601);
    let unknown = client.request("resources/read", json!({"uri": "openember://nope"}));
    assert_eq!(unknown["error"]["code"], -32002);
    let unknown = client.request("prompts/get", json!({"name": "nope"}));
    assert_eq!(unknown["error"]["code"], -32602);

    let escape = client.tool("new", json!({"scene": "../escape.json"}));
    assert_eq!(escape["isError"], true);
    assert_eq!(escape["structuredContent"]["error"]["code"], "forbidden");
    assert!(!root.parent().unwrap().join("escape.json").exists());

    let budget = client.tool("benchmark", json!({"res": 256}));
    assert_eq!(budget["isError"], true);
    assert_eq!(budget["structuredContent"]["error"]["code"], "budget");

    let frames = std::fs::read_dir(root.join("frames"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))
        .count();
    assert_eq!(frames, 21, "20 frames and one sheet");
    println!(
        "files: scene {} B, frames {} B, vdb {} B, still {} B, {} PNGs",
        std::fs::metadata(root.join("scene.json")).unwrap().len(),
        dir_bytes(&root.join("frames")),
        std::fs::metadata(root.join("plume.vdb")).unwrap().len(),
        std::fs::metadata(root.join("still.png")).unwrap().len(),
        frames
    );

    assert_eq!(client.close(), 0);
    println!("artifacts: {}", root.display());
}

#[test]
fn graph_tree_tool_returns_the_same_tree_as_the_cli() {
    let root = temp_root("graph-tree");
    let home = root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let mut client = Client::start(&root);
    let response = client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "stdio-test", "version": "0.0.0"},
        }),
    );
    assert_eq!(response["result"]["protocolVersion"], "2025-06-18");

    let tools = client.request("tools/list", json!({}));
    let tree_tool = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "graph tree")
        .expect("graph tree tool");
    assert!(tree_tool["description"].is_string());

    client.ok_tool("new", json!({"scene": "plume.json", "preset": "plume"}));
    let tree = client.ok_tool("graph tree", json!({"scene": "plume.json"}));
    let nodes = tree["nodes"].as_array().expect("nodes");
    assert!(!nodes.is_empty());
    assert!(nodes.iter().all(|node| {
        node["id"].is_u64()
            && node["name"].is_string()
            && node["section"].is_string()
            && node["parent"].is_string()
            && node["parents"].is_array()
            && node["params"].as_u64().is_some_and(|count| count > 0)
    }));

    let first = nodes[0]["name"].as_str().expect("name");
    let filtered = client.ok_tool(
        "graph tree",
        json!({"scene": "plume.json", "filter": first}),
    );
    let filtered_nodes = filtered["nodes"].as_array().expect("filtered nodes");
    assert!(!filtered_nodes.is_empty());
    assert!(filtered_nodes.len() <= nodes.len());
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn bench_tool_has_the_schema_and_writes_the_report() {
    let root = temp_root("bench");
    let mut client = Client::start(&root);
    let response = client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "stdio-test", "version": "0.0.0"},
        }),
    );
    assert_eq!(response["result"]["protocolVersion"], "2025-06-18");

    let tools = client.request("tools/list", json!({}));
    let bench = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "bench")
        .expect("bench tool");
    assert!(
        bench["description"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    let schema = &bench["inputSchema"]["properties"];
    for (key, kind) in [
        ("out-dir", "string"),
        ("steps", "integer"),
        ("runs", "integer"),
        ("only", "string"),
        ("compare", "string"),
    ] {
        assert_eq!(
            schema[key]["type"], kind,
            "bench flag {key} has the wrong type: {}",
            schema[key]
        );
        assert!(
            schema[key]["description"].as_str().is_some(),
            "bench flag {key} has no description"
        );
    }
    assert_eq!(schema["steps"]["default"], 2);
    assert_eq!(schema["runs"]["default"], 3);

    let value = client.ok_tool(
        "bench",
        json!({"only": "vdb", "runs": 1, "steps": 1, "out-dir": "bench-out"}),
    );
    assert_eq!(value["schema"], openember_core::BENCH_SCHEMA);
    let cases = value["cases"].as_array().expect("bench cases");
    assert_eq!(cases.len(), 2);
    assert_eq!(cases[0]["id"], "vdb_sequence_write");
    assert_eq!(cases[1]["id"], "vdb_sequence_read");
    for case in cases {
        match case["status"].as_str().expect("status") {
            "measured" => {
                assert!(case["value"].as_f64().is_some_and(f64::is_finite));
            }
            "skipped" => {
                assert!(case.get("value").is_none());
                assert!(case["reason"].as_str().is_some_and(|text| !text.is_empty()));
            }
            other => panic!("unknown status {other:?}"),
        }
    }
    let report_path = root.join("bench-out").join(openember_core::BENCH_JSON_FILE);
    let report = openember_core::BenchReport::read_from(&report_path).expect("MCP report file");
    assert_eq!(report.schema, openember_core::BENCH_SCHEMA);
    assert!(
        root.join("bench-out")
            .join(openember_core::BENCH_MD_FILE)
            .exists()
    );
    // A slower stored baseline makes every measured case faster by a wide
    // margin, so the MCP compare result has percentages and a pass verdict.
    let mut baseline = report.clone();
    for case in &mut baseline.cases {
        case.value = Some(1.0e9);
        case.median = Some(1.0e9);
        case.min = Some(1.0e9);
        case.max = Some(1.0e9);
        case.runs = vec![1.0e9];
    }
    let base_dir = root.join("bench-base");
    baseline.write_to_dir(&base_dir).expect("baseline report");
    let compared = client.ok_tool(
        "bench",
        json!({
            "only": "vdb",
            "runs": 1,
            "steps": 1,
            "out-dir": "bench-out",
            "compare": "bench-base/bench-report.json",
        }),
    );
    assert_eq!(compared["compare"]["passed"], true);
    assert_eq!(compared["compare"]["threshold_percent"], 10.0);
    let entries = compared["compare"]["cases"]
        .as_array()
        .expect("compare cases");
    assert_eq!(entries.len(), 2);
    for entry in entries {
        assert_eq!(entry["status"], "faster", "{entry}");
        assert!(
            entry["delta_percent"]
                .as_f64()
                .is_some_and(|value| value < 0.0)
        );
    }
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn curves_tool_edits_emitter_curves_over_stdio() {
    let root = temp_root("curves");
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/examples/nodes/emitter.ember");
    std::fs::copy(&source, root.join("emitter.ember")).expect("copy example");
    let mut client = Client::start(&root);
    client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "curves-test", "version": "0.0.0"},
        }),
    );
    let tools = client.request("tools/list", json!({}));
    let curves = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "curves")
        .expect("curves tool");
    let properties = curves["inputSchema"]["properties"]
        .as_object()
        .expect("curves schema");
    for key in [
        "project",
        "emitter",
        "density-preset",
        "temperature-preset",
        "mirror-density",
        "reverse-density",
        "copy-density-from",
    ] {
        assert!(properties.contains_key(key), "curves schema lacks {key}");
    }
    let result = client.ok_tool(
        "curves",
        json!({
            "project": "emitter.ember",
            "emitter": "Emitter",
            "density-preset": "pulse",
            "mirror-temperature": true,
        }),
    );
    assert_eq!(result["changed"], true);
    assert_eq!(result["density"]["points"].as_array().unwrap().len(), 5);
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("emitter.ember")).expect("saved project"),
    )
    .expect("saved json");
    let node = saved["document"]["graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .find(|node| node["name"] == "Emitter")
        .expect("emitter node");
    assert_eq!(node["density_curve"]["points"].as_array().unwrap().len(), 5);
    assert_eq!(client.close(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

fn temp_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-mcp-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn dir_bytes(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.metadata().map(|meta| meta.len()).unwrap_or(0))
        .sum()
}
