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

    /// Values of the grid this import source reads: density or temperature.
    /// `None` when the file has no temperature grid and temperature is asked
    /// for, or for a source this importer does not map to a scalar field.
    pub fn values_for(&self, source: openember_graph::VdbSource) -> Option<&[f32]> {
        match source {
            openember_graph::VdbSource::Density => Some(&self.density),
            openember_graph::VdbSource::Temperature => self.temperature.as_deref(),
        }
    }

    /// Writes the cells that pass `threshold` into a volume of `grid_size`,
    /// with `scale` and `offset` placing the file in the box.
    ///
    /// `offset` is in metres from the centre of the box. A cell the file does
    /// not cover is left alone.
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

    /// Writes one scalar field of the file into `out` with the placement and
    /// threshold rules of [`VolumeGrid::write_into`].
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
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let before = out.iter().copied().fold(0.0f32, f32::max);
        let box_extent = [
            grid_size[0] as f32 * cell_size,
            grid_size[1] as f32 * cell_size,
            grid_size[2] as f32 * cell_size,
        ];
        for z in 0..grid_size[2] {
            for y in 0..grid_size[1] {
                for x in 0..grid_size[0] {
                    let point = [
                        (x as f32 + 0.5) * cell_size - box_extent[0] * 0.5,
                        (y as f32 + 0.5) * cell_size - box_extent[1] * 0.5,
                        (z as f32 + 0.5) * cell_size - box_extent[2] * 0.5,
                    ];
                    let file = [
                        (point[0] - offset[0]) / (cell_size * scale),
                        (point[1] - offset[1]) / (cell_size * scale),
                        (point[2] - offset[2]) / (cell_size * scale),
                    ];
                    let fx = file[0] + self.size[0] as f32 * 0.5;
                    let fy = file[1] + self.size[1] as f32 * 0.5;
                    let fz = file[2] + self.size[2] as f32 * 0.5;
                    if fx < 0.0
                        || fy < 0.0
                        || fz < 0.0
                        || fx >= self.size[0] as f32
                        || fy >= self.size[1] as f32
                        || fz >= self.size[2] as f32
                    {
                        continue;
                    }
                    let source = [
                        fx.floor() as usize,
                        fy.floor() as usize,
                        fz.floor() as usize,
                    ];
                    let index = source[0]
                        + self.size[0] as usize * (source[1] + self.size[1] as usize * source[2]);
                    let Some(&value) = values.get(index) else {
                        continue;
                    };
                    if value < threshold {
                        continue;
                    }
                    let target = x as usize
                        + grid_size[0] as usize * (y as usize + grid_size[1] as usize * z as usize);
                    out[target] = out[target].max(value);
                }
            }
        }
        out.iter().copied().fold(0.0f32, f32::max) > before
    }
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
pub(crate) fn read_volume(path: &Path) -> Result<VolumeGrid, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read volume {}: {error}", path.display()))?;
    if bytes.len() >= 4 && bytes[..4] == [0x20, 0x42, 0x44, 0x56] {
        // A real OpenVDB file starts with the magic number 0x56444220.
        let decoded = openember_io::read_vdb(path)
            .map_err(|error| format!("cannot read volume {}: {error}", path.display()))?;
        return Ok(VolumeGrid {
            size: decoded.grid.size,
            cell_size: decoded.grid.cell_size,
            density: decoded.volume.density,
            temperature: decoded
                .temperature
                .as_ref()
                .map(|_| decoded.volume.temperature),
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
    Ok(VolumeGrid {
        size,
        cell_size,
        density,
        temperature: None,
    })
}

/// A volume file ready to write into the box.
pub(crate) struct VolumeSeed {
    /// The grid as it was read.
    pub grid: VolumeGrid,
    /// Which simulation field the imported scalar grid feeds.
    pub source: openember_graph::VdbSource,
    /// How much of the file goes into the box.
    pub scale: f32,
    /// Cells under this threshold stay out.
    pub threshold: f32,
    /// Where the grid sits, in metres from the centre of the box.
    pub offset: [f32; 3],
}

/// The volume file a document asks for, when one is wired and reads.
pub(crate) fn volume_seed(document: &Document, root: &Path) -> Option<VolumeSeed> {
    // An import node's volume wins over a VDB import, so one node can carry
    // both files.
    let found = document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Import(params) if params.volume_active() => Some(params.volume.clone()),
            NodeKind::VdbImport(params) if params.active() => Some(params.clone()),
            _ => None,
        })?;
    let grid = read_volume(&resolve(root, &found.path)).ok()?;
    Some(VolumeSeed {
        grid,
        source: found.source,
        scale: found.scale,
        threshold: found.threshold,
        offset: found.offset,
    })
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
    let values = seed.grid.values_for(seed.source)?;
    let mut out = vec![0.0f32; grid.cell_count()];
    seed.grid
        .write_values_into(
            values,
            &mut out,
            grid.size,
            grid.cell_size,
            seed.scale,
            seed.threshold,
            seed.offset,
        )
        .then_some(out)
}

