//! The headless command layer shared by the binary and the MCP server.
//!
//! Parsing, defaults and help come from `openember_core::COMMANDS`. The MCP
//! server builds argument tokens from the same table and calls [`execute`], so
//! both front ends run the same code.

#![recursion_limit = "256"]
mod actions;
pub mod bench_suite;
pub mod blend_map;
mod front;
pub mod look_map;
mod parse;
pub mod scene_map;
mod sim;
pub mod sprite_map;
pub mod volume_ops;

use std::path::Path;

use openember_io::Scene;

pub use actions::Output;
pub use bench_suite::{BenchOptions, run_bench, run_default};
pub use front::{asks_for_help, is_command, run};

/// A CLI failure with a stable code for JSON agents.
pub struct CliError {
    /// Short machine code, for example `budget`.
    pub code: &'static str,
    /// One sentence for a person or a model.
    pub message: String,
}

impl CliError {
    /// Builds an error with a code.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// A usage error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new("usage", message)
    }

    /// A file error with the path in the message.
    pub fn io(path: &Path, error: std::io::Error) -> Self {
        Self::new("io", format!("cannot use {}: {error}", path.display()))
    }
}

/// Parses and runs one command from table-order tokens. No shell is involved.
pub fn execute(tokens: &[String]) -> Result<Output, CliError> {
    let parsed = parse::parse(tokens)?;
    actions::dispatch(&parsed)
}

/// Returns one embedded preset as a scene. The CLI uses the same text, so
/// `preset apply` works with no checkout on disk.
pub fn embedded_preset(name: &str) -> Option<Scene> {
    actions::preset_scene(name)
}
