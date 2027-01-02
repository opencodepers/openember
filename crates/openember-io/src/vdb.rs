//! An OpenVDB writer for density, temperature and velocity grids.
//!
//! The plain uncompressed path for a density/temperature volume up to 128^3
//! keeps the original compact single-node writer, so its bytes stay identical
//! to the checked fixture. Every other case (a velocity grid, Zip or Blosc
//! compression, or any axis over 128 cells) goes through the OpenVDB-rs writer.
//! A dense volume holds at most 512 cells on one axis and 512^3 cells in total,
//! matching the reader. `VdbSlabWriter` accepts one z-slab at a time and keeps
//! only non-background voxels in the sparse tree, so a big simulation can feed
//! its slabs straight to disk without materializing a dense volume.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use OpenVDB_rs::grid::{AnyGrid, FloatGrid, Vec3SGrid, meta_names};
use OpenVDB_rs::io::{Compression, WriteOptions};
use OpenVDB_rs::math::{Transform, Vec3, Vec3i};
use OpenVDB_rs::metadata::{MetaMap, MetaValue};
use openember_core::{Grid, Volume};

use crate::ExportError;

/// Magic bytes of a VDB file.
const MAGIC: [u8; 8] = [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0];
/// File format version this writer produces.
const FILE_VERSION: u32 = 224;
/// Simulated library version.
const LIBRARY_VERSION: (u32, u32) = (11, 0);
/// A fixed UUID. It is only an identity tag; readers accept it.
const UUID: &str = "00000000-0000-4000-8000-000000000000";
/// Node value byte that means "no compression, no mask".
const NO_COMPRESSION: u8 = 6;
/// Largest grid the compact single-node writer supports.
const MAX_SIZE: u32 = 128;
/// Largest grid the writer accepts on one axis (dense and chunked paths).
pub const MAX_AXIS: u32 = 512;
/// Largest number of cells the writer accepts.
const MAX_CELLS: u64 = 512 * 512 * 512;

/// Compression of a written OpenVDB file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VdbCompression {
    /// No compression: the compact single-node layout where it applies.
    #[default]
    None,
    /// zlib compression of node buffers. OpenVDB disables Zip on fog-volume
    /// grids, so density and temperature are written with class `unknown`
    /// when Zip is requested; the values and names are unchanged.
    Zip,
    /// Blosc (byte shuffle plus LZ4) compression of node buffers.
    Blosc,
}

impl VdbCompression {
    /// Every compression, in menu order.
    pub const ALL: [Self; 3] = [Self::None, Self::Zip, Self::Blosc];

    /// Stable name used on the command line and in JSON.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Zip => "zip",
            Self::Blosc => "blosc",
        }
    }

    /// Parses [`VdbCompression::name`], ignoring case.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|item| item.name() == name)
    }

    fn openvdb(self) -> Compression {
        match self {
            Self::None => Compression::NONE,
            Self::Zip => Compression::ZIP,
            Self::Blosc => Compression::BLOSC,
        }
    }
}

impl std::fmt::Display for VdbCompression {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// Up axis of an OpenVDB file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VdbUpAxis {
    /// Y up: grid axes are `(x, y, z)` with Y as the up axis. The default.
    #[default]
    Y,
    /// Z up: Y and Z are swapped. The file stores grid axes `(x, z, y)` and
    /// velocity components `(x, z, y)`. Use this for Z-up programs such as
    /// Unreal Engine.
    Z,
}

impl VdbUpAxis {
    /// Every axis, in menu order.
    pub const ALL: [Self; 2] = [Self::Y, Self::Z];

    /// Stable name used on the command line and in JSON.
    pub fn name(self) -> &'static str {
        match self {
            Self::Y => "y",
            Self::Z => "z",
        }
    }

    /// Name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Y => "Y up",
            Self::Z => "Z up",
        }
    }

    /// Parses [`VdbUpAxis::name`], ignoring case. `y-up` and `z-up` are also
    /// accepted.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "y" | "y-up" | "yup" => Some(Self::Y),
            "z" | "z-up" | "zup" => Some(Self::Z),
            _ => None,
        }
    }
}

/// How an OpenVDB file maps to world metres and axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VdbTransform {
    /// Metres per VDB unit. Default `1.0` (the file is in metres). Use `0.01`
    /// when a program reads VDB units as centimetres, for example Unreal
    /// Engine: the stored voxel size becomes `cell_size / 0.01`.
    pub unit_scale: f32,
    /// Up axis stored in the file. `Y` leaves the axes unchanged; `Z` swaps
    /// Y and Z in grid indices and velocity.
    pub up_axis: VdbUpAxis,
}

impl Default for VdbTransform {
    fn default() -> Self {
        Self {
            unit_scale: 1.0,
            up_axis: VdbUpAxis::Y,
        }
    }
}

impl VdbTransform {
    /// True when the transform keeps the default metres and Y-up axes.
    pub fn is_default(&self) -> bool {
        self.unit_scale == 1.0 && self.up_axis == VdbUpAxis::Y
    }

