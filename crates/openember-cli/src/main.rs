//! openember-cli: make smoke, tune it and export it with no window.
//!
//! Parsing, defaults and help come from `openember_core::COMMANDS`; the output
//! modes are in the library, shared with the app binary.

use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(String::as_str) == Some("--version")
        || argv.first().map(String::as_str) == Some("-V")
    {
        println!("openember-cli {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if argv.is_empty() || openember_cli::asks_for_help(&argv) {
        print!("{}", openember_core::help_text());
        return ExitCode::SUCCESS;
    }
    openember_cli::run(&argv)
}
