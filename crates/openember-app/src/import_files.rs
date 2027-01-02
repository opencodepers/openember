//! Reads the files the import nodes point at, and reports what failed.
//!
//! The volume reader accepts real OpenVDB files through
//! `openember_io::read_vdb` (OpenVDB version 220 to 225 files, including the
//! uncompressed files OpenEmber writes), and the older VDB-lite container:
//! the eight bytes `VDBLITE1`, three little-endian `u32` cell counts, a
//! little-endian `f32` cell size in metres, then one `f32` density per cell in
//! x-major order. VDB-lite stays for projects made before real VDB reading.

use std::path::{Path, PathBuf};

use openember_graph::camera::{BASE_EYE, ZOOM_MAX, ZOOM_MIN};
use openember_graph::params::{MeshFlowParams, MeshShape};
use openember_graph::{Document, NodeId, NodeKind, aim};

/// Magic at the start of a VDB-lite volume file.
pub(crate) const VDB_MAGIC: &[u8; 8] = b"VDBLITE1";

/// One density grid read from a file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VolumeGrid {
    /// Cells along x, y and z.
    pub size: [u32; 3],
    /// Width of one cell in metres.
    pub cell_size: f32,
    /// Density per cell, x-major.
    pub density: Vec<f32>,
    /// Temperature per cell from a real OpenVDB file, x-major. `None` when
    /// the file has no temperature grid or is a legacy VDB-lite container.
    pub temperature: Option<Vec<f32>>,
    /// Fuel per cell from a real OpenVDB file, x-major. `None` when the file
    /// has no fuel grid or is a legacy VDB-lite container.
    pub fuel: Option<Vec<f32>>,
}

impl VolumeGrid {
    /// Smallest density in the file.
    #[cfg(test)]
    pub fn minimum(&self) -> f32 {
        self.density.iter().copied().fold(f32::INFINITY, f32::min)
    }

    /// Largest density in the file.
    #[cfg(test)]
    pub fn maximum(&self) -> f32 {
        self.density.iter().copied().fold(0.0f32, f32::max)
    }

    /// Scalar grid names present in the file, in canonical order.
    pub fn grid_names(&self) -> Vec<String> {
        let mut names = vec!["density".to_string()];
        if self.temperature.is_some() {
            names.push("temperature".to_string());
        }
        if self.fuel.is_some() {
            names.push("fuel".to_string());
        }
        names
    }

    /// Values of one named scalar grid. `None` when the file has no grid of
    /// that name.
    pub fn values_for_grid(&self, grid: &str) -> Option<&[f32]> {
        match grid.trim() {
            "density" => Some(&self.density),
            "temperature" => self.temperature.as_deref(),
            "fuel" => self.fuel.as_deref(),
            _ => None,
        }
    }

    /// Values of the grid this import source reads with no remapping.
    #[allow(dead_code)]
    pub fn values_for(&self, source: openember_graph::VdbSource) -> Option<&[f32]> {
        self.values_for_grid(source.grid_name())
    }

    /// Writes the cells that pass `threshold` into a volume of `grid_size`,
    /// with `scale` and `offset` placing the file in the box. Nearest sampling
    /// and union composition are used.
    #[allow(dead_code)]
    pub fn write_into(
        &self,
        density: &mut [f32],
        grid_size: [u32; 3],
        cell_size: f32,
        scale: f32,
        threshold: f32,
        offset: [f32; 3],
    ) {
        self.write_values_into(
            &self.density,
            density,
            grid_size,
            cell_size,
            scale,
            threshold,
            offset,
        );
    }

    /// Writes one scalar field of the file into `out` with nearest sampling
    /// and union composition.
    #[allow(clippy::too_many_arguments)]
    pub fn write_values_into(
        &self,
        values: &[f32],
        out: &mut [f32],
        grid_size: [u32; 3],
        cell_size: f32,
        scale: f32,
        threshold: f32,
        offset: [f32; 3],
    ) -> bool {
        self.resample_into(
            values,
            out,
            grid_size,
            cell_size,
            scale,
            threshold,
            offset,
            openember_graph::VdbResample::Nearest,
            openember_graph::VdbComposite::Union,
        )
    }

    /// Samples one scalar field at scene cell centres and composes it into
    /// `out`.
    ///
    /// Sampling uses the source cell size in metres: a scene cell at `p` maps
    /// to source index `(p - offset) / (cell_size * scale) + (size - 1) / 2`.
    /// `nearest` rounds that index; `trilinear` blends the eight neighbouring
    /// cells. A point outside the source extent has no imported value. Values
    /// below `threshold` and exact zeros have no imported value. Composition
    /// modes are union (imported value replaces the scene value where it has a
    /// value), add (scene plus imported) and max (larger value kept).
    #[allow(clippy::too_many_arguments)]
    pub fn resample_into(
        &self,
        values: &[f32],
        out: &mut [f32],
        grid_size: [u32; 3],
        cell_size: f32,
        scale: f32,
        threshold: f32,
        offset: [f32; 3],
        resample: openember_graph::VdbResample,
        composite: openember_graph::VdbComposite,
    ) -> bool {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let source_cell = self.cell_size * scale;
        if !source_cell.is_finite() || source_cell <= 0.0 || self.size.contains(&0) {
            return false;
        }
        let target_cells = grid_size[0] as usize * grid_size[1] as usize * grid_size[2] as usize;
        if out.len() != target_cells
            || values.len() != self.size[0] as usize * self.size[1] as usize * self.size[2] as usize
        {
            return false;
        }
        let extent = [
            grid_size[0] as f32 * cell_size,
            grid_size[1] as f32 * cell_size,
            grid_size[2] as f32 * cell_size,
        ];
        let half = [
            (self.size[0] as f32 - 1.0) * 0.5,
            (self.size[1] as f32 - 1.0) * 0.5,
            (self.size[2] as f32 - 1.0) * 0.5,
        ];
        let mut changed = false;
        for z in 0..grid_size[2] {
            for y in 0..grid_size[1] {
                for x in 0..grid_size[0] {
                    let point = [
                        (x as f32 + 0.5) * cell_size - extent[0] * 0.5,
                        (y as f32 + 0.5) * cell_size - extent[1] * 0.5,
                        (z as f32 + 0.5) * cell_size - extent[2] * 0.5,
                    ];
                    let index = [
                        (point[0] - offset[0]) / source_cell + half[0],
                        (point[1] - offset[1]) / source_cell + half[1],
                        (point[2] - offset[2]) / source_cell + half[2],
                    ];
                    let sample = match resample {
                        openember_graph::VdbResample::Nearest => {
                            nearest_sample(values, self.size, index)
                        }
                        openember_graph::VdbResample::Trilinear => {
                            trilinear_sample(values, self.size, index)
                        }
                    };
                    let Some(value) = sample else {
                        continue;
                    };
                    if value < threshold || value == 0.0 {
                        continue;
                    }
                    let target = x as usize
                        + grid_size[0] as usize * (y as usize + grid_size[1] as usize * z as usize);
                    let before = out[target];
                    out[target] = match composite {
                        openember_graph::VdbComposite::Union => value,
                        openember_graph::VdbComposite::Add => before + value,
                        openember_graph::VdbComposite::Max => before.max(value),
                    };
                    changed |= out[target] != before;
                }
            }
        }
        changed
    }
}