    /// Checks the unit scale before a write or read.
    pub fn validate(&self) -> Result<(), String> {
        if !self.unit_scale.is_finite() || self.unit_scale <= 0.0 {
            return Err(format!(
                "unit scale {} must be a positive number of metres per VDB unit",
                self.unit_scale
            ));
        }
        Ok(())
    }

    /// Voxel size stored in the file for a world cell size in metres.
    pub fn file_voxel_size(&self, cell_size: f32) -> f32 {
        cell_size / self.unit_scale
    }

    /// World cell size in metres from the voxel size stored in the file.
    pub fn world_cell_size(&self, file_voxel: f32) -> f32 {
        file_voxel * self.unit_scale
    }

    /// File voxel size for a world cell size, rejecting a quotient that is
    /// not finite and positive at this unit scale.
    pub fn checked_file_voxel_size(&self, cell_size: f32) -> Result<f32, String> {
        let file = self.file_voxel_size(cell_size);
        if !file.is_finite() || file <= 0.0 {
            return Err(format!(
                "unit scale {} turns cell size {cell_size} metres into a file voxel size of {file}; it must be finite and positive",
                self.unit_scale
            ));
        }
        Ok(file)
    }
}

/// One simulation field that a VDB export can write as a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VdbField {
    /// Smoke density, a 32-bit float fog-volume grid named `density`.
    Density,
    /// Temperature, a 32-bit float fog-volume grid named `temperature`.
    Temperature,
    /// Unburnt fuel, a 32-bit float fog-volume grid named `fuel`.
    Fuel,
    /// Smoke age in seconds, a 32-bit float fog-volume grid named `age`.
    Age,
    /// Flow velocity, a 32-bit vector grid named `velocity`.
    Velocity,
}

impl VdbField {
    /// Every field in canonical write order: density, temperature, fuel, age, velocity.
    pub const ALL: [Self; 5] = [
        Self::Density,
        Self::Temperature,
        Self::Fuel,
        Self::Age,
        Self::Velocity,
    ];

    /// Stable grid and command-line name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Temperature => "temperature",
            Self::Fuel => "fuel",
            Self::Age => "age",
            Self::Velocity => "velocity",
        }
    }

    /// Parses [`VdbField::name`], ignoring case.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "density" => Some(Self::Density),
            "temperature" => Some(Self::Temperature),
            "fuel" => Some(Self::Fuel),
            "age" => Some(Self::Age),
            "velocity" => Some(Self::Velocity),
            _ => None,
        }
    }
}

/// Parses a comma-separated field list such as `density,temperature,fuel`.
/// `all` selects every field. The result is in canonical write order with no
/// duplicates.
pub fn parse_vdb_fields(text: &str) -> Result<Vec<VdbField>, String> {
    let mut selected = Vec::new();
    for raw in text
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        if raw.eq_ignore_ascii_case("all") {
            selected.extend(VdbField::ALL);
            continue;
        }
        let field = VdbField::from_name(raw).ok_or_else(|| {
            format!(
                "unknown VDB field {raw:?}; use density, temperature, fuel, age, velocity or all"
            )
        })?;
        selected.push(field);
    }
    selected.sort();
    selected.dedup();
    if selected.is_empty() {
        return Err(
            "select at least one VDB field: density, temperature, fuel, age or velocity"
                .to_string(),
        );
    }
    Ok(selected)
}

/// Values for the fields of one VDB file. Every selected field slice must hold
/// one value per cell of `grid`. Unselected fields may be empty.
pub struct VdbFieldData<'a> {
    /// Fields to write, one grid each, in canonical order.
    pub fields: &'a [VdbField],
    /// Density per cell.
    pub density: &'a [f32],
    /// Temperature per cell.
    pub temperature: &'a [f32],
    /// Fuel per cell.
    pub fuel: &'a [f32],
    /// Smoke age in seconds per cell.
    pub age: &'a [f32],
    /// Velocity per cell.
    pub velocity: &'a [[f32; 3]],
}

/// Writes selected fields into one OpenVDB file, one grid per field, with the
/// grid's voxel size recorded as a uniform affine transform. Density, temperature
/// and fuel are 32-bit float fog-volume grids; velocity is a 32-bit vector grid.
///
/// No field selection is written twice. The compact byte layout is kept only
/// for the historical uncompressed density+temperature file up to 128^3.
pub fn write_vdb_with_fields(
    path: &Path,
    grid: &Grid,
    data: &VdbFieldData<'_>,
    background: f32,
    compression: VdbCompression,
) -> Result<(), ExportError> {
    write_vdb_with_fields_transform(
        path,
        grid,
        data,
        background,
        compression,
        VdbTransform::default(),
    )
}

