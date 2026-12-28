//! State of the Performance panel's Benchmark tab.
//!
//! The tab shows the last `bench-report.json` it loaded, or an empty state
//! before any run. The Run benchmark button starts the same suite as
//! `openember bench` on a worker thread and loads the report it writes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};

use openember_core::{BENCH_JSON_FILE, BenchReport};

/// Which page of the Performance window is shown.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum BenchTab {
    /// Live frame profile and steady-state table.
    #[default]
    Profile,
    /// The last benchmark report and the Run benchmark button.
    Benchmark,
}

/// Panel state for the benchmark report.
pub(crate) struct BenchState {
    /// Selected tab.
    pub tab: BenchTab,
    /// Last loaded or freshly measured report.
    pub report: Option<BenchReport>,
    /// Path of the report file this state reads and writes.
    pub report_path: PathBuf,
    /// Baseline report to compare against, when one is loaded.
    pub baseline: Option<BenchReport>,
    /// Editable baseline path shown in the Benchmark tab.
    pub baseline_text: String,
    /// Error from the last baseline load attempt, when one failed.
    pub baseline_error: Option<String>,
    /// One status sentence for the panel, when an action just happened.
    pub message: Option<String>,
    /// True while the worker thread runs the suite.
    pub running: bool,
    /// Result channel of the running worker, when one is running.
    receiver: Option<Receiver<Result<BenchReport, String>>>,
}

impl Default for BenchState {
    fn default() -> Self {
        Self::new()
    }
}

