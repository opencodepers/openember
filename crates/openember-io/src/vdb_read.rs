//! Reads density, temperature, velocity and level-set grids out of an
//! OpenVDB file.
//!
//! The decoder is built on `OpenVDB-rs`, a pure-Rust OpenVDB library. It
//! accepts the files this crate writes and other OpenVDB files in the formats
//! that library reads (file versions 220 to 225, 5-4-3 trees, none, zip,
//! active-mask and Blosc compression, and linear transforms). The sparse tree
//! is made dense inside the grid's bounding box so the rest of OpenEmber can
//! use it as a [`Volume`].
//!
//! A 32-bit float grid named `density` is the usual primary field. When no
//! density grid exists, a 32-bit float level-set grid is decoded as the
//! primary scalar instead (a signed distance field in `density`). A float
//! `temperature` grid, a float `fuel` grid and a `Vec3S` `velocity` grid are
//! loaded when present.
//! A second level-set grid beside a density grid is decoded into
//! [`VdbLevelSet`]. Other grids are listed in [`VdbVolume::other_grids`] and
//! not decoded.
//!
//! Before any grid tree is loaded, the OpenVDB header and grid metadata are
//! scanned for the grid dimensions, voxel count, grid list and compression.
//! Files whose dense source grids would exceed the source-memory budget
//! ([`SOURCE_MEMORY_BUDGET_BYTES`], 384 MiB) are refused with a message naming
//! the measured figures and the limit, so a hostile 512^3 file cannot trigger
//! a large allocation first.

use std::io::Cursor;
use std::path::Path;

use OpenVDB_rs::grid::AnyGrid;
use OpenVDB_rs::math::CoordBBox;
use OpenVDB_rs::metadata::MetaValue;
use openember_core::{Grid, Volume};

use crate::{ExportError, VdbTransform, VdbUpAxis};

/// Largest side of a dense grid this reader will materialize.
const MAX_AXIS: i64 = 512;
/// Largest number of cells this reader will materialize.
const MAX_CELLS: i64 = 512 * 512 * 512;
/// Largest dense source memory this reader will materialize across all decoded
/// grids (density, temperature, fuel, velocity and level-set), in bytes:
/// 384 MiB. A 300^3 density+temperature file needs 216,000,000 bytes and is
/// accepted; a 512^3 density grid alone needs 536,870,912 bytes and is refused
/// before its tree or dense arrays are allocated.
pub const SOURCE_MEMORY_BUDGET_BYTES: u64 = 384 * 1024 * 1024;
/// The same source-memory budget in MiB (384).
pub const SOURCE_MEMORY_BUDGET_MIB: u64 = SOURCE_MEMORY_BUDGET_BYTES / (1024 * 1024);

/// Metadata of one decoded grid.
#[derive(Clone, Debug, PartialEq)]
pub struct VdbGridInfo {
    /// Grid name from the file (`density`, `temperature`, `velocity`, ...).
    pub name: String,
    /// OpenVDB grid class, for example `fog volume` or `level set`.
    pub grid_class: String,
    /// OpenVDB grid type, for example `Tree_float_5_4_3`.
    pub grid_type: String,
    /// Number of active voxels the tree holds.
    pub active_voxels: u64,
    /// Background value outside the active voxels (zero for velocity grids).
    pub background: f32,
    /// First grid index that was materialized.
    pub bbox_min: [i32; 3],
    /// Last grid index that was materialized.
    pub bbox_max: [i32; 3],
}

/// A level-set grid decoded beside a density grid.
#[derive(Clone, Debug)]
pub struct VdbLevelSet {
    /// Metadata of the level-set grid.
    pub info: VdbGridInfo,
    /// Dense signed distance values, in the same x-major order as the volume.
    pub values: Vec<f32>,
}

