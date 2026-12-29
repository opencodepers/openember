//! The command table is the one source for the CLI and for agents.

use openember_core::{COMMANDS, MAX_VOXELS, PARAMETERS, command, help_text};

#[test]
fn the_table_has_every_required_verb_once() {
    let mut names: Vec<&str> = COMMANDS.iter().map(|command| command.name).collect();
    let expected = [
        "doctor",
        "new",
        "run",
        "step",
        "set",
        "export vdb",
        "import vdb",
        "vdb",
        "export flipbook",
        "export particles",
        "render",
        "render still",
        "render settings",
        "blender",
        "emitters",
        "node",
        "params",
        "open",
        "save",
        "recent list",
        "preset load",
        "preset list",
        "preset apply",
        "benchmark",
        "bench",
        "profile",
        "queue add",
        "queue list",
        "queue start",
        "queue status",
        "queue cancel",
        "key set",
        "key edit",
        "key remove",
        "key list",
        "timeline show",
        "timeline edit",
        "render animation",
        "variations plan",
        "variations run",
        "graph tree",
        "domains list",
        "domains set",
        "curves",
    ];
    assert_eq!(names.len(), expected.len());
    for name in expected {
        let found = command(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(!found.summary.is_empty(), "{name} needs a summary");
        assert!(
            found.flags.iter().any(|flag| flag.name == "--json"),
            "{name} must accept --json"
        );
        for arg in found.args {
            if arg.required {
                assert!(arg.default.is_none(), "{} default on required", arg.name);
            }
            assert!(!arg.help.is_empty());
        }
        for flag in found.flags {
            assert!(flag.name.starts_with("--"));
            assert!(!flag.help.is_empty());
            if flag.kind.is_none() {
                assert!(flag.default.is_none(), "switch {} has a default", flag.name);
            }
        }
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), COMMANDS.len(), "duplicate command name");
}

#[test]
fn help_is_generated_from_the_table() {
    let help = help_text();
    for command in COMMANDS {
        assert!(help.contains(command.name), "help omits {}", command.name);
        assert!(help.contains(command.summary), "help omits a summary");
    }
    assert!(help.contains("--allow-large"));
    assert!(help.contains("--range"));
}

#[test]
fn parameters_are_unique_and_cover_render_fields() {
    let mut names: Vec<&str> = PARAMETERS.iter().map(|param| param.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), PARAMETERS.len());
    for field in ["buoyancy", "vorticity", "smoke_sigma", "zoom"] {
        assert!(PARAMETERS.iter().any(|param| param.name == field));
    }
    assert_eq!(MAX_VOXELS, 128u64.pow(3));
}
