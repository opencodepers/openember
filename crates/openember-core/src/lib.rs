// CORE-OWNED CRATE: only the Core agent may change the public interfaces here.
//!
//! Frozen data types and traits shared by the solver, renderer and exporter.
//! The field order of [`SimParams`] and the signatures of [`Solver`] and
//! [`Exporter`] are part of the contract for every later phase.

mod advection;
mod bench_report;
mod collider;
mod commands;
mod cpu;
mod domains;
mod error;
mod exporter;
mod grid;
mod multigrid;
mod params;
mod profile;
mod projection;
mod solver;
mod volume;

pub use advection::AdvectionScheme;
pub use bench_report::{
    BENCH_JSON_FILE, BENCH_MD_FILE, BENCH_REGRESSION_THRESHOLD_PERCENT, BENCH_REPORT_VERSION,
    BENCH_SCHEMA, BUILD_COMMIT, BenchCase, BenchComparison, BenchReport, CaseStatus, CompareCase,
    CompareStatus, utc_from_unix, utc_now,
};
pub use collider::ColliderSolid;
pub use commands::{
    ArgKind, ArgSpec, COMMANDS, CommandSpec, FlagSpec, MAX_VOXELS, PARAMETERS, ParamSpec, command,
    help_text,
};
pub use cpu::CpuSolver;
pub use domains::{DomainBlend, DomainConfig, DomainInjection, DomainRuntime, DomainStepStats};
pub use error::{IoError, SimError};
pub use exporter::Exporter;
pub use grid::Grid;
pub use multigrid::{GridPlan, GridRole, GridSpec, MAX_DIVISOR, MIN_AXIS};
pub use params::SimParams;
pub use profile::{
    FrameRecord, PROFILE_CAPTURE_CAP, PROFILE_RING, PROFILE_SCHEMA_VERSION, PROFILE_SPARKLINE,
    PROFILE_WARMUP_SKIP, PassTimes, ProfileAggregate, ProfileAggregates, ProfilePass,
    ProfileReport, Profiler, TimingSummary, aggregate_frames, elapsed_ms, now,
};
pub use projection::{
    MAX_PRESSURE_ITERATIONS, MIN_PRESSURE_ITERATIONS, ProjectionPreset, clamp_pressure_iterations,
    level_sweeps,
};
pub use solver::Solver;
pub use volume::Volume;