/// A volume decoded from an OpenVDB file.
#[derive(Clone, Debug)]
pub struct VdbVolume {
    /// Grid shape and cell size.
    pub grid: Grid,
    /// Dense density, temperature (zero when no temperature grid exists) and
    /// velocity (zero when no velocity grid exists).
    pub volume: Volume,
    /// Metadata of the primary scalar grid: `density`, or the level-set grid
    /// when the file has no density grid.
    pub density: VdbGridInfo,
    /// Metadata of the temperature grid, when the file has one.
    pub temperature: Option<VdbGridInfo>,
    /// Metadata of the fuel grid, when the file has one.
    pub fuel: Option<VdbGridInfo>,
    /// Dense fuel values, in the same x-major order as the volume, when the
    /// file has a 32-bit float grid named `fuel`.
    pub fuel_values: Option<Vec<f32>>,
    /// Metadata of the age grid, when the file has one.
    pub age: Option<VdbGridInfo>,
    /// Dense smoke age values in seconds, in the same x-major order as the
    /// volume, when the file has a 32-bit float grid named `age`.
    pub age_values: Option<Vec<f32>>,
    /// Metadata of the velocity vector grid, when the file has one.
    pub velocity: Option<VdbGridInfo>,
    /// A level-set grid decoded beside a density grid, when present.
    pub level_set: Option<VdbLevelSet>,
    /// Names of grids in the file that were not decoded.
    pub other_grids: Vec<String>,
}

/// Reads an OpenVDB file from disk and materializes its density, temperature,
/// velocity and level-set grids.
pub fn read_vdb(path: &Path) -> Result<VdbVolume, ExportError> {
    read_vdb_with_transform(path, VdbTransform::default())
}

/// Reads an OpenVDB file and maps it back to world metres and axes with a
/// unit scale and up axis. The default transform matches [`read_vdb`].
pub fn read_vdb_with_transform(
    path: &Path,
    transform: VdbTransform,
) -> Result<VdbVolume, ExportError> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode_vdb_with_transform(&bytes, transform).map_err(|error| match error {
        ExportError::VdbDecode { message } => ExportError::VdbRead {
            path: path.to_path_buf(),
            message,
        },
        other => other,
    })
}

/// Decodes OpenVDB bytes and materializes their grids.
pub fn decode_vdb(bytes: &[u8]) -> Result<VdbVolume, ExportError> {
    decode_vdb_with_transform(bytes, VdbTransform::default())
}

/// Decodes OpenVDB bytes with a unit scale and up axis, inverting the write.
pub fn decode_vdb_with_transform(
    bytes: &[u8],
    transform: VdbTransform,
) -> Result<VdbVolume, ExportError> {
    transform
        .validate()
        .map_err(|message| ExportError::VdbUnsupported { message })?;
    // Refuse an over-budget file from its header and grid metadata before the
    // OpenVDB tree reader allocates anything for it. A malformed header falls
    // through so the shared reader reports its own decode error below.
    if let Some(scan) = scan_vdb_source(bytes) {
        enforce_source_budget(&scan)?;
    }
    let (_, grids) = OpenVDB_rs::io::read_stream(Cursor::new(bytes)).map_err(|error| {
        ExportError::VdbDecode {
            message: error.to_string(),
        }
    })?;
    decode_grids(&grids, transform)
}

