//! Project tools through the real MCP stdio server: load a preset by name,
//! open, save and list recents, with the same names as the CLI.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

use serde_json::{Value, json};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    next: u64,
}

impl Client {
    fn start(root: &Path, home: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_openember-mcp"))
            .current_dir(root)
            .env("XDG_DATA_HOME", home)
            .env("HOME", home)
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
        assert_eq!(response["id"], id);
        response
    }

    fn ok(&mut self, name: &str, arguments: Value) -> Value {
        let response = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        assert!(
            response.get("error").is_none(),
            "protocol error: {response}"
        );
        let result = response["result"].clone();
        assert_eq!(result["isError"], false, "{name} failed: {result}");
        let value = result["structuredContent"].clone();
        assert_eq!(value["ok"], true, "{name}: {value}");
        value
    }

    fn close(mut self) {
        drop(self.stdin);
        let _ = self.child.wait();
    }
}

#[test]
fn mcp_project_tools_load_open_save_and_list_recents() {
    let root = std::env::temp_dir().join(format!(
        "openember-mcp-project-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("home");

    let mut client = Client::start(&root, &home);
    client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "project-test", "version": "0.0.0"},
        }),
    );
    let listed = client.request("tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for wanted in ["open", "save", "recent list", "preset load"] {
        assert!(names.contains(&wanted), "missing tool {wanted}");
    }

    let loaded = client.ok(
        "preset load",
        json!({"name": "Campfire Night", "out": "campfire.ember"}),
    );
    assert_eq!(loaded["title"], "Campfire Night");
    assert!(root.join("campfire.ember").is_file());

    let opened = client.ok("open", json!({"path": "campfire.ember"}));
    assert_eq!(opened["kind"], "project");

    let saved = client.ok(
        "save",
        json!({"path": "campfire.ember", "out": "campfire.json"}),
    );
    assert_eq!(saved["out"], "campfire.json");

    let recent = client.ok("recent list", json!({}));
    let paths: Vec<String> = recent["recent"]
        .as_array()
        .expect("recent")
        .iter()
        .filter_map(|item| item["path"].as_str().map(str::to_string))
        .collect();
    assert!(paths.iter().any(|path| path.ends_with("campfire.json")));
    assert!(paths.iter().any(|path| path.ends_with("campfire.ember")));

    client.close();
    let _ = std::fs::remove_dir_all(root);
}