/// Writes selected fields into one OpenVDB file with a unit scale and up axis.
///
/// `transform.unit_scale` is metres per VDB unit: the stored voxel size is
/// `grid.cell_size / unit_scale`. A Z-up transform swaps Y and Z in the grid
/// size, index order and velocity components. The default transform keeps the
/// bytes unchanged, including the compact layout for density and temperature.
pub fn write_vdb_with_fields_transform(
    path: &Path,
    grid: &Grid,
    data: &VdbFieldData<'_>,
    background: f32,
    compression: VdbCompression,
    transform: VdbTransform,
) -> Result<(), ExportError> {
    let bytes = encode_vdb_with_fields_transform(grid, data, background, compression, transform)?;
    create_parent(path)?;
    fs::write(path, &bytes).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Encodes selected fields into OpenVDB bytes in memory, with the same field,
/// transform, compression and compact-layout rules as
/// [`write_vdb_with_fields_transform`]. Both the desktop file writer and the
/// browser bridge call this one encoder, so neither carries a second layout.
pub fn encode_vdb_with_fields_transform(
    grid: &Grid,
    data: &VdbFieldData<'_>,
    background: f32,
    compression: VdbCompression,
    transform: VdbTransform,
) -> Result<Vec<u8>, ExportError> {
    validate_fields(grid, data, background)?;
    transform
        .validate()
        .map_err(|message| ExportError::VdbEncode { message })?;
    transform
        .checked_file_voxel_size(grid.cell_size)
        .map_err(|message| ExportError::VdbEncode { message })?;
    check_limits(grid.size)?;
    let fields = canonical_fields(data.fields);
    if transform.is_default()
        && fields == [VdbField::Density, VdbField::Temperature]
        && compression == VdbCompression::None
        && grid.size.iter().all(|&n| n <= MAX_SIZE)
    {
        return encode_compact(grid, data.density, data.temperature, background);
    }
    let grids = build_grids(grid, &fields, data, background, compression, transform);
    let options = WriteOptions {
        compression: compression.openvdb(),
        write_grid_stats: false,
    };
    let mut bytes = Vec::new();
    OpenVDB_rs::io::write_to(&mut bytes, &grids, &MetaMap::new(), &options).map_err(|error| {
        ExportError::VdbEncode {
            message: error.to_string(),
        }
    })?;
    Ok(bytes)
}

/// Canonical field order without duplicates.
pub fn canonical_fields(fields: &[VdbField]) -> Vec<VdbField> {
    let mut out = fields.to_vec();
    out.sort();
    out.dedup();
    out
}

fn validate_fields(
    grid: &Grid,
    data: &VdbFieldData<'_>,
    background: f32,
) -> Result<(), ExportError> {
    if grid.size.contains(&0) {
        return Err(ExportError::EmptyGrid { size: grid.size });
    }
    if !background.is_finite() {
        return Err(ExportError::VdbEncode {
            message: "background must be a finite number".to_string(),
        });
    }
    let fields = canonical_fields(data.fields);
    if fields.is_empty() {
        return Err(ExportError::VdbEncode {
            message: "select at least one VDB field".to_string(),
        });
    }
    let expected = grid.cell_count();
    for field in fields {
        let found = match field {
            VdbField::Density => data.density.len(),
            VdbField::Temperature => data.temperature.len(),
            VdbField::Fuel => data.fuel.len(),
            VdbField::Age => data.age.len(),
            VdbField::Velocity => data.velocity.len(),
        };
        if found != expected {
            return Err(ExportError::DimensionMismatch { expected, found });
        }
    }
    Ok(())
}

/// The file-side grid shape for an up axis. Z-up stores `(x, z, y)`.
fn transform_file_grid(grid: &Grid, up_axis: VdbUpAxis) -> Grid {
    let size = match up_axis {
        VdbUpAxis::Y => grid.size,
        VdbUpAxis::Z => [grid.size[0], grid.size[2], grid.size[1]],
    };
    Grid {
        size,
        cell_size: grid.cell_size,
    }
}

fn build_grids(
    grid: &Grid,
    fields: &[VdbField],
    data: &VdbFieldData<'_>,
    background: f32,
    compression: VdbCompression,
    transform: VdbTransform,
) -> Vec<AnyGrid> {
    let [nx, ny, nz] = grid.size;
    let file_grid = transform_file_grid(grid, transform.up_axis);
    let z_up = transform.up_axis == VdbUpAxis::Z;
    let scalar_class = scalar_class(compression);
    let mut grids: Vec<AnyGrid> = Vec::new();
    for field in fields {
        let file_coord = |x: u32, y: u32, z: u32| {
            if z_up {
                OpenVDB_rs::math::Coord::new(x as i32, z as i32, y as i32)
            } else {
                OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32)
            }
        };
        match field {
            VdbField::Velocity => {
                let mut velocity = new_velocity_grid(&file_grid, transform);
                for z in 0..nz {
                    for y in 0..ny {
                        for x in 0..nx {
                            let index = (x + nx * (y + ny * z)) as usize;
                            let value = data.velocity[index];
                            if value != [0.0; 3] {
                                let vector = if z_up {
                                    Vec3::new(value[0], value[2], value[1])
                                } else {
                                    Vec3::new(value[0], value[1], value[2])
                                };
                                velocity.set_value(&file_coord(x, y, z), vector);
                            }
                        }
                    }
                }
                grids.push(velocity.into());
            }
            scalar => {
                let (name, values) = match scalar {
                    VdbField::Density => ("density", data.density),
                    VdbField::Temperature => ("temperature", data.temperature),
                    VdbField::Fuel => ("fuel", data.fuel),
                    VdbField::Age => ("age", data.age),
                    VdbField::Velocity => unreachable!("handled above"),
                };
                let mut out = new_scalar_grid(
                    name,
                    &file_grid,
                    background,
                    compression,
                    scalar_class,
                    transform,
                );
                for z in 0..nz {
                    for y in 0..ny {
                        for x in 0..nx {
                            let index = (x + nx * (y + ny * z)) as usize;
                            let value = values[index];
                            if value != background {
                                out.set_value(&file_coord(x, y, z), value);
                            }
                        }
                    }
                }
                grids.push(out.into());
            }
        }
    }
    grids
}

