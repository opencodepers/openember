//! Embeds the short git commit of the source tree for the benchmark report.
//!
//! Set `OPENEMBER_COMMIT` to override it. When git is missing or the build
//! runs outside a checkout, the value is `unknown`; no commit is invented.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=OPENEMBER_COMMIT");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    let commit = std::env::var("OPENEMBER_COMMIT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            let output = Command::new("git")
                .args(["rev-parse", "--short=9", "HEAD"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let text = String::from_utf8(output.stdout).ok()?;
            let text = text.trim().to_owned();
            (!text.is_empty()).then_some(text)
        })
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=OPENEMBER_COMMIT={commit}");
}
