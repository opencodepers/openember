//! The v0.51.0 benchmark report: schema, JSON round trip and Markdown text.
//!
//! A case carries a number only when the suite measured one. A case that could
//! not run has `status = skipped`, no value and a reason sentence. The JSON and
//! Markdown files are written from the same report, so the two never disagree.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Short git commit the binary was built from, or `unknown`.
pub const BUILD_COMMIT: &str = env!("OPENEMBER_COMMIT");

/// Report schema name stored in every JSON file.
pub const BENCH_SCHEMA: &str = "openember-bench-report";
/// Report schema version.
pub const BENCH_REPORT_VERSION: u32 = 1;
/// Default JSON file name in the report folder.
pub const BENCH_JSON_FILE: &str = "bench-report.json";
/// Default Markdown file name in the report folder.
pub const BENCH_MD_FILE: &str = "bench-report.md";

/// Whether a case measured a number or was skipped.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseStatus {
    /// The case ran and its value is a measured number.
    Measured,
    /// The case did not run; `reason` says why and there is no value.
    Skipped,
}

impl CaseStatus {
    /// Stable lowercase name used in JSON, Markdown and the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Skipped => "skipped",
        }
    }
}

/// One measured or skipped benchmark case.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct BenchCase {
    /// Stable machine name, for example `sim_256_threads_4`.
    pub id: String,
    /// Short name shown to a person.
    pub name: String,
    /// `measured` or `skipped`.
    pub status: CaseStatus,
    /// What the value is, for example `ms/step` or `ms/frame`.
    pub metric: String,
    /// Unit of `value`, `min`, `median`, `max` and `runs`.
    pub unit: String,
    /// Median measured value, or `None` for a skipped case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Smallest run value, when the case took repeated runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Median run value (same as `value`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median: Option<f64>,
    /// Largest run value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Raw run values in the order the suite measured them.
    #[serde(default)]
    pub runs: Vec<f64>,
    /// Machine name the case ran on.
    pub machine: String,
    /// Why the case was skipped; empty for a measured case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What the case measured and with which settings.
    #[serde(default)]
    pub detail: String,
    /// Further measured numbers for one case, for example both sides of the
    /// sparse and dense comparison.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, f64>,
}

impl BenchCase {
    /// A case with repeated measured runs. `value` is the median.
    #[allow(clippy::too_many_arguments)]
    pub fn measured(
        id: impl Into<String>,
        name: impl Into<String>,
        metric: impl Into<String>,
        unit: impl Into<String>,
        machine: impl Into<String>,
        runs: Vec<f64>,
        detail: impl Into<String>,
    ) -> Self {
        let mut sorted = runs.clone();
        sorted.sort_by(f64::total_cmp);
        let median = if sorted.len() % 2 == 1 {
            sorted[sorted.len() / 2]
        } else {
            0.5 * (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2])
        };
        Self {
            id: id.into(),
            name: name.into(),
            status: CaseStatus::Measured,
            metric: metric.into(),
            unit: unit.into(),
            value: Some(median),
            min: sorted.first().copied(),
            median: Some(median),
            max: sorted.last().copied(),
            runs,
            machine: machine.into(),
            reason: None,
            detail: detail.into(),
            extra: BTreeMap::new(),
        }
    }

    /// A case that measured one number, such as an allocated byte count.
    pub fn measured_single(
        id: impl Into<String>,
        name: impl Into<String>,
        metric: impl Into<String>,
        unit: impl Into<String>,
        machine: impl Into<String>,
        value: f64,
        detail: impl Into<String>,
    ) -> Self {
        Self::measured(id, name, metric, unit, machine, vec![value], detail)
    }

    /// A case that did not run. It has no value and a non-empty reason.
    pub fn skipped(
        id: impl Into<String>,
        name: impl Into<String>,
        metric: impl Into<String>,
        unit: impl Into<String>,
        machine: impl Into<String>,
        reason: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: CaseStatus::Skipped,
            metric: metric.into(),
            unit: unit.into(),
            value: None,
            min: None,
            median: None,
            max: None,
            runs: Vec::new(),
            machine: machine.into(),
            reason: Some(reason.into()),
            detail: detail.into(),
            extra: BTreeMap::new(),
        }
    }

    /// Adds a secondary measured number to the case.
    pub fn with_extra(mut self, key: impl Into<String>, value: f64) -> Self {
        self.extra.insert(key.into(), value);
        self
    }

    /// Checks the rule that a number only appears with a measurement.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("a bench case needs an id".to_owned());
        }
        if self.machine.trim().is_empty() {
            return Err(format!("case {} needs a machine name", self.id));
        }
        match self.status {
            CaseStatus::Measured => {
                if self.runs.is_empty() {
                    return Err(format!("measured case {} has no runs", self.id));
                }
                for (label, value) in [
                    ("value", self.value),
                    ("min", self.min),
                    ("median", self.median),
                    ("max", self.max),
                ] {
                    match value {
                        Some(number) if number.is_finite() => {}
                        _ => {
                            return Err(format!("measured case {} has no finite {label}", self.id));
                        }
                    }
                }
                if self.runs.iter().any(|value| !value.is_finite()) {
                    return Err(format!("measured case {} has a non-finite run", self.id));
                }
                if self
                    .reason
                    .as_deref()
                    .is_some_and(|text| !text.trim().is_empty())
                {
                    return Err(format!(
                        "measured case {} must not carry a skip reason",
                        self.id
                    ));
                }
            }
            CaseStatus::Skipped => {
                if self.value.is_some()
                    || self.min.is_some()
                    || self.median.is_some()
                    || self.max.is_some()
                    || !self.runs.is_empty()
                {
                    return Err(format!("skipped case {} must not carry a number", self.id));
                }
                if !self
                    .reason
                    .as_deref()
                    .is_some_and(|text| !text.trim().is_empty())
                {
                    return Err(format!("skipped case {} needs a reason", self.id));
                }
            }
        }
        for (key, value) in &self.extra {
            if !value.is_finite() {
                return Err(format!("case {} has a non-finite extra {key}", self.id));
            }
        }
        Ok(())
    }
}

