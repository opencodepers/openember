//! Volume import and export for OpenEmber.
//!
//! This crate writes OpenVDB files (density and temperature), top-down PNG
//! flipbooks and versioned scene JSON. It reads and writes local files only and
//! never uses the network.

pub mod export;
mod png_export;
pub mod queue;
mod scene;
mod vdb;
mod vdb_read;

use std::path::PathBuf;

use thiserror::Error;

pub use export::{
    ExportFailure, ExportSettings, Format, Frame, FrameSource, Outcome, Progress, export,
};
pub use png_export::{
    density_front, encode_rgba_png, write_density_png, write_rgba_png, write_sheet_png,
};
pub use queue::{
    EditLock, JobStatus, QUEUE_FILE_ENV, QUEUE_VERSION, QueueFile, QueueFormat, QueueJob,
    QueueVariation, RunLock, VariationManifest, VariationManifestEntry, VariationManifestFile,
    cancel_marker, cancel_requested, clear_cancel_marker, default_queue_path, load_queue, now_ms,
    request_cancel, save_queue, variation_frames, write_variation_manifest,
};
pub use scene::{
    PRESET_NAMES, SCENE_VERSION, Scene, SceneRender, SceneSim, load_preset, load_scene,
    parse_scene, preset_path, save_scene,
};
pub use vdb::{
    MAX_AXIS as VDB_MAX_AXIS, VdbCompression, VdbExporter, VdbField, VdbFieldData, VdbSlabWriter,
    VdbTransform, VdbUpAxis, canonical_fields, encode_vdb, encode_vdb_compact,
    encode_vdb_compact_with_transform, encode_vdb_with_fields_transform, encode_vdb_with_options,
    parse_vdb_fields, write_vdb, write_vdb_with_background, write_vdb_with_fields,
    write_vdb_with_fields_transform, write_vdb_with_options, write_vdb_with_options_transform,
};
pub use vdb_read::{
    SOURCE_MEMORY_BUDGET_BYTES, SOURCE_MEMORY_BUDGET_MIB, VdbGridInfo, VdbLevelSet, VdbVolume,
    decode_vdb, decode_vdb_with_transform, read_vdb, read_vdb_with_transform,
};

/// A failure while writing or reading a file.
#[derive(Debug, Error)]
pub enum ExportError {
    /// The file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// Destination path.
        path: PathBuf,
        /// Operating system error.
        #[source]
        source: std::io::Error,
    },
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// Source path.
        path: PathBuf,
        /// Operating system error.
        #[source]
        source: std::io::Error,
    },
    /// The JSON did not match a scene.
    #[error("invalid scene JSON: {source}")]
    Json {
        /// Parser error with line and column.
        #[source]
        source: serde_json::Error,
    },
    /// The file uses a scene version this build does not read.
    #[error("scene version {found} is not supported; this build reads version 1")]
    SceneVersion {
        /// Version found in the file.
        found: u32,
    },
    /// A field does not match the grid.
    #[error("volume does not match grid: expected {expected} cells, found {found}")]
    DimensionMismatch {
        /// Cells required by the grid.
        expected: usize,
        /// Cells in the field.
        found: usize,
    },
    /// The grid has a zero-sized axis.
    #[error("grid size has a zero axis: {size:?}")]
    EmptyGrid {
        /// Grid size.
        size: [u32; 3],
    },
    /// The grid is larger than this writer supports.
    #[error(
        "grid {size:?} is too large for this writer; the maximum is 512 cells on one axis and 512^3 cells in total"
    )]
    GridTooLarge {
        /// Grid size.
        size: [u32; 3],
    },
    /// The preset name is not shipped.
    #[error("unknown preset \"{name}\"; expected one of plume, explosion, candle, chimney")]
    UnknownPreset {
        /// Name that was requested.
        name: String,
    },
    /// PNG encoding failed.
    #[error("PNG encoding failed: {0}")]
    Png(#[from] png::EncodingError),
    /// An image buffer has the wrong length.
    #[error("image buffer has {found} bytes; expected {expected}")]
    ImageSize {
        /// Required length.
        expected: usize,
        /// Provided length.
        found: usize,
    },
    /// A sheet would need more than 16 tiles.
    #[error("sheet has {found} tiles; a 4x4 sheet holds 16")]
    SheetTooManyTiles {
        /// Number of tiles provided.
        found: usize,
    },
    /// An OpenVDB file could not be read.
    #[error("cannot read OpenVDB file {path}: {message}")]
    VdbRead {
        /// File that failed.
        path: PathBuf,
        /// Reader error or reason.
        message: String,
    },
    /// OpenVDB bytes could not be decoded.
    #[error("cannot decode OpenVDB data: {message}")]
    VdbDecode {
        /// Reader error or reason.
        message: String,
    },
    /// An OpenVDB file could not be encoded.
    #[error("cannot encode OpenVDB data: {message}")]
    VdbEncode {
        /// Encoder error.
        message: String,
    },
    /// An OpenVDB grid uses a type or layout this reader does not load.
    #[error("unsupported OpenVDB grid: {message}")]
    VdbUnsupported {
        /// What is not supported.
        message: String,
    },
    /// The dense source memory of an OpenVDB file exceeds the reader budget.
    #[error("VDB source budget exceeded: {message}")]
    VdbSourceBudget {
        /// Measured header figures and the limit.
        message: String,
    },
}