fn decode_grids(grids: &[AnyGrid], transform: VdbTransform) -> Result<VdbVolume, ExportError> {
    // Second gate, after tree decode but before the dense source arrays are
    // allocated: catches files whose metadata carried no saved bounding box.
    enforce_source_budget(&scan_grids_source(grids))?;
    let mut density: Option<DecodedScalar> = None;
    let mut level_set: Option<DecodedScalar> = None;
    let mut temperature: Option<(Vec<f32>, VdbGridInfo, Grid)> = None;
    let mut fuel: Option<(Vec<f32>, VdbGridInfo)> = None;
    let mut age: Option<(Vec<f32>, VdbGridInfo)> = None;
    let mut velocity: Option<(Vec<[f32; 3]>, VdbGridInfo, Grid)> = None;
    let mut other_grids = Vec::new();
    // First pass: explicit names win over class-based level-set selection, so
    // a file with both `density` and a level-set grid keeps both.
    for grid in grids {
        let name = grid.name().to_string();
        match name.as_str() {
            "density" if density.is_none() => {
                if !matches!(grid, AnyGrid::Float(_)) {
                    return Err(wrong_type(&name, grid, "a 32-bit float grid"));
                }
                density = Some(extract_scalar(grid, transform)?);
            }
            "temperature" if temperature.is_none() => {
                if !matches!(grid, AnyGrid::Float(_)) {
                    return Err(wrong_type(&name, grid, "a 32-bit float grid"));
                }
                let decoded = extract_scalar(grid, transform)?;
                temperature = Some((decoded.values, decoded.info, decoded.grid));
            }
            "fuel" if fuel.is_none() => {
                if !matches!(grid, AnyGrid::Float(_)) {
                    return Err(wrong_type(&name, grid, "a 32-bit float grid"));
                }
                let decoded = extract_scalar(grid, transform)?;
                fuel = Some((decoded.values, decoded.info));
            }
            "age" if age.is_none() => {
                if !matches!(grid, AnyGrid::Float(_)) {
                    return Err(wrong_type(&name, grid, "a 32-bit float grid"));
                }
                let decoded = extract_scalar(grid, transform)?;
                age = Some((decoded.values, decoded.info));
            }
            "velocity" if velocity.is_none() => {
                if !matches!(grid, AnyGrid::Vec3S(_)) {
                    return Err(wrong_type(&name, grid, "a 32-bit vector grid"));
                }
                velocity = Some(extract_velocity(grid, transform)?);
            }
            _ => {
                if grid.grid_class() == OpenVDB_rs::grid::GridClass::LevelSet
                    && matches!(grid, AnyGrid::Float(_))
                    && level_set.is_none()
                {
                    level_set = Some(extract_scalar(grid, transform)?);
                } else {
                    other_grids.push(name);
                }
            }
        }
    }
    // A level-set-only file is decoded as the primary scalar field. Its grid
    // metadata keeps the class `level set`, so callers can tell what it is.
    let (density_values, density_info, mut grid, mut level_set) = match (density, level_set) {
        (Some(primary), extra) => {
            let extra = match extra {
                Some(level_set) if level_set.info.name != primary.info.name => Some(VdbLevelSet {
                    info: level_set.info,
                    values: level_set.values,
                }),
                _ => None,
            };
            (primary.values, primary.info, primary.grid, extra)
        }
        (None, Some(primary)) => (primary.values, primary.info, primary.grid, None),
        (None, None) => {
            return Err(ExportError::VdbUnsupported {
                message: "no float grid named \"density\" or float level-set grid was found; OpenEmber reads float density, level-set, temperature and vector velocity grids".to_string(),
            });
        }
    };
    let cells = grid.cell_count();
    let (temperature_values, temperature_info) = match temperature {
        Some((values, info, shape)) => {
            if values.len() != cells
                || shape.size != grid.size
                || info.bbox_min != density_info.bbox_min
            {
                return Err(ExportError::VdbUnsupported {
                    message: "temperature grid extent differs from density; both grids must have the same extent".to_string(),
                });
            }
            (values, Some(info))
        }
        None => (vec![0.0; cells], None),
    };
    if let Some(level_set) = &level_set
        && level_set.values.len() != cells
    {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "level-set grid has {} cells but density has {cells}; both grids must have the same extent",
                level_set.values.len()
            ),
        });
    }
    let (fuel_values, fuel_info) = match fuel {
        Some((values, info)) => {
            if values.len() != cells || info.bbox_min != density_info.bbox_min {
                return Err(ExportError::VdbUnsupported {
                    message: "fuel grid extent or origin differs from density; both grids must have the same extent and origin".to_string(),
                });
            }
            (Some(values), Some(info))
        }
        None => (None, None),
    };
    let (age_values, age_info) = match age {
        Some((values, info)) => {
            if values.len() != cells || info.bbox_min != density_info.bbox_min {
                return Err(ExportError::VdbUnsupported {
                    message: "age grid extent or origin differs from density; both grids must have the same extent and origin".to_string(),
                });
            }
            (Some(values), Some(info))
        }
        None => (None, None),
    };
    let (velocity_values, velocity_info) = match velocity {
        Some((values, info, shape)) => {
            if values.len() != cells
                || shape.size != grid.size
                || info.bbox_min != density_info.bbox_min
            {
                return Err(ExportError::VdbUnsupported {
                    message: "velocity grid extent or origin differs from density; both grids must have the same extent and origin".to_string(),
                });
            }
            (values, Some(info))
        }
        None => (vec![[0.0; 3]; cells], None),
    };
    let mut density_values = density_values;
    let mut temperature_values = temperature_values;
    let mut fuel_values = fuel_values;
    let mut age_values = age_values;
    let mut velocity_values = velocity_values;
    if transform.up_axis == VdbUpAxis::Z {
        let file_size = grid.size;
        density_values = swap_yz_scalar(&density_values, file_size);
        temperature_values = swap_yz_scalar(&temperature_values, file_size);
        fuel_values = fuel_values.map(|values| swap_yz_scalar(&values, file_size));
        age_values = age_values.map(|values| swap_yz_scalar(&values, file_size));
        velocity_values = swap_yz_velocity(&velocity_values, file_size);
        if let Some(set) = &mut level_set {
            set.values = swap_yz_scalar(&set.values, file_size);
        }
        grid.size = [file_size[0], file_size[2], file_size[1]];
    }
    let volume = Volume {
        density: density_values,
        temperature: temperature_values,
        velocity: velocity_values,
    };
    Ok(VdbVolume {
        grid,
        volume,
        density: density_info,
        temperature: temperature_info,
        fuel: fuel_info,
        fuel_values,
        age: age_info,
        age_values,
        velocity: velocity_info,
        level_set,
        other_grids,
    })
}

