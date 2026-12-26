//! openember-cli: make smoke, tune it and export it with no window.
//!
//! Parsing, defaults and help come from `openember_core::COMMANDS`; this file
//! only formats the two output modes.

use serde_json::{Map, Value, json};

use openember_cli::{CliError, execute};

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let want_json = argv
        .iter()
        .any(|arg| arg == "--json" || arg.starts_with("--json="));

    if argv.first().map(String::as_str) == Some("--version")
        || argv.first().map(String::as_str) == Some("-V")
    {
        println!("openember-cli {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if argv.is_empty() || argv[0] == "help" || argv[0] == "--help" || argv[0] == "-h" {
        print!("{}", openember_core::help_text());
        return;
    }

    match execute(&argv) {
        Ok(output) => {
            if want_json {
                let mut object = Map::new();
                object.insert("version".to_owned(), json!(1));
                object.insert("command".to_owned(), json!(command_name(&argv)));
                object.insert("ok".to_owned(), json!(true));
                if let Value::Object(fields) = output.value {
                    object.extend(fields);
                }
                println!("{}", Value::Object(object));
            } else {
                println!("{}", output.text);
            }
        }
        Err(error) => fail(want_json, &command_name(&argv), &error),
    }
}

fn command_name(argv: &[String]) -> String {
    let mut words = Vec::new();
    for (index, word) in argv.iter().enumerate() {
        if word.starts_with("--") {
            break;
        }
        words.push(word.as_str());
        let joined = words.join(" ");
        if openember_core::command(&joined).is_some() {
            // A one-word command can be the start of a longer one, for
            // example `render` and `render settings`.
            if words.len() == 1
                && let Some(next) = argv.get(index + 1)
                && !next.starts_with("--")
                && openember_core::command(&format!("{joined} {next}")).is_some()
            {
                continue;
            }
            break;
        }
    }
    words.join(" ")
}

fn fail(want_json: bool, command: &str, error: &CliError) {
    if want_json {
        let value = json!({
            "version": 1,
            "command": command,
            "ok": false,
            "error": {
                "code": error.code,
                "message": error.message,
            }
        });
        println!("{value}");
    } else {
        eprintln!("error: {}", error.message);
    }
    std::process::exit(1);
}
