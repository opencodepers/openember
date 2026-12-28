//! The command line front end: both output modes, the exit code and the test
//! for which words are commands. `openember-cli` and the app binary share it.

use std::process::ExitCode;

use serde_json::{Map, Value, json};

use crate::parse::match_command;
use crate::{CliError, execute};

/// True when the first word asks for the help text.
pub fn asks_for_help(argv: &[String]) -> bool {
    matches!(
        argv.first().map(String::as_str),
        Some("help" | "--help" | "-h")
    )
}

/// True when the first word starts a command of the table. The app binary uses
/// it to tell a headless command from its own window flags.
pub fn is_command(argv: &[String]) -> bool {
    argv.first().is_some_and(|word| {
        openember_core::COMMANDS
            .iter()
            .any(|spec| spec.name.split(' ').next() == Some(word.as_str()))
    })
}

/// Runs one command and prints its result as text, or as one JSON object with
/// `--json`. Exit code 0 is success and 1 is failure.
pub fn run(argv: &[String]) -> ExitCode {
    let want_json = argv
        .iter()
        .any(|arg| arg == "--json" || arg.starts_with("--json="));
    match execute(argv) {
        Ok(output) => {
            if want_json {
                let mut object = Map::new();
                object.insert("version".to_owned(), json!(1));
                object.insert("command".to_owned(), json!(command_name(argv)));
                object.insert("ok".to_owned(), json!(true));
                if let Value::Object(fields) = &output.value {
                    object.extend(fields.clone());
                }
                println!("{}", Value::Object(object));
            } else {
                println!("{}", output.text);
            }
            // A benchmark compare that fails the regression threshold is a
            // successful command with a failing gate: print the full result
            // and exit non-zero so CI or a script can stop on it.
            let regressed = output
                .value
                .get("compare")
                .and_then(|compare| compare.get("passed"))
                .and_then(Value::as_bool)
                == Some(false);
            if regressed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => fail(want_json, &command_name(argv), &error),
    }
}

/// The table name of the command in `argv`, for the JSON `command` field. It is
/// the command the parser runs; an unknown command gives its leading words.
fn command_name(argv: &[String]) -> String {
    if let Ok(spec) = match_command(argv) {
        return spec.name.to_owned();
    }
    let words: Vec<&str> = argv
        .iter()
        .map(String::as_str)
        .take_while(|word| !word.starts_with("--"))
        .collect();
    words.join(" ")
}

/// Prints a failure in the asked output mode.
fn fail(want_json: bool, command: &str, error: &CliError) -> ExitCode {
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
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_string()).collect()
    }

    #[test]
    fn every_table_command_is_a_command() {
        for spec in openember_core::COMMANDS {
            let words: Vec<&str> = spec.name.split(' ').collect();
            assert!(is_command(&argv(&words)), "{} is not forwarded", spec.name);
        }
    }

    #[test]
    fn the_json_command_is_the_longest_table_name() {
        for spec in openember_core::COMMANDS {
            let mut words: Vec<&str> = spec.name.split(' ').collect();
            words.extend(["scene.json", "--json"]);
            assert_eq!(command_name(&argv(&words)), spec.name);
        }
        assert_eq!(command_name(&argv(&["no", "such", "--json"])), "no such");
    }

    #[test]
    fn window_flags_and_no_arguments_are_not_commands() {
        for words in [
            &[][..],
            &["--export", "mp4"],
            &["--ui-shot", "a.png"],
            &["exports"],
        ] {
            assert!(!is_command(&argv(words)), "{words:?}");
        }
    }

    #[test]
    fn help_is_asked_for_by_the_first_word_only() {
        for word in ["help", "--help", "-h"] {
            assert!(asks_for_help(&argv(&[word])));
        }
        assert!(!asks_for_help(&argv(&["render", "--help"])));
        assert!(!asks_for_help(&[]));
    }
}
