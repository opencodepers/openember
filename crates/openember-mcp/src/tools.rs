//! Tools are generated from `openember_core::COMMANDS`, one per verb.

use std::path::{Component, Path, PathBuf};

use openember_core::{ArgKind, COMMANDS, CommandSpec, FlagSpec};
use openember_io::PRESET_NAMES;
use serde_json::{Map, Value, json};

use crate::server::{RpcError, Server};

/// One tool input problem, reported to the model as a tool error.
struct Fault {
    code: &'static str,
    message: String,
}

impl Fault {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            code: "usage",
            message: message.into(),
        }
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self {
            code: "forbidden",
            message: message.into(),
        }
    }
}

/// `tools/list` for every table entry.
pub fn list() -> Value {
    json!({
        "tools": COMMANDS.iter().map(tool).collect::<Vec<_>>(),
    })
}

fn tool(spec: &'static CommandSpec) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for arg in spec.args {
        properties.insert(arg.name.to_owned(), schema(arg.kind, arg.help, arg.default));
        if arg.required {
            required.push(json!(arg.name));
        }
    }
    for flag in spec.flags {
        let key = flag.name.trim_start_matches("--").to_owned();
        properties.insert(key, flag_schema(flag));
    }
    json!({
        "name": spec.name,
        "description": spec.summary,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        },
    })
}

fn schema(kind: ArgKind, help: &str, default: Option<&str>) -> Value {
    let mut schema = match kind {
        ArgKind::UInt => json!({"type": "integer", "minimum": 0}),
        ArgKind::Name => json!({"type": "string", "enum": PRESET_NAMES}),
        ArgKind::Size => json!({"type": "string", "pattern": "^[0-9]+x[0-9]+$"}),
        ArgKind::Range => json!({"type": "string", "pattern": "^[0-9]+-[0-9]+$"}),
        ArgKind::Path | ArgKind::Text => json!({"type": "string"}),
    };
    let object = schema.as_object_mut().expect("schema object");
    object.insert("description".to_owned(), json!(help));
    if let Some(default) = default {
        object.insert("default".to_owned(), default_value(kind, default));
    }
    schema
}

fn flag_schema(flag: &FlagSpec) -> Value {
    if flag.name == "--aov" {
        // `--aov` repeats: one name or an array of names, including `all`.
        return json!({
            "oneOf": [
                {"type": "string"},
                {"type": "array", "items": {"type": "string"}},
            ],
            "description": flag.help,
        });
    }
    match flag.kind {
        Some(kind) => schema(kind, flag.help, flag.default),
        None => json!({"type": "boolean", "description": flag.help}),
    }
}

fn default_value(kind: ArgKind, default: &str) -> Value {
    if kind == ArgKind::UInt {
        default
            .parse::<u32>()
            .map(Value::from)
            .unwrap_or(Value::from(default))
    } else {
        Value::from(default)
    }
}

/// `tools/call`: turn JSON arguments into table-order tokens and run the CLI.
pub fn call(server: &mut Server, params: &Value) -> Result<Value, RpcError> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| RpcError::params("tools/call needs a tool name"))?;
    let spec = COMMANDS
        .iter()
        .find(|spec| spec.name == name)
        .ok_or_else(|| RpcError::params(format!("unknown tool: {name}")))?;
    let empty = Map::new();
    let arguments = params
        .get("arguments")
        .and_then(Value::as_object)
        .unwrap_or(&empty);

    let (tokens, paths, paths_error) = match tokens(spec, arguments) {
        Ok(tokens) => {
            let paths = collect_paths(spec, arguments);
            (tokens, paths, None)
        }
        Err(fault) => (Vec::new(), Vec::new(), Some(fault)),
    };
    let mut tokens = tokens;
    tokens.push("--json".to_owned());

    if let Some(fault) = paths_error {
        return Ok(tool_error(name, &fault));
    }
    for path in paths {
        if let Err(message) = check_path(&server.root, &path) {
            return Ok(tool_error(name, &Fault::forbidden(message)));
        }
    }
    if let Some(queue) = arguments.get("queue").and_then(Value::as_str)
        && let Err(message) = check_queue(&server.root, queue)
    {
        return Ok(tool_error(name, &Fault::forbidden(message)));
    }

    let result = openember_cli::execute(&tokens);
    match result {
        Ok(output) => {
            let mut object = Map::new();
            object.insert("version".to_owned(), json!(1));
            object.insert("command".to_owned(), json!(name));
            object.insert("ok".to_owned(), json!(true));
            if let Value::Object(fields) = output.value {
                object.extend(fields);
            }
            let value = Value::Object(object);
            update_state(server, name, arguments, &value);
            Ok(tool_ok(value))
        }
        Err(error) => Ok(tool_error(
            name,
            &Fault {
                code: error.code,
                message: error.message,
            },
        )),
    }
}

