//! Frame profiler: per-pass timings, a ring buffer, capture aggregates and
//! the JSON report shared by the app, the CLI and MCP.
//!
//! The profiler stores one [`FrameRecord`] per frame. The ring buffer always
//! keeps the last [`PROFILE_RING`] frames for the live panels; a capture keeps
//! every frame since it started. Aggregates are computed over a capture, or
//! over the ring when no capture has frames. The steady-state aggregate skips
//! the first [`PROFILE_WARMUP_SKIP`] frames of the capture, the warm-up.

use std::collections::{BTreeMap, VecDeque};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use serde::{Deserialize, Serialize};

/// Version of the exported JSON report.
pub const PROFILE_SCHEMA_VERSION: u32 = 1;
/// Frames the live ring keeps.
pub const PROFILE_RING: usize = 240;
/// Frames a sparkline shows.
pub const PROFILE_SPARKLINE: usize = 120;
/// Frames the steady-state aggregate skips at the start of a capture.
pub const PROFILE_WARMUP_SKIP: usize = 30;
/// Frames the default capture keeps, so one capture cannot grow without end.
pub const PROFILE_CAPTURE_CAP: usize = 10_000;

/// One timed pass of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfilePass {
    /// Semi-Lagrangian advection of velocity and scalars.
    Advection,
    /// Buoyancy, gravity, wind, turbulence, sub-grid and graph force passes.
    BuoyancyForces,
    /// Curl and vorticity confinement.
    Vorticity,
    /// Multigrid pressure projection (solve and velocity correction).
    PressureProjection,
    /// Density outflow and dissipation.
    Density,
    /// Combustion, temperature cooling and velocity damping.
    TemperatureCombustion,
    /// Self-shadow render pass and its blur chain.
    SelfShadow,
    /// Particle depth and sprite render passes.
    Particles,
    /// Volume raymarch, accumulation, bloom and tone map.
    VolumeRaymarch,
    /// UI draw and egui submission.
    UiDraw,
}

impl ProfilePass {
    /// Every pass in table order.
    pub const ALL: [ProfilePass; 10] = [
        Self::Advection,
        Self::BuoyancyForces,
        Self::Vorticity,
        Self::PressureProjection,
        Self::Density,
        Self::TemperatureCombustion,
        Self::SelfShadow,
        Self::Particles,
        Self::VolumeRaymarch,
        Self::UiDraw,
    ];
    /// Number of passes.
    pub const COUNT: usize = 10;

    /// Stable JSON key of the pass.
    pub fn key(self) -> &'static str {
        match self {
            Self::Advection => "advection",
            Self::BuoyancyForces => "buoyancy_forces",
            Self::Vorticity => "vorticity",
            Self::PressureProjection => "pressure_projection",
            Self::Density => "density",
            Self::TemperatureCombustion => "temperature_combustion",
            Self::SelfShadow => "self_shadow",
            Self::Particles => "particles",
            Self::VolumeRaymarch => "volume_raymarch",
            Self::UiDraw => "ui_draw",
        }
    }

    /// Human label for the Performance panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::Advection => "Advection",
            Self::BuoyancyForces => "Buoyancy / forces",
            Self::Vorticity => "Vorticity",
            Self::PressureProjection => "Pressure projection",
            Self::Density => "Density",
            Self::TemperatureCombustion => "Temperature / combustion",
            Self::SelfShadow => "Self-shadow",
            Self::Particles => "Particles",
            Self::VolumeRaymarch => "Volume raymarch",
            Self::UiDraw => "UI draw",
        }
    }

    /// One line on what the pass covers, for tooltips and docs.
    pub fn description(self) -> &'static str {
        match self {
            Self::Advection => {
                "Backtrace and interpolation of velocity, density, temperature and fuel."
            }
            Self::BuoyancyForces => {
                "Buoyancy, gravity, wind, turbulence, sub-grid and graph forces."
            }
            Self::Vorticity => "Curl, vorticity confinement and extra confinement.",
            Self::PressureProjection => {
                "Divergence, multigrid pressure solve and velocity correction."
            }
            Self::Density => "Open-top density outflow and density dissipation.",
            Self::TemperatureCombustion => "Fuel burn, temperature cooling and velocity damping.",
            Self::SelfShadow => "Self-shadow depth and its blur chain.",
            Self::Particles => "Particle depth and sprite draws.",
            Self::VolumeRaymarch => "Volume raymarch, accumulation, bloom and tone map.",
            Self::UiDraw => "egui layout, tessellation and UI draw submission.",
        }
    }

    /// Index into a fixed pass array.
    #[inline]
    pub fn index(self) -> usize {
        match self {
            Self::Advection => 0,
            Self::BuoyancyForces => 1,
            Self::Vorticity => 2,
            Self::PressureProjection => 3,
            Self::Density => 4,
            Self::TemperatureCombustion => 5,
            Self::SelfShadow => 6,
            Self::Particles => 7,
            Self::VolumeRaymarch => 8,
            Self::UiDraw => 9,
        }
    }
}