/// Writes density and temperature to `path` with a zero background.
pub fn write_vdb(path: &Path, grid: &Grid, volume: &Volume) -> Result<(), ExportError> {
    write_vdb_with_background(path, grid, volume, 0.0)
}

/// Writes density and temperature with a chosen background value.
///
/// A volume that equals `background` everywhere has no leaves. The file then
/// stores only the background, not a block of zeros.
pub fn write_vdb_with_background(
    path: &Path,
    grid: &Grid,
    volume: &Volume,
    background: f32,
) -> Result<(), ExportError> {
    write_vdb_with_options(path, grid, volume, background, VdbCompression::None)
}

/// Writes density, temperature and (when present) velocity with a chosen
/// compression and background.
pub fn write_vdb_with_options(
    path: &Path,
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
) -> Result<(), ExportError> {
    write_vdb_with_options_transform(
        path,
        grid,
        volume,
        background,
        compression,
        VdbTransform::default(),
    )
}

/// Like [`write_vdb_with_options`], with a unit scale and up axis.
pub fn write_vdb_with_options_transform(
    path: &Path,
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
    transform: VdbTransform,
) -> Result<(), ExportError> {
    validate(grid, volume)?;
    transform
        .validate()
        .map_err(|message| ExportError::VdbEncode { message })?;
    transform
        .checked_file_voxel_size(grid.cell_size)
        .map_err(|message| ExportError::VdbEncode { message })?;
    check_limits(grid.size)?;
    let has_velocity = volume
        .velocity
        .iter()
        .any(|value| value.iter().any(|axis| *axis != 0.0));
    let compact = transform.is_default()
        && compression == VdbCompression::None
        && !has_velocity
        && grid.size.iter().all(|&n| n <= MAX_SIZE);
    create_parent(path)?;
    if compact {
        let bytes = encode_compact(grid, &volume.density, &volume.temperature, background)?;
        return fs::write(path, &bytes).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        });
    }
    let grids = dense_grids(
        grid,
        volume,
        background,
        compression,
        has_velocity,
        transform,
    );
    write_grids_file(path, &grids, compression)
}

/// Creates the parent folder of `path` when it does not exist yet.
fn create_parent(path: &Path) -> Result<(), ExportError> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    Ok(())
}

/// Refuses a grid over the documented limit: `MAX_AXIS` cells on one axis and
/// `MAX_CELLS` cells in total.
fn check_limits(size: [u32; 3]) -> Result<(), ExportError> {
    let cells = u64::from(size[0]) * u64::from(size[1]) * u64::from(size[2]);
    if size.iter().any(|&n| n > MAX_AXIS) || cells > MAX_CELLS {
        return Err(ExportError::GridTooLarge { size });
    }
    Ok(())
}