fn tool_ok(value: Value) -> Value {
    let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
    json!({
        "content": [{"type": "text", "text": text}],
        "structuredContent": value,
        "isError": false,
        "_meta": {"exitCode": 0},
    })
}

fn tool_error(command: &str, fault: &Fault) -> Value {
    let value = json!({
        "version": 1,
        "command": command,
        "ok": false,
        "error": {"code": fault.code, "message": fault.message},
    });
    let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
    json!({
        "content": [{"type": "text", "text": text}],
        "structuredContent": value,
        "isError": true,
        "_meta": {"exitCode": 1},
    })
}

fn update_state(server: &mut Server, name: &str, arguments: &Map<String, Value>, value: &Value) {
    let scene_path = match name {
        "new" | "set" => arguments.get("scene").and_then(Value::as_str),
        "open" => value
            .get("path")
            .and_then(Value::as_str)
            .or_else(|| arguments.get("path").and_then(Value::as_str)),
        "save" => value
            .get("out")
            .and_then(Value::as_str)
            .or_else(|| arguments.get("path").and_then(Value::as_str)),
        "preset load" => value
            .get("out")
            .and_then(Value::as_str)
            .or(Some("preset.ember")),
        "preset apply" => value
            .get("path")
            .and_then(Value::as_str)
            .or(Some("scene.json")),
        _ => None,
    };
    if let Some(path) = scene_path {
        server.refresh_scene(path);
    }
    if name == "benchmark" {
        server.last_benchmark = Some(value.clone());
    }
}

/// Builds `[command words..., arguments..., flags...]` from typed JSON.
fn tokens(
    spec: &'static CommandSpec,
    arguments: &Map<String, Value>,
) -> Result<Vec<String>, Fault> {
    let mut tokens: Vec<String> = spec.name.split(' ').map(str::to_owned).collect();
    for arg in spec.args {
        let Some(value) = arguments.get(arg.name) else {
            if arg.required {
                return Err(Fault::usage(format!("{} needs {}", spec.name, arg.name)));
            }
            continue;
        };
        if arg.variadic {
            let values = match value {
                Value::Array(values) => values.clone(),
                other => vec![other.clone()],
            };
            for value in values {
                tokens.push(scalar(&value, arg.kind, arg.name)?);
            }
        } else {
            tokens.push(scalar(value, arg.kind, arg.name)?);
        }
    }

    for flag in spec.flags {
        let key = flag.name.trim_start_matches("--");
        let Some(value) = arguments.get(key) else {
            continue;
        };
        match flag.kind {
            None => match value {
                Value::Bool(true) => tokens.push(flag.name.to_owned()),
                Value::Bool(false) => {}
                _ => {
                    return Err(Fault::usage(format!("{key} must be true or false")));
                }
            },
            Some(kind) => {
                if let Value::Array(values) = value
                    && flag.name == "--aov"
                {
                    for item in values {
                        tokens.push(flag.name.to_owned());
                        tokens.push(scalar(item, kind, key)?);
                    }
                } else {
                    tokens.push(flag.name.to_owned());
                    tokens.push(scalar(value, kind, key)?);
                }
            }
        }
    }

    for key in arguments.keys() {
        let known = spec.args.iter().any(|arg| arg.name == key)
            || spec
                .flags
                .iter()
                .any(|flag| flag.name.trim_start_matches("--") == key);
        if !known {
            return Err(Fault::usage(format!(
                "unknown argument {key:?} for {}",
                spec.name
            )));
        }
    }
    Ok(tokens)
}