/// One complete benchmark report written by `openember bench`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct BenchReport {
    /// Always [`BENCH_SCHEMA`].
    pub schema: String,
    /// Always [`BENCH_REPORT_VERSION`].
    pub version: u32,
    /// UTC date and time the report was written, ISO 8601.
    pub date: String,
    /// OpenEmber version that ran the suite.
    pub app_version: String,
    /// Git commit the binary was built from, or `unknown`.
    pub commit: String,
    /// Machine name where the suite ran.
    pub machine: String,
    /// Operating system name and version.
    pub os: String,
    /// CPU architecture, for example `x86_64`.
    pub arch: String,
    /// CPU model reported by the system.
    pub cpu: String,
    /// Logical CPU threads available on the machine.
    pub threads: u32,
    /// GPU adapter name, when an adapter was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    /// GPU driver name and version, when an adapter was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    /// Every case in run order, measured or skipped.
    pub cases: Vec<BenchCase>,
}

impl BenchReport {
    /// Builds a report and checks that its schema and cases are valid.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        date: String,
        app_version: String,
        commit: String,
        machine: String,
        os: String,
        arch: String,
        cpu: String,
        threads: u32,
        gpu: Option<String>,
        driver: Option<String>,
        cases: Vec<BenchCase>,
    ) -> Result<Self, String> {
        let report = Self {
            schema: BENCH_SCHEMA.to_owned(),
            version: BENCH_REPORT_VERSION,
            date,
            app_version,
            commit,
            machine,
            os,
            arch,
            cpu,
            threads,
            gpu,
            driver,
            cases,
        };
        report.validate()?;
        Ok(report)
    }

    /// Checks the schema and every case.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != BENCH_SCHEMA {
            return Err(format!(
                "unexpected bench report schema {:?}, expected {BENCH_SCHEMA:?}",
                self.schema
            ));
        }
        if self.version != BENCH_REPORT_VERSION {
            return Err(format!(
                "unexpected bench report version {}, expected {BENCH_REPORT_VERSION}",
                self.version
            ));
        }
        if self.machine.trim().is_empty() {
            return Err("a bench report needs a machine name".to_owned());
        }
        if self.date.trim().is_empty() {
            return Err("a bench report needs a date".to_owned());
        }
        let mut seen = std::collections::BTreeSet::new();
        for case in &self.cases {
            case.validate()?;
            if !seen.insert(case.id.as_str()) {
                return Err(format!("duplicate bench case id {}", case.id));
            }
        }
        if self.cases.is_empty() {
            return Err("a bench report needs at least one case".to_owned());
        }
        Ok(())
    }

    /// Parses and validates a JSON report.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let report: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        report.validate()?;
        Ok(report)
    }

    /// Pretty JSON with a trailing newline.
    pub fn to_json(&self) -> Result<String, String> {
        self.validate()?;
        let mut text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        text.push('\n');
        Ok(text)
    }

    /// Markdown report for people. Every number comes from this report.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# OpenEmber benchmark report\n\n");
        out.push_str(&format!("- Version: {}\n", self.app_version));
        out.push_str(&format!("- Commit: {}\n", self.commit));
        out.push_str(&format!("- Date (UTC): {}\n", self.date));
        out.push_str(&format!("- Machine: {}\n", self.machine));
        out.push_str(&format!("- OS: {}\n", self.os));
        out.push_str(&format!("- Architecture: {}\n", self.arch));
        out.push_str(&format!("- CPU: {}\n", self.cpu));
        out.push_str(&format!("- Logical threads: {}\n", self.threads));
        out.push_str(&format!(
            "- GPU: {}\n",
            self.gpu.as_deref().unwrap_or("none found")
        ));
        out.push_str(&format!(
            "- Driver: {}\n\n",
            self.driver.as_deref().unwrap_or("none found")
        ));
        out.push_str("| Case | Status | Value | Machine | What it measured |\n");
        out.push_str("| --- | --- | ---: | --- | --- |\n");
        for case in &self.cases {
            let value = match case.status {
                CaseStatus::Measured => match (case.value, case.min, case.max) {
                    (Some(value), Some(min), Some(max)) => {
                        let base = format!("{value:.3} {}", case.unit);
                        if min != max {
                            format!("{base} ({min:.3}–{max:.3})")
                        } else {
                            base
                        }
                    }
                    _ => "—".to_owned(),
                },
                CaseStatus::Skipped => "skipped".to_owned(),
            };
            let detail = match case.status {
                CaseStatus::Measured => case.detail.clone(),
                CaseStatus::Skipped => {
                    let reason = case.reason.as_deref().unwrap_or("not run");
                    if case.detail.trim().is_empty() {
                        reason.to_owned()
                    } else {
                        format!("{reason} {}", case.detail)
                    }
                }
            };
            out.push_str(&format!(
                "| {} (`{}`) | {} | {} | {} | {} |\n",
                escape_md(&case.name),
                case.id,
                case.status.name(),
                value,
                escape_md(&case.machine),
                escape_md(detail.trim())
            ));
            for (key, number) in &case.extra {
                out.push_str(&format!(
                    "| ↳ {} | measured | {:.3} | {} | from the same run; the key names the unit |\n",
                    escape_md(key),
                    number,
                    escape_md(&case.machine)
                ));
            }
        }
        out.push_str(
            "\nSkipped cases have no value. A number appears only when this run measured it.\n",
        );
        out
    }

    /// Writes `bench-report.json` and `bench-report.md` into `dir`.
    pub fn write_to_dir(
        &self,
        dir: &Path,
    ) -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
        std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        let json_path = dir.join(BENCH_JSON_FILE);
        let md_path = dir.join(BENCH_MD_FILE);
        for path in [&json_path, &md_path] {
            if let Ok(meta) = std::fs::symlink_metadata(path)
                && meta.file_type().is_symlink()
            {
                return Err(format!(
                    "{}: refusing to write a report through a symbolic link",
                    path.display()
                ));
            }
        }
        std::fs::write(&json_path, self.to_json()?)
            .map_err(|error| format!("{}: {error}", json_path.display()))?;
        std::fs::write(&md_path, self.to_markdown())
            .map_err(|error| format!("{}: {error}", md_path.display()))?;
        Ok((json_path, md_path))
    }

    /// Reads a JSON report from a path.
    pub fn read_from(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::from_json(&text)
    }

    /// Number of measured cases.
    pub fn measured_count(&self) -> usize {
        self.cases
            .iter()
            .filter(|case| case.status == CaseStatus::Measured)
            .count()
    }

    /// Number of skipped cases.
    pub fn skipped_count(&self) -> usize {
        self.cases.len() - self.measured_count()
    }
}