/// One source cell by nearest index. `None` outside the source extent.
fn nearest_sample(values: &[f32], size: [u32; 3], index: [f32; 3]) -> Option<f32> {
    let mut cell = [0usize; 3];
    for axis in 0..3 {
        if index[axis] < -0.5 || index[axis] > size[axis] as f32 - 0.5 {
            return None;
        }
        cell[axis] = (index[axis] + 0.5)
            .floor()
            .clamp(0.0, size[axis] as f32 - 1.0) as usize;
    }
    let at = cell[0] + size[0] as usize * (cell[1] + size[1] as usize * cell[2]);
    values.get(at).copied()
}

/// Trilinear blend of the eight source cells around `index`. `None` outside
/// the source extent.
fn trilinear_sample(values: &[f32], size: [u32; 3], index: [f32; 3]) -> Option<f32> {
    let mut low = [0usize; 3];
    let mut high = [0usize; 3];
    let mut t = [0.0f32; 3];
    for axis in 0..3 {
        if index[axis] < -0.5 || index[axis] > size[axis] as f32 - 0.5 {
            return None;
        }
        let base = index[axis].floor();
        t[axis] = index[axis] - base;
        low[axis] = base.clamp(0.0, size[axis] as f32 - 1.0) as usize;
        high[axis] = (base + 1.0).clamp(0.0, size[axis] as f32 - 1.0) as usize;
    }
    let at =
        |x: usize, y: usize, z: usize| values[x + size[0] as usize * (y + size[1] as usize * z)];
    let x00 = at(low[0], low[1], low[2]) * (1.0 - t[0]) + at(high[0], low[1], low[2]) * t[0];
    let x10 = at(low[0], high[1], low[2]) * (1.0 - t[0]) + at(high[0], high[1], low[2]) * t[0];
    let x01 = at(low[0], low[1], high[2]) * (1.0 - t[0]) + at(high[0], low[1], high[2]) * t[0];
    let x11 = at(low[0], high[1], high[2]) * (1.0 - t[0]) + at(high[0], high[1], high[2]) * t[0];
    let y0 = x00 * (1.0 - t[1]) + x10 * t[1];
    let y1 = x01 * (1.0 - t[1]) + x11 * t[1];
    Some(y0 * (1.0 - t[2]) + y1 * t[2])
}

/// A camera shot read from a JSON file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CameraShot {
    /// Where the camera stands, in metres from the centre of the box.
    pub position: [f32; 3],
    /// The point it looks at.
    pub target: [f32; 3],
    /// Field of view across the frame, in degrees.
    pub field_of_view: f32,
}

/// The JSON shape of a camera file. `fov` and `field_of_view` both work.
#[derive(serde::Deserialize)]
struct CameraFile {
    position: [f32; 3],
    target: [f32; 3],
    #[serde(alias = "field_of_view", alias = "fov_degrees")]
    fov: f32,
}

/// Reads a camera file. The error names the file and the reason.
pub(crate) fn read_camera(path: &Path) -> Result<CameraShot, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read camera {}: {error}", path.display()))?;
    let file: CameraFile = serde_json::from_str(&text)
        .map_err(|error| format!("camera {} is not valid JSON: {error}", path.display()))?;
    if !file.position.iter().all(|value| value.is_finite())
        || !file.target.iter().all(|value| value.is_finite())
    {
        return Err(format!(
            "camera {} has a position that is not a number",
            path.display()
        ));
    }
    if !file.fov.is_finite() || file.fov <= 1.0 || file.fov >= 170.0 {
        return Err(format!(
            "camera {} needs a field of view between 1 and 170 degrees, found {}",
            path.display(),
            file.fov
        ));
    }
    Ok(CameraShot {
        position: file.position,
        target: file.target,
        field_of_view: file.fov,
    })
}

/// Reads an OpenVDB or VDB-lite volume file. The error names the file and the
/// reason.
#[cfg(test)]
pub(crate) fn read_volume(path: &Path) -> Result<VolumeGrid, String> {
    read_volume_with_transform(path, openember_io::VdbTransform::default())
}

/// The VDB transform stored on a VDB Import node. A bad row falls back to the
/// default metres and Y up instead of failing the whole load.
fn import_transform(params: &openember_graph::VdbImportParams) -> openember_io::VdbTransform {
    let unit_scale = if params.unit_scale.is_finite() && params.unit_scale > 0.0 {
        params.unit_scale
    } else {
        1.0
    };
    openember_io::VdbTransform {
        unit_scale,
        up_axis: openember_io::VdbUpAxis::from_name(&params.up_axis)
            .unwrap_or(openember_io::VdbUpAxis::Y),
    }
}