/// Timing of one frame, in milliseconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FrameRecord {
    /// Simulation frame index.
    pub frame: u64,
    /// Per-pass milliseconds, one entry for every [`ProfilePass`].
    pub passes: BTreeMap<String, f32>,
    /// Total time spent in the solver for this frame.
    pub total_sim_ms: f32,
    /// Total time spent in the renderer and UI for this frame.
    pub total_render_ms: f32,
    /// Grid dimensions.
    pub grid: [u32; 3],
    /// Worker threads the solver used.
    pub threads: u32,
    /// Solver device name.
    pub device: String,
    /// Substeps the solver ran this frame.
    pub substeps: u32,
    /// Pressure V-cycles run this frame, summed over substeps.
    pub pressure_cycles: u32,
    /// Largest divergence left after the last pressure cycle, when the
    /// convergence control measured it. Zero when no residual was measured.
    pub pressure_residual: f32,
}

impl FrameRecord {
    /// A zeroed record with every pass present.
    pub fn new(
        frame: u64,
        grid: [u32; 3],
        threads: u32,
        device: impl Into<String>,
        substeps: u32,
    ) -> Self {
        let mut passes = BTreeMap::new();
        for pass in ProfilePass::ALL {
            passes.insert(pass.key().to_string(), 0.0);
        }
        Self {
            frame,
            passes,
            total_sim_ms: 0.0,
            total_render_ms: 0.0,
            grid,
            threads,
            device: device.into(),
            substeps,
            pressure_cycles: 0,
            pressure_residual: 0.0,
        }
    }

    /// Sets one pass time.
    pub fn set(&mut self, pass: ProfilePass, ms: f32) {
        self.passes.insert(pass.key().to_string(), ms.max(0.0));
    }

    /// Adds to one pass time.
    pub fn add(&mut self, pass: ProfilePass, ms: f32) {
        let value = self.pass_ms(pass) + ms.max(0.0);
        self.set(pass, value);
    }

    /// One pass time.
    pub fn pass_ms(&self, pass: ProfilePass) -> f32 {
        self.passes.get(pass.key()).copied().unwrap_or(0.0)
    }

    /// Total frame time: simulation plus render and UI.
    pub fn total_ms(&self) -> f32 {
        self.total_sim_ms + self.total_render_ms
    }
}

/// Min, median, mean, p95 and max of one series in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TimingSummary {
    /// Smallest value.
    pub min_ms: f32,
    /// Median value.
    pub median_ms: f32,
    /// Arithmetic mean.
    pub mean_ms: f32,
    /// 95th percentile.
    pub p95_ms: f32,
    /// Largest value.
    pub max_ms: f32,
    /// True when `median_ms` is above the frame budget.
    pub over_budget: bool,
}

impl TimingSummary {
    fn of(values: &[f32], budget_ms: f32) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let mut sorted = values.to_vec();
        sorted.sort_by(f32::total_cmp);
        let n = sorted.len();
        let mean = sorted.iter().sum::<f32>() / n as f32;
        let median = if n % 2 == 1 {
            sorted[n / 2]
        } else {
            0.5 * (sorted[n / 2 - 1] + sorted[n / 2])
        };
        // Nearest-rank p95: the smallest value with at least 95% below it.
        let rank = ((0.95 * n as f64).ceil() as usize).saturating_sub(1);
        let p95 = sorted[rank.min(n - 1)];
        Self {
            min_ms: sorted[0],
            median_ms: median,
            mean_ms: mean,
            p95_ms: p95,
            max_ms: sorted[n - 1],
            over_budget: median > budget_ms,
        }
    }
}