fn escape_md(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// UTC time as `YYYY-MM-DDTHH:MM:SSZ`, without a date crate.
pub fn utc_now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    utc_from_unix(seconds)
}

/// Formats Unix seconds as an ISO 8601 UTC timestamp.
pub fn utc_from_unix(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60
    )
}

/// Days since 1970-01-01 to a Gregorian calendar date (Howard Hinnant's rule).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_report() -> BenchReport {
        BenchReport::new(
            "2026-12-27T22:00:00Z".to_owned(),
            "0.51.0".to_owned(),
            "abcdef1".to_owned(),
            "vm-test".to_owned(),
            "Ubuntu 24.04".to_owned(),
            "x86_64".to_owned(),
            "Test CPU 4 vCPU".to_owned(),
            4,
            None,
            None,
            vec![
                BenchCase::measured(
                    "sim_256_threads_4",
                    "256³ step, 4 threads",
                    "ms/step",
                    "ms",
                    "vm-test",
                    vec![2.0, 4.0, 3.0],
                    "fixed substeps",
                ),
                BenchCase::skipped(
                    "viewport_frame",
                    "Viewport frame time",
                    "ms/frame",
                    "ms",
                    "vm-test",
                    "no real GPU adapter",
                    "GPU timestamps need a hardware adapter",
                ),
            ],
        )
        .expect("a valid report")
    }

    #[test]
    fn the_report_schema_is_fixed() {
        let report = sample_report();
        assert_eq!(report.schema, "openember-bench-report");
        assert_eq!(report.version, 1);
        assert_eq!(report.cases.len(), 2);
        assert_eq!(report.measured_count(), 1);
        assert_eq!(report.skipped_count(), 1);
        let case = &report.cases[0];
        assert_eq!(case.value, Some(3.0));
        assert_eq!(case.min, Some(2.0));
        assert_eq!(case.max, Some(4.0));
        assert_eq!(case.runs, vec![2.0, 4.0, 3.0]);
    }

    #[test]
    fn json_round_trip_keeps_every_field() {
        let report = sample_report();
        let text = report.to_json().expect("json");
        let back = BenchReport::from_json(&text).expect("parsed");
        assert_eq!(report, back);
        assert!(text.contains("\"schema\": \"openember-bench-report\""));
        assert!(text.contains("\"status\": \"skipped\""));
    }

    #[test]
    fn json_and_markdown_are_written_from_one_report() {
        let dir = std::env::temp_dir().join(format!("openember-bench-test-{}", std::process::id()));
        let report = sample_report();
        let (json, md) = report.write_to_dir(&dir).expect("written");
        let back = BenchReport::read_from(&json).expect("read back");
        assert_eq!(back, report);
        let markdown = std::fs::read_to_string(&md).expect("markdown");
        assert!(markdown.contains("vm-test"));
        assert!(markdown.contains("3.000 ms"));
        assert!(markdown.contains("skipped"));
        assert!(markdown.contains("no real GPU adapter"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_skipped_case_cannot_carry_a_number() {
        let mut case = BenchCase::skipped("gpu", "GPU", "ms/frame", "ms", "vm", "no adapter", "");
        assert!(case.validate().is_ok());
        case.value = Some(1.0);
        assert!(case.validate().is_err());
    }

    #[test]
    fn a_skipped_case_needs_a_reason() {
        let mut case = BenchCase::skipped("gpu", "GPU", "ms/frame", "ms", "vm", "", "");
        assert!(case.validate().is_err());
        case.reason = Some("no real GPU adapter".to_owned());
        assert!(case.validate().is_ok());
    }

    #[test]
    fn a_measured_case_needs_a_finite_number() {
        let mut case = BenchCase::measured("x", "X", "ms/step", "ms", "vm", vec![1.0], "");
        assert!(case.validate().is_ok());
        case.value = Some(f64::NAN);
        assert!(case.validate().is_err());
    }

    #[test]
    fn a_wrong_schema_or_duplicate_id_is_rejected() {
        let mut report = sample_report();
        report.schema = "other".to_owned();
        assert!(report.validate().is_err());
        let mut report = sample_report();
        report.cases.push(report.cases[0].clone());
        assert!(report.validate().is_err());
    }

    #[test]
    fn the_date_formats_utc() {
        assert_eq!(utc_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_from_unix(1_798_400_000), "2026-12-27T19:33:20Z");
    }
}