/// Writes built grids to a file through OpenVDB-rs.
fn write_grids_file(
    path: &Path,
    grids: &[AnyGrid],
    compression: VdbCompression,
) -> Result<(), ExportError> {
    let options = WriteOptions {
        compression: compression.openvdb(),
        write_grid_stats: false,
    };
    let file = File::create(path).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    let mut writer = BufWriter::new(file);
    OpenVDB_rs::io::write_to(&mut writer, grids, &MetaMap::new(), &options).map_err(|error| {
        ExportError::VdbEncode {
            message: error.to_string(),
        }
    })?;
    writer.flush().map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Encodes the compact layout for uncompressed density and temperature.
fn encode_compact(
    grid: &Grid,
    density: &[f32],
    temperature: &[f32],
    background: f32,
) -> Result<Vec<u8>, ExportError> {
    let mut out = Bytes::default();
    out.raw(&MAGIC);
    out.u32(FILE_VERSION);
    out.u32(LIBRARY_VERSION.0);
    out.u32(LIBRARY_VERSION.1);
    out.u8(0); // no grid offsets
    out.raw(UUID.as_bytes());
    out.u32(0); // file metadata entries
    out.u32(2); // grid count
    write_grid(&mut out, "density", grid, density, background)?;
    write_grid(&mut out, "temperature", grid, temperature, background)?;
    Ok(out.bytes)
}

/// Encodes a VDB file in memory. The tests use this to parse it back.
pub fn encode_vdb(grid: &Grid, volume: &Volume, background: f32) -> Result<Vec<u8>, ExportError> {
    encode_vdb_with_options(grid, volume, background, VdbCompression::None)
}

/// Encodes the compact uncompressed layout with density and temperature grids
/// only (no velocity), up to 128 cells on an axis.
///
/// The WebAssembly bridge uses this path because the OpenVDB-rs archive writer
/// reads the system clock for its UUID, which traps on `wasm32-unknown-unknown`.
/// The bytes are a valid OpenVDB 224 file with the same two grids the desktop
/// compact writer produces for a volume without velocity.
pub fn encode_vdb_compact(
    grid: &Grid,
    density: &[f32],
    temperature: &[f32],
    background: f32,
) -> Result<Vec<u8>, ExportError> {
    let cells = grid.cell_count();
    let volume = Volume {
        density: density.to_vec(),
        temperature: temperature.to_vec(),
        velocity: vec![[0.0; 3]; cells],
    };
    validate(grid, &volume)?;
    check_limits(grid.size)?;
    if grid.size.iter().any(|&n| n > MAX_SIZE) {
        return Err(ExportError::VdbEncode {
            message: format!(
                "compact VDB encoding supports up to {MAX_SIZE} cells on an axis, got {:?}",
                grid.size
            ),
        });
    }
    encode_compact(grid, density, temperature, background)
}

/// Encodes the compact two-grid layout with a scene unit scale and up axis.
///
/// The stored voxel size is `cell_size / unit_scale` and a Z-up transform
/// swaps Y and Z in the grid shape and values, matching the desktop writer.
pub fn encode_vdb_compact_with_transform(
    grid: &Grid,
    density: &[f32],
    temperature: &[f32],
    background: f32,
    transform: VdbTransform,
) -> Result<Vec<u8>, ExportError> {
    transform
        .validate()
        .map_err(|message| ExportError::VdbEncode { message })?;
    transform
        .checked_file_voxel_size(grid.cell_size)
        .map_err(|message| ExportError::VdbEncode { message })?;
    if transform.is_default() {
        return encode_vdb_compact(grid, density, temperature, background);
    }
    let cells = grid.cell_count();
    let volume = Volume {
        density: density.to_vec(),
        temperature: temperature.to_vec(),
        velocity: vec![[0.0; 3]; cells],
    };
    validate(grid, &volume)?;
    check_limits(grid.size)?;
    if grid.size.iter().any(|&n| n > MAX_SIZE) {
        return Err(ExportError::VdbEncode {
            message: format!(
                "compact VDB encoding supports up to {MAX_SIZE} cells on an axis, got {:?}",
                grid.size
            ),
        });
    }
    let file_size = transform_file_grid(grid, transform.up_axis).size;
    let file_grid = Grid {
        size: file_size,
        cell_size: transform.file_voxel_size(grid.cell_size),
    };
    let reorder = |values: &[f32]| -> Vec<f32> {
        if transform.up_axis == VdbUpAxis::Y {
            return values.to_vec();
        }
        let [nx, ny, nz] = grid.size;
        let mut out = vec![background; values.len()];
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let scene = (x + nx * (y + ny * z)) as usize;
                    let file = (x + nx * (z + nz * y)) as usize;
                    out[file] = values[scene];
                }
            }
        }
        out
    };
    encode_compact(
        &file_grid,
        &reorder(density),
        &reorder(temperature),
        background,
    )
}

/// Encodes a VDB file in memory with a chosen compression.
pub fn encode_vdb_with_options(
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
) -> Result<Vec<u8>, ExportError> {
    validate(grid, volume)?;
    check_limits(grid.size)?;
    let has_velocity = volume
        .velocity
        .iter()
        .any(|value| value.iter().any(|axis| *axis != 0.0));
    let mut fields = vec![VdbField::Density, VdbField::Temperature];
    if has_velocity {
        fields.push(VdbField::Velocity);
    }
    let data = VdbFieldData {
        fields: &fields,
        density: &volume.density,
        temperature: &volume.temperature,
        fuel: &[],
        age: &[],
        velocity: &volume.velocity,
    };
    encode_vdb_with_fields_transform(
        grid,
        &data,
        background,
        compression,
        VdbTransform::default(),
    )
}

/// Builds the OpenVDB-rs grids from one dense volume. File-level statistics
/// are off so the saved bounding box is the full grid even when it is uniform.
fn dense_grids(
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
    has_velocity: bool,
    transform: VdbTransform,
) -> Vec<AnyGrid> {
    let mut fields = vec![VdbField::Density, VdbField::Temperature];
    if has_velocity {
        fields.push(VdbField::Velocity);
    }
    let data = VdbFieldData {
        fields: &fields,
        density: &volume.density,
        temperature: &volume.temperature,
        fuel: &[],
        age: &[],
        velocity: &volume.velocity,
    };
    build_grids(grid, &fields, &data, background, compression, transform)
}