/// Smallest and largest value of one scalar field of a file.
pub(crate) fn source_range(
    grid: &VolumeGrid,
    source: openember_graph::VdbSource,
    path: &Path,
) -> Result<(f32, f32), String> {
    let Some(values) = grid.values_for(source) else {
        return Err(format!(
            "volume {} has no {} grid; choose a file with a 32-bit float {} grid",
            path.display(),
            source.grid_name(),
            source.grid_name()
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
                    loaded.low = low;
                    loaded.high = high;
                }
            }
            Err(error) => return Err((shown, error)),
        }
    }
    Ok(loaded)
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
                            params.bounds_min = loaded.low;
                            params.bounds_max = loaded.high;
                            params.flow.frames_loaded = loaded.frames;
                            params.flow.current_frame = loaded.current;
                            params.error = None;
                        }
                        Err((path, error)) => {
                            params.triangles = 0;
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
                if !params.active() {
                    params.size = [0; 3];
                    params.error = None;
                    continue;
                }
                let path = resolve(root, &params.path);
                match read_volume(&path)
                    .and_then(|grid| source_range(&grid, params.source, &path).map(|r| (grid, r)))
                {
                    Ok((grid, (minimum, maximum))) => {
                        params.size = grid.size;
                        params.minimum = minimum;
                        params.maximum = maximum;
                        params.error = None;
                    }
                    Err(error) => {
                        params.size = [0; 3];
                        params.minimum = 0.0;
                        params.maximum = 0.0;
                        params.error = Some(error);
                    }
                }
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
                            params.bounds_min = loaded.low;
                            params.bounds_max = loaded.high;
                            params.flow.frames_loaded = loaded.frames;
                            params.flow.current_frame = loaded.current;
                            params.mesh_error = None;
                        }
                        Err((path, error)) => {
                            params.triangles = 0;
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
                    let path = resolve(root, &params.volume.path);
                    match read_volume(&path).and_then(|grid| {
                        source_range(&grid, params.volume.source, &path).map(|r| (grid, r))
                    }) {
                        Ok((grid, (minimum, maximum))) => {
                            params.volume.size = grid.size;
                            params.volume.minimum = minimum;
                            params.volume.maximum = maximum;
                            params.volume.error = None;
                        }
                        Err(error) => {
                            params.volume.size = [0; 3];
                            params.volume.minimum = 0.0;
                            params.volume.maximum = 0.0;
                            params.volume.error = Some(error);
                        }
                    }
                } else {
                    params.volume.size = [0; 3];
                    params.volume.error = None;
                }
            }
            NodeKind::MidiImport(params) => {
                if !params.active() {
                    params.tempo = 0.0;
                    params.tracks.clear();
                    params.notes.clear();
                    params.error = None;
                    continue;
                }
                let path = resolve(root, &params.path);
                match openember_graph::midi::MidiFile::load(&path) {
                    Ok(file) => {
                        params.tempo = file.tempo;
                        params.tracks = file.tracks.clone();
                        params.notes = file.notes;
                        params.error = None;
                    }
                    Err(error) => {
                        params.tempo = 0.0;
                        params.tracks.clear();
                        params.notes.clear();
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
}