const VDB_MAGIC_BYTES: [u8; 8] = [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0];

/// Dense source bytes and header figures for one grid that the reader would
/// materialize.
#[derive(Clone, Debug)]
struct SourceGridUse {
    name: String,
    dims: [u64; 3],
    voxels: u64,
    bytes: u64,
    compression: String,
}

/// Header-level source use of a VDB file before any tree is loaded.
#[derive(Clone, Debug, Default)]
struct SourceScan {
    /// Grid count declared by the file header (a stream file without grid
    /// offsets can only have its first grid header inspected before decode).
    declared_grids: usize,
    grids: Vec<SourceGridUse>,
    bytes: u64,
}

/// Refuses a source scan over the dense source-memory budget with the measured
/// header dimensions, voxel count, grid list and compression figures.
fn enforce_source_budget(scan: &SourceScan) -> Result<(), ExportError> {
    if scan.bytes <= SOURCE_MEMORY_BUDGET_BYTES {
        return Ok(());
    }
    let details = scan
        .grids
        .iter()
        .map(|grid| {
            format!(
                "{} {}x{}x{} ({} voxels, {}, {} bytes)",
                grid.name,
                grid.dims[0],
                grid.dims[1],
                grid.dims[2],
                grid.voxels,
                grid.compression,
                grid.bytes
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    let names = scan
        .grids
        .iter()
        .map(|grid| grid.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let mut compressions: Vec<&str> = scan
        .grids
        .iter()
        .map(|grid| grid.compression.as_str())
        .collect();
    compressions.sort_unstable();
    compressions.dedup();
    let total_voxels: u64 = scan.grids.iter().map(|grid| grid.voxels).sum();
    Err(ExportError::VdbSourceBudget {
        message: format!(
            "header declares {} grid(s); measured dense grids {} ({names}), {} source voxels in total, compression {}, dense source memory {} bytes; the limit is {} bytes ({} MiB). Per grid: {}. Reduce the VDB resolution or export fewer grids.",
            scan.declared_grids,
            scan.grids.len(),
            total_voxels,
            compressions.join(" / "),
            scan.bytes,
            SOURCE_MEMORY_BUDGET_BYTES,
            SOURCE_MEMORY_BUDGET_MIB,
            details
        ),
    })
}

/// Reads the OpenVDB header, grid descriptors and grid metadata without
/// loading any tree. Returns `None` for an unsupported or malformed layout so
/// the shared reader reports its own error; a valid header yields the dense
/// source figures for every grid that the reader would decode.
fn scan_vdb_source(bytes: &[u8]) -> Option<SourceScan> {
    let mut c = HeadCursor { bytes, pos: 0 };
    if c.take(8)? != VDB_MAGIC_BYTES {
        return None;
    }
    let version = c.u32()?;
    if !(220..=225).contains(&version) {
        return None;
    }
    let _major = c.u32()?;
    let _minor = c.u32()?;
    let has_offsets = c.u8()? != 0;
    let header_compression = if version < 222 {
        if c.u8()? != 0 {
            "zip".to_string()
        } else {
            "none".to_string()
        }
    } else {
        String::new()
    };
    c.take(36)?; // UUID
    skip_head_meta_map(&mut c)?;
    let count = c.i32()?;
    if !(0..=4096).contains(&count) {
        return None;
    }
    let mut scan = SourceScan {
        declared_grids: count as usize,
        ..SourceScan::default()
    };
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..count {
        let unique_name = c.string()?;
        let grid_type = c.string()?;
        let _instance_parent = c.string()?;
        let grid_pos = c.i64()?;
        let _block_pos = c.i64()?;
        let end_pos = c.i64()?;
        let head_pos = if has_offsets {
            if grid_pos < 0
                || end_pos < grid_pos
                || end_pos as usize > bytes.len()
                || grid_pos as usize >= bytes.len()
            {
                return None;
            }
            grid_pos as usize
        } else {
            c.pos
        };
        let mut head = HeadCursor {
            bytes,
            pos: head_pos,
        };
        let compression = if version >= 222 {
            compression_label(head.u32()?)
        } else {
            header_compression.clone()
        };
        let meta = read_head_meta(&mut head)?;
        let name = unique_name.split('\x1e').next().unwrap_or("").to_string();
        let bytes_per_voxel = match name.as_str() {
            "density" | "temperature" | "fuel" | "age" if grid_type == "Tree_float_5_4_3" => {
                Some(4u64)
            }
            "velocity" if grid_type == "Tree_vec3s_5_4_3" => Some(12u64),
            _ if grid_type == "Tree_float_5_4_3" && meta.class.as_deref() == Some("level set") => {
                Some(4u64)
            }
            _ => None,
        };
        if let Some(bytes_per_voxel) = bytes_per_voxel {
            let key = if matches!(
                name.as_str(),
                "density" | "temperature" | "fuel" | "age" | "velocity"
            ) {
                name.clone()
            } else {
                format!("level-set:{name}")
            };
            if !seen.contains(&key)
                && let (Some(min), Some(max)) = (meta.bbox_min, meta.bbox_max)
                && min.iter().zip(max).all(|(low, high)| low <= &high)
            {
                let dims = [
                    (i64::from(max[0]) - i64::from(min[0]) + 1) as u64,
                    (i64::from(max[1]) - i64::from(min[1]) + 1) as u64,
                    (i64::from(max[2]) - i64::from(min[2]) + 1) as u64,
                ];
                let voxels = u128::from(dims[0]) * u128::from(dims[1]) * u128::from(dims[2]);
                let bytes = voxels.saturating_mul(u128::from(bytes_per_voxel));
                let voxels = u64::try_from(voxels).unwrap_or(u64::MAX);
                let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
                seen.insert(key);
                scan.bytes = scan.bytes.saturating_add(bytes);
                scan.grids.push(SourceGridUse {
                    name,
                    dims,
                    voxels,
                    bytes,
                    compression: compression.clone(),
                });
            }
        }
        if has_offsets {
            c.pos = end_pos as usize;
        } else {
            break;
        }
    }
    Some(scan)
}

/// Second budget gate from decoded grids (tree bounds are known, so a file
/// without saved bounding-box metadata is still checked before its dense
/// source arrays are allocated).
fn scan_grids_source(grids: &[AnyGrid]) -> SourceScan {
    let mut scan = SourceScan {
        declared_grids: grids.len(),
        ..SourceScan::default()
    };
    let mut seen = std::collections::BTreeSet::new();
    for grid in grids {
        let name = grid.name().to_string();
        let class = grid.grid_class();
        let bytes_per_voxel = match name.as_str() {
            "density" | "temperature" | "fuel" | "age" if matches!(grid, AnyGrid::Float(_)) => {
                Some(4u64)
            }
            "velocity" if matches!(grid, AnyGrid::Vec3S(_)) => Some(12u64),
            _ if matches!(grid, AnyGrid::Float(_))
                && class == OpenVDB_rs::grid::GridClass::LevelSet =>
            {
                Some(4u64)
            }
            _ => None,
        };
        let Some(bytes_per_voxel) = bytes_per_voxel else {
            continue;
        };
        let key = if matches!(
            name.as_str(),
            "density" | "temperature" | "fuel" | "age" | "velocity"
        ) {
            name.clone()
        } else {
            format!("level-set:{name}")
        };
        if seen.contains(&key) {
            continue;
        }
        let bbox = grid_bounds(grid);
        let (min, max) = (bbox.min.0, bbox.max.0);
        let dims = [
            (i64::from(max[0]) - i64::from(min[0]) + 1).max(0) as u64,
            (i64::from(max[1]) - i64::from(min[1]) + 1).max(0) as u64,
            (i64::from(max[2]) - i64::from(min[2]) + 1).max(0) as u64,
        ];
        let voxels = u128::from(dims[0]) * u128::from(dims[1]) * u128::from(dims[2]);
        let bytes = voxels.saturating_mul(u128::from(bytes_per_voxel));
        let voxels = u64::try_from(voxels).unwrap_or(u64::MAX);
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        let compression = grid
            .metadata()
            .get("file_compression")
            .and_then(MetaValue::as_str)
            .unwrap_or("not stated")
            .to_string();
        seen.insert(key);
        scan.bytes = scan.bytes.saturating_add(bytes);
        scan.grids.push(SourceGridUse {
            name,
            dims,
            voxels,
            bytes,
            compression,
        });
    }
    scan
}

#[derive(Default)]
struct HeadMeta {
    bbox_min: Option<[i32; 3]>,
    bbox_max: Option<[i32; 3]>,
    class: Option<String>,
}

struct HeadCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> HeadCursor<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        if end > self.bytes.len() {
            return None;
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Some(slice)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
    }

    fn i32(&mut self) -> Option<i32> {
        self.take(4)
            .map(|b| i32::from_le_bytes(b.try_into().expect("4 bytes")))
    }

    fn i64(&mut self) -> Option<i64> {
        self.take(8)
            .map(|b| i64::from_le_bytes(b.try_into().expect("8 bytes")))
    }

    fn string(&mut self) -> Option<String> {
        let len = self.u32()? as usize;
        if len > 1 << 20 {
            return None;
        }
        let bytes = self.take(len)?;
        Some(String::from_utf8_lossy(bytes).into_owned())
    }
}

fn skip_head_meta_map(c: &mut HeadCursor<'_>) -> Option<()> {
    let count = c.u32()?;
    if count > 100_000 {
        return None;
    }
    for _ in 0..count {
        c.string()?;
        c.string()?;
        let size = c.u32()? as usize;
        c.take(size)?;
    }
    Some(())
}

fn read_head_meta(c: &mut HeadCursor<'_>) -> Option<HeadMeta> {
    let count = c.u32()?;
    if count > 100_000 {
        return None;
    }
    let mut meta = HeadMeta::default();
    for _ in 0..count {
        let name = c.string()?;
        let type_name = c.string()?;
        let size = c.u32()? as usize;
        let data = c.take(size)?;
        match (name.as_str(), type_name.as_str(), size) {
            ("file_bbox_min", "vec3i", 12) | ("file_bbox_max", "vec3i", 12) => {
                let value = [
                    i32::from_le_bytes(data[0..4].try_into().ok()?),
                    i32::from_le_bytes(data[4..8].try_into().ok()?),
                    i32::from_le_bytes(data[8..12].try_into().ok()?),
                ];
                if name == "file_bbox_min" {
                    meta.bbox_min = Some(value);
                } else {
                    meta.bbox_max = Some(value);
                }
            }
            ("class", "string", _) => {
                meta.class = Some(String::from_utf8_lossy(data).into_owned());
            }
            _ => {}
        }
    }
    Some(meta)
}

fn compression_label(bits: u32) -> String {
    let mut parts = Vec::new();
    if bits & 0x1 != 0 {
        parts.push("zip");
    }
    if bits & 0x4 != 0 {
        parts.push("blosc");
    }
    if bits & 0x2 != 0 {
        parts.push("active values");
    }
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(" + ")
    }
}

/// Reverses a Z-up write: file axes `(x, z, y)` become world axes `(x, y, z)`.
fn swap_yz_scalar(values: &[f32], file_size: [u32; 3]) -> Vec<f32> {
    let [nx, file_y, file_z] = file_size;
    let ny = file_z;
    let nz = file_y;
    let mut out = vec![0.0; values.len()];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let world = (x + nx * (y + ny * z)) as usize;
                let file = (x + nx * (z + nz * y)) as usize;
                out[world] = values[file];
            }
        }
    }
    out
}