/// OpenVDB never applies Zip to fog-volume grids. Keep the fog-volume class
/// for none and Blosc, and use unknown class when Zip is requested so the file
/// really carries Zip data.
fn scalar_class(compression: VdbCompression) -> OpenVDB_rs::grid::GridClass {
    if compression == VdbCompression::Zip {
        OpenVDB_rs::grid::GridClass::Unknown
    } else {
        OpenVDB_rs::grid::GridClass::FogVolume
    }
}

fn new_scalar_grid(
    name: &str,
    grid: &Grid,
    background: f32,
    compression: VdbCompression,
    class: OpenVDB_rs::grid::GridClass,
    transform: VdbTransform,
) -> FloatGrid {
    let mut out = FloatGrid::new(background).with_name(name);
    out.set_transform(Transform::linear(f64::from(
        transform.file_voxel_size(grid.cell_size),
    )));
    out.set_grid_class(class);
    add_full_bbox(out.metadata_mut(), grid, compression);
    out
}

fn new_velocity_grid(grid: &Grid, transform: VdbTransform) -> Vec3SGrid {
    let mut velocity = Vec3SGrid::new(Vec3::new(0.0, 0.0, 0.0)).with_name("velocity");
    velocity.set_transform(Transform::linear(f64::from(
        transform.file_voxel_size(grid.cell_size),
    )));
    velocity.set_grid_class(OpenVDB_rs::grid::GridClass::Unknown);
    velocity.set_vector_type(OpenVDB_rs::grid::VecType::ContravariantRelative);
    add_full_bbox(velocity.metadata_mut(), grid, VdbCompression::None);
    velocity
}

/// A chunked OpenVDB writer: the caller feeds one z-slab at a time.
///
/// No dense volume is held by the writer. Only voxels that differ from
/// `background` go into the sparse tree, so a big grid costs memory in
/// proportion to its active voxels plus the one slab the caller passes in.
/// The documented limit is 512 cells on one axis and 512^3 cells in total.
pub struct VdbSlabWriter {
    path: PathBuf,
    grid: Grid,
    background: f32,
    compression: VdbCompression,
    next_z: u32,
    density: FloatGrid,
    temperature: FloatGrid,
    velocity: Option<Vec3SGrid>,
}

impl VdbSlabWriter {
    /// Opens a writer for `grid`. `has_velocity` adds a velocity grid and
    /// expects `write_velocity_slab` for every slab.
    pub fn create(
        path: impl Into<PathBuf>,
        grid: Grid,
        background: f32,
        compression: VdbCompression,
        has_velocity: bool,
    ) -> Result<Self, ExportError> {
        if grid.size.contains(&0) {
            return Err(ExportError::EmptyGrid { size: grid.size });
        }
        check_limits(grid.size)?;
        if !background.is_finite() {
            return Err(ExportError::VdbEncode {
                message: "background must be a finite number".to_string(),
            });
        }
        let class = scalar_class(compression);
        Ok(Self {
            path: path.into(),
            grid,
            background,
            compression,
            next_z: 0,
            density: new_scalar_grid(
                "density",
                &grid,
                background,
                compression,
                class,
                VdbTransform::default(),
            ),
            temperature: new_scalar_grid(
                "temperature",
                &grid,
                background,
                compression,
                class,
                VdbTransform::default(),
            ),
            velocity: has_velocity.then(|| new_velocity_grid(&grid, VdbTransform::default())),
        })
    }

    /// Number of slabs written so far.
    pub fn slabs_written(&self) -> u32 {
        self.next_z
    }

