//! The v0.51.0 `bench` command: report files, schema, flags and the
//! skip-with-a-reason path.

use std::path::{Path, PathBuf};
use std::process::Command;

use openember_core::{BENCH_JSON_FILE, BENCH_MD_FILE, BenchReport, CaseStatus};
use serde_json::Value;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "openember-bench-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp folder");
    dir
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_openember-cli"))
        .args(args)
        .output()
        .expect("run openember-cli")
}

fn parse_json(output: &std::process::Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("bad JSON ({error}): {text}"))
}

fn assert_case_rule(case: &Value) {
    assert!(
        case["machine"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    match case["status"].as_str().expect("status") {
        "measured" => {
            assert!(
                case["value"].as_f64().is_some_and(f64::is_finite),
                "measured case has no finite value: {case}"
            );
            assert!(case.get("reason").is_none());
        }
        "skipped" => {
            assert!(
                case.get("value").is_none(),
                "skipped case must have no value: {case}"
            );
            assert!(
                case["reason"].as_str().is_some_and(|text| !text.is_empty()),
                "skipped case needs a reason: {case}"
            );
        }
        other => panic!("unknown status {other:?}"),
    }
}

#[test]
fn bench_writes_json_and_markdown_with_the_report_schema() {
    let dir = temp_dir("vdb");
    let out = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "bench failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let value = parse_json(&out);
    assert_eq!(value["command"], "bench");
    assert_eq!(value["ok"], true);
    assert_eq!(value["schema"], openember_core::BENCH_SCHEMA);
    assert_eq!(value["version"], 1);
    assert_eq!(value["cases"].as_array().map(Vec::len), Some(2));
    for key in [
        "date",
        "app_version",
        "commit",
        "machine",
        "os",
        "arch",
        "cpu",
    ] {
        assert!(
            value[key].as_str().is_some_and(|text| !text.is_empty()),
            "report lacks {key}"
        );
    }
    assert!(value["threads"].as_u64().is_some_and(|count| count >= 1));
    let cases = value["cases"].as_array().unwrap();
    let ids: Vec<&str> = cases
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["vdb_sequence_write", "vdb_sequence_read"]);
    for case in cases {
        assert_case_rule(case);
        assert_eq!(case["status"], "measured", "{case}");
    }

    let json_path = dir.join(BENCH_JSON_FILE);
    let md_path = dir.join(BENCH_MD_FILE);
    assert!(json_path.exists(), "bench-report.json was not written");
    assert!(md_path.exists(), "bench-report.md was not written");
    let report = BenchReport::read_from(&json_path).expect("the written report parses");
    assert_eq!(report.measured_count(), 2);
    assert_eq!(report.skipped_count(), 0);
    let markdown = std::fs::read_to_string(&md_path).unwrap();
    assert!(markdown.contains("OpenEmber benchmark report"));
    assert!(markdown.contains(&report.machine));
    assert!(markdown.contains("vdb_sequence_write"));
}

#[test]
fn bench_records_a_skipped_case_with_a_reason_and_no_number() {
    let dir = temp_dir("viewport");
    let out = run(&[
        "bench",
        "--only",
        "viewport",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "bench failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let value = parse_json(&out);
    assert_eq!(value["cases"].as_array().map(Vec::len), Some(1));
    let case = &value["cases"][0];
    assert_eq!(case["id"], "viewport_frame");
    assert_case_rule(case);
    let report = BenchReport::read_from(&dir.join(BENCH_JSON_FILE)).expect("report");
    if let CaseStatus::Skipped = report.cases[0].status {
        assert!(
            report.cases[0]
                .reason
                .as_deref()
                .is_some_and(|r| !r.is_empty())
        );
        let markdown = std::fs::read_to_string(dir.join(BENCH_MD_FILE)).unwrap();
        assert!(markdown.contains("skipped"));
    }
}

#[test]
fn bench_rejects_bad_flags_with_a_usage_error() {
    for (args, needle) in [
        (
            vec!["bench", "--only", "nope", "--runs", "1", "--steps", "1"],
            "sim256",
        ),
        (
            vec!["bench", "--only", "vdb", "--runs", "0", "--steps", "1"],
            "--runs",
        ),
        (
            vec!["bench", "--only", "vdb", "--runs", "1", "--steps", "0"],
            "--steps",
        ),
    ] {
        let out = run(&args);
        assert!(!out.status.success(), "{args:?} should fail");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(text.contains(needle), "{args:?} output: {text}");
    }
}

#[test]
fn bench_compare_passes_faster_cases_and_exits_nonzero_on_regression() {
    let dir = temp_dir("compare");
    let base_out = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--json",
    ]);
    assert!(base_out.status.success(), "baseline bench");
    let current = BenchReport::read_from(&dir.join(BENCH_JSON_FILE)).expect("baseline report");
    // A baseline 0.0001 ms case makes the measured run look slower by far more
    // than the documented 10% threshold.
    let mut slow = current.clone();
    for case in &mut slow.cases {
        case.value = Some(0.0001);
        case.median = Some(0.0001);
        case.min = Some(0.0001);
        case.max = Some(0.0001);
        case.runs = vec![0.0001];
    }
    let slow_dir = dir.join("slow");
    slow.write_to_dir(&slow_dir).expect("slow baseline");
    let slow_path = slow_dir.join(BENCH_JSON_FILE);
    let failing = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--compare",
        slow_path.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        failing.status.code(),
        Some(1),
        "a regression past the threshold must exit non-zero"
    );
    let value = parse_json(&failing);
    assert_eq!(value["compare"]["passed"], false);
    assert_eq!(value["compare"]["threshold_percent"], 10.0);
    let regressions = value["compare"]["regressions"].as_u64().unwrap();
    assert_eq!(regressions, 2);
    for entry in value["compare"]["cases"].as_array().unwrap() {
        assert_eq!(entry["status"], "slower", "{entry}");
        assert!(entry["delta_percent"].as_f64().unwrap() > 10.0);
        assert_eq!(entry["regressed"], true);
    }
    // The human text carries the same pass or fail line as the panel.
    let text = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--compare",
        slow_path.to_str().unwrap(),
    ]);
    assert_eq!(text.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert!(stdout.contains("FAIL:"), "{stdout}");
    assert!(stdout.contains("REGRESSION"), "{stdout}");

    let mut fast = current.clone();
    for case in &mut fast.cases {
        case.value = Some(1.0e9);
        case.median = Some(1.0e9);
        case.min = Some(1.0e9);
        case.max = Some(1.0e9);
        case.runs = vec![1.0e9];
    }
    let fast_dir = dir.join("fast");
    fast.write_to_dir(&fast_dir).expect("fast baseline");
    let passing = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--compare",
        fast_dir.join(BENCH_JSON_FILE).to_str().unwrap(),
        "--json",
    ]);
    assert!(passing.status.success(), "a faster run passes");
    let value = parse_json(&passing);
    assert_eq!(value["compare"]["passed"], true);
    assert_eq!(value["compare"]["regressions"], 0);
    for entry in value["compare"]["cases"].as_array().unwrap() {
        assert_eq!(entry["status"], "faster", "{entry}");
        assert!(entry["delta_percent"].as_f64().unwrap() < 0.0);
    }
    // Comparing against the same path the run overwrites still reads the old
    // report first.
    let same_dir = dir.join("same");
    fast.write_to_dir(&same_dir).expect("same folder baseline");
    let same = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        same_dir.to_str().unwrap(),
        "--compare",
        same_dir.join(BENCH_JSON_FILE).to_str().unwrap(),
        "--json",
    ]);
    assert!(same.status.success());
    let value = parse_json(&same);
    assert_eq!(value["compare"]["passed"], true);
    assert_eq!(value["compare"]["cases"][0]["status"], "faster");
}