fn scalar(value: &Value, kind: ArgKind, name: &str) -> Result<String, Fault> {
    match kind {
        ArgKind::UInt => match value {
            Value::Number(number) => {
                let number = number
                    .as_u64()
                    .ok_or_else(|| Fault::usage(format!("{name} needs a whole number")))?;
                Ok(number.to_string())
            }
            Value::String(text) if text.parse::<u32>().is_ok() => Ok(text.clone()),
            _ => Err(Fault::usage(format!("{name} needs a whole number"))),
        },
        ArgKind::Path => match value {
            Value::String(text) => Ok(text.clone()),
            _ => Err(Fault::usage(format!("{name} needs a path string"))),
        },
        _ => match value {
            Value::String(text) => Ok(text.clone()),
            // Older clients sent integer frame counts for `frames`; keep them working.
            Value::Number(number) => Ok(number.to_string()),
            _ => Err(Fault::usage(format!("{name} needs text"))),
        },
    }
}

fn collect_paths(spec: &'static CommandSpec, arguments: &Map<String, Value>) -> Vec<String> {
    let mut paths = Vec::new();
    for arg in spec.args {
        if arg.kind == ArgKind::Path
            && let Some(value) = arguments.get(arg.name)
        {
            if let Value::Array(values) = value {
                paths.extend(values.iter().filter_map(Value::as_str).map(str::to_owned));
            } else if let Some(path) = value.as_str() {
                paths.push(path.to_owned());
            }
        }
    }
    for flag in spec.flags {
        if flag.kind == Some(ArgKind::Path)
            && let Some(path) = arguments
                .get(flag.name.trim_start_matches("--"))
                .and_then(Value::as_str)
        {
            paths.push(path.to_owned());
        }
    }
    paths
}

/// Refuses a queue file with a link beside it. The queue writes its lock and
/// cancel files there, and a link could lead them out of the working folder.
fn check_queue(root: &Path, raw: &str) -> Result<(), String> {
    match openember_io::queue::linked_sibling(&root.join(raw)) {
        Ok(None) => Ok(()),
        Ok(Some(link)) => Err(format!(
            "{} is a link; the queue only uses plain files",
            link.display()
        )),
        Err(error) => Err(format!("cannot read the folder of {raw:?}: {error}")),
    }
}

/// Refuses a path outside the working folder, including a symlink escape.
pub fn check_path(root: &Path, raw: &str) -> Result<(), String> {
    // Resolve the working root and the original candidate's existing ancestor
    // before lexical cleanup, so a symlink followed by `..` cannot step outside.
    let canonical_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let candidate = if Path::new(raw).is_absolute() {
        PathBuf::from(raw)
    } else {
        canonical_root.join(raw)
    };
    let mut probe = candidate.as_path();
    loop {
        match probe.canonicalize() {
            Ok(canonical) => {
                if !canonical.starts_with(&canonical_root) {
                    return Err(format!(
                        "path {raw:?} resolves outside the working folder {}",
                        canonical_root.display()
                    ));
                }
                break;
            }
            Err(_) => match probe.parent() {
                Some(parent) => probe = parent,
                None => break,
            },
        }
    }
    let mut normalized = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(format!(
                        "path {raw:?} is outside the working folder {}",
                        canonical_root.display()
                    ));
                }
            }
            Component::Normal(part) => normalized.push(part),
        }
    }
    if !normalized.starts_with(&canonical_root) {
        return Err(format!(
            "path {raw:?} is outside the working folder {}",
            canonical_root.display()
        ));
    }

    let mut probe = normalized.as_path();
    loop {
        match probe.canonicalize() {
            Ok(canonical) => {
                if !canonical.starts_with(&canonical_root) {
                    return Err(format!(
                        "path {raw:?} resolves outside the working folder {}",
                        canonical_root.display()
                    ));
                }
                break;
            }
            Err(_) => match probe.parent() {
                Some(parent) => probe = parent,
                None => break,
            },
        }
    }
    Ok(())
}