impl BenchState {
    /// New state that points at `bench-report.json` in the current folder.
    pub(crate) fn new() -> Self {
        let directory = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            tab: BenchTab::Profile,
            report: None,
            report_path: directory.join(BENCH_JSON_FILE),
            baseline: None,
            baseline_text: "bench-baseline.json".to_owned(),
            baseline_error: None,
            message: None,
            running: false,
            receiver: None,
        }
    }

    /// Points the state at another report file and loads it when it exists.
    pub(crate) fn load_from(&mut self, path: &Path) {
        self.report_path = path.to_path_buf();
        match BenchReport::read_from(path) {
            Ok(report) => {
                self.report = Some(report);
                self.message = None;
            }
            Err(error) => {
                self.report = None;
                self.message = Some(format!("Cannot read the last report: {error}"));
            }
        }
    }

    /// Loads the default report file when it exists and no report is set.
    pub(crate) fn load_last(&mut self) {
        if self.report.is_none()
            && let Ok(report) = BenchReport::read_from(&self.report_path)
        {
            self.report = Some(report);
            if self.baseline.is_none() {
                let beside = self.report_path.with_file_name("bench-baseline.json");
                if beside.is_file() {
                    self.load_baseline_from(&beside);
                }
            }
        }
    }

    /// Shows a report in a panel test or a capture.
    #[cfg(test)]
    pub(crate) fn set_report(&mut self, report: BenchReport) {
        self.report = Some(report);
    }

    /// Shows a baseline in a panel test or a capture.
    #[cfg(test)]
    pub(crate) fn set_baseline(&mut self, baseline: BenchReport) {
        self.baseline_text = format!("baseline {}", baseline.app_version);
        self.baseline = Some(baseline);
        self.baseline_error = None;
    }

    /// Reads a baseline report from `path`. Leaves the previous baseline in
    /// place when the file cannot be read, and shows the error in the tab.
    pub(crate) fn load_baseline_from(&mut self, path: &Path) {
        match BenchReport::read_from(path) {
            Ok(report) => {
                self.baseline_text = path.display().to_string();
                self.baseline = Some(report);
                self.baseline_error = None;
            }
            Err(error) => {
                self.baseline_error = Some(format!("Cannot read the baseline: {error}"));
            }
        }
    }

    /// Loads the path in the baseline field, so the button and the capture use
    /// the same code path.
    pub(crate) fn load_baseline(&mut self) {
        let path = PathBuf::from(self.baseline_text.trim());
        self.load_baseline_from(&path);
    }

    /// Clears the loaded baseline and the comparison column.
    pub(crate) fn clear_baseline(&mut self) {
        self.baseline = None;
        self.baseline_error = None;
    }

    /// The comparison of the current report against the loaded baseline, when
    /// both are present.
    pub(crate) fn comparison(&self) -> Option<openember_core::BenchComparison> {
        Some(self.report.as_ref()?.compare(self.baseline.as_ref()?))
    }

    /// Clears the report to show the empty state.
    pub(crate) fn clear(&mut self) {
        self.report = None;
        self.message = None;
    }

    /// Starts the full suite on a worker thread. Does nothing when one runs.
    pub(crate) fn start(&mut self, ctx: &egui::Context) {
        if self.running {
            return;
        }
        let directory = self
            .report_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        self.running = true;
        self.message = Some("Running benchmark…".to_owned());
        let (sender, receiver) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = openember_cli::run_default(&directory).map_err(|error| error.message);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
        self.receiver = Some(receiver);
    }

    /// Checks the worker thread for a finished report. Call once per frame.
    pub(crate) fn poll(&mut self) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(report)) => {
                let measured = report.measured_count();
                let skipped = report.skipped_count();
                self.report = Some(report);
                self.running = false;
                self.receiver = None;
                self.message = Some(format!(
                    "Benchmark complete: {measured} measured, {skipped} skipped"
                ));
            }
            Ok(Err(message)) => {
                self.running = false;
                self.receiver = None;
                self.message = Some(format!("Benchmark failed: {message}"));
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.running = false;
                self.receiver = None;
                self.message = Some("Benchmark failed: the worker stopped".to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_core::BenchCase;

    fn report() -> BenchReport {
        BenchReport::new(
            "2026-12-27T22:00:00Z".to_owned(),
            "0.51.0".to_owned(),
            "abc123".to_owned(),
            "vm".to_owned(),
            "Ubuntu 24.04".to_owned(),
            "x86_64".to_owned(),
            "Test CPU".to_owned(),
            4,
            None,
            None,
            vec![BenchCase::measured(
                "sim_256_threads_4",
                "256³ step",
                "ms/step",
                "ms",
                "vm",
                vec![2.0],
                "detail",
            )],
        )
        .expect("report")
    }

    #[test]
    fn the_initial_state_is_empty_and_not_running() {
        let state = BenchState::new();
        assert_eq!(state.tab, BenchTab::Profile);
        assert!(state.report.is_none());
        assert!(!state.running);
        assert!(state.message.is_none());
    }

    #[test]
    fn a_report_is_loaded_and_cleared() {
        let mut state = BenchState::new();
        state.set_report(report());
        assert_eq!(
            state.report.as_ref().map(BenchReport::measured_count),
            Some(1)
        );
        state.clear();
        assert!(state.report.is_none());
    }

    #[test]
    fn a_baseline_loads_and_compares_against_the_report() {
        let mut state = BenchState::new();
        state.set_report(report());
        assert!(state.comparison().is_none(), "no baseline yet");
        let dir =
            std::env::temp_dir().join(format!("openember-bench-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut baseline = report();
        baseline.cases[0].value = Some(4.0);
        baseline.cases[0].median = Some(4.0);
        baseline.cases[0].min = Some(4.0);
        baseline.cases[0].max = Some(4.0);
        baseline.cases[0].runs = vec![4.0];
        let (path, _) = baseline.write_to_dir(&dir).expect("baseline written");
        state.load_baseline_from(&path);
        assert!(state.baseline.is_some());
        assert!(state.baseline_error.is_none());
        let compare = state.comparison().expect("comparison");
        assert!(compare.passed);
        assert_eq!(
            compare.cases[0].status,
            openember_core::CompareStatus::Faster
        );
        assert!((compare.cases[0].delta_percent.unwrap() + 50.0).abs() < 1.0e-9);
        state.clear_baseline();
        assert!(state.baseline.is_none());
        assert!(state.comparison().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_baseline_keeps_the_previous_one_and_shows_the_error() {
        let mut state = BenchState::new();
        state.set_report(report());
        state.set_baseline(report());
        let missing = std::env::temp_dir().join("openember-no-such-bench-baseline.json");
        state.load_baseline_from(&missing);
        assert!(state.baseline.is_some(), "previous baseline stays loaded");
        assert!(
            state
                .baseline_error
                .as_deref()
                .is_some_and(|text| text.contains("Cannot read the baseline"))
        );
    }

    #[test]
    fn a_missing_or_broken_file_loads_as_an_error_message() {
        let mut state = BenchState::new();
        let missing = std::env::temp_dir().join("openember-no-such-bench-report.json");
        state.load_from(&missing);
        assert!(state.report.is_none());
        assert!(
            state
                .message
                .as_deref()
                .is_some_and(|text| text.contains("Cannot read"))
        );
    }
}