/// Aggregates over a set of frames.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileAggregate {
    /// Frames the aggregate covers.
    pub frames: usize,
    /// Budget in milliseconds the over-budget flags compare against.
    pub budget_ms: f32,
    /// Overall frame time (simulation plus render and UI).
    pub total: TimingSummary,
    /// Simulation total.
    pub sim: TimingSummary,
    /// Render and UI total.
    pub render: TimingSummary,
    /// Per-pass summaries keyed by pass.
    pub passes: BTreeMap<String, TimingSummary>,
    /// Pass keys whose median is above the frame budget, in table order.
    pub over_budget_passes: Vec<String>,
}

/// All-frame and steady-state aggregates of a capture.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfileAggregates {
    /// Every frame of the capture.
    pub all: Option<ProfileAggregate>,
    /// Capture after the first [`PROFILE_WARMUP_SKIP`] warm-up frames.
    pub steady: Option<ProfileAggregate>,
    /// Frames the steady-state aggregate skipped.
    pub warmup_skip: usize,
}

/// Aggregates over `records`, skipping the first `skip` frames.
pub fn aggregate_frames(
    records: &[FrameRecord],
    budget_ms: f32,
    skip: usize,
) -> Option<ProfileAggregate> {
    let steady: Vec<&FrameRecord> = records.iter().skip(skip).collect();
    if steady.is_empty() {
        return None;
    }
    let totals: Vec<f32> = steady.iter().map(|record| record.total_ms()).collect();
    let sims: Vec<f32> = steady.iter().map(|record| record.total_sim_ms).collect();
    let renders: Vec<f32> = steady.iter().map(|record| record.total_render_ms).collect();
    let mut passes = BTreeMap::new();
    let mut over_budget_passes = Vec::new();
    for pass in ProfilePass::ALL {
        let values: Vec<f32> = steady.iter().map(|record| record.pass_ms(pass)).collect();
        let summary = TimingSummary::of(&values, budget_ms);
        if summary.over_budget {
            over_budget_passes.push(pass.key().to_string());
        }
        passes.insert(pass.key().to_string(), summary);
    }
    Some(ProfileAggregate {
        frames: steady.len(),
        budget_ms,
        total: TimingSummary::of(&totals, budget_ms),
        sim: TimingSummary::of(&sims, budget_ms),
        render: TimingSummary::of(&renders, budget_ms),
        passes,
        over_budget_passes,
    })
}

/// The exported JSON report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileReport {
    /// Schema version; see `docs/PROFILER.md`.
    pub schema_version: u32,
    /// Frame budget in milliseconds.
    pub budget_ms: f32,
    /// Frames the steady-state aggregate skips.
    pub warmup_skip: usize,
    /// Grid dimensions of the capture.
    pub grid: [u32; 3],
    /// Worker threads the solver used.
    pub threads: u32,
    /// Solver device name.
    pub device: String,
    /// Substeps of the last captured frame.
    pub substeps: u32,
    /// Captured frames in order.
    pub frames: Vec<FrameRecord>,
    /// All-frame and steady-state aggregates.
    pub aggregates: ProfileAggregates,
    /// Pressure warm-start setting the capture ran with.
    pub pressure_warm_start: bool,
    /// Pressure convergence tolerance in grid divergence units; zero when
    /// the fixed-sweep control ran.
    pub pressure_tolerance: f32,
    /// Maximum pressure V-cycles per projection.
    pub pressure_max_cycles: u32,
}

impl ProfileReport {
    /// Parses a report back from JSON.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Pretty JSON with a trailing newline, so the export diffs well.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("profile report serializes");
        text.push('\n');
        text
    }

    /// The steady-state aggregate when it has frames, otherwise all frames.
    pub fn display_aggregate(&self) -> Option<&ProfileAggregate> {
        self.aggregates
            .steady
            .as_ref()
            .or(self.aggregates.all.as_ref())
    }
}

/// The profiler state: ring buffer, active capture and budget.
#[derive(Clone, Debug)]
pub struct Profiler {
    budget_ms: f32,
    warmup_skip: usize,
    ring: VecDeque<FrameRecord>,
    capture: Vec<FrameRecord>,
    capturing: bool,
    pressure_warm_start: bool,
    pressure_tolerance: f32,
    pressure_max_cycles: u32,
}