    /// Writes slab `z` with `nx * ny` density and temperature values in
    /// x-major order. Slabs must arrive in order, 0 upward.
    pub fn write_slab(
        &mut self,
        z: u32,
        density: &[f32],
        temperature: &[f32],
    ) -> Result<(), ExportError> {
        let [nx, ny, nz] = self.grid.size;
        if z != self.next_z {
            return Err(ExportError::VdbEncode {
                message: format!(
                    "slab {z} arrived out of order; expected slab {}",
                    self.next_z
                ),
            });
        }
        if z >= nz {
            return Err(ExportError::VdbEncode {
                message: format!("slab {z} is past the last slab {}", nz - 1),
            });
        }
        let expected = nx as usize * ny as usize;
        for found in [density.len(), temperature.len()] {
            if found != expected {
                return Err(ExportError::DimensionMismatch { expected, found });
            }
        }
        let background = self.background;
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * y) as usize;
                let coord = OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32);
                let d = density[index];
                if d != background {
                    self.density.set_value(&coord, d);
                }
                let t = temperature[index];
                if t != background {
                    self.temperature.set_value(&coord, t);
                }
            }
        }
        self.next_z += 1;
        Ok(())
    }

    /// Writes slab `z` of the velocity grid, `nx * ny` triples in x-major order.
    pub fn write_velocity_slab(
        &mut self,
        z: u32,
        velocity: &[[f32; 3]],
    ) -> Result<(), ExportError> {
        let [nx, ny, nz] = self.grid.size;
        if self.velocity.is_none() {
            return Err(ExportError::VdbEncode {
                message: "this writer has no velocity grid".to_string(),
            });
        }
        if z >= nz || z > self.next_z {
            return Err(ExportError::VdbEncode {
                message: format!("velocity slab {z} does not fit the slabs written so far"),
            });
        }
        let expected = nx as usize * ny as usize;
        if velocity.len() != expected {
            return Err(ExportError::DimensionMismatch {
                expected,
                found: velocity.len(),
            });
        }
        let grid = self.velocity.as_mut().expect("checked above");
        for y in 0..ny {
            for x in 0..nx {
                let value = velocity[(x + nx * y) as usize];
                if value != [0.0; 3] {
                    grid.set_value(
                        &OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32),
                        Vec3::new(value[0], value[1], value[2]),
                    );
                }
            }
        }
        Ok(())
    }

    /// Writes the file. Every slab must have been written first.
    pub fn finish(self) -> Result<PathBuf, ExportError> {
        let [_, _, nz] = self.grid.size;
        if self.next_z != nz {
            return Err(ExportError::VdbEncode {
                message: format!(
                    "only {} of {nz} slabs were written; call write_slab for every z",
                    self.next_z
                ),
            });
        }
        let mut grids: Vec<AnyGrid> = vec![self.density.into(), self.temperature.into()];
        if let Some(velocity) = self.velocity {
            grids.push(velocity.into());
        }
        create_parent(&self.path)?;
        write_grids_file(&self.path, &grids, self.compression)?;
        Ok(self.path)
    }
}

/// Adds the full grid extent and compression label to a grid's metadata, so
/// the reader knows the shape even when every voxel equals the background.
fn add_full_bbox(meta: &mut MetaMap, grid: &Grid, compression: VdbCompression) {
    let [nx, ny, nz] = grid.size;
    meta.insert(
        meta_names::FILE_BBOX_MIN,
        MetaValue::Vec3i(Vec3i::new(0, 0, 0)),
    );
    meta.insert(
        meta_names::FILE_BBOX_MAX,
        MetaValue::Vec3i(Vec3i::new(nx as i32 - 1, ny as i32 - 1, nz as i32 - 1)),
    );
    meta.insert(
        meta_names::FILE_COMPRESSION,
        MetaValue::String(compression.name().to_string()),
    );
    meta.insert(meta_names::SAVE_HALF_FLOAT, MetaValue::Bool(false));
}

fn validate(grid: &Grid, volume: &Volume) -> Result<(), ExportError> {
    if grid.size.contains(&0) {
        return Err(ExportError::EmptyGrid { size: grid.size });
    }
    let expected = grid.cell_count();
    for found in [
        volume.density.len(),
        volume.temperature.len(),
        volume.velocity.len(),
    ] {
        if found != expected {
            return Err(ExportError::DimensionMismatch { expected, found });
        }
    }
    Ok(())
}

fn write_grid(
    out: &mut Bytes,
    name: &str,
    grid: &Grid,
    values: &[f32],
    background: f32,
) -> Result<(), ExportError> {
    let [nx, ny, nz] = grid.size;
    out.name(name);
    out.name("Tree_float_5_4_3");
    out.name(""); // no instance parent
    let descriptor_start = out.bytes.len() as u64 + 24;
    out.u64(descriptor_start);
    out.u64(0);
    out.u64(0);
    out.u32(0); // no compression
    write_metadata(out, name, grid);
    write_transform(out, grid.cell_size);

    // Leaves that hold at least one value different from the background.
    let mut leaves = Vec::new();
    let leaf_span = MAX_SIZE / 8;
    for lx in 0..leaf_span {
        for ly in 0..leaf_span {
            for lz in 0..leaf_span {
                if leaf_has_data(grid.size, values, background, [lx, ly, lz]) {
                    leaves.push((lx, ly, lz));
                }
            }
        }
    }

    // Root node.
    out.u32(1);
    out.f32(background);
    out.u32(0); // no root tiles
    out.u32(u32::from(!leaves.is_empty()));
    if leaves.is_empty() {
        return Ok(());
    }

    // One 32^3 node at the origin, with one 16^3 child.
    out.i32(0);
    out.i32(0);
    out.i32(0);
    let mut mask5 = [0u64; 512];
    mask5[0] = 1;
    for word in mask5 {
        out.u64(word);
    }
    for _ in 0..512 {
        out.u64(0);
    }
    out.u8(NO_COMPRESSION);
    for _ in 0..32768 {
        out.f32(0.0);
    }

    // The 16^3 node holds every leaf of the grid.
    let mut mask4 = [0u64; 64];
    for &(lx, ly, lz) in &leaves {
        let bit = lz + ly * 16 + lx * 256;
        mask4[(bit / 64) as usize] |= 1u64 << (bit % 64);
    }
    for word in mask4 {
        out.u64(word);
    }
    for _ in 0..64 {
        out.u64(0);
    }
    out.u8(NO_COMPRESSION);
    for _ in 0..4096 {
        out.f32(0.0);
    }

    // Leaf topology. Every voxel in a present leaf is active.
    for _ in &leaves {
        for _ in 0..8 {
            out.u64(u64::MAX);
        }
    }

    // Leaf values, in the same order as the topology.
    let mut leaf = [background; 512];
    for &(lx, ly, lz) in &leaves {
        leaf.fill(background);
        for i in 0..8 {
            for j in 0..8 {
                for k in 0..8 {
                    let x = lx * 8 + i;
                    let y = ly * 8 + j;
                    let z = lz * 8 + k;
                    if x < nx && y < ny && z < nz {
                        leaf[(k + 8 * j + 64 * i) as usize] =
                            values[(x + nx * (y + ny * z)) as usize];
                    }
                }
            }
        }
        for _ in 0..8 {
            out.u64(u64::MAX);
        }
        out.u8(NO_COMPRESSION);
        for value in leaf {
            out.f32(value);
        }
    }
    Ok(())
}