/// Reverses a Z-up write for a vector grid: swap the Y and Z components.
fn swap_yz_velocity(values: &[[f32; 3]], file_size: [u32; 3]) -> Vec<[f32; 3]> {
    let [nx, file_y, file_z] = file_size;
    let ny = file_z;
    let nz = file_y;
    let mut out = vec![[0.0; 3]; values.len()];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let world = (x + nx * (y + ny * z)) as usize;
                let file = (x + nx * (z + nz * y)) as usize;
                let value = values[file];
                out[world] = [value[0], value[2], value[1]];
            }
        }
    }
    out
}

fn wrong_type(name: &str, grid: &AnyGrid, expected: &str) -> ExportError {
    ExportError::VdbUnsupported {
        message: format!("grid \"{name}\" is {}, not {expected}", grid.grid_type()),
    }
}

struct DecodedScalar {
    values: Vec<f32>,
    info: VdbGridInfo,
    grid: Grid,
}

/// Turns one 32-bit float grid into a dense array at its bounding box.
fn extract_scalar(grid: &AnyGrid, transform: VdbTransform) -> Result<DecodedScalar, ExportError> {
    let name = grid.name().to_string();
    let AnyGrid::Float(float_grid) = grid else {
        return Err(wrong_type(&name, grid, "a 32-bit float grid"));
    };
    let (shape, cells, min) = extract_shape(grid, &name, transform)?;
    let background = *float_grid.tree().background();
    let mut values = vec![background; cells];
    let [nx, ny, nz] = [
        shape.size[0] as i32,
        shape.size[1] as i32,
        shape.size[2] as i32,
    ];
    let max = [min[0] + nx - 1, min[1] + ny - 1, min[2] + nz - 1];
    for item in float_grid.tree().iter_values_on() {
        let low = item.bbox.min.0;
        let high = item.bbox.max.0;
        for z in low[2].max(min[2])..=high[2].min(max[2]) {
            for y in low[1].max(min[1])..=high[1].min(max[1]) {
                for x in low[0].max(min[0])..=high[0].min(max[0]) {
                    let local = [
                        (x - min[0]).clamp(0, nx - 1),
                        (y - min[1]).clamp(0, ny - 1),
                        (z - min[2]).clamp(0, nz - 1),
                    ];
                    let index = (local[0] + nx * (local[1] + ny * local[2])) as usize;
                    values[index] = item.value;
                }
            }
        }
    }
    let info = grid_info(grid, &name, background, min, max);
    Ok(DecodedScalar {
        values: finite_scalar(values, &name)?,
        info,
        grid: shape,
    })
}