/// Reads a volume file with a scene unit scale and up axis, mapping its stored
/// voxel size and axes back to scene metres and Y up.
pub(crate) fn read_volume_with_transform(
    path: &Path,
    transform: openember_io::VdbTransform,
) -> Result<VolumeGrid, String> {
    transform
        .validate()
        .map_err(|error| format!("volume {}: {error}", path.display()))?;
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read volume {}: {error}", path.display()))?;
    if bytes.len() >= 4 && bytes[..4] == [0x20, 0x42, 0x44, 0x56] {
        // A real OpenVDB file starts with the magic number 0x56444220.
        let decoded = openember_io::read_vdb_with_transform(path, transform)
            .map_err(|error| format!("cannot read volume {}: {error}", path.display()))?;
        return Ok(VolumeGrid {
            size: decoded.grid.size,
            cell_size: decoded.grid.cell_size,
            density: decoded.volume.density,
            temperature: decoded
                .temperature
                .as_ref()
                .map(|_| decoded.volume.temperature),
            fuel: decoded.fuel_values,
        });
    }
    if bytes.len() < 24 {
        return Err(format!(
            "volume {} is too short to be a VDB-lite file",
            path.display()
        ));
    }
    if &bytes[..8] != VDB_MAGIC {
        return Err(format!(
            "volume {} is not an OpenVDB file and has no VDBLITE1 header",
            path.display()
        ));
    }
    let word =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let size = [word(8), word(12), word(16)];
    if size.contains(&0) || size.iter().any(|axis| *axis > 512) {
        return Err(format!(
            "volume {} has a size of {}×{}×{} cells; each side must be 1 to 512",
            path.display(),
            size[0],
            size[1],
            size[2]
        ));
    }
    let cell_size = f32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if !cell_size.is_finite() || cell_size <= 0.0 {
        return Err(format!(
            "volume {} has a cell size of {cell_size}, which must be positive",
            path.display()
        ));
    }
    let cells = size[0] as usize * size[1] as usize * size[2] as usize;
    let expected = 24 + cells * 4;
    if bytes.len() < expected {
        return Err(format!(
            "volume {} is cut short: {} cells need {expected} bytes, found {}",
            path.display(),
            cells,
            bytes.len()
        ));
    }
    let mut density = Vec::with_capacity(cells);
    for index in 0..cells {
        let at = 24 + index * 4;
        density.push(f32::from_le_bytes([
            bytes[at],
            bytes[at + 1],
            bytes[at + 2],
            bytes[at + 3],
        ]));
    }
    if !density.iter().all(|value| value.is_finite()) {
        return Err(format!(
            "volume {} holds a density that is not a number",
            path.display()
        ));
    }
    let world_cell = transform.world_cell_size(cell_size);
    if !world_cell.is_finite() || world_cell <= 0.0 {
        return Err(format!(
            "volume {} has a scene cell size of {world_cell} metres at unit scale {}; it must be finite and positive",
            path.display(),
            transform.unit_scale
        ));
    }
    let (size, density) = if transform.up_axis == openember_io::VdbUpAxis::Z {
        let [nx, file_y, file_z] = size;
        let (ny, nz) = (file_z, file_y);
        let mut scene = vec![0.0f32; density.len()];
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let world = (x + nx * (y + ny * z)) as usize;
                    let file = (x + nx * (z + nz * y)) as usize;
                    scene[world] = density[file];
                }
            }
        }
        ([nx, ny, nz], scene)
    } else {
        (size, density)
    };
    Ok(VolumeGrid {
        size,
        cell_size: world_cell,
        density,
        temperature: None,
        fuel: None,
    })
}

/// A volume file ready to write into the box.
pub(crate) struct VolumeSeed {
    /// The grid as it was read.
    pub grid: VolumeGrid,
    /// Which simulation field the imported scalar grid feeds.
    pub source: openember_graph::VdbSource,
    /// Which file grid drives each field.
    pub field_map: openember_graph::VdbFieldMap,
    /// Nearest or trilinear sampling onto the scene grid.
    pub resample: openember_graph::VdbResample,
    /// How the imported volume combines with the simulation volume.
    pub composite: openember_graph::VdbComposite,
    /// How much of the file goes into the box.
    pub scale: f32,
    /// Cells under this threshold stay out.
    pub threshold: f32,
    /// Where the grid sits, in metres from the centre of the box.
    pub offset: [f32; 3],
}

/// Converts a VDB Import parameter block and its file into a seed.
fn seed_from_params(
    root: &Path,
    params: &openember_graph::VdbImportParams,
    timeline_frame: u32,
) -> Option<VolumeSeed> {
    let (_, shown) = params.path_at(timeline_frame);
    let grid = read_volume_with_transform(&resolve(root, &shown), import_transform(params)).ok()?;
    Some(VolumeSeed {
        grid,
        source: params.source,
        field_map: params.field_map.clone(),
        resample: params.resample,
        composite: params.composite,
        scale: params.scale,
        threshold: params.threshold,
        offset: params.offset,
    })
}

/// The first volume file a document asks for at frame 0.
#[allow(dead_code)]
pub(crate) fn volume_seed(document: &Document, root: &Path) -> Option<VolumeSeed> {
    volume_seeds_at(document, root, 0).into_iter().next()
}

/// Writes the file number shown at `timeline_frame` into each volume node so
/// the panel can show the frame that was last loaded.
pub(crate) fn sync_loaded_frames(document: &mut Document, timeline_frame: u32) {
    let ids: Vec<NodeId> = document.graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        let params = match &mut node.kind {
            NodeKind::Import(params) if params.use_volume => &mut params.volume,
            NodeKind::VdbImport(params) => params,
            _ => continue,
        };
        if params.active() {
            params.loaded_frame = if params.sequence {
                params.frame_at(timeline_frame)
            } else {
                0
            };
        }
    }
}

/// Every active volume import in the document, read at `timeline_frame`.
pub(crate) fn volume_seeds_at(
    document: &Document,
    root: &Path,
    timeline_frame: u32,
) -> Vec<VolumeSeed> {
    let mut seeds = Vec::new();
    for node in document.graph.nodes() {
        let params = match &node.kind {
            NodeKind::Import(params) if params.volume_active() => &params.volume,
            NodeKind::VdbImport(params) if params.active() => params,
            _ => continue,
        };
        if let Some(seed) = seed_from_params(root, params, timeline_frame) {
            seeds.push(seed);
        }
    }
    seeds
}

/// True when a panel clicked Reload on an import node. Clears the flags.
pub(crate) fn take_reload(document: &mut Document) -> bool {
    let mut asked = false;
    let ids: Vec<NodeId> = document.graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        if let NodeKind::Import(params) = &mut node.kind
            && params.reload
        {
            params.reload = false;
            asked = true;
        }
    }
    asked
}

/// Fills `density` from `seed`. True when any cell was written.
/// Seeds the simulation field the import node chose: density or temperature.
/// Returns `None` when the file has no grid for that source or every value is
/// under the threshold.
pub(crate) fn seed_source(seed: &VolumeSeed, grid: openember_core::Grid) -> Option<Vec<f32>> {
    let grid_name = seed.field_map.grid_for(seed.source);
    let values = seed.grid.values_for_grid(grid_name)?;
    let mut out = vec![0.0f32; grid.cell_count()];
    seed.grid
        .resample_into(
            values,
            &mut out,
            grid.size,
            grid.cell_size,
            seed.scale,
            seed.threshold,
            seed.offset,
            seed.resample,
            openember_graph::VdbComposite::Union,
        )
        .then_some(out)
}