impl Default for Profiler {
    fn default() -> Self {
        Self::new()
    }
}

impl Profiler {
    /// A profiler with a 16 ms frame budget and no capture.
    pub fn new() -> Self {
        Self {
            budget_ms: 16.0,
            warmup_skip: PROFILE_WARMUP_SKIP,
            ring: VecDeque::with_capacity(PROFILE_RING),
            capture: Vec::new(),
            capturing: false,
            pressure_warm_start: false,
            pressure_tolerance: 0.0,
            pressure_max_cycles: 1,
        }
    }

    /// The frame budget in milliseconds.
    pub fn budget_ms(&self) -> f32 {
        self.budget_ms
    }

    /// Sets the frame budget in milliseconds.
    pub fn set_budget_ms(&mut self, ms: f32) {
        if ms.is_finite() && ms > 0.0 {
            self.budget_ms = ms.clamp(0.1, 100_000.0);
        }
    }

    /// Frames the steady-state aggregate skips.
    pub fn warmup_skip(&self) -> usize {
        self.warmup_skip
    }

    /// Sets the warm-up skip.
    pub fn set_warmup_skip(&mut self, skip: usize) {
        self.warmup_skip = skip;
    }

    /// True while a capture is running.
    pub fn is_capturing(&self) -> bool {
        self.capturing
    }

    /// Starts a capture, dropping the previous one.
    pub fn start_capture(&mut self) {
        self.capture.clear();
        self.capturing = true;
    }

    /// Stops a capture; its frames stay available for aggregates and export.
    pub fn stop_capture(&mut self) {
        self.capturing = false;
    }

    /// Toggles capture and returns the new state.
    pub fn toggle_capture(&mut self) -> bool {
        if self.capturing {
            self.stop_capture();
        } else {
            self.start_capture();
        }
        self.capturing
    }

    /// Drops captured frames.
    pub fn clear_capture(&mut self) {
        self.capture.clear();
    }

    /// Records the pressure settings a capture ran with.
    pub fn set_pressure_settings(&mut self, warm_start: bool, tolerance: f32, max_cycles: u32) {
        self.pressure_warm_start = warm_start;
        self.pressure_tolerance = tolerance;
        self.pressure_max_cycles = max_cycles;
    }

    /// Pressure settings recorded with the report.
    pub fn pressure_settings(&self) -> (bool, f32, u32) {
        (
            self.pressure_warm_start,
            self.pressure_tolerance,
            self.pressure_max_cycles,
        )
    }

    /// Adds one frame to the ring, and to the capture when one is running.
    pub fn push_frame(&mut self, record: FrameRecord) {
        if self.ring.len() == PROFILE_RING {
            self.ring.pop_front();
        }
        self.ring.push_back(record.clone());
        if self.capturing && self.capture.len() < PROFILE_CAPTURE_CAP {
            self.capture.push(record);
        }
    }

    /// Frames kept in the ring.
    pub fn ring_len(&self) -> usize {
        self.ring.len()
    }

    /// The last frame, if any.
    pub fn last(&self) -> Option<&FrameRecord> {
        self.ring.back()
    }

    /// The ring frames, oldest first.
    pub fn ring(&self) -> Vec<FrameRecord> {
        self.ring.iter().cloned().collect()
    }

    /// Captured frames, oldest first; empty when no capture has frames.
    pub fn captured(&self) -> &[FrameRecord] {
        &self.capture
    }

    /// The frames the aggregates use: the capture when it has frames,
    /// otherwise the ring.
    pub fn records(&self) -> Vec<FrameRecord> {
        if self.capture.is_empty() {
            self.ring()
        } else {
            self.capture.clone()
        }
    }

    /// Last [`PROFILE_SPARKLINE`] values of one pass from the ring.
    pub fn sparkline(&self, pass: ProfilePass) -> Vec<f32> {
        let skip = self.ring.len().saturating_sub(PROFILE_SPARKLINE);
        self.ring
            .iter()
            .skip(skip)
            .map(|record| record.pass_ms(pass))
            .collect()
    }

    /// Last [`PROFILE_SPARKLINE`] total frame times from the ring.
    pub fn sparkline_total(&self) -> Vec<f32> {
        let skip = self.ring.len().saturating_sub(PROFILE_SPARKLINE);
        self.ring
            .iter()
            .skip(skip)
            .map(FrameRecord::total_ms)
            .collect()
    }