/// Turns one 32-bit vector grid into a dense array at its bounding box.
fn extract_velocity(
    grid: &AnyGrid,
    transform: VdbTransform,
) -> Result<(Vec<[f32; 3]>, VdbGridInfo, Grid), ExportError> {
    let name = grid.name().to_string();
    let AnyGrid::Vec3S(vector_grid) = grid else {
        return Err(wrong_type(&name, grid, "a 32-bit vector grid"));
    };
    let (shape, cells, min) = extract_shape(grid, &name, transform)?;
    let background = *vector_grid.tree().background();
    let mut values = vec![background.0; cells];
    let [nx, ny, nz] = [
        shape.size[0] as i32,
        shape.size[1] as i32,
        shape.size[2] as i32,
    ];
    let max = [min[0] + nx - 1, min[1] + ny - 1, min[2] + nz - 1];
    for item in vector_grid.tree().iter_values_on() {
        let low = item.bbox.min.0;
        let high = item.bbox.max.0;
        for z in low[2].max(min[2])..=high[2].min(max[2]) {
            for y in low[1].max(min[1])..=high[1].min(max[1]) {
                for x in low[0].max(min[0])..=high[0].min(max[0]) {
                    let local = [
                        (x - min[0]).clamp(0, nx - 1),
                        (y - min[1]).clamp(0, ny - 1),
                        (z - min[2]).clamp(0, nz - 1),
                    ];
                    let index = (local[0] + nx * (local[1] + ny * local[2])) as usize;
                    values[index] = item.value.0;
                }
            }
        }
    }
    if !values
        .iter()
        .all(|value| value.iter().all(|axis| axis.is_finite()))
    {
        return Err(ExportError::VdbUnsupported {
            message: format!("grid \"{name}\" holds a value that is not a finite number"),
        });
    }
    let info = grid_info(grid, &name, 0.0, min, max);
    Ok((values, info, shape))
}

