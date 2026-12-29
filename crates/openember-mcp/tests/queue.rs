//! The v0.34.0 render queue through the real MCP stdio server: list jobs, add
//! a job, start, read progress and cancel, with the same names as the CLI.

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

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin, "{request}").expect("write request");
        self.stdin.flush().expect("flush");
        let mut line = String::new();
        self.stdout.read_line(&mut line).expect("read response");
        assert!(!line.is_empty(), "server closed stdout");
        let response: Value = serde_json::from_str(&line).expect("JSON response");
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

    fn ok(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.tool(name, arguments);
        assert_eq!(result["isError"], false, "{name} failed: {result}");
        assert_eq!(result["_meta"]["exitCode"], 0, "{name}: {result}");
        let value = result["structuredContent"].clone();
        assert_eq!(value["ok"], true, "{name} ok: {value}");
        value
    }

    fn close(mut self) {
        drop(self.stdin);
        let _ = self.child.wait();
    }
}

fn temp_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-mcp-queue-{tag}-{}-{}",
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

#[test]
fn mcp_queue_tools_list_add_start_read_progress_and_cancel() {
    let root = temp_root("run");
    let mut client = Client::start(&root);
    client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "queue-test", "version": "0.0.0"},
        }),
    );
    let listed = client.request("tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for wanted in [
        "queue add",
        "queue list",
        "queue start",
        "queue status",
        "queue cancel",
    ] {
        assert!(
            names.contains(&wanted),
            "missing MCP tool {wanted}: {names:?}"
        );
    }
    let status_tool = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "queue status")
        .expect("queue status tool");
    let properties = status_tool["inputSchema"]["properties"]
        .as_object()
        .expect("schema properties");
    assert!(
        properties.contains_key("queue"),
        "queue flag missing: {status_tool}"
    );
    assert!(
        properties.contains_key("id"),
        "id flag missing: {status_tool}"
    );

    client.ok("new", json!({"scene": "plume.json", "preset": "plume"}));

    let added = client.ok(
        "queue add",
        json!({
            "scene": "plume.json",
            "format": "png",
            "start": 0,
            "end": 1,
            "out": "out",
            "name": "mcp_job",
            "resolution": "160x90",
            "res": 32,
            "queue": "queue.json",
        }),
    );
    assert_eq!(added["job"]["status"], "queued", "{added}");
    assert_eq!(added["job"]["frames_total"], 2, "{added}");
    let id = added["job"]["id"].as_u64().expect("id");

    let pending = client.ok("queue list", json!({"queue": "queue.json"}));
    assert_eq!(pending["counts"]["queued"], 1, "{pending}");
    let waiting = client.ok("queue status", json!({"queue": "queue.json", "id": id}));
    assert_eq!(waiting["jobs"][0]["status"], "queued", "{waiting}");
    assert_eq!(waiting["jobs"][0]["frames_done"], 0, "{waiting}");

    let started = client.ok("queue start", json!({"queue": "queue.json"}));
    assert_eq!(started["jobs"][0]["status"], "done", "{started}");
    assert_eq!(started["jobs"][0]["frames_done"], 2, "{started}");
    let progress = client.ok("queue status", json!({"queue": "queue.json", "id": id}));
    assert_eq!(progress["jobs"][0]["status"], "done", "{progress}");
    assert_eq!(progress["jobs"][0]["frames_done"], 2, "{progress}");
    assert!(
        progress["jobs"][0]["current_frame"].is_number(),
        "{progress}"
    );
    assert!(progress["jobs"][0]["elapsed_ms"].is_number(), "{progress}");
    for frame in 0..=1 {
        let file = root
            .join("out")
            .join("mcp_job")
            .join(format!("mcp_job_{frame:04}.png"));
        assert!(
            std::fs::metadata(&file).is_ok_and(|meta| meta.len() > 100),
            "missing output {}",
            file.display()
        );
    }

    // A second job is added and cancelled before it runs.
    let second = client.ok(
        "queue add",
        json!({
            "scene": "plume.json",
            "format": "png",
            "start": 0,
            "end": 3,
            "out": "out",
            "name": "mcp_cancelled",
            "resolution": "160x90",
            "res": 32,
            "queue": "queue.json",
        }),
    );
    let second_id = second["job"]["id"].as_u64().expect("second id");
    let cancelled = client.ok(
        "queue cancel",
        json!({"queue": "queue.json", "id": second_id}),
    );
    assert_eq!(cancelled["cancelled"], json!([second_id]));
    let after = client.ok(
        "queue status",
        json!({"queue": "queue.json", "id": second_id}),
    );
    assert_eq!(after["jobs"][0]["status"], "cancelled", "{after}");
    let started = client.ok("queue start", json!({"queue": "queue.json"}));
    assert_eq!(started["jobs"][1]["status"], "cancelled", "{started}");
    assert!(
        !root.join("out").join("mcp_cancelled").exists(),
        "a cancelled job must not write files"
    );

    client.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_link_beside_the_queue_file_is_refused() {
    let root = temp_root("link");
    let outside = temp_root("outside");
    let secret = outside.join("secret.txt");
    std::fs::write(&secret, "keep").unwrap();
    let mut client = Client::start(&root);
    client.ok("new", json!({"scene": "plume.json", "preset": "plume"}));
    client.ok(
        "queue add",
        json!({"scene": "plume.json", "queue": "queue.json"}),
    );
    client.ok("queue status", json!({"queue": "queue.json"}));
    // One link to a file that is there, and one to a file that is not.
    for (link, target) in [
        ("queue.json.run-1", secret.clone()),
        ("queue.json.cancel-1", outside.join("new.txt")),
    ] {
        let link = root.join(link);
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        for tool in ["queue status", "queue list", "queue start", "queue cancel"] {
            let result = client.tool(tool, json!({"queue": "queue.json"}));
            assert_eq!(result["isError"], true, "{tool}: {result}");
            assert_eq!(result["structuredContent"]["error"]["code"], "forbidden");
        }
        std::fs::remove_file(&link).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&secret).unwrap(), "keep");
    assert!(!outside.join("new.txt").exists());
    client.ok("queue status", json!({"queue": "queue.json"}));
    client.close();
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&outside);
}