#[test]
fn bench_compare_skips_a_case_when_either_report_skips_it() {
    let dir = temp_dir("compare-skip");
    let out = run(&[
        "bench",
        "--only",
        "viewport",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--json",
    ]);
    assert!(out.status.success());
    let current = BenchReport::read_from(&dir.join(BENCH_JSON_FILE)).expect("report");
    let mut baseline = current.clone();
    baseline.cases = vec![openember_core::BenchCase::skipped(
        "viewport_frame",
        "Viewport frame time",
        "ms/frame",
        "ms",
        &current.machine,
        "no real GPU adapter",
        "GPU timestamps need a hardware adapter",
    )];
    baseline.write_to_dir(&dir.join("base")).expect("baseline");
    let compared = run(&[
        "bench",
        "--only",
        "viewport",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--compare",
        dir.join("base").join(BENCH_JSON_FILE).to_str().unwrap(),
        "--json",
    ]);
    assert!(compared.status.success(), "a skipped case does not fail");
    let value = parse_json(&compared);
    let entry = &value["compare"]["cases"][0];
    assert_eq!(entry["status"], "skipped");
    assert!(entry.get("delta_percent").is_none());
    assert!(
        entry["reason"]
            .as_str()
            .is_some_and(|text| text.contains("skipped"))
    );
    assert_eq!(value["compare"]["passed"], true);
}

#[test]
fn bench_compare_rejects_a_missing_baseline() {
    let dir = temp_dir("compare-missing");
    let out = run(&[
        "bench",
        "--only",
        "vdb",
        "--runs",
        "1",
        "--steps",
        "1",
        "--out-dir",
        dir.to_str().unwrap(),
        "--compare",
        "nope.json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("nope.json"), "{text}");
}

#[test]
fn the_report_folder_is_usable_from_a_path() {
    let dir = temp_dir("path");
    assert!(Path::new(&dir).is_dir());
    let _ = std::fs::remove_dir_all(&dir);
}