    /// Aggregates of the capture, or of the ring when the capture is empty.
    pub fn aggregates(&self) -> ProfileAggregates {
        let records = self.records();
        let skip = self.warmup_skip;
        ProfileAggregates {
            all: aggregate_frames(&records, self.budget_ms, 0),
            steady: aggregate_frames(&records, self.budget_ms, skip),
            warmup_skip: skip,
        }
    }

    /// Builds the JSON report.
    pub fn report(&self) -> ProfileReport {
        let frames = self.records();
        let aggregates = self.aggregates();
        let last = frames.last();
        ProfileReport {
            schema_version: PROFILE_SCHEMA_VERSION,
            budget_ms: self.budget_ms,
            warmup_skip: self.warmup_skip,
            grid: last.map(|record| record.grid).unwrap_or([0; 3]),
            threads: last.map(|record| record.threads).unwrap_or(0),
            device: last
                .map(|record| record.device.clone())
                .unwrap_or_else(|| "none".to_string()),
            substeps: last.map(|record| record.substeps).unwrap_or(0),
            frames,
            aggregates,
            pressure_warm_start: self.pressure_warm_start,
            pressure_tolerance: self.pressure_tolerance,
            pressure_max_cycles: self.pressure_max_cycles,
        }
    }

    /// Builds and serializes the report.
    pub fn export_json(&self) -> String {
        self.report().to_json()
    }
}

/// A lightweight stopwatch that adds one pass into an array of pass times.
#[derive(Clone, Copy, Debug, Default)]
pub struct PassTimes {
    /// Milliseconds per pass, indexed by [`ProfilePass::index`].
    pub ms: [f32; ProfilePass::COUNT],
}

impl PassTimes {
    /// Adds `elapsed_ms` to one pass.
    #[inline]
    pub fn add(&mut self, pass: ProfilePass, elapsed_ms: f32) {
        self.ms[pass.index()] += elapsed_ms.max(0.0);
    }

    /// Clears every pass.
    pub fn reset(&mut self) {
        self.ms = [0.0; ProfilePass::COUNT];
    }

    /// One pass time.
    pub fn get(&self, pass: ProfilePass) -> f32 {
        self.ms[pass.index()]
    }

    /// Copies the times into a frame record.
    pub fn write_into(&self, record: &mut FrameRecord) {
        for pass in ProfilePass::ALL {
            record.set(pass, self.get(pass));
        }
    }
}

/// Starts a stopwatch for one pass measurement.
/// A monotonic timestamp for pass timing.
///
/// `wasm32-unknown-unknown` has no clock import, so there `now()` is a zero
/// cost placeholder and every pass time is `0.0`; the web build does not use
/// the profiler.
#[derive(Clone, Copy)]
pub struct Stamp {
    #[cfg(not(target_arch = "wasm32"))]
    instant: Instant,
}

/// Captures the current instant for a pass timer.
#[inline]
pub fn now() -> Stamp {
    Stamp {
        #[cfg(not(target_arch = "wasm32"))]
        instant: Instant::now(),
    }
}