/// Shared bounding-box, extent and uniform-scale checks for one grid.
fn extract_shape(
    grid: &AnyGrid,
    name: &str,
    transform: VdbTransform,
) -> Result<(Grid, usize, [i32; 3]), ExportError> {
    let bbox = grid_bounds(grid);
    let (min, max) = (bbox.min.0, bbox.max.0);
    let mut size = [0u32; 3];
    for axis in 0..3 {
        let span = i64::from(max[axis]) - i64::from(min[axis]) + 1;
        if span <= 0 || span > MAX_AXIS {
            return Err(ExportError::VdbUnsupported {
                message: format!(
                    "grid \"{name}\" has an extent of {span} cells along axis {axis}; this reader materializes grids up to {MAX_AXIS} cells along one axis"
                ),
            });
        }
        size[axis] = span as u32;
    }
    let cells = i64::from(size[0]) * i64::from(size[1]) * i64::from(size[2]);
    if cells > MAX_CELLS {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" would need {cells} cells; this reader materializes up to {MAX_CELLS} cells"
            ),
        });
    }
    let voxel = grid.transform().voxel_size();
    let [vx, vy, vz] = [voxel[0], voxel[1], voxel[2]];
    let tolerance = 1.0e-4 * vx.abs().max(vy.abs()).max(vz.abs()).max(1.0e-12);
    if !vx.is_finite() || vx <= 0.0 || (vy - vx).abs() > tolerance || (vz - vx).abs() > tolerance {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" has a non-uniform or non-positive transform (voxel size {vx}, {vy}, {vz}); OpenEmber needs a uniform positive scale"
            ),
        });
    }
    let world_cell = transform.world_cell_size(vx as f32);
    if !world_cell.is_finite() || world_cell <= 0.0 {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" has a scene cell size of {world_cell} metres at unit scale {}; it must be finite and positive",
                transform.unit_scale
            ),
        });
    }
    let shape = Grid {
        size,
        cell_size: world_cell,
    };
    Ok((shape, cells as usize, min))
}

