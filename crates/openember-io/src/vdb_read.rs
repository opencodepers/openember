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
    let (_, grids) = OpenVDB_rs::io::read_stream(Cursor::new(bytes)).map_err(|error| {
        ExportError::VdbDecode {
            message: error.to_string(),
        }
    })?;
    decode_grids(&grids, transform)
}

fn decode_grids(grids: &[AnyGrid], transform: VdbTransform) -> Result<VdbVolume, ExportError> {
    let mut density: Option<DecodedScalar> = None;
    let mut level_set: Option<DecodedScalar> = None;
    let mut temperature: Option<(Vec<f32>, VdbGridInfo, Grid)> = None;
    let mut fuel: Option<(Vec<f32>, VdbGridInfo)> = None;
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
            if values.len() != cells {
                return Err(ExportError::VdbUnsupported {
                    message: format!(
                        "fuel grid has {} cells but density has {cells}; both grids must have the same extent",
                        values.len()
                    ),
                });
            }
            (Some(values), Some(info))
        }
        None => (None, None),
    };
    let (velocity_values, velocity_info) = match velocity {
        Some((values, info, shape)) => {
            if values.len() != cells || shape.size != grid.size {
                return Err(ExportError::VdbUnsupported {
                    message: format!(
                        "velocity grid has {} cells but density has {cells}; both grids must have the same extent",
                        values.len()
                    ),
                });
            }
            (values, Some(info))
        }
        None => (vec![[0.0; 3]; cells], None),
    };
    let mut density_values = density_values;
    let mut temperature_values = temperature_values;
    let mut fuel_values = fuel_values;
    let mut velocity_values = velocity_values;
    if transform.up_axis == VdbUpAxis::Z {
        let file_size = grid.size;
        density_values = swap_yz_scalar(&density_values, file_size);
        temperature_values = swap_yz_scalar(&temperature_values, file_size);
        fuel_values = fuel_values.map(|values| swap_yz_scalar(&values, file_size));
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
        velocity: velocity_info,
        level_set,
        other_grids,
    })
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