/// Milliseconds since `started`.
#[inline]
pub fn elapsed_ms(started: Stamp) -> f32 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        started.instant.elapsed().as_secs_f32() * 1000.0
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = started;
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(frame: u64, advection: f32, total: f32) -> FrameRecord {
        let mut record = FrameRecord::new(frame, [64, 64, 64], 4, "CPU reference solver", 1);
        record.set(ProfilePass::Advection, advection);
        record.total_sim_ms = total;
        record
    }

    #[test]
    fn a_record_has_every_pass_key() {
        let record = FrameRecord::new(0, [32, 32, 32], 2, "test", 4);
        for pass in ProfilePass::ALL {
            assert!(
                record.passes.contains_key(pass.key()),
                "missing {}",
                pass.key()
            );
            assert_eq!(record.pass_ms(pass), 0.0);
        }
        assert_eq!(record.passes.len(), ProfilePass::COUNT);
    }

    #[test]
    fn the_ring_keeps_only_the_last_two_hundred_forty_frames() {
        let mut profiler = Profiler::new();
        for frame in 0..260 {
            profiler.push_frame(record(frame, frame as f32, 1.0));
        }
        assert_eq!(profiler.ring_len(), PROFILE_RING);
        assert_eq!(profiler.ring()[0].frame, 20);
        assert_eq!(profiler.last().expect("last").frame, 259);
        assert_eq!(
            profiler.sparkline(ProfilePass::Advection).len(),
            PROFILE_SPARKLINE
        );
    }

    #[test]
    fn aggregates_have_min_median_mean_p95_and_max() {
        let records: Vec<FrameRecord> = (0..100)
            .map(|frame| record(frame, frame as f32, 1.0))
            .collect();
        let aggregate = aggregate_frames(&records, 1000.0, 0).expect("aggregate");
        let pass = aggregate.passes.get("advection").expect("advection");
        assert_eq!(pass.min_ms, 0.0);
        assert_eq!(pass.max_ms, 99.0);
        assert_eq!(pass.mean_ms, 49.5);
        assert_eq!(pass.median_ms, 49.5);
        assert!((pass.p95_ms - 94.0).abs() < 1.0e-4, "p95 {}", pass.p95_ms);
        assert!(!aggregate.total.over_budget);
    }

    #[test]
    fn steady_state_skips_the_first_thirty_frames() {
        let records: Vec<FrameRecord> = (0..40)
            .map(|frame| record(frame, if frame < 30 { 100.0 } else { 1.0 }, 1.0))
            .collect();
        let aggregates = ProfileAggregates {
            all: aggregate_frames(&records, 16.0, 0),
            steady: aggregate_frames(&records, 16.0, PROFILE_WARMUP_SKIP),
            warmup_skip: PROFILE_WARMUP_SKIP,
        };
        let all = aggregates.all.expect("all");
        let steady = aggregates.steady.expect("steady");
        assert_eq!(all.frames, 40);
        assert_eq!(steady.frames, 10);
        assert_eq!(steady.passes["advection"].max_ms, 1.0);
        assert_eq!(all.passes["advection"].max_ms, 100.0);
        assert!(aggregate_frames(&records, 16.0, 40).is_none());
    }

    #[test]
    fn over_budget_passes_are_flagged() {
        let records = vec![record(0, 20.0, 20.0), record(1, 21.0, 21.0)];
        let aggregate = aggregate_frames(&records, 16.0, 0).expect("aggregate");
        assert!(aggregate.total.over_budget);
        assert!(aggregate.passes["advection"].over_budget);
        assert!(!aggregate.passes["density"].over_budget);
        assert_eq!(aggregate.over_budget_passes, vec!["advection".to_string()]);
    }

    #[test]
    fn capture_records_only_while_running() {
        let mut profiler = Profiler::new();
        profiler.push_frame(record(0, 1.0, 1.0));
        profiler.start_capture();
        profiler.push_frame(record(1, 2.0, 1.0));
        profiler.push_frame(record(2, 3.0, 1.0));
        profiler.stop_capture();
        profiler.push_frame(record(3, 4.0, 1.0));
        assert_eq!(profiler.captured().len(), 2);
        assert_eq!(profiler.captured()[0].frame, 1);
        assert_eq!(profiler.ring_len(), 4);
        assert!(profiler.toggle_capture());
        assert!(profiler.is_capturing());
        assert_eq!(profiler.captured().len(), 0);
    }

    #[test]
    fn the_report_round_trips_and_has_a_schema_version() {
        let mut profiler = Profiler::new();
        profiler.set_budget_ms(20.0);
        profiler.start_capture();
        for frame in 0..35 {
            let mut item = record(frame, 1.5, 2.0);
            item.total_render_ms = 0.5;
            profiler.push_frame(item);
        }
        let report = profiler.report();
        assert_eq!(report.schema_version, PROFILE_SCHEMA_VERSION);
        assert_eq!(report.schema_version, 1);
        assert_eq!(report.grid, [64, 64, 64]);
        assert_eq!(report.threads, 4);
        assert_eq!(report.device, "CPU reference solver");
        assert_eq!(report.substeps, 1);
        assert_eq!(report.frames.len(), 35);
        assert_eq!(report.aggregates.steady.as_ref().expect("steady").frames, 5);
        let json = report.to_json();
        assert!(json.contains("\"schema_version\": 1"));
        let back = ProfileReport::from_json(&json).expect("parse");
        assert_eq!(back, report);
    }
}