fn finite_scalar(values: Vec<f32>, name: &str) -> Result<Vec<f32>, ExportError> {
    if !values.iter().all(|value| value.is_finite()) {
        return Err(ExportError::VdbUnsupported {
            message: format!("grid \"{name}\" holds a value that is not a finite number"),
        });
    }
    Ok(values)
}

fn grid_info(
    grid: &AnyGrid,
    name: &str,
    background: f32,
    bbox_min: [i32; 3],
    bbox_max: [i32; 3],
) -> VdbGridInfo {
    VdbGridInfo {
        name: name.to_string(),
        grid_class: grid.grid_class().as_str().to_string(),
        grid_type: grid.grid_type(),
        active_voxels: grid.active_voxel_count(),
        background,
        bbox_min,
        bbox_max,
    }
}

/// The box the grid is materialized in: the file's saved bounding box when it
/// has one, else the box of active voxels.
fn grid_bounds(grid: &AnyGrid) -> CoordBBox {
    let metadata = grid.metadata();
    let saved = |key: &str| {
        metadata
            .get(key)
            .and_then(MetaValue::as_vec3i)
            .map(|value| value.0)
    };
    if let (Some(min), Some(max)) = (saved("file_bbox_min"), saved("file_bbox_max"))
        && min.iter().zip(max).all(|(low, high)| low <= &high)
    {
        return CoordBBox::new(
            OpenVDB_rs::math::Coord::new(min[0], min[1], min[2]),
            OpenVDB_rs::math::Coord::new(max[0], max[1], max[2]),
        );
    }
    grid.eval_active_voxel_bbox()
}