/// Combines an imported-only target array with the live simulation field.
/// Union keeps the simulation where the import is zero and replaces it where
/// the import has a value; add sums the two; max keeps the larger value.
pub(crate) fn compose_values(
    existing: &mut [f32],
    imported: &[f32],
    composite: openember_graph::VdbComposite,
) -> bool {
    let mut changed = false;
    for (live, imported) in existing.iter_mut().zip(imported) {
        let before = *live;
        *live = match composite {
            openember_graph::VdbComposite::Union => {
                if *imported != 0.0 {
                    *imported
                } else {
                    *live
                }
            }
            openember_graph::VdbComposite::Add => *live + *imported,
            openember_graph::VdbComposite::Max => live.max(*imported),
        };
        changed |= *live != before;
    }
    changed
}

/// Smallest and largest value of one scalar field of a file.
#[allow(dead_code)]
pub(crate) fn source_range(
    grid: &VolumeGrid,
    source: openember_graph::VdbSource,
    path: &Path,
) -> Result<(f32, f32), String> {
    range_for_grid(grid, source.grid_name(), path)
}

/// Smallest and largest value of a named scalar grid in a file.
pub(crate) fn range_for_grid(
    grid: &VolumeGrid,
    grid_name: &str,
    path: &Path,
) -> Result<(f32, f32), String> {
    let Some(values) = grid.values_for_grid(grid_name) else {
        return Err(format!(
            "volume {} has no {} grid; scalar grids in the file: {}; choose a 32-bit float grid",
            path.display(),
            grid_name,
            grid.grid_names().join(", ")
        ));
    };
    let min = values.iter().copied().fold(f32::INFINITY, f32::min);
    let max = values.iter().copied().fold(0.0f32, f32::max);
    Ok((if min.is_finite() { min } else { 0.0 }, max))
}

/// Writes a VDB-lite file. Used by the tests and by the sample asset.
#[allow(dead_code)]
pub(crate) fn write_volume(path: &Path, grid: &VolumeGrid) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(24 + grid.density.len() * 4);
    bytes.extend_from_slice(VDB_MAGIC);
    for axis in grid.size {
        bytes.extend_from_slice(&axis.to_le_bytes());
    }
    bytes.extend_from_slice(&grid.cell_size.to_le_bytes());
    for value in &grid.density {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    std::fs::write(path, bytes)
}

/// The folder a relative import path is joined to.
pub(crate) fn resolve(root: &Path, relative: &str) -> PathBuf {
    root.join(relative)
}

