//! Typed parsing and help, driven only by the command table in core.

use std::collections::BTreeMap;

use openember_core::{ArgKind, COMMANDS, CommandSpec, FlagSpec};

use crate::CliError;

/// A command after the table has checked it.
pub struct Parsed {
    /// The matching table entry.
    pub spec: &'static CommandSpec,
    /// Positional values in table order.
    pub args: Vec<String>,
    /// Flags, including table defaults; booleans appear only when set.
    pub flags: BTreeMap<&'static str, String>,
    /// Every explicit value of a flag in command-line order, for repeatable
    /// flags such as `--aov`. Defaults are not included.
    pub repeated: BTreeMap<&'static str, Vec<String>>,
}

impl Parsed {
    /// A positional value, or `None` when an optional argument was omitted.
    pub fn arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(String::as_str)
    }

    /// A flag value, with its table default already applied.
    pub fn flag(&self, name: &str) -> Option<&str> {
        self.flags.get(name).map(String::as_str)
    }

    /// A numeric flag that the table guarantees is present and valid.
    pub fn number(&self, name: &str) -> u32 {
        self.flag(name)
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    }

    /// A boolean flag.
    pub fn switch(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }

    /// Every explicit value of a repeatable flag, in command-line order.
    pub fn repeated(&self, name: &str) -> &[String] {
        self.repeated.get(name).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// Finds the longest command name at the front of `argv`.
fn match_command(argv: &[String]) -> Result<&'static CommandSpec, CliError> {
    let mut found = None;
    for spec in COMMANDS {
        let words: Vec<&str> = spec.name.split(' ').collect();
        let matches = words.len() <= argv.len()
            && words
                .iter()
                .zip(argv)
                .all(|(word, given)| *word == given.as_str());
        if matches
            && found.is_none_or(|best: &CommandSpec| words.len() > best.name.split(' ').count())
        {
            found = Some(spec);
        }
    }
    found.ok_or_else(|| {
        CliError::usage(format!(
            "unknown command {:?}; run openember-cli help",
            argv.first().map(String::as_str).unwrap_or("")
        ))
    })
}

/// Parses `argv` against the table. Every default comes from the table.
pub fn parse(argv: &[String]) -> Result<Parsed, CliError> {
    let spec = match_command(argv)?;
    let used = spec.name.split(' ').count();
    let mut rest = argv[used..].iter();
    let mut args = Vec::new();
    let mut flags = BTreeMap::new();
    let mut repeated: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let mut positional = 0usize;

    while let Some(token) = rest.next() {
        if let Some(body) = token.strip_prefix("--") {
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (format!("--{name}"), Some(value.to_owned())),
                None => (format!("--{body}"), None),
            };
            let flag = spec
                .flags
                .iter()
                .find(|flag| flag.name == name)
                .ok_or_else(|| {
                    CliError::usage(format!(
                        "unknown flag {name} for {}; run openember-cli help",
                        spec.name
                    ))
                })?;
            if flag.kind.is_some() {
                let value = match inline {
                    Some(value) => value,
                    None => rest
                        .next()
                        .cloned()
                        .ok_or_else(|| CliError::usage(format!("{name} needs a value")))?,
                };
                check_value(flag, &value)?;
                repeated.entry(flag.name).or_default().push(value.clone());
                flags.insert(flag.name, value);
            } else {
                if inline.is_some() {
                    return Err(CliError::usage(format!(
                        "{name} is a switch and takes no value"
                    )));
                }
                flags.insert(flag.name, "true".to_owned());
            }
            continue;
        }

        let arg = spec.args.get(positional).ok_or_else(|| {
            CliError::usage(format!(
                "too many arguments for {}; run openember-cli help",
                spec.name
            ))
        })?;
        check_arg(arg, token)?;
        args.push(token.clone());
        if !arg.variadic {
            positional += 1;
        }
    }

    for (index, arg) in spec.args.iter().enumerate() {
        if arg.required && args.get(index).is_none() {
            return Err(CliError::usage(format!(
                "{} needs <{}>",
                spec.name, arg.name
            )));
        }
    }
    for flag in spec.flags {
        if flag.kind.is_some()
            && !flags.contains_key(flag.name)
            && let Some(default) = flag.default
        {
            flags.insert(flag.name, default.to_owned());
        }
    }

    Ok(Parsed {
        spec,
        args,
        flags,
        repeated,
    })
}

fn check_arg(arg: &openember_core::ArgSpec, value: &str) -> Result<(), CliError> {
    check(arg.kind, value, arg.name)
}

fn check_value(flag: &FlagSpec, value: &str) -> Result<(), CliError> {
    if let Some(kind) = flag.kind {
        check(kind, value, flag.name)?;
    }
    Ok(())
}

fn check(kind: ArgKind, value: &str, name: &str) -> Result<(), CliError> {
    let ok = match kind {
        ArgKind::Path | ArgKind::Text | ArgKind::Name => !value.is_empty(),
        ArgKind::UInt => value.parse::<u32>().is_ok(),
        ArgKind::Size => parse_size(value).is_some(),
        ArgKind::Range => parse_range(value).is_some(),
    };
    if ok {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "{name} has an invalid value {value:?}"
        )))
    }
}

/// Parses `WIDTHxHEIGHT`.
pub fn parse_size(value: &str) -> Option<(u32, u32)> {
    let (width, height) = value.split_once('x')?;
    let width: u32 = width.parse().ok()?;
    let height: u32 = height.parse().ok()?;
    (width > 0 && height > 0 && width <= 16_384 && height <= 16_384).then_some((width, height))
}

/// Parses an inclusive `START-END` frame range.
pub fn parse_range(value: &str) -> Option<(u32, u32)> {
    let (start, end) = value.split_once('-')?;
    let start: u32 = start.parse().ok()?;
    let end: u32 = end.parse().ok()?;
    (start >= 1 && end >= start && end <= 100_000).then_some((start, end))
}