fn leaf_has_data(size: [u32; 3], values: &[f32], background: f32, leaf: [u32; 3]) -> bool {
    let [nx, ny, nz] = size;
    let [lx, ly, lz] = leaf;
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..8 {
                let x = lx * 8 + i;
                let y = ly * 8 + j;
                let z = lz * 8 + k;
                if x >= nx || y >= ny || z >= nz {
                    continue;
                }
                let value = values[(x + nx * (y + ny * z)) as usize];
                if value != background {
                    return true;
                }
            }
        }
    }
    false
}

fn write_metadata(out: &mut Bytes, name: &str, grid: &Grid) {
    let [nx, ny, nz] = grid.size;
    let cell = grid.cell_size;
    out.u32(8);
    out.meta_string("name", name);
    out.meta_string("class", "fog volume");
    out.meta_string("file_compression", "none");
    out.meta_bool("is_saved_as_half_float", false);
    out.meta_vec3i("file_bbox_min", [0, 0, 0]);
    out.meta_vec3i(
        "file_bbox_max",
        [nx as i32 - 1, ny as i32 - 1, nz as i32 - 1],
    );
    out.meta_vec3s("world_bbox_min", [-0.5 * cell; 3]);
    out.meta_vec3s(
        "world_bbox_max",
        [
            (nx as f32 - 0.5) * cell,
            (ny as f32 - 0.5) * cell,
            (nz as f32 - 0.5) * cell,
        ],
    );
}

fn write_transform(out: &mut Bytes, cell: f32) {
    out.name("AffineMap");
    let s = cell as f64;
    for value in [
        s, 0.0, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, 0.0, 1.0,
    ] {
        out.f64(value);
    }
}

#[derive(Default)]
struct Bytes {
    bytes: Vec<u8>,
}

impl Bytes {
    fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    fn u32(&mut self, value: u32) {
        self.raw(&value.to_le_bytes());
    }

    fn i32(&mut self, value: i32) {
        self.raw(&value.to_le_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.raw(&value.to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        self.raw(&value.to_le_bytes());
    }

    fn f64(&mut self, value: f64) {
        self.raw(&value.to_le_bytes());
    }

    fn name(&mut self, value: &str) {
        self.u32(value.len() as u32);
        self.raw(value.as_bytes());
    }

    fn meta_string(&mut self, name: &str, value: &str) {
        self.name(name);
        self.name("string");
        self.name(value);
    }

    fn meta_bool(&mut self, name: &str, value: bool) {
        self.name(name);
        self.name("bool");
        self.u32(1);
        self.u8(u8::from(value));
    }

    fn meta_vec3i(&mut self, name: &str, value: [i32; 3]) {
        self.name(name);
        self.name("vec3i");
        self.u32(12);
        for item in value {
            self.i32(item);
        }
    }

    fn meta_vec3s(&mut self, name: &str, value: [f32; 3]) {
        self.name(name);
        self.name("vec3s");
        self.u32(12);
        for item in value {
            self.f32(item);
        }
    }
}

/// A VDB exporter for the frozen [`openember_core::Exporter`] trait.
#[derive(Debug, Default, Clone, Copy)]
pub struct VdbExporter;

impl openember_core::Exporter for VdbExporter {
    fn write(
        &self,
        volume: &Volume,
        grid: &Grid,
        path: &Path,
    ) -> Result<(), openember_core::IoError> {
        write_vdb(path, grid, volume).map_err(|error| openember_core::IoError::Write {
            path: path.to_path_buf(),
            source: std::io::Error::other(error.to_string()),
        })
    }
}