/// Bounds of a triangle list.
fn bounds(triangles: &[[[f32; 3]; 3]]) -> ([f32; 3], [f32; 3]) {
    let mut low = [f32::INFINITY; 3];
    let mut high = [f32::NEG_INFINITY; 3];
    for triangle in triangles {
        for point in triangle {
            for axis in 0..3 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
    }
    if !low[0].is_finite() {
        return ([0.0; 3], [0.0; 3]);
    }
    (low, high)
}

/// One mesh file or animation frame read from disk.
struct LoadedFlow {
    triangles: u32,
    source_bytes: u64,
    low: [f32; 3],
    high: [f32; 3],
    frames: u32,
    current: u32,
}

/// Reads the static mesh or every frame of the animation at the current time.
///
/// A missing frame stops the load with the path that failed, so the panel can
/// show one plain line naming the exact file.
fn load_flow(
    root: &Path,
    flow: &MeshFlowParams,
    base: &MeshShape,
) -> Result<LoadedFlow, (String, openember_mesh::MeshError)> {
    let total = flow.animation_frames.max(1);
    let current = flow.frame_index().min(total - 1);
    let mut loaded = LoadedFlow {
        triangles: 0,
        source_bytes: 0,
        low: [0.0; 3],
        high: [0.0; 3],
        frames: 0,
        current,
    };
    for index in 0..total {
        let shown = flow.frame_path(&base.path, index);
        let path = resolve(root, &shown);
        match openember_mesh::load(&path) {
            Ok(triangles) => {
                loaded.frames += 1;
                if index == current {
                    let (low, high) = bounds(&triangles);
                    loaded.triangles = triangles.len() as u32;
                    loaded.source_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    loaded.low = low;
                    loaded.high = high;
                }
            }
            Err(error) => return Err((shown, error)),
        }
    }
    Ok(loaded)
}

/// Reads the stats and grid list of one VDB Import block. For a sequence,
/// checks that every numbered frame file exists and reads the first one.
fn inspect_volume(
    root: &Path,
    params: &mut openember_graph::VdbImportParams,
) -> Result<(), String> {
    params.size = [0; 3];
    params.cell_size = 0.0;
    params.minimum = 0.0;
    params.maximum = 0.0;
    params.available_grids.clear();
    params.frames_loaded = 0;
    params.loaded_frame = 0;
    if !params.active() {
        return Ok(());
    }
    if params.sequence {
        if params.last_frame < params.first_frame {
            return Err(format!(
                "volume sequence frames {}..{} end before they start",
                params.first_frame, params.last_frame
            ));
        }
        for frame in params.first_frame..=params.last_frame {
            let shown = params.frame_path(frame);
            let path = resolve(root, &shown);
            if !path.is_file() {
                return Err(format!(
                    "volume sequence frame {frame} is missing: {}",
                    path.display()
                ));
            }
            params.frames_loaded += 1;
        }
    }
    let first = params.first_frame;
    let shown = params.frame_path(first);
    let path = resolve(root, &shown);
    let grid = read_volume_with_transform(&path, import_transform(params))?;
    let grid_name = params.field_map.grid_for(params.source);
    let (minimum, maximum) = range_for_grid(&grid, grid_name, &path)?;
    params.size = grid.size;
    params.cell_size = grid.cell_size;
    params.available_grids = grid.grid_names();
    params.minimum = minimum;
    params.maximum = maximum;
    params.loaded_frame = if params.sequence { first } else { 0 };
    if !params.sequence {
        params.frames_loaded = 1;
    }
    Ok(())
}

/// Reads every import file a document points at and fills the node.
pub(crate) fn load_all(document: &mut Document, root: &Path) {
    let ids: Vec<NodeId> = document.graph.nodes().iter().map(|node| node.id).collect();
    let mut camera: Option<CameraShot> = None;
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        match &mut node.kind {
            NodeKind::MeshImport(params) => {
                params.flow.clear_loaded();
                if !params.mesh.path.trim().is_empty() {
                    let flow = params.flow.clone();
                    match load_flow(root, &flow, &params.mesh) {
                        Ok(loaded) => {
                            params.triangles = loaded.triangles;
                            params.source_bytes = loaded.source_bytes;
                            params.bounds_min = loaded.low;
                            params.bounds_max = loaded.high;
                            params.flow.frames_loaded = loaded.frames;
                            params.flow.current_frame = loaded.current;
                            params.error = None;
                        }
                        Err((path, error)) => {
                            params.triangles = 0;
                            params.source_bytes = 0;
                            params.bounds_min = [0.0; 3];
                            params.bounds_max = [0.0; 3];
                            params.error = Some(format!("mesh {path}: {error}"));
                        }
                    }
                } else {
                    params.clear_loaded();
                    params.error = None;
                }
            }
            NodeKind::VdbImport(params) => {
                params.error = inspect_volume(root, params).err();
            }
            // The import node reads both files at once, and a click on Reload
            // clears it back to this pass.
            NodeKind::Import(params) => {
                params.reload = false;
                params.flow.clear_loaded();
                if params.mesh_active() {
                    let flow = params.flow.clone();
                    match load_flow(root, &flow, &params.mesh) {
                        Ok(loaded) => {
                            params.triangles = loaded.triangles;
                            params.source_bytes = loaded.source_bytes;
                            params.bounds_min = loaded.low;
                            params.bounds_max = loaded.high;
                            params.flow.frames_loaded = loaded.frames;
                            params.flow.current_frame = loaded.current;
                            params.mesh_error = None;
                        }
                        Err((path, error)) => {
                            params.triangles = 0;
                            params.source_bytes = 0;
                            params.bounds_min = [0.0; 3];
                            params.bounds_max = [0.0; 3];
                            // One plain line, the same wording the compiler
                            // uses: a file that cannot be read is missing, and
                            // a file that reads but does not parse is not an OBJ.
                            params.mesh_error =
                                Some(if error.reason.starts_with("cannot read the file") {
                                    format!("mesh not found: {path}")
                                } else {
                                    format!("mesh is not a valid OBJ: {path}")
                                });
                        }
                    }
                } else {
                    params.clear_loaded();
                    params.mesh_error = None;
                }
                if params.volume_active() {
                    params.volume.error = inspect_volume(root, &mut params.volume).err();
                } else {
                    params.volume.size = [0; 3];
                    params.volume.cell_size = 0.0;
                    params.volume.available_grids.clear();
                    params.volume.frames_loaded = 0;
                    params.volume.error = None;
                }
            }
            NodeKind::MidiImport(params) => {
                if !params.active() {
                    params.tempo = 0.0;
                    params.tracks.clear();
                    params.notes.clear();
                    params.source_bytes = 0;
                    params.error = None;
                    continue;
                }
                let path = resolve(root, &params.path);
                match openember_graph::midi::MidiFile::load(&path) {
                    Ok(file) => {
                        params.tempo = file.tempo;
                        params.tracks = file.tracks.clone();
                        params.notes = file.notes;
                        params.source_bytes = file.source_bytes;
                        params.error = None;
                    }
                    Err(error) => {
                        params.tempo = 0.0;
                        params.tracks.clear();
                        params.notes.clear();
                        params.source_bytes = 0;
                        params.error = Some(error);
                    }
                }
            }
            NodeKind::CameraImport(params) => {
                if !params.active() {
                    params.error = None;
                    continue;
                }
                let path = resolve(root, &params.path);
                match read_camera(&path) {
                    Ok(shot) => {
                        params.position = shot.position;
                        params.target = shot.target;
                        params.field_of_view = shot.field_of_view;
                        params.error = None;
                        camera = Some(shot);
                    }
                    Err(error) => {
                        params.error = Some(error);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(shot) = camera {
        apply_camera(document, &shot);
    }
}

/// True when the document holds a camera import that loaded.
pub(crate) fn has_camera_import(document: &Document) -> bool {
    document.graph.nodes().iter().any(|node| match &node.kind {
        NodeKind::CameraImport(params) => params.active() && params.error.is_none(),
        _ => false,
    })
}

/// Puts an imported shot on the document camera, so the viewport and the
/// export look through it.
pub(crate) fn apply_camera(document: &mut Document, shot: &CameraShot) {
    let direction = [
        shot.target[0] - shot.position[0],
        shot.target[1] - shot.position[1],
        shot.target[2] - shot.position[2],
    ];
    let length =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if length < 1.0e-5 {
        return;
    }
    let (yaw, pitch) = aim(direction);
    let base =
        (BASE_EYE[0] * BASE_EYE[0] + BASE_EYE[1] * BASE_EYE[1] + BASE_EYE[2] * BASE_EYE[2]).sqrt();
    document.camera.yaw = yaw;
    document.camera.pitch = pitch;
    document.camera.zoom = (length / base).clamp(ZOOM_MIN, ZOOM_MAX);
    document.camera.target = shot.target;
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{Graph, ImportParams, MeshShape, NodeKind};

    /// The folder the tiny test files live in.
    fn testdata() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/import")
    }

    /// A document with one import node, pointing at a mesh and a volume.
    fn import_document(mesh: &str, volume: &str) -> Document {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("one simulation");
        let import = ImportParams {
            mesh: MeshShape::emit(mesh, 200, [0.0; 3], 1.0),
            volume: openember_graph::VdbImportParams {
                path: volume.to_string(),
                ..openember_graph::VdbImportParams::default()
            },
            use_mesh: true,
            use_volume: true,
            ..ImportParams::default()
        };
        graph
            .add_node(NodeKind::Import(import))
            .expect("an import always fits");
        Document::new("imported", graph)
    }

    fn import_of(document: &Document) -> ImportParams {
        document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Import(params) => Some(params.clone()),
                _ => None,
            })
            .expect("the import node is there")
    }

    #[test]
    fn an_import_node_reads_the_mesh_and_the_volume() {
        let mut document = import_document("tetra.obj", "blob.vdb");
        load_all(&mut document, &testdata());
        let params = import_of(&document);
        assert!(params.mesh_error.is_none(), "{:?}", params.mesh_error);
        assert_eq!(params.triangles, 4, "the four faces of the test mesh");
        assert_eq!(params.volume.size, [2, 2, 2]);
        assert!(params.volume.error.is_none(), "{:?}", params.volume.error);
        assert!(params.error().is_none());
        // The same file seeds the density of the box.
        let seed = volume_seed(&document, &testdata()).expect("the volume reads");
        assert_eq!(seed.grid.size, [2, 2, 2]);
        assert!((seed.grid.maximum() - 0.9).abs() < 1.0e-6);
    }

    #[test]
    fn a_missing_mesh_names_the_file_in_the_panel() {
        let mut document = import_document("missing.obj", "blob.vdb");
        load_all(&mut document, &testdata());
        let params = import_of(&document);
        assert_eq!(params.triangles, 0);
        let error = params.mesh_error.expect("a missing mesh is reported");
        assert!(error.contains("missing.obj"), "{error}");
        assert!(error.contains("mesh not found"), "{error}");
    }

    #[test]
    fn a_mesh_that_is_not_an_obj_says_so() {
        let mut document = import_document("not_a_mesh.obj", "blob.vdb");
        load_all(&mut document, &testdata());
        let error = import_of(&document)
            .mesh_error
            .expect("a broken mesh is reported");
        assert!(error.contains("not_a_mesh.obj"), "{error}");
        assert!(
            error.contains("not a valid OBJ") || error.contains("cannot read"),
            "{error}"
        );
    }

    #[test]
    fn a_volume_that_is_not_vdb_lite_says_so() {
        let mut document = import_document("tetra.obj", "not_a_volume.vdb");
        load_all(&mut document, &testdata());
        let params = import_of(&document);
        let error = params.volume.error.expect("a broken volume is reported");
        assert!(error.contains("not_a_volume.vdb"), "{error}");
        assert!(error.contains("VDBLITE1"), "{error}");
        assert_eq!(params.volume.size, [0, 0, 0]);
        // The mesh still loaded, so one bad file does not stop the other.
        assert_eq!(params.triangles, 4);
    }

    #[test]
    fn a_mesh_import_reads_its_animation_frames_and_names_a_missing_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let build = |frames: u32| {
            let mut graph = Graph::default();
            graph
                .add_node(NodeKind::Simulation(Default::default()))
                .expect("sim");
            graph
                .add_node(NodeKind::MeshImport(openember_graph::MeshImportParams {
                    mesh: MeshShape::collide("assets/meshes/anim/pulse.obj", [0.0; 3], 1.0),
                    flow: openember_graph::params::MeshFlowParams {
                        animation_frames: frames,
                        frame_padding: 4,
                        animation_fps: 24.0,
                        preview_time: 2.0 / 24.0,
                        ..openember_graph::params::MeshFlowParams::default()
                    },
                    ..openember_graph::MeshImportParams::default()
                }))
                .expect("import");
            Document::new("anim", graph)
        };
        let mut document = build(4);
        load_all(&mut document, &root);
        let NodeKind::MeshImport(params) = &document.graph.nodes()[1].kind else {
            panic!("import node");
        };
        assert!(params.error.is_none(), "{:?}", params.error);
        assert_eq!(params.flow.frames_loaded, 4);
        assert_eq!(params.flow.current_frame, 2);
        assert!(params.triangles > 0);

        let mut missing = build(6);
        load_all(&mut missing, &root);
        let NodeKind::MeshImport(params) = &missing.graph.nodes()[1].kind else {
            panic!("import node");
        };
        assert_eq!(params.flow.frames_loaded, 0);
        let error = params.error.clone().expect("missing frame is reported");
        assert!(error.contains("pulse_0004.obj"), "{error}");
    }

    #[test]
    fn the_reload_flag_is_taken_once() {
        let mut document = import_document("tetra.obj", "blob.vdb");
        assert!(!take_reload(&mut document));
        let id = document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Import(_)))
            .expect("the import is there")
            .id;
        if let Some(node) = document.graph.node_mut(id)
            && let NodeKind::Import(params) = &mut node.kind
        {
            params.reload = true;
        }
        assert!(take_reload(&mut document), "the click is seen");
        assert!(!take_reload(&mut document), "and only once");
    }

    fn sample() -> VolumeGrid {
        let size = [4u32, 4, 4];
        let mut density = vec![0.0; 64];
        // A single dense cell near the middle.
        density[1 + 4 * (1 + 4 * 2)] = 0.8;
        VolumeGrid {
            size,
            cell_size: 0.05,
            density,
            temperature: None,
            fuel: None,
        }
    }

    #[test]
    fn a_volume_file_round_trips() {
        let folder = std::env::temp_dir().join("openember_vdb_round_trip");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("blob.vdb");
        write_volume(&path, &sample()).expect("written");
        let grid = read_volume(&path).expect("read");
        assert_eq!(grid.size, [4, 4, 4]);
        assert!((grid.minimum() - 0.0).abs() < 1.0e-6);
        assert!((grid.maximum() - 0.8).abs() < 1.0e-6);
    }

    #[test]
    fn a_real_openvdb_file_is_read() {
        let folder = std::env::temp_dir().join("openember_vdb_real");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("plume.vdb");
        let grid = openember_core::Grid {
            size: [16, 16, 16],
            cell_size: 0.0675,
        };
        let cells = grid.cell_count();
        let mut density = vec![0.0f32; cells];
        let mut temperature = vec![0.0f32; cells];
        density[3 + 16 * (4 + 16 * 5)] = 1.5;
        temperature[3 + 16 * (4 + 16 * 5)] = 4.0;
        let volume = openember_core::Volume {
            density,
            temperature,
            velocity: vec![[0.0; 3]; cells],
        };
        openember_io::write_vdb(&path, &grid, &volume).expect("write real VDB");
        let read = read_volume(&path).expect("read real VDB");
        assert_eq!(read.size, [16, 16, 16]);
        assert!((read.cell_size - 0.0675).abs() < 1.0e-6);
        assert!((read.minimum() - 0.0).abs() < 1.0e-6);
        assert!((read.maximum() - 1.5).abs() < 1.0e-6);
    }

    #[test]
    fn a_temperature_grid_can_be_the_import_source() {
        let folder = std::env::temp_dir().join("openember_vdb_temperature_source");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("heat.vdb");
        let grid = openember_core::Grid {
            size: [8, 8, 8],
            cell_size: 0.125,
        };
        let cells = grid.cell_count();
        let mut density = vec![0.0f32; cells];
        let mut temperature = vec![0.0f32; cells];
        density[10] = 0.75;
        temperature[10] = 3.5;
        temperature[11] = 6.25;
        let volume = openember_core::Volume {
            density,
            temperature,
            velocity: vec![[0.0; 3]; cells],
        };
        openember_io::write_vdb(&path, &grid, &volume).expect("write real VDB");
        let read = read_volume(&path).expect("read real VDB");
        assert!(read.temperature.is_some(), "the temperature grid is kept");
        let density_range =
            source_range(&read, openember_graph::VdbSource::Density, &path).expect("density");
        assert!((density_range.1 - 0.75).abs() < 1.0e-6);
        let heat_range =
            source_range(&read, openember_graph::VdbSource::Temperature, &path).expect("heat");
        assert!((heat_range.1 - 6.25).abs() < 1.0e-6);

        let seed = VolumeSeed {
            grid: read,
            source: openember_graph::VdbSource::Temperature,
            field_map: openember_graph::VdbFieldMap::default(),
            resample: openember_graph::VdbResample::Nearest,
            composite: openember_graph::VdbComposite::Union,
            scale: 1.0,
            threshold: 0.0,
            offset: [0.0; 3],
        };
        let seeded = seed_source(&seed, grid).expect("temperature seed");
        assert!((seeded[10] - 3.5).abs() < 1.0e-6);
        assert!((seeded[11] - 6.25).abs() < 1.0e-6);
        assert!(seeded.iter().sum::<f32>() > 9.0);

        let mut density_seed = seed;
        density_seed.source = openember_graph::VdbSource::Density;
        let seeded = seed_source(&density_seed, grid).expect("density seed");
        assert!((seeded[10] - 0.75).abs() < 1.0e-6);
        assert_eq!(seeded[11], 0.0, "density source ignores the heat grid");

        // A density-only file refuses the temperature source with a clear error.
        let plain = folder.join("plain.vdb");
        let mut plain_density = vec![0.0f32; cells];
        plain_density[10] = 2.0;
        openember_io::write_vdb_with_fields(
            &plain,
            &grid,
            &openember_io::VdbFieldData {
                fields: &[openember_io::VdbField::Density],
                density: &plain_density,
                temperature: &[],
                fuel: &[],
                age: &[],
                velocity: &[],
            },
            0.0,
            openember_io::VdbCompression::None,
        )
        .expect("write density-only");
        let plain_grid = read_volume(&plain).expect("read density-only");
        let error = source_range(&plain_grid, openember_graph::VdbSource::Temperature, &plain)
            .expect_err("no temperature grid");
        assert!(error.contains("no temperature grid"), "{error}");
        assert!(error.contains("plain.vdb"), "{error}");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_damaged_openvdb_file_names_the_file_and_reason() {
        let folder = std::env::temp_dir().join("openember_vdb_damaged");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("broken.vdb");
        // OpenVDB magic number, then an empty body.
        std::fs::write(&path, [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0, 0, 0, 0, 0]).expect("written");
        let error = read_volume(&path).expect_err("refused");
        assert!(error.contains("broken.vdb"), "{error}");
        assert!(error.contains("OpenVDB"), "{error}");
    }

    #[test]
    fn a_cut_short_file_says_how_many_bytes_it_needs() {
        let folder = std::env::temp_dir().join("openember_vdb_short");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("short.vdb");
        let mut bytes = VDB_MAGIC.to_vec();
        for axis in [4u32, 4, 4] {
            bytes.extend_from_slice(&axis.to_le_bytes());
        }
        bytes.extend_from_slice(&0.05f32.to_le_bytes());
        std::fs::write(&path, bytes).expect("written");
        let error = read_volume(&path).expect_err("refused");
        assert!(error.contains("cut short"), "{error}");
        assert!(error.contains("short.vdb"), "{error}");
    }

    #[test]
    fn the_volume_lands_in_the_box() {
        let mut boxed = vec![0.0f32; 8 * 8 * 8];
        let grid = VolumeGrid {
            size: [2, 2, 2],
            cell_size: 0.1,
            density: vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.9],
            temperature: None,
            fuel: None,
        };
        grid.write_into(&mut boxed, [8, 8, 8], 0.1, 1.0, 0.6, [0.0; 3]);
        let lit: Vec<usize> = boxed
            .iter()
            .enumerate()
            .filter(|(_, value)| **value > 0.0)
            .map(|(index, _)| index)
            .collect();
        assert!(!lit.is_empty(), "the dense cell should land in the box");
        assert!(
            boxed.iter().all(|value| *value <= 0.9 + 1.0e-6),
            "the threshold keeps the thin cells out"
        );
    }

    #[test]
    fn a_camera_file_needs_a_usable_field_of_view() {
        let folder = std::env::temp_dir().join("openember_camera_reading");
        std::fs::create_dir_all(&folder).expect("folder");
        let path = folder.join("shot.json");
        std::fs::write(
            &path,
            r#"{"position":[1.0,2.0,3.0],"target":[0.0,0.5,0.0],"fov":35.0}"#,
        )
        .expect("written");
        let shot = read_camera(&path).expect("read");
        assert!((shot.field_of_view - 35.0).abs() < 1.0e-6);
        assert!((shot.position[2] - 3.0).abs() < 1.0e-6);
        std::fs::write(
            &path,
            r#"{"position":[1.0,2.0,3.0],"target":[0.0,0.0,0.0],"fov":400.0}"#,
        )
        .expect("written");
        let error = read_camera(&path).expect_err("refused");
        assert!(error.contains("shot.json"), "{error}");
        assert!(error.contains("field of view"), "{error}");
    }
    #[test]
    fn resample_nearest_and_trilinear_match_a_known_linear_grid() {
        // A 4x4x4 source with cell size 0.1 m whose value is its x index.
        let mut values = vec![0.0f32; 64];
        for z in 0..4usize {
            for y in 0..4usize {
                for x in 0..4usize {
                    values[x + 4 * (y + 4 * z)] = x as f32;
                }
            }
        }
        let grid = VolumeGrid {
            size: [4, 4, 4],
            cell_size: 0.1,
            density: values.clone(),
            temperature: None,
            fuel: None,
        };
        // A 3x3x3 scene at the same cell size. Its centre cell sits at source
        // x index 1.5: nearest snaps to 2, trilinear blends 1 and 2 to 1.5.
        let mut nearest = vec![0.0f32; 27];
        assert!(grid.resample_into(
            &values,
            &mut nearest,
            [3, 3, 3],
            0.1,
            1.0,
            0.0,
            [0.0; 3],
            openember_graph::VdbResample::Nearest,
            openember_graph::VdbComposite::Union,
        ));
        let mut trilinear = vec![0.0f32; 27];
        assert!(grid.resample_into(
            &values,
            &mut trilinear,
            [3, 3, 3],
            0.1,
            1.0,
            0.0,
            [0.0; 3],
            openember_graph::VdbResample::Trilinear,
            openember_graph::VdbComposite::Union,
        ));
        let centre = 1 + 3 * (1 + 3);
        assert!(
            (nearest[centre] - 2.0).abs() < 1.0e-6,
            "nearest {}",
            nearest[centre]
        );
        assert!(
            (trilinear[centre] - 1.5).abs() < 1.0e-6,
            "trilinear {}",
            trilinear[centre]
        );
        // Edge cells blend from the source edge with a zero neighbour.
        assert!(
            (trilinear[0] - 0.5).abs() < 1.0e-6,
            "edge trilinear {}",
            trilinear[0]
        );

        // Trilinear must not exceed the source range.
        assert!(trilinear.iter().all(|value| *value >= 0.0 && *value <= 3.0));
    }

    #[test]
    fn field_mapping_reads_the_chosen_grid_and_fuel_sources_work() {
        let grid = VolumeGrid {
            size: [2, 2, 2],
            cell_size: 0.2,
            density: vec![1.0; 8],
            temperature: Some(vec![3.0; 8]),
            fuel: Some(vec![5.0; 8]),
        };
        let scene = openember_core::Grid {
            size: [2, 2, 2],
            cell_size: 0.2,
        };
        let mut seed = VolumeSeed {
            grid: grid.clone(),
            source: openember_graph::VdbSource::Fuel,
            field_map: openember_graph::VdbFieldMap::default(),
            resample: openember_graph::VdbResample::Nearest,
            composite: openember_graph::VdbComposite::Union,
            scale: 1.0,
            threshold: 0.0,
            offset: [0.0; 3],
        };
        let fuel = seed_source(&seed, scene).expect("fuel seed");
        assert!(fuel.iter().all(|value| (*value - 5.0).abs() < 1.0e-6));

        // Map the density source onto the imported temperature grid.
        seed.source = openember_graph::VdbSource::Density;
        seed.field_map
            .set(openember_graph::VdbSource::Density, "temperature");
        let mapped = seed_source(&seed, scene).expect("mapped density seed");
        assert!(mapped.iter().all(|value| (*value - 3.0).abs() < 1.0e-6));

        // The file's grid list names every scalar grid for the panel.
        assert_eq!(grid.grid_names(), vec!["density", "temperature", "fuel"]);

        // An explicit mapping to a grid the file lacks gives the clear error.
        let error = range_for_grid(&grid, "smoke", Path::new("plume.vdb"))
            .expect_err("missing grid is refused");
        assert!(error.contains("no smoke grid"), "{error}");
        assert!(error.contains("density, temperature, fuel"), "{error}");
    }

    #[test]
    fn union_add_and_max_combine_an_import_with_the_sim_volume() {
        use openember_graph::VdbComposite;
        let original = [0.1f32, 0.2, 0.3, 4.0];
        let imported = [0.0f32, 0.5, 0.2, 2.0];
        let combine = |mode| {
            let mut live = original;
            compose_values(&mut live, &imported, mode);
            live
        };
        let union = combine(VdbComposite::Union);
        for (got, want) in union.iter().zip([0.1f32, 0.5, 0.2, 2.0]) {
            assert!((got - want).abs() < 1.0e-6, "union {union:?}");
        }
        let add = combine(VdbComposite::Add);
        assert!((add[0] - 0.1).abs() < 1.0e-6);
        assert!((add[1] - 0.7).abs() < 1.0e-6);
        assert!((add[2] - 0.5).abs() < 1.0e-6);
        assert!((add[3] - 6.0).abs() < 1.0e-6);
        let max = combine(VdbComposite::Max);
        for (got, want) in max.iter().zip([0.1f32, 0.5, 0.3, 4.0]) {
            assert!((got - want).abs() < 1.0e-6, "max {max:?}");
        }
        let mut unchanged = original;
        assert!(!compose_values(
            &mut unchanged,
            &[0.0; 4],
            VdbComposite::Add
        ));
        assert_eq!(unchanged, original);
    }

    #[test]
    fn a_numbered_sequence_loads_as_one_node_and_follows_the_timeline() {
        let folder =
            std::env::temp_dir().join(format!("openember_vdb_sequence_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        for frame in 2..=4u32 {
            let mut grid = sample();
            grid.density[0] = frame as f32;
            write_volume(&folder.join(format!("fireball_{frame:04}.vdb")), &grid)
                .expect("frame written");
        }
        let template = folder.join("fireball_{frame}.vdb");
        let mut document = openember_graph::Document::default();
        let id = document
            .graph
            .add_node(NodeKind::VdbImport(openember_graph::VdbImportParams {
                path: template.to_string_lossy().into_owned(),
                source: openember_graph::VdbSource::Density,
                sequence: true,
                first_frame: 2,
                last_frame: 4,
                ..openember_graph::VdbImportParams::default()
            }))
            .expect("node");
        load_all(&mut document, &folder);
        let loaded = match &document.graph.node(id).expect("node").kind {
            NodeKind::VdbImport(params) => params,
            _ => panic!("vdb import node"),
        };
        assert_eq!(loaded.error, None);
        assert_eq!(loaded.frames_loaded, 3);
        assert_eq!(loaded.loaded_frame, 2);
        assert_eq!(loaded.available_grids, vec!["density"]);
        assert_eq!(loaded.size, [4, 4, 4]);
        assert!((loaded.cell_size - 0.05).abs() < 1.0e-6);

        sync_loaded_frames(&mut document, 3);
        let shown = match &document.graph.node(id).expect("node").kind {
            NodeKind::VdbImport(params) => params.loaded_frame,
            _ => panic!("vdb import node"),
        };
        assert_eq!(shown, 3, "timeline frame 3 shows file 3");
        let seeds = volume_seeds_at(&document, &folder, 4);
        assert_eq!(seeds.len(), 1);
        assert_eq!(seeds[0].grid.density[0], 4.0, "frame 4 reads file 4");
        let seeds = volume_seeds_at(&document, &folder, 5);
        assert_eq!(
            seeds[0].grid.density[0], 2.0,
            "after the end it loops to file 2"
        );
        let seeds = volume_seeds_at(&document, &folder, 0);
        assert_eq!(
            seeds[0].grid.density[0], 2.0,
            "before the start it holds file 2"
        );

        // A missing frame stops the sequence with the frame number and path.
        std::fs::remove_file(folder.join("fireball_0003.vdb")).expect("remove frame");
        load_all(&mut document, &folder);
        let error = match &document.graph.node(id).expect("node").kind {
            NodeKind::VdbImport(params) => params.error.clone().expect("missing frame error"),
            _ => panic!("vdb import node"),
        };
        assert!(error.contains("frame 3 is missing"), "{error}");
        assert!(error.contains("fireball_0003.vdb"), "{error}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
