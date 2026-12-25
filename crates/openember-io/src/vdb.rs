//! An OpenVDB writer for density, temperature and velocity grids.
//!
//! The plain uncompressed path for a density/temperature volume up to 128^3
//! keeps the original compact single-node writer, so its bytes stay identical
//! to the checked fixture. Every other case (a velocity grid, Zip or Blosc
//! compression, or any axis over 128 cells) goes through the OpenVDB-rs writer.
//! The dense volume holds at most 256 cells on one axis, matching the reader.

use std::fs;
use std::path::Path;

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
/// Largest grid the dense input volume can write, on one axis.
pub const MAX_AXIS: u32 = 256;
/// Largest number of cells the writer accepts.
const MAX_CELLS: u64 = 256 * 256 * 256;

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
    let bytes = encode_vdb_with_options(grid, volume, background, compression)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, &bytes).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Encodes a VDB file in memory. The tests use this to parse it back.
pub fn encode_vdb(grid: &Grid, volume: &Volume, background: f32) -> Result<Vec<u8>, ExportError> {
    encode_vdb_with_options(grid, volume, background, VdbCompression::None)
}

/// Encodes a VDB file in memory with a chosen compression.
pub fn encode_vdb_with_options(
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
) -> Result<Vec<u8>, ExportError> {
    validate(grid, volume)?;
    if grid.size.iter().any(|&n| n > MAX_AXIS) {
        return Err(ExportError::GridTooLarge { size: grid.size });
    }
    let cells = u64::from(grid.size[0]) * u64::from(grid.size[1]) * u64::from(grid.size[2]);
    if cells > MAX_CELLS {
        return Err(ExportError::GridTooLarge { size: grid.size });
    }
    let has_velocity = volume
        .velocity
        .iter()
        .any(|value| value.iter().any(|axis| *axis != 0.0));
    let compact = compression == VdbCompression::None
        && !has_velocity
        && grid.size.iter().all(|&n| n <= MAX_SIZE);
    if !compact {
        return encode_with_openvdb(grid, volume, background, compression, has_velocity);
    }
    let mut out = Bytes::default();
    out.raw(&MAGIC);
    out.u32(FILE_VERSION);
    out.u32(LIBRARY_VERSION.0);
    out.u32(LIBRARY_VERSION.1);
    out.u8(0); // no grid offsets
    out.raw(UUID.as_bytes());
    out.u32(0); // file metadata entries
    out.u32(2); // grid count
    write_grid(&mut out, "density", grid, &volume.density, background)?;
    write_grid(
        &mut out,
        "temperature",
        grid,
        &volume.temperature,
        background,
    )?;
    Ok(out.bytes)
}

/// Writes the grids with OpenVDB-rs: used for velocity, compression and grids
/// over 128 cells an axis. File-level statistics are off so the saved bounding
/// box is the full grid even when a grid is uniform.
fn encode_with_openvdb(
    grid: &Grid,
    volume: &Volume,
    background: f32,
    compression: VdbCompression,
    has_velocity: bool,
) -> Result<Vec<u8>, ExportError> {
    let [nx, ny, nz] = grid.size;
    let map_error = |error: OpenVDB_rs::io::Error| ExportError::VdbEncode {
        message: error.to_string(),
    };
    // OpenVDB itself never applies Zip to fog-volume grids. Keep the fog-volume
    // class for none and Blosc, and use unknown class when Zip is requested so
    // the file really carries Zip data.
    let scalar_class = if compression == VdbCompression::Zip {
        OpenVDB_rs::grid::GridClass::Unknown
    } else {
        OpenVDB_rs::grid::GridClass::FogVolume
    };
    let mut density = FloatGrid::new(background).with_name("density");
    density.set_transform(Transform::linear(f64::from(grid.cell_size)));
    density.set_grid_class(scalar_class);
    add_full_bbox(density.metadata_mut(), grid, compression);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let value = volume.density[index];
                if value != background {
                    density.set_value(
                        &OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32),
                        value,
                    );
                }
            }
        }
    }
    let mut temperature = FloatGrid::new(background).with_name("temperature");
    temperature.set_transform(Transform::linear(f64::from(grid.cell_size)));
    temperature.set_grid_class(scalar_class);
    add_full_bbox(temperature.metadata_mut(), grid, compression);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let value = volume.temperature[index];
                if value != background {
                    temperature.set_value(
                        &OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32),
                        value,
                    );
                }
            }
        }
    }
    let mut grids: Vec<AnyGrid> = vec![density.into(), temperature.into()];
    if has_velocity {
        let mut velocity = Vec3SGrid::new(Vec3::new(0.0, 0.0, 0.0)).with_name("velocity");
        velocity.set_transform(Transform::linear(f64::from(grid.cell_size)));
        velocity.set_grid_class(OpenVDB_rs::grid::GridClass::Unknown);
        velocity.set_vector_type(OpenVDB_rs::grid::VecType::ContravariantRelative);
        add_full_bbox(velocity.metadata_mut(), grid, compression);
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let index = (x + nx * (y + ny * z)) as usize;
                    let value = volume.velocity[index];
                    if value != [0.0; 3] {
                        velocity.set_value(
                            &OpenVDB_rs::math::Coord::new(x as i32, y as i32, z as i32),
                            Vec3::new(value[0], value[1], value[2]),
                        );
                    }
                }
            }
        }
        grids.push(velocity.into());
    }
    let options = WriteOptions {
        compression: compression.openvdb(),
        write_grid_stats: false,
    };
    let mut bytes = Vec::new();
    OpenVDB_rs::io::write_to(&mut bytes, &grids, &MetaMap::new(), &options).map_err(map_error)?;
    Ok(bytes)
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
