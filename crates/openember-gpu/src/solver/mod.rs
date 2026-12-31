//! The GPU Eulerian solver.
//!
//! The step order, units and boundary rules match the CPU reference solver.
//! Velocity, density, temperature and fuel use structure-of-arrays storage:
//! one `f32` buffer per field, and three separate buffers for the velocity
//! components. Advection uses ping-pong buffer pairs; every other pass runs in
//! place. One compute dispatch runs each pass, with workgroup size 8x8x2.
//!
//! Fuel lives on the device. [`GpuSolver::upload_fuel`] writes it and the
//! solver advects, burns and cools it in the same order as the CPU solver.

mod collider;
mod collider_layout;
mod field_list;
pub mod fields;
mod force;
mod force_layout;
mod force_step;
mod inject;
mod inject_layout;
mod mask;
mod mask_layout;
mod noise;
mod slab_pass;
pub mod slabs;

pub use collider::ColliderField;
pub use force::ForceSpec;
pub use inject::FieldSource;
pub use mask::MaskField;

use std::sync::mpsc;

use bytemuck::{Pod, Zeroable};
use openember_core::{
    Grid, PassTimes, ProfilePass, SimError, SimParams, Solver, Volume, elapsed_ms, now,
};

use crate::GpuError;

use field_list::FieldList;

/// One workgroup covers 8x8x2 cells.
const WORKGROUP: (u32, u32, u32) = (8, 8, 2);

/// Shows the byte layout that matches the WGSL `Uniforms` struct.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    mac: u32,
    cell_size: f32,
    dt: f32,
    k: f32,
    buoyancy: f32,
    vorticity: f32,
    cooling: f32,
    ambient: f32,
    density_dissipation: f32,
    velocity_damping: f32,
    ignition: f32,
    turbulence: f32,
    emit_noise: f32,
    gravity: [f32; 3],
    emit_heat: f32,
    burner_holes: u32,
    burner_spacing: f32,
    emit_phase: u32,
    confinement: f32,
    seed: u32,
    origin_x: f32,
    origin_y: f32,
    origin_z: f32,
    origin_axis: f32,
    emit_radius: f32,
    /// First plane of the slab the compute pass reads, in cells along z.
    slab_start_z: u32,
    /// How many planes the slab holds. Zero means the whole grid.
    slab_depth_z: u32,
    /// Projection relaxation per Jacobi sweep.
    relax: f32,
    /// Sub-grid turbulence strength, metres per second squared.
    subgrid_strength: f32,
    /// Sub-grid turbulence wavelength, in cells.
    subgrid_scale: f32,
    /// Sub-grid turbulence octaves, 1 to 4.
    subgrid_octaves: u32,
    time: f32,
    wind_x: f32,
    wind_y: f32,
    wind_z: f32,
    /// Nonzero selects the shared RK4 backtrace for velocity and scalars.
    rk4: u32,
    reaction_sheet: f32,
    sheet_thickness: f32,
    pad_rk4_c: u32,
    flame_curl: f32,
    flame_tear: f32,
    pad_flame_c: u32,
    pad_flame_d: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GridUniform {
    nx: u32,
    ny: u32,
    nz: u32,
    _pad: u32,
    /// Where the level's slab starts, and how many planes it holds. A level
    /// that fits in one buffer keeps 0 and the whole height.
    slab_start: u32,
    slab_depth: u32,
    _pad2: u32,
    /// Projection relaxation, carried as bits so the struct stays 32 bytes.
    relax: f32,
}

struct Scratch {
    a: FieldList,
    b: FieldList,
    c: FieldList,
    d: FieldList,
}

struct VelocityBuffers {
    x: FieldList,
    y: FieldList,
    z: FieldList,
}

struct ScalarBuffers {
    density: FieldList,
    temperature: FieldList,
    fuel: FieldList,
    /// The age of the smoke at each cell, in seconds.
    age: FieldList,
}

struct Level {
    pressure: [FieldList; 2],
    rhs: FieldList,
}

struct Buffers {
    velocity: VelocityBuffers,
    scalars: ScalarBuffers,
    /// Where advection writes. A cell reads its neighbours, so a field cannot
    /// be advected into itself: every advected field lands here and is copied
    /// back after its own pass. Five fields cover all seven outputs: velocity
    /// takes three, density and temperature take two, and fuel and age take the
    /// first of those on their own pass.
    scratch: Scratch,
    levels: Vec<Level>,
    /// Curl x, y and z plus its magnitude. These alias the four scratch
    /// fields: curl is computed after advection and consumed before the next
    /// advect pass writes the scratch, so no fifth set of buffers is needed.
    curl: [FieldList; 3],
    curl_magnitude: FieldList,
    noise: [FieldList; 3],
}

struct Layouts {
    advect_scalars: wgpu::BindGroupLayout,
    velocity_fuel: wgpu::BindGroupLayout,
    advect_age: wgpu::BindGroupLayout,
    boundaries: wgpu::BindGroupLayout,
    subgrid: wgpu::BindGroupLayout,
    forces: wgpu::BindGroupLayout,
    curl: wgpu::BindGroupLayout,
    turbulence: wgpu::BindGroupLayout,
    divergence: wgpu::BindGroupLayout,
    multigrid: wgpu::BindGroupLayout,
    multigrid_uniform: wgpu::BindGroupLayout,
    residual: wgpu::BindGroupLayout,
    gradient: wgpu::BindGroupLayout,
    gradient_scalars: wgpu::BindGroupLayout,
    sheet_outflow: wgpu::BindGroupLayout,
    sheet_swirl: wgpu::BindGroupLayout,
    sheet_combust: wgpu::BindGroupLayout,
    sheet_relax: wgpu::BindGroupLayout,
    sanitize: wgpu::BindGroupLayout,
}

struct Pipelines {
    advect_scalars: wgpu::ComputePipeline,
    advect_velocity_fuel_clamped: wgpu::ComputePipeline,
    advect_age: wgpu::ComputePipeline,
    boundaries: wgpu::ComputePipeline,
    subgrid: wgpu::ComputePipeline,
    forces: wgpu::ComputePipeline,
    curl: wgpu::ComputePipeline,
    vorticity: wgpu::ComputePipeline,
    vorticity_confinement: wgpu::ComputePipeline,
    confinement: wgpu::ComputePipeline,
    turbulence: wgpu::ComputePipeline,
    turbulence_clamped: wgpu::ComputePipeline,
    divergence: wgpu::ComputePipeline,
    smooth: wgpu::ComputePipeline,
    restrict: wgpu::ComputePipeline,
    prolong: wgpu::ComputePipeline,
    residual: wgpu::ComputePipeline,
    gradient_clamped: wgpu::ComputePipeline,
    gradient_scalars: wgpu::ComputePipeline,
    scalars_outflow: wgpu::ComputePipeline,
    sheet_swirl: wgpu::ComputePipeline,
    sheet_combust: wgpu::ComputePipeline,
    sheet_relax: wgpu::ComputePipeline,
    sanitize: wgpu::ComputePipeline,
    emit: wgpu::ComputePipeline,
    field_to_texture: wgpu::ComputePipeline,
    max_speed: wgpu::ComputePipeline,
}

/// The layouts the advection bind groups are built from, one a slab.
struct AdvectLayouts {
    scalars: wgpu::BindGroupLayout,
    velocity_fuel: wgpu::BindGroupLayout,
    age: wgpu::BindGroupLayout,
}

/// The GPU Eulerian solver.
pub struct GpuSolver {
    device: wgpu::Device,
    queue: wgpu::Queue,
    grid: Grid,
    cells: u32,
    uniform: wgpu::Buffer,
    level_dims: Vec<[u32; 3]>,
    density_texture: wgpu::Texture,
    temperature_texture: wgpu::Texture,
    fuel_texture: wgpu::Texture,
    age_texture: wgpu::Texture,
    max_speed_buffer: wgpu::Buffer,
    max_speed_readback: wgpu::Buffer,
    /// One atomic u32 holding the maximum pressure residual of a sweep.
    residual_buffer: wgpu::Buffer,
    residual_readback: wgpu::Buffer,
    emit_noise: f32,
    emit_heat: f32,
    emit_radius: f32,
    emit_origin: [f32; 4],
    emit_phase: u32,
    time: f32,
    last_substeps: u32,
    last_peak_velocity: f32,
    last_cfl: f32,
    /// True when the last write to the live fields ended with a sanitize pass
    /// or only zeroed buffers were written. A step then skips the leading
    /// sanitize, because the trailing one already guaranteed finite fields.
    sanitized: bool,
    /// Jacobi sweeps per multigrid level, from the pressure iteration count.
    sweeps: u32,
    pipelines: Pipelines,
    buffers: Buffers,
    force: force::ForcePass,
    inject: inject::InjectPass,
    /// The largest storage buffer the device allows, capped by the slab limit.
    buffer_limit: u64,
    /// How the grid is cut into slabs for the inject source.
    inject_plan: slabs::SlabPlan,
    /// How every field is cut into slabs, and the limit each slab is held to.
    field_plans: fields::GridFields,
    /// Advection runs once a slab: its runs, its uniforms and uniform groups.
    advect_runs: Vec<slab_pass::SlabRun>,
    advect_uniforms: Vec<wgpu::Buffer>,
    advect_groups: Vec<wgpu::BindGroup>,
    /// The layouts the per-slab advection bind groups are built from.
    advect_layouts: AdvectLayouts,
    /// The layouts the per-slab force, curl and divergence groups are built
    /// from.
    forces_layout: wgpu::BindGroupLayout,
    curl_layout: wgpu::BindGroupLayout,
    divergence_layout: wgpu::BindGroupLayout,
    /// The layouts the per-slab turbulence, outflow, combustion, relax,
    /// sanitize, emit, field copy and CFL groups are built from.
    turbulence_layout: wgpu::BindGroupLayout,
    gradient_scalars_layout: wgpu::BindGroupLayout,
    sheet_outflow_layout: wgpu::BindGroupLayout,
    sheet_swirl_layout: wgpu::BindGroupLayout,
    sheet_combust_layout: wgpu::BindGroupLayout,
    sheet_relax_layout: wgpu::BindGroupLayout,
    sanitize_layout: wgpu::BindGroupLayout,
    emit_layout: wgpu::BindGroupLayout,
    field_layout: wgpu::BindGroupLayout,
    max_speed_layout: wgpu::BindGroupLayout,
    /// The texture each field is copied into for the renderer, one slab a pass.
    density_view: wgpu::TextureView,
    temperature_view: wgpu::TextureView,
    fuel_view: wgpu::TextureView,
    age_view: wgpu::TextureView,
    /// The layouts the per-slab boundary and gradient groups are built from.
    boundaries_layout: wgpu::BindGroupLayout,
    subgrid_layout: wgpu::BindGroupLayout,
    gradient_layout: wgpu::BindGroupLayout,
    /// Jacobi runs once a slab at every level: its runs, the grid uniform each
    /// slab owns, and the uniform groups those make.
    smooth_runs: Vec<Vec<slab_pass::SlabRun>>,
    smooth_uniforms: Vec<Vec<wgpu::Buffer>>,
    smooth_groups: Vec<Vec<wgpu::BindGroup>>,
    /// The layout the per-slab Jacobi bind groups are built from.
    smooth_layout: wgpu::BindGroupLayout,
    /// The uniform layout the restrict and prolong pairs are built from at
    /// dispatch time: one per-slab grid for the fine level, one for the coarse.
    smooth_uniform_layout: wgpu::BindGroupLayout,
    collider: collider::ColliderPass,
    mask: mask::MaskPass,
    /// `false` selects buffer set A, `true` selects set B.
    noise_seed: Option<(u32, f32, u32)>,
    noise_potential: Vec<[f32; 3]>,
    noise_field: Vec<[f32; 3]>,
    host_x: Vec<f32>,
    host_y: Vec<f32>,
    host_z: Vec<f32>,
    host_noise: [Vec<f32>; 3],
    /// Per-pass CPU time spent submitting each solver pass in the last step.
    pass_ms: PassTimes,
    /// Opt-in pressure warm start: keep the previous pressure as the guess.
    pressure_warm_start: bool,
    /// Fast pressure projection: one warm-started fine-level solve, no coarse
    /// levels. Off keeps the recursive V-cycle path.
    fast_projection: bool,
    /// Residual tolerance for the fast projection. Zero runs every sweep; a
    /// positive value measures each sweep's residual and stops at or below it.
    pressure_tolerance: f32,
    /// Single-level fast sweeps the last step ran, summed over its substeps.
    last_pressure_sweeps: u32,
    /// Largest pressure residual measured after the last fast projection.
    last_pressure_residual: f32,
    /// Layout of the residual reduction bind group.
    residual_layout: wgpu::BindGroupLayout,
}

/// The `true` entry means a read-only storage binding.
type StorageEntry = (u32, bool);

impl GpuSolver {
    /// Builds the solver and every pipeline for `grid`.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, grid: Grid) -> Result<Self, GpuError> {
        Self::with_limit(device, queue, grid, None)
    }

    /// Builds a solver whose slabs are held under `limit` bytes.
    ///
    /// `new` passes none, so the device decides. The limit is capped by the
    /// device's own buffer limit and by [`slabs::SLAB_LIMIT`].
    pub fn with_limit(
        device: wgpu::Device,
        queue: wgpu::Queue,
        grid: Grid,
        limit: Option<u64>,
    ) -> Result<Self, GpuError> {
        Self::build(device, queue, grid, limit, None)
    }

    /// Builds a solver whose fields are cut into slabs under `field_limit`
    /// bytes, whatever the device allows. A test uses it to force a seam.
    pub fn with_field_limit(
        device: wgpu::Device,
        queue: wgpu::Queue,
        grid: Grid,
        field_limit: u64,
    ) -> Result<Self, GpuError> {
        Self::build(device, queue, grid, None, Some(field_limit))
    }

    /// Builds the solver. `limit` sizes the inject, mask and collider buffers;
    /// `field_limit` sizes the slabs of the fields themselves.
    fn build(
        device: wgpu::Device,
        queue: wgpu::Queue,
        grid: Grid,
        limit: Option<u64>,
        field_limit_override: Option<u64>,
    ) -> Result<Self, GpuError> {
        if grid.size.contains(&0) {
            return Err(GpuError::Sim(SimError::EmptyGrid { size: grid.size }));
        }
        if !grid.cell_size.is_finite() || grid.cell_size <= 0.0 {
            return Err(GpuError::Sim(SimError::InvalidParameter {
                field: "grid.cell_size",
            }));
        }
        let cells = grid
            .size
            .iter()
            .try_fold(1usize, |total, &n| total.checked_mul(n as usize));
        let cells = cells.ok_or(GpuError::Sim(SimError::InvalidParameter {
            field: "grid.size",
        }))?;
        let cells_u32 = u32::try_from(cells)
            .map_err(|_| GpuError::Sim(SimError::InvalidParameter { field: "grid.size" }))?;
        let bytes = cells as u64 * 4;
        // Every field is cut into z slabs, so a grid may hold far more than one
        // buffer. What still has to fit is the 3D texture each field is copied
        // into for the renderer, and the 32 bits a cell index needs.
        let texture_limit = device.limits().max_texture_dimension_3d;
        if let Some(&axis) = grid.size.iter().find(|&&n| n > texture_limit) {
            return Err(GpuError::TextureTooLarge {
                axis,
                limit: texture_limit,
            });
        }
        // One field a cell. A field's slabs follow the device's own limits, not
        // the smaller limit `with_limit` gives the mask, collider and inject
        // buffers, and `FieldList` holds each slab under `slabs::SLAB_LIMIT`.
        let mut field_limit = device
            .limits()
            .max_buffer_size
            .min(device.limits().max_storage_buffer_binding_size);
        if let Some(forced) = field_limit_override {
            field_limit = field_limit.min(forced.max(4096));
        }
        // A slab is a run of z planes, so every slab but the last is whole.
        let field_plane = u64::from(grid.size[0]) * u64::from(grid.size[1]);
        let _ = field_plane;

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("solver uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("solver uniform layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let mut level_dims = vec![grid.size];
        loop {
            let current = *level_dims.last().expect("level");
            // Coarsen until every axis is small. A one-cell axis stays one
            // cell and the shader weights each axis by its own spacing ratio,
            // so long axes on thin shaped grids can keep coarsening
            // (v0.64.0 item 4).
            if current.iter().all(|&n| n <= 4) {
                break;
            }
            let next = [
                current[0].div_ceil(2).max(1),
                current[1].div_ceil(2).max(1),
                current[2].div_ceil(2).max(1),
            ];
            if next == current {
                break;
            }
            level_dims.push(next);
        }
        let multigrid_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("multigrid uniform layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let velocity =
            velocity_buffers(&device, "velocity", cells as u64, field_limit, field_plane);
        let scalars = scalar_buffers(&device, "scalars", cells as u64, field_limit, field_plane);
        let scratch = Scratch {
            a: FieldList::new(
                &device,
                "advect scratch a",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
            b: FieldList::new(
                &device,
                "advect scratch b",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
            c: FieldList::new(
                &device,
                "advect scratch c",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
            d: FieldList::new(
                &device,
                "advect scratch d",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
        };
        // Each level is cut at a depth that lines its slabs up with the level
        // below, so a coarse slab holds the coarse planes of one fine slab.
        let level_planes = level_planes(&level_dims, field_limit, field_plane);
        let levels: Vec<Level> = level_dims
            .iter()
            .zip(&level_planes)
            .map(|(dims, &planes)| {
                let level_cells = u64::from(dims[0]) * u64::from(dims[1]) * u64::from(dims[2]);
                let level_plane = u64::from(dims[0]) * u64::from(dims[1]);
                let cut = |label: &str| {
                    FieldList::with_planes(&device, label, level_cells, planes, 4, level_plane)
                };
                Level {
                    pressure: [cut("level pressure A"), cut("level pressure B")],
                    rhs: cut("level rhs"),
                }
            })
            .collect();
        let density_texture = field_texture(&device, "density field", grid.size);
        let temperature_texture = field_texture(&device, "temperature field", grid.size);
        let fuel_texture = field_texture(&device, "fuel field", grid.size);
        let age_texture = field_texture(&device, "age field", grid.size);
        let density_view = density_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let temperature_view =
            temperature_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let fuel_view = fuel_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let age_view = age_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let max_speed_buffer = storage_buffer(&device, "max speed", 4);
        let residual_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("pressure residual max"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let residual_readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("pressure residual readback"),
            size: 4,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let max_speed_readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("max speed readback"),
            size: 4,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Curl reuses the advect scratch buffers. Advection copies its
        // results into the live state before the curl pass writes here, and
        // curl is consumed by confinement before the next advect pass.
        let curl = [scratch.a.clone(), scratch.b.clone(), scratch.c.clone()];
        let curl_magnitude = scratch.d.clone();
        let noise_buffers = [
            FieldList::new(
                &device,
                "noise x",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
            FieldList::new(
                &device,
                "noise y",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
            FieldList::new(
                &device,
                "noise z",
                cells as u64,
                4,
                field_limit,
                field_plane,
            ),
        ];
        let buffers = Buffers {
            velocity,
            scalars,
            scratch,
            levels,
            curl,
            curl_magnitude,
            noise: noise_buffers,
        };

        let layouts = Layouts {
            advect_scalars: storage_layout(
                &device,
                "advect scalars layout",
                &[
                    (0, true),
                    (1, true),
                    (2, true),
                    (6, true),
                    (7, false),
                    (8, true),
                    (9, false),
                ],
            ),
            velocity_fuel: storage_layout(
                &device,
                "advect velocity and fuel layout",
                &[
                    (0, true),
                    (1, true),
                    (2, true),
                    (3, false),
                    (4, false),
                    (5, false),
                    (10, true),
                    (11, false),
                ],
            ),
            advect_age: storage_layout(
                &device,
                "advect age layout",
                &[
                    (0, true),
                    (1, true),
                    (2, true),
                    (36, true),
                    (34, true),
                    (35, false),
                ],
            ),
            boundaries: storage_layout(
                &device,
                "boundaries layout",
                &[(12, false), (13, false), (14, false)],
            ),
            subgrid: storage_layout(
                &device,
                "subgrid layout",
                &[(12, false), (13, false), (14, false)],
            ),
            forces: storage_layout(
                &device,
                "forces layout",
                &[(12, false), (13, false), (14, false), (18, true)],
            ),
            curl: storage_layout(
                &device,
                "curl layout",
                &[
                    (12, false),
                    (13, false),
                    (14, false),
                    (19, false),
                    (20, false),
                    (21, false),
                    (22, false),
                ],
            ),
            turbulence: storage_layout(
                &device,
                "turbulence layout",
                &[
                    (12, false),
                    (13, false),
                    (14, false),
                    (23, true),
                    (24, true),
                    (25, true),
                ],
            ),
            divergence: storage_layout(
                &device,
                "divergence layout",
                &[(12, false), (13, false), (14, false), (29, false)],
            ),
            multigrid: storage_layout(
                &device,
                "multigrid layout",
                &[(0, true), (1, true), (2, false)],
            ),
            multigrid_uniform: multigrid_layout,
            residual: storage_layout(
                &device,
                "pressure residual layout",
                &[(0, true), (1, true), (2, false)],
            ),
            gradient: storage_layout(
                &device,
                "gradient layout",
                &[(32, true), (12, false), (13, false), (14, false)],
            ),
            gradient_scalars: storage_layout(
                &device,
                "gradient and scalars layout",
                &[
                    (32, true),
                    (12, false),
                    (13, false),
                    (14, false),
                    (15, false),
                    (16, false),
                    (17, false),
                ],
            ),
            sheet_outflow: storage_layout(
                &device,
                "sheet outflow layout",
                &[(13, false), (15, false), (16, false), (17, false)],
            ),
            sheet_swirl: storage_layout(
                &device,
                "sheet swirl layout",
                &[
                    (37, true),
                    (38, true),
                    (39, true),
                    (40, true),
                    (12, false),
                    (13, false),
                    (14, false),
                    (17, false),
                ],
            ),
            sheet_combust: storage_layout(
                &device,
                "sheet combustion layout",
                &[
                    (37, true),
                    (38, true),
                    (39, true),
                    (40, true),
                    (15, false),
                    (16, false),
                    (17, false),
                ],
            ),
            sheet_relax: storage_layout(
                &device,
                "sheet relax layout",
                &[
                    (12, false),
                    (13, false),
                    (14, false),
                    (15, false),
                    (16, false),
                ],
            ),
            sanitize: storage_layout(
                &device,
                "sanitize layout",
                &[
                    (12, false),
                    (13, false),
                    (14, false),
                    (15, false),
                    (16, false),
                    (17, false),
                ],
            ),
        };

        let device = device;
        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("solver passes"),
            source: wgpu::ShaderSource::Wgsl(include_str!("passes.wgsl").into()),
        });
        let multigrid_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("multigrid passes"),
            source: wgpu::ShaderSource::Wgsl(include_str!("multigrid.wgsl").into()),
        });
        let residual_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pressure residual pass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("residual.wgsl").into()),
        });
        let emit_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("emitter and field copy"),
            source: wgpu::ShaderSource::Wgsl(include_str!("emit.wgsl").into()),
        });
        let cfl_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("CFL reduction"),
            source: wgpu::ShaderSource::Wgsl(include_str!("cfl.wgsl").into()),
        });
        let max_speed_layout = storage_layout(
            &device,
            "max speed layout",
            &[(0, true), (1, true), (2, true), (3, false)],
        );
        let mut emit_entries: Vec<wgpu::BindGroupLayoutEntry> = (0..7)
            .map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage {
                        read_only: binding >= 3,
                    },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            })
            .collect();
        emit_entries.push(wgpu::BindGroupLayoutEntry {
            binding: 8,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        });
        emit_entries.push(wgpu::BindGroupLayoutEntry {
            binding: 7,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: wgpu::TextureFormat::R32Float,
                view_dimension: wgpu::TextureViewDimension::D3,
            },
            count: None,
        });
        let emit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("emit layout"),
            entries: &emit_entries,
        });
        // Four storage reads and four texture writes: one dispatch copies
        // density, temperature, fuel and age to their volume textures.
        let field_entries = [
            (6u32, true),
            (9, true),
            (10, true),
            (11, true),
            (7, false),
            (12, false),
            (13, false),
            (14, false),
        ];
        let field_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("field copy layout"),
            entries: &field_entries.map(|(binding, read_only)| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: if read_only {
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    }
                } else {
                    wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::R32Float,
                        view_dimension: wgpu::TextureViewDimension::D3,
                    }
                },
                count: None,
            }),
        });
        let pipelines = Pipelines {
            advect_scalars: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.advect_scalars,
                "advect_scalars",
            ),
            advect_velocity_fuel_clamped: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.velocity_fuel,
                "advect_velocity_fuel_clamped",
            ),
            advect_age: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.advect_age,
                "advect_age",
            ),
            boundaries: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.boundaries,
                "boundaries",
            ),
            subgrid: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.subgrid,
                "subgrid",
            ),
            forces: pipeline(&device, &shader, &uniform_layout, &layouts.forces, "forces"),
            curl: pipeline(&device, &shader, &uniform_layout, &layouts.curl, "curl"),
            vorticity: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.curl,
                "vorticity",
            ),
            confinement: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.curl,
                "confinement",
            ),
            vorticity_confinement: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.curl,
                "vorticity_confinement",
            ),
            turbulence: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.turbulence,
                "turbulence",
            ),
            turbulence_clamped: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.turbulence,
                "turbulence_clamped",
            ),
            divergence: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.divergence,
                "divergence_pass",
            ),
            smooth: pipeline(
                &device,
                &multigrid_shader,
                &layouts.multigrid_uniform,
                &layouts.multigrid,
                "jacobi_smooth",
            ),
            restrict: pipeline(
                &device,
                &multigrid_shader,
                &layouts.multigrid_uniform,
                &layouts.multigrid,
                "restrict_residual",
            ),
            prolong: pipeline(
                &device,
                &multigrid_shader,
                &layouts.multigrid_uniform,
                &layouts.multigrid,
                "prolong_add",
            ),
            residual: pipeline(
                &device,
                &residual_shader,
                &layouts.multigrid_uniform,
                &layouts.residual,
                "pressure_residual",
            ),
            gradient_clamped: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.gradient,
                "gradient_clamped",
            ),
            gradient_scalars: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.gradient_scalars,
                "gradient_scalars",
            ),
            scalars_outflow: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.sheet_outflow,
                "scalars_outflow",
            ),
            sheet_swirl: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.sheet_swirl,
                "sheet_swirl",
            ),
            sheet_combust: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.sheet_combust,
                "sheet_combust",
            ),
            sheet_relax: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.sheet_relax,
                "sheet_relax",
            ),
            sanitize: pipeline(
                &device,
                &shader,
                &uniform_layout,
                &layouts.sanitize,
                "sanitize",
            ),
            emit: pipeline(&device, &emit_shader, &uniform_layout, &emit_layout, "emit"),
            field_to_texture: pipeline(
                &device,
                &emit_shader,
                &uniform_layout,
                &field_layout,
                "fields_to_texture",
            ),
            max_speed: pipeline(
                &device,
                &cfl_shader,
                &uniform_layout,
                &max_speed_layout,
                "max_speed_pass",
            ),
        };
        if let Some(error) = pollster::block_on(error_scope.pop()) {
            return Err(GpuError::Shader(error.to_string()));
        }

        // Advection runs once a slab. Each slab gets its own uniform, holding
        // its first plane and its depth, and its own bind groups, built when
        // the pass is recorded from the layouts kept here.
        let advect_layouts = AdvectLayouts {
            scalars: layouts.advect_scalars.clone(),
            velocity_fuel: layouts.velocity_fuel.clone(),
            age: layouts.advect_age.clone(),
        };
        let curl_layout = layouts.curl.clone();
        let divergence_layout = layouts.divergence.clone();
        let boundaries_layout = layouts.boundaries.clone();
        let subgrid_layout = layouts.subgrid.clone();
        let gradient_layout = layouts.gradient.clone();
        let gradient_scalars_layout = layouts.gradient_scalars.clone();
        let sheet_outflow_layout = layouts.sheet_outflow.clone();
        let sheet_swirl_layout = layouts.sheet_swirl.clone();
        let sheet_combust_layout = layouts.sheet_combust.clone();
        let sheet_relax_layout = layouts.sheet_relax.clone();
        let forces_layout = layouts.forces.clone();
        // The passes that run once a slab too keep their layouts, so a bind
        // group can be made for each slab of a cut field.
        let turbulence_layout = layouts.turbulence.clone();
        let sanitize_layout = layouts.sanitize.clone();
        // Jacobi runs once a slab at every level. Each slab owns a grid uniform
        // with its first plane and its depth, and a uniform group over it; the
        // bind groups over pressure and right-hand side are built per sweep.
        let mut smooth_runs = Vec::with_capacity(buffers.levels.len());
        let mut smooth_uniforms = Vec::with_capacity(buffers.levels.len());
        let mut smooth_groups = Vec::with_capacity(buffers.levels.len());
        for (level, dims) in buffers.levels.iter().zip(&level_dims) {
            let level_cells = u64::from(dims[0]) * u64::from(dims[1]) * u64::from(dims[2]);
            let runs = slab_pass::plane_runs(&level.pressure[0].slabs(), *dims, level_cells);
            let mut uniforms = Vec::with_capacity(runs.len());
            let mut groups = Vec::with_capacity(runs.len());
            for run in &runs {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("jacobi slab uniform"),
                    size: std::mem::size_of::<GridUniform>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                queue.write_buffer(
                    &buffer,
                    0,
                    bytemuck::bytes_of(&GridUniform {
                        nx: dims[0],
                        ny: dims[1],
                        nz: dims[2],
                        _pad: 0,
                        slab_start: run.z_start,
                        slab_depth: run.depth,
                        _pad2: 0,
                        relax: 1.0,
                    }),
                );
                groups.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("jacobi slab uniform group"),
                    layout: &layouts.multigrid_uniform,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: buffer.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: buffer.as_entire_binding(),
                        },
                    ],
                }));
                uniforms.push(buffer);
            }
            smooth_runs.push(runs);
            smooth_uniforms.push(uniforms);
            smooth_groups.push(groups);
        }
        let smooth_layout = layouts.multigrid.clone();
        let smooth_uniform_layout = layouts.multigrid_uniform.clone();
        let advect_runs =
            slab_pass::plane_runs(&buffers.velocity.x.slabs(), grid.size, cells as u64);
        let advect_uniforms: Vec<wgpu::Buffer> = advect_runs
            .iter()
            .map(|_| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("advect slab uniform"),
                    size: std::mem::size_of::<Uniforms>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect();
        let advect_groups: Vec<wgpu::BindGroup> = advect_uniforms
            .iter()
            .map(|buffer| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("advect slab uniform group"),
                    layout: &uniform_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                })
            })
            .collect();

        let force = force::ForcePass::new(
            &device,
            &buffers.velocity,
            &buffers.scalars,
            &density_view,
            &temperature_view,
            &uniform_layout,
        );
        let device_limit = device
            .limits()
            .max_storage_buffer_binding_size
            .min(slabs::SLAB_LIMIT);
        let buffer_limit = limit.unwrap_or(device_limit).min(device_limit);
        let inject_plan = slabs::SlabPlan::new(cells as u64, 24, buffer_limit);
        let field_plans =
            fields::GridFields::new(grid.size[0], grid.size[1], grid.size[2], buffer_limit);
        let inject = inject::InjectPass::new(
            &device,
            &buffers.velocity,
            &buffers.scalars,
            bytes,
            inject_plan.bytes(24).min(bytes * 6),
            &uniform_layout,
        );
        let collider = collider::ColliderPass::new(
            &device,
            &buffers.velocity,
            &buffers.scalars,
            grid.size,
            buffer_limit,
            &uniform_layout,
        );
        let mask = mask::MaskPass::new(
            &device,
            &buffers.velocity,
            &buffers.scalars,
            grid.size,
            buffer_limit,
            &uniform_layout,
        );
        let zero = Vec::new();
        Ok(Self {
            device,
            queue,
            grid,
            cells: cells_u32,
            uniform,
            level_dims,
            density_texture,
            temperature_texture,
            fuel_texture,
            age_texture,
            max_speed_buffer,
            max_speed_readback,
            residual_buffer,
            residual_readback,
            emit_noise: 0.0,
            emit_heat: 0.9,
            emit_radius: 0.055,
            emit_origin: [0.0; 4],
            emit_phase: 0,
            time: 0.0,
            last_substeps: 1,
            last_peak_velocity: 0.0,
            last_cfl: 0.0,
            sanitized: true,
            sweeps: 2,
            pipelines,
            buffers,
            force,
            inject,
            buffer_limit,
            inject_plan,
            field_plans,
            advect_runs,
            advect_uniforms,
            advect_groups,
            advect_layouts,
            curl_layout,
            divergence_layout,
            boundaries_layout,
            subgrid_layout,
            gradient_layout,
            forces_layout,
            turbulence_layout,
            gradient_scalars_layout,
            sheet_outflow_layout,
            sheet_swirl_layout,
            sheet_combust_layout,
            sheet_relax_layout,
            sanitize_layout,
            emit_layout,
            field_layout,
            max_speed_layout,
            density_view: density_view.clone(),
            temperature_view: temperature_view.clone(),
            fuel_view: fuel_view.clone(),
            age_view: age_view.clone(),
            smooth_runs,
            smooth_uniforms,
            smooth_groups,
            smooth_layout,
            smooth_uniform_layout,
            collider,
            mask,
            noise_seed: None,
            noise_potential: Vec::new(),
            noise_field: Vec::new(),
            host_x: zero.clone(),
            host_y: zero.clone(),
            host_z: zero.clone(),
            host_noise: [Vec::new(), Vec::new(), Vec::new()],
            pass_ms: PassTimes::default(),
            pressure_warm_start: false,
            fast_projection: false,
            pressure_tolerance: 0.0,
            last_pressure_sweeps: 0,
            last_pressure_residual: 0.0,
            residual_layout: layouts.residual.clone(),
        })
    }

    /// Per-pass CPU submit times of the last step, indexed by
    /// [`ProfilePass::index`]. These are the times spent encoding and
    /// submitting each pass group, not GPU kernel durations.
    pub fn profile_times(&self) -> [f32; ProfilePass::COUNT] {
        self.pass_ms.ms
    }

    /// Clears the per-pass submit times before a step records them.
    pub(crate) fn reset_profile_times(&mut self) {
        self.pass_ms.reset();
    }

    /// Turns the opt-in pressure warm start on or off.
    ///
    /// The default is off, which clears pressure before every projection and
    /// keeps the numbers of the releases before 0.39.0 unchanged.
    pub fn set_pressure_warm_start(&mut self, on: bool) {
        self.pressure_warm_start = on;
    }

    /// True when the pressure warm start is on.
    pub fn pressure_warm_start(&self) -> bool {
        self.pressure_warm_start
    }

    /// Single-level fast sweeps the last step ran, summed over its substeps.
    /// Zero on the recursive V-cycle path or when the fast path ran no sweep.
    pub fn pressure_sweeps(&self) -> u32 {
        self.last_pressure_sweeps
    }

    /// Largest pressure residual measured after the last fast projection;
    /// zero when no tolerance was measured.
    pub fn pressure_residual(&self) -> f32 {
        self.last_pressure_residual
    }

    fn reset_pressure_report(&mut self) {
        self.last_pressure_sweeps = 0;
        self.last_pressure_residual = 0.0;
    }

    fn fast_tolerance_active(&self) -> bool {
        self.fast_projection && self.pressure_tolerance > 0.0
    }

    /// The largest storage buffer the device allows, capped by the slab limit.
    pub fn buffer_limit(&self) -> u64 {
        self.buffer_limit
    }

    /// The plan that cuts the grid into slabs, and how many it found.
    pub fn inject_plan(&self) -> slabs::SlabPlan {
        self.inject_plan
    }

    /// How every field would be cut into slabs at this device's limit.
    ///
    /// The inject source is the only field bound slab by slab today; the rest
    /// are still bound whole, so this reports the plan the tiling will use.
    pub fn field_plans(&self) -> &fields::GridFields {
        &self.field_plans
    }

    /// How many slabs the fields are cut into. One means one buffer a field.
    pub fn field_slabs(&self) -> u32 {
        self.advect_runs.len() as u32
    }

    /// How many slabs the fine pressure is cut into.
    pub fn pressure_slabs(&self) -> u32 {
        self.buffers.levels[0].pressure[0].len() as u32
    }

    /// The grid this solver was built for.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// The live density field as a 3D texture, for the renderer. It is
    /// updated on the device after every step, with no host copy.
    pub fn density_texture(&self) -> &wgpu::Texture {
        &self.density_texture
    }

    /// The live temperature field as a 3D texture.
    pub fn temperature_texture(&self) -> &wgpu::Texture {
        &self.temperature_texture
    }

    /// The live fuel field as a 3D texture.
    pub fn fuel_texture(&self) -> &wgpu::Texture {
        &self.fuel_texture
    }

    /// The smoke age field as a 3D texture, in seconds.
    pub fn age_texture(&self) -> &wgpu::Texture {
        &self.age_texture
    }

    /// Runs a device-side plume emitter, then leaves the state on the device.
    pub fn inject_plume(&mut self, p: &SimParams, noise: f32) {
        self.inject_burner(p, noise, 0.9);
    }

    /// Runs the burner emitter with a chosen heat, then leaves the state on the device.
    pub fn inject_burner(&mut self, p: &SimParams, noise: f32, heat: f32) {
        let [nx, _, nz] = self.grid.size;
        self.inject_source(
            p,
            noise,
            heat,
            0.055,
            [nx as f32 * 0.5, 0.0, nz as f32 * 0.5, 0.0],
        );
    }

    /// Runs the emitter at a chosen heat, radius and origin. `origin` is in
    /// cells; its `w` component is 0 for an upward source and 1 for a source
    /// that enters from the left wall.
    pub fn inject_source(
        &mut self,
        p: &SimParams,
        noise: f32,
        heat: f32,
        radius: f32,
        origin: [f32; 4],
    ) {
        self.sanitized = false;
        self.emit_noise = noise;
        self.emit_heat = heat;
        self.emit_radius = radius;
        self.emit_origin = origin;
        self.emit_phase = self.emit_phase.wrapping_add(1);
        self.prepare(p, p.substeps.max(1));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("plume emitter"),
            });
        self.encode_emit(&mut encoder);
        self.queue.submit(Some(encoder.finish()));
    }

    /// Runs every substep and the field texture copy without reading anything
    /// back. Use [`GpuSolver::read_volume`] only for export, stills or tests.
    pub fn step_device(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.validate_params(p)?;
        self.pass_ms.reset();
        self.last_substeps = if p.adaptive_substeps {
            self.device_substeps(p)?
        } else {
            p.substeps.max(1)
        };
        self.last_cfl = p.reached_cfl(
            self.last_peak_velocity,
            self.last_substeps,
            self.grid.cell_size,
        );
        self.time += p.dt;
        self.prepare(p, self.last_substeps);
        self.run_substeps(p, None)
    }

    /// Reduces the maximum speed on the device and reads back that one
    /// number. The substep rule is the same as the CPU path.
    fn device_substeps(&mut self, p: &SimParams) -> Result<u32, SimError> {
        self.queue
            .write_buffer(&self.max_speed_buffer, 0, &0u32.to_ne_bytes());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("CFL reduction"),
            });
        self.encode_max_speed(&mut encoder);
        encoder.copy_buffer_to_buffer(&self.max_speed_buffer, 0, &self.max_speed_readback, 0, 4);
        let index = self.queue.submit(Some(encoder.finish()));
        let slice = self.max_speed_readback.slice(..);
        let (sender, receiver) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| SimError::Backend(error.to_string()))?;
        receiver
            .recv()
            .map_err(|error| SimError::Backend(error.to_string()))?
            .map_err(|error| SimError::Backend(format!("{error:?}")))?;
        let view = slice
            .get_mapped_range()
            .map_err(|error| SimError::Backend(error.to_string()))?;
        let bits = u32::from_ne_bytes(view[..4].try_into().expect("four bytes"));
        drop(view);
        self.max_speed_readback.unmap();
        let max_speed = f32::from_bits(bits);
        let peak = if max_speed.is_finite() && max_speed > 1.0e-6 {
            max_speed
        } else {
            0.0
        };
        self.last_peak_velocity = peak;
        let (steps, _) = p.substeps_for_speed(peak, self.grid.cell_size);
        self.last_cfl = p.reached_cfl(peak, steps, self.grid.cell_size);
        Ok(steps)
    }

    /// Records the CFL reduction once for each slab.
    ///
    /// The pass reads the velocity of the cell it is handed and folds its speed
    /// into one atomic maximum, so every slab writes the same place.
    fn encode_max_speed(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.max_speed_layout,
                &[
                    (0, velocity.x.slab(slab)),
                    (1, velocity.y.slab(slab)),
                    (2, velocity.z.slab(slab)),
                    (3, &self.max_speed_buffer),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.max_speed,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    /// Copies the three fields the renderer shows into their textures, one
    /// slab a dispatch.
    ///
    /// The shader writes the texture at the cell's own place, so a slab fills
    /// its own stretch of the texture and nothing is copied twice.
    fn encode_fields(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let started = now();
        let scalars = &self.buffers.scalars;
        for run in &self.advect_runs {
            let slab = run.index;
            let uniform = &self.advect_groups[slab as usize];
            let group = field_bind_group(
                &self.device,
                &self.field_layout,
                [
                    scalars.density.slab(slab),
                    scalars.temperature.slab(slab),
                    scalars.fuel.slab(slab),
                    scalars.age.slab(slab),
                ],
                [
                    &self.density_view,
                    &self.temperature_view,
                    &self.fuel_view,
                    &self.age_view,
                ],
            );
            self.run_with(encoder, &self.pipelines.field_to_texture, uniform, &group);
        }
        self.pass_ms.add(ProfilePass::Density, elapsed_ms(started));
    }

    /// Records the emitter once for each slab.
    ///
    /// The emitter writes the cells around its source, so each slab takes its
    /// noise and its scalars from its own buffers, and the shader skips the
    /// planes that are not its own.
    fn encode_emit(&self, encoder: &mut wgpu::CommandEncoder) {
        let scalars = &self.buffers.scalars;
        let velocity_y = &self.buffers.velocity.y;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = emit_bind_group(
                &self.device,
                &self.emit_layout,
                scalars.density.slab(slab),
                scalars.temperature.slab(slab),
                velocity_y.slab(slab),
                scalars.age.slab(slab),
                [
                    self.buffers.noise[0].slab(slab),
                    self.buffers.noise[1].slab(slab),
                    self.buffers.noise[2].slab(slab),
                ],
                self.buffers.noise[0].slab(slab),
                &self.density_view,
            );
            self.run_with(
                encoder,
                &self.pipelines.emit,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    /// The density buffer for the current ping-pong parity, as an `f32`
    /// structure-of-arrays field. It is usable as a read-only storage buffer.
    pub fn density_buffer(&self) -> &wgpu::Buffer {
        &self.buffers.scalars.density
    }

    /// The temperature buffer for the current parity, in the same layout as
    /// [`GpuSolver::density_buffer`].
    pub fn temperature_buffer(&self) -> &wgpu::Buffer {
        &self.buffers.scalars.temperature
    }

    /// The smoke age buffer for the current parity, in seconds.
    pub fn age_buffer(&self) -> &wgpu::Buffer {
        &self.buffers.scalars.age
    }

    /// Writes the internal fuel field. The length must match the grid.
    pub fn upload_fuel(&mut self, fuel: &[f32]) -> Result<(), SimError> {
        self.upload_scalar(fuel, 2)
    }

    /// Writes the density field as an initial source, with no stepping. The
    /// live density texture follows it, so a paused viewport shows it at once.
    pub fn upload_density(&mut self, density: &[f32]) -> Result<(), SimError> {
        self.upload_scalar(density, 0)
    }

    /// Writes the temperature field as an initial source, with no stepping.
    pub fn upload_temperature(&mut self, temperature: &[f32]) -> Result<(), SimError> {
        self.upload_scalar(temperature, 1)
    }

    fn upload_scalar(&mut self, values: &[f32], target: u8) -> Result<(), SimError> {
        if values.len() != self.cells as usize {
            return Err(SimError::DimensionMismatch {
                expected: self.cells as usize,
                found: values.len(),
            });
        }
        self.sanitized = false;
        let cells = self.cells as u64;
        let field = match target {
            0 => &self.buffers.scalars.density,
            1 => &self.buffers.scalars.temperature,
            _ => &self.buffers.scalars.fuel,
        };
        write_field(&self.queue, field, cells, values);
        // Keep the live volume textures in step with the uploaded field, so a
        // paused frame shows it before the next solver step. The field-copy
        // pass reads its grid bounds from the advect uniforms, so make sure
        // they hold the grid even before the first step.
        let mut base = Uniforms::zeroed();
        base.nx = self.grid.size[0];
        base.ny = self.grid.size[1];
        base.nz = self.grid.size[2];
        base.cell_size = self.grid.cell_size;
        base.slab_depth_z = self.grid.size[2];
        for (run, buffer) in self.advect_runs.iter().zip(&self.advect_uniforms) {
            let mut slab = base;
            slab.slab_start_z = run.z_start;
            slab.slab_depth_z = run.depth;
            self.queue
                .write_buffer(buffer, 0, bytemuck::bytes_of(&slab));
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("scalar upload copy"),
            });
        self.encode_fields(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        Ok(())
    }

    /// Reads the internal fuel field back in grid order.
    pub fn read_fuel(&self) -> Result<Vec<f32>, GpuError> {
        self.read_field(&self.buffers.scalars.fuel)
    }

    /// Runs the substeps on the current device state, without upload or
    /// readback. Use this when the state already lives on the device, for
    /// example to time one frame.
    pub fn step_retained(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.validate_params(p)?;
        self.pass_ms.reset();
        self.last_substeps = p.substeps.max(1);
        self.time += p.dt;
        self.prepare(p, self.last_substeps);
        self.run_substeps(p, None)
    }

    /// Copies density, temperature and velocity back into a volume.
    ///
    /// The copy uses a staging buffer with `MAP_READ`; the device is polled
    /// once for the mapping callback instead of spinning.
    pub fn read_volume(&self) -> Result<Volume, GpuError> {
        let cells = self.cells as usize;
        let plan = self.buffers.scalars.density.slabs();
        let cell_count = self.cells as u64;
        let mut volume = Volume {
            density: vec![0.0; cells],
            temperature: vec![0.0; cells],
            velocity: vec![[0.0; 3]; cells],
        };
        // One slab a staging round, and the slab is split again so five
        // fields fit under the device buffer limit. A 256³ grid is 64 MB a
        // field, so copying all five at once asks for more than lavapipe's
        // 256 MB buffer limit; 64 MB of staging keeps every card in range.
        const STAGING_LIMIT: u64 = 64 * 1024 * 1024;
        let max_cells = (STAGING_LIMIT / 5 / 4).max(1);
        for index in 0..plan.count {
            let (start, length) = plan.range(index, cell_count);
            let mut offset = 0u64;
            while offset < length {
                let count = (length - offset).min(max_cells);
                let bytes = count * 4;
                let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("volume readback"),
                    size: (bytes * 5).max(4),
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let mut encoder =
                    self.device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("volume readback copy"),
                        });
                for (field, layer) in [
                    (&self.buffers.velocity.x, 0u64),
                    (&self.buffers.velocity.y, 1),
                    (&self.buffers.velocity.z, 2),
                    (&self.buffers.scalars.density, 3),
                    (&self.buffers.scalars.temperature, 4),
                ] {
                    encoder.copy_buffer_to_buffer(
                        field.slab(index),
                        offset * 4,
                        &staging,
                        layer * bytes,
                        bytes,
                    );
                }
                let submission = self.queue.submit(Some(encoder.finish()));
                let floats = self.read_chunk(submission, &staging)?;
                let count = count as usize;
                for i in 0..count {
                    let at = start as usize + offset as usize + i;
                    volume.velocity[at] = [floats[i], floats[count + i], floats[2 * count + i]];
                    volume.density[at] = floats[3 * count + i];
                    volume.temperature[at] = floats[4 * count + i];
                }
                offset += count as u64;
            }
        }
        Ok(volume)
    }

    /// Submits the copies already recorded into `staging` and reads it back.
    ///
    /// The staging buffer is at most one slab, so a readback never wants a
    /// buffer larger than the device allows.
    /// The bytes the solver holds on the device now, every field and texture
    /// counted once.
    ///
    /// The figure a cell costs is this divided by the cell count. It is
    /// measured from the buffers, not estimated from a field list, so a change
    /// that adds or drops a field moves it.
    pub fn device_bytes(&self) -> u64 {
        let field = |list: &FieldList| -> u64 { list.buffers().iter().map(|b| b.size()).sum() };
        let mut total = 0u64;
        let v = &self.buffers.velocity;
        total += field(&v.x) + field(&v.y) + field(&v.z);
        let s = &self.buffers.scalars;
        total += field(&s.density) + field(&s.temperature) + field(&s.fuel) + field(&s.age);
        let scratch = &self.buffers.scratch;
        total += field(&scratch.a) + field(&scratch.b) + field(&scratch.c) + field(&scratch.d);
        for level in &self.buffers.levels {
            total += field(&level.pressure[0]) + field(&level.pressure[1]) + field(&level.rhs);
        }
        // Curl and curl magnitude alias these four scratch fields, so they
        // are already counted above and must not be counted a second time.
        for noise in &self.buffers.noise {
            total += field(noise);
        }
        // Density, temperature, fuel and age: four R32Float 3D textures.
        let textures = u64::from(self.grid.size[0])
            * u64::from(self.grid.size[1])
            * u64::from(self.grid.size[2])
            * 4
            * 4;
        total + textures
    }

    /// The bytes one cell costs, averaged over the grid.
    pub fn bytes_per_cell(&self) -> f64 {
        let cells = u64::from(self.grid.size[0])
            * u64::from(self.grid.size[1])
            * u64::from(self.grid.size[2]);
        self.device_bytes() as f64 / cells as f64
    }

    fn read_chunk(
        &self,
        index: wgpu::SubmissionIndex,
        staging: &wgpu::Buffer,
    ) -> Result<Vec<f32>, GpuError> {
        let slice = staging.slice(..);
        let (sender, receiver) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| GpuError::Readback(error.to_string()))?;
        receiver
            .recv()
            .map_err(|error| GpuError::Readback(error.to_string()))?
            .map_err(|error| GpuError::Readback(format!("{error:?}")))?;
        let view = slice
            .get_mapped_range()
            .map_err(|error| GpuError::Readback(error.to_string()))?;
        let floats: &[f32] = bytemuck::cast_slice(&view[..]);
        let out = floats.to_vec();
        drop(view);
        staging.unmap();
        Ok(out)
    }

    /// The pressure of the last projection, one entry per cell, in grid units.
    ///
    /// The multigrid solve leaves the fine level in its first buffer, which the
    /// gradient pass then reads. The copy goes to a staging buffer with
    /// `MAP_READ`, and the device is polled once for the mapping callback.
    pub fn pressure(&self) -> Result<Vec<f32>, GpuError> {
        self.read_field(&self.buffers.levels[0].pressure[0])
    }

    /// Uploads a right-hand side and a pressure into the fine level.
    ///
    /// A test uses it to give Jacobi known values without a step.
    pub fn load_pressure(&mut self, rhs: &[f32], pressure: &[f32]) -> Result<(), SimError> {
        let cells = self.cells as usize;
        for found in [rhs.len(), pressure.len()] {
            if found != cells {
                return Err(SimError::DimensionMismatch {
                    expected: cells,
                    found,
                });
            }
        }
        let cells = self.cells as u64;
        write_field(&self.queue, &self.buffers.levels[0].rhs, cells, rhs);
        write_field(
            &self.queue,
            &self.buffers.levels[0].pressure[0],
            cells,
            pressure,
        );
        Ok(())
    }

    /// Runs one Jacobi sweep over the fine level, once a slab, and leaves the
    /// result in the other pressure buffer. A test compares it with a whole
    /// field.
    pub fn smooth_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, 1);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("jacobi only"),
            });
        self.encode_smooth(&mut encoder, 0, 1);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    /// Runs one pressure projection for tests and measurement: the configured
    /// fast single-level path or one multigrid V-cycle on the loaded right-hand
    /// side and pressure. Leaves the fine pressure in `pressure[0]`.
    pub fn projection_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, 1);
        self.reset_pressure_report();
        if self.fast_tolerance_active() {
            let mut prep = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("projection rhs halo"),
                });
            for run in &self.smooth_runs[0] {
                self.encode_field_halo(
                    &mut prep,
                    &self.buffers.levels[0].rhs,
                    run,
                    &self.smooth_runs[0],
                );
            }
            let index = self.queue.submit(Some(prep.finish()));
            self.wait(index)
                .map_err(|error| SimError::Backend(error.to_string()))?;
            return self.run_fast_projection_tolerance();
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("projection only"),
            });
        self.encode_projection(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        if self.fast_projection {
            self.last_pressure_sweeps += self.sweeps.max(1);
        }
        Ok(())
    }

    /// The pressure buffer one Jacobi sweep writes, in grid order, for the tests.
    pub fn smoothed_pressure_values(&self) -> Result<Vec<f32>, GpuError> {
        self.read_field(&self.buffers.levels[0].pressure[1])
    }

    /// Runs one restriction, two sweeps of the next level and one
    /// prolongation, for the tests. A forced multi-slab grid can then be
    /// compared with a whole one.
    pub fn restrict_prolong_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        if self.buffers.levels.len() < 2 {
            return Err(SimError::Backend(
                "restrict_prolong_once needs at least two pressure levels".to_string(),
            ));
        }
        self.prepare(p, 1);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("restrict and prolong only"),
            });
        self.encode_restrict(&mut encoder, 0);
        for index in 0..self.buffers.levels[1].pressure[0].buffers().len() as u32 {
            encoder.clear_buffer(self.buffers.levels[1].pressure[0].slab(index), 0, None);
        }
        self.encode_smooth(&mut encoder, 1, 2);
        self.encode_prolong(&mut encoder, 0);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    /// How many slabs one level's pressure is cut into.
    pub fn level_pressure_slabs(&self, level: usize) -> u32 {
        self.buffers.levels[level].pressure[0].len() as u32
    }

    /// Runs the gradient and the velocity subtract once, once a slab, for the
    /// tests. The caller loads the pressure and the velocity first.
    pub fn gradient_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, 1);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("gradient only"),
            });
        self.encode_gradient(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    fn validate(&self, vol: &Volume, p: &SimParams) -> Result<(), SimError> {
        let cells = self.cells as usize;
        if vol.density.len() != cells {
            return Err(SimError::DimensionMismatch {
                expected: cells,
                found: vol.density.len(),
            });
        }
        if vol.temperature.len() != cells {
            return Err(SimError::DimensionMismatch {
                expected: cells,
                found: vol.temperature.len(),
            });
        }
        if vol.velocity.len() != cells {
            return Err(SimError::DimensionMismatch {
                expected: cells,
                found: vol.velocity.len(),
            });
        }
        self.validate_params(p)
    }

    fn validate_params(&self, p: &SimParams) -> Result<(), SimError> {
        if !p.dt.is_finite() || p.dt <= 0.0 {
            return Err(SimError::InvalidParameter { field: "dt" });
        }
        if p.substeps == 0 {
            return Err(SimError::InvalidParameter { field: "substeps" });
        }
        if p.pressure_iterations == 0 {
            return Err(SimError::InvalidParameter {
                field: "pressure_iterations",
            });
        }
        if p.burner_holes == 0 || p.burner_holes > 12 {
            return Err(SimError::InvalidParameter {
                field: "burner_holes",
            });
        }
        for (field, value) in [
            ("buoyancy", p.buoyancy),
            ("vorticity", p.vorticity),
            ("cooling", p.cooling),
            ("ambient_temperature", p.ambient_temperature),
            ("density_dissipation", p.density_dissipation),
            ("ignition_temperature", p.ignition_temperature),
            ("turbulence", p.turbulence),
            ("velocity_damping", p.velocity_damping),
            ("burner_spacing", p.burner_spacing),
            ("confinement", p.confinement),
            ("reaction_sheet", p.reaction_sheet),
            ("sheet_thickness", p.sheet_thickness),
        ] {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field });
            }
        }
        for value in p.gravity {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field: "gravity" });
            }
        }
        for value in p.wind {
            if !value.is_finite() {
                return Err(SimError::InvalidParameter { field: "wind" });
            }
        }
        for (field, value) in [
            ("cooling", p.cooling),
            ("density_dissipation", p.density_dissipation),
            ("velocity_damping", p.velocity_damping),
            ("turbulence", p.turbulence),
        ] {
            if value < 0.0 {
                return Err(SimError::InvalidParameter { field });
            }
        }
        Ok(())
    }

    /// Records the four advection passes once for each slab.
    ///
    /// Each slab is advected with its own uniform, its own bind groups and the
    /// two halo planes it reads across a seam, so a field cut into slabs is
    /// advected slab by slab instead of as one buffer.
    fn encode_advect(&self, encoder: &mut wgpu::CommandEncoder) {
        // Every output lands in its own scratch field, then copies into the
        // stable state field. The state buffers keep their identity so the
        // prebuilt bind groups of the collider, force, inject and field passes
        // always write and read the live fields. All three advection passes
        // read the old velocity of the step; the copies make each pass's
        // output live before the next pass as before.
        for run in &self.advect_runs {
            self.encode_advect_halo(encoder, run);
        }
        for run in &self.advect_runs {
            let group = self.advect_bind_group(1, run.index);
            let uniform = &self.advect_groups[run.index as usize];
            self.run_with(encoder, &self.pipelines.advect_scalars, uniform, &group);
        }
        copy_same_shape(
            encoder,
            &self.buffers.scratch.a,
            &self.buffers.scalars.density,
        );
        copy_same_shape(
            encoder,
            &self.buffers.scratch.b,
            &self.buffers.scalars.temperature,
        );
        // Age is a passive scalar that needs the old velocity too.
        for run in &self.advect_runs {
            let group = self.advect_bind_group(3, run.index);
            let uniform = &self.advect_groups[run.index as usize];
            self.run_with(encoder, &self.pipelines.advect_age, uniform, &group);
        }
        copy_same_shape(encoder, &self.buffers.scratch.a, &self.buffers.scalars.age);
        // Last, so the passes above advect with the velocity of the step and
        // not with the one this step just made. Velocity and fuel share one
        // backtrace and one dispatch.
        for run in &self.advect_runs {
            let group = self.advect_bind_group(2, run.index);
            let uniform = &self.advect_groups[run.index as usize];
            self.run_with(
                encoder,
                &self.pipelines.advect_velocity_fuel_clamped,
                uniform,
                &group,
            );
        }
        copy_same_shape(encoder, &self.buffers.scratch.a, &self.buffers.velocity.x);
        copy_same_shape(encoder, &self.buffers.scratch.b, &self.buffers.velocity.y);
        copy_same_shape(encoder, &self.buffers.scratch.c, &self.buffers.velocity.z);
        copy_same_shape(encoder, &self.buffers.scratch.d, &self.buffers.scalars.fuel);
    }

    /// The bind groups of one slab, built from the layouts kept for this pass.
    fn advect_bind_group(&self, pass: usize, slab: u32) -> wgpu::BindGroup {
        let velocity_src = &self.buffers.velocity;
        let velocity_dst = &self.buffers.scratch;
        let scalars_src = &self.buffers.scalars;
        let scalars_dst = &self.buffers.scratch;
        let make = |layout: &wgpu::BindGroupLayout, entries: &[(u32, &wgpu::Buffer)]| {
            bind_group(&self.device, layout, entries)
        };
        match pass {
            1 => make(
                &self.advect_layouts.scalars,
                &[
                    (0, velocity_src.x.slab(slab)),
                    (1, velocity_src.y.slab(slab)),
                    (2, velocity_src.z.slab(slab)),
                    (6, scalars_src.density.slab(slab)),
                    (7, scalars_dst.a.slab(slab)),
                    (8, scalars_src.temperature.slab(slab)),
                    (9, scalars_dst.b.slab(slab)),
                ],
            ),
            2 => make(
                &self.advect_layouts.velocity_fuel,
                &[
                    (0, velocity_src.x.slab(slab)),
                    (1, velocity_src.y.slab(slab)),
                    (2, velocity_src.z.slab(slab)),
                    (3, velocity_dst.a.slab(slab)),
                    (4, velocity_dst.b.slab(slab)),
                    (5, velocity_dst.c.slab(slab)),
                    (10, scalars_src.fuel.slab(slab)),
                    (11, scalars_dst.d.slab(slab)),
                ],
            ),
            _ => make(
                &self.advect_layouts.age,
                &[
                    (0, velocity_src.x.slab(slab)),
                    (1, velocity_src.y.slab(slab)),
                    (2, velocity_src.z.slab(slab)),
                    (36, scalars_src.density.slab(slab)),
                    (34, scalars_src.age.slab(slab)),
                    (35, scalars_dst.a.slab(slab)),
                ],
            ),
        }
    }

    /// Records the curl pass once for each slab.
    ///
    /// Curl reads the velocity at its six neighbours, so each slab gets the two
    /// halo planes from the slabs beside it before its dispatch.
    fn encode_curl(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            for field in [&velocity.x, &velocity.y, &velocity.z] {
                self.encode_field_halo(encoder, field, run, &self.advect_runs);
            }
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.curl_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (19, self.buffers.curl[0].slab(slab)),
                    (20, self.buffers.curl[1].slab(slab)),
                    (21, self.buffers.curl[2].slab(slab)),
                    (22, self.buffers.curl_magnitude.slab(slab)),
                ],
            );
            let uniform = &self.advect_groups[slab as usize];
            self.run_with(encoder, &self.pipelines.curl, uniform, &group);
        }
    }

    /// Records the force pass once for each slab.
    ///
    /// The pass reads the temperature of the cell itself and writes the
    /// velocity, so the slab seams matter only for the writes. Each slab takes
    /// its temperature halo planes first, and the velocity haloes are refreshed
    /// from the written bodies after every slab has run.
    fn encode_force_pass(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        let temperature = &self.buffers.scalars.temperature;
        for run in &self.advect_runs {
            self.encode_field_halo(encoder, temperature, run, &self.advect_runs);
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.forces_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (18, temperature.slab(slab)),
                ],
            );
            let uniform = &self.advect_groups[slab as usize];
            self.run_with(encoder, &self.pipelines.forces, uniform, &group);
        }
        for run in &self.advect_runs {
            self.encode_velocity_halo(encoder, run);
        }
    }

    /// Copies the curl and curl magnitude halo planes into one slab.
    fn encode_curl_halo(&self, encoder: &mut wgpu::CommandEncoder, run: &slab_pass::SlabRun) {
        for field in [
            &self.buffers.curl[0],
            &self.buffers.curl[1],
            &self.buffers.curl[2],
            &self.buffers.curl_magnitude,
        ] {
            self.encode_field_halo(encoder, field, run, &self.advect_runs);
        }
    }

    /// Records a confinement pass once for each slab.
    ///
    /// The pass takes the curl magnitude at its six neighbours, so each slab
    /// takes the curl halo planes from the slabs beside it first. It writes the
    /// velocity, so the velocity haloes are refreshed from the written bodies
    /// after every slab has run.
    fn encode_confinement(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::ComputePipeline,
    ) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            self.encode_curl_halo(encoder, run);
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.curl_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (19, self.buffers.curl[0].slab(slab)),
                    (20, self.buffers.curl[1].slab(slab)),
                    (21, self.buffers.curl[2].slab(slab)),
                    (22, self.buffers.curl_magnitude.slab(slab)),
                ],
            );
            let uniform = &self.advect_groups[slab as usize];
            self.run_with(encoder, pipeline, uniform, &group);
        }
        for run in &self.advect_runs {
            self.encode_velocity_halo(encoder, run);
        }
    }

    /// Records the divergence pass once for each slab.
    ///
    /// Divergence reads the velocity at its six neighbours, so it takes the
    /// same halo planes the curl pass does.
    fn encode_divergence(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            for field in [&velocity.x, &velocity.y, &velocity.z] {
                self.encode_field_halo(encoder, field, run, &self.advect_runs);
            }
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.divergence_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (29, self.buffers.levels[0].rhs.slab(slab)),
                ],
            );
            let uniform = &self.advect_groups[slab as usize];
            self.run_with(encoder, &self.pipelines.divergence, uniform, &group);
        }
    }

    /// Copies the halo planes a slab reads from the slabs on either side.
    fn encode_advect_halo(&self, encoder: &mut wgpu::CommandEncoder, run: &slab_pass::SlabRun) {
        let scalars = &self.buffers.scalars;
        self.encode_velocity_halo(encoder, run);
        for field in [
            &scalars.density,
            &scalars.temperature,
            &scalars.fuel,
            &scalars.age,
        ] {
            self.encode_field_halo(encoder, field, run, &self.advect_runs);
        }
    }

    /// Copies one field's halo planes into one slab.
    ///
    /// `runs` are the runs of the field's own level, so a coarse level takes
    /// its haloes from its own slabs and not from the fine ones. The low halo
    /// is the last planes of the slab before it, and the high halo is the first
    /// planes of the slab after it. Two planes are copied each way: advection
    /// samples up to two cells away, so one plane is not always enough. At the
    /// ends of the grid there is no neighbour, and the sampler clamps to the
    /// edge, so that halo is left as it is.
    fn encode_field_halo(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        field: &field_list::FieldList,
        run: &slab_pass::SlabRun,
        runs: &[slab_pass::SlabRun],
    ) {
        /// Planes copied at each end of a slab.
        const HALO_PLANES: u64 = 2;
        let plane = field.plane();
        let plane_bytes = plane * 4;
        let body = u64::from(run.depth) * plane;
        let target = field.slab(run.index);
        // The planes below the slab are the last planes of the slab before it,
        // nearest plane first.
        if let Some(previous) = run.index.checked_sub(1) {
            let depth = u64::from(runs[previous as usize].depth);
            let source = field.slab(previous);
            if !std::ptr::eq(source, target) {
                for step in 0..HALO_PLANES.min(depth) {
                    encoder.copy_buffer_to_buffer(
                        source,
                        (depth - 1 - step) * plane * 4,
                        target,
                        (body + step * plane) * 4,
                        plane_bytes,
                    );
                }
            }
        }
        // The planes above the slab are the first planes of the slab after it.
        let next = run.index + 1;
        if (next as usize) < runs.len() {
            let depth = u64::from(runs[next as usize].depth);
            let source = field.slab(next);
            if !std::ptr::eq(source, target) {
                for step in 0..HALO_PLANES.min(depth) {
                    encoder.copy_buffer_to_buffer(
                        source,
                        step * plane * 4,
                        target,
                        (body + (HALO_PLANES + step) * plane) * 4,
                        plane_bytes,
                    );
                }
            }
        }
    }

    /// Records the pressure gradient and the velocity subtract once for each
    /// slab.
    ///
    /// The pass reads the pressure at its six neighbours, so each slab takes
    /// the two halo planes from the slabs beside it. It writes the velocity,
    /// so the velocity haloes are refreshed from the written bodies last.
    fn encode_gradient(&self, encoder: &mut wgpu::CommandEncoder) {
        let pressure = &self.buffers.levels[0].pressure[0];
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            self.encode_field_halo(encoder, pressure, run, &self.advect_runs);
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.gradient_layout,
                &[
                    (32, pressure.slab(slab)),
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.gradient_clamped,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        for run in &self.advect_runs {
            self.encode_velocity_halo(encoder, run);
        }
    }

    /// Records the velocity boundary pass once for each slab.
    ///
    /// The pass reads no neighbour and only sets edge cells, so it needs no
    /// halo copies before its dispatch. Its halo planes are refreshed from the
    /// written bodies after every slab has run.
    /// Records the gradient and the scalar step as one cell-local pass.
    ///
    /// The gradient clamps the face velocity it writes; the scalar step then
    /// reads only the same cell, so one dispatch does both and keeps the exact
    /// arithmetic order of the two passes.
    fn encode_gradient_scalars(&self, encoder: &mut wgpu::CommandEncoder) {
        let pressure = &self.buffers.levels[0].pressure[0];
        let velocity = &self.buffers.velocity;
        let scalars = &self.buffers.scalars;
        for run in &self.advect_runs {
            self.encode_field_halo(encoder, pressure, run, &self.advect_runs);
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.gradient_scalars_layout,
                &[
                    (32, pressure.slab(slab)),
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (15, scalars.density.slab(slab)),
                    (16, scalars.temperature.slab(slab)),
                    (17, scalars.fuel.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.gradient_scalars,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    fn encode_boundaries(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.boundaries_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.boundaries,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        for run in &self.advect_runs {
            self.encode_velocity_halo(encoder, run);
        }
    }

    /// Records the sub-grid turbulence pass once for each slab.
    ///
    /// It writes the three velocity fields in place, like the boundary pass, so
    /// each slab binds its own planes and skips any plane outside its bounds.
    /// The seam planes are refreshed after it, so the next pass reads them.
    fn encode_subgrid(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.subgrid_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.subgrid,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        for run in &self.advect_runs {
            self.encode_velocity_halo(encoder, run);
        }
    }

    /// Copies the three velocity fields' halo planes into one slab.
    fn encode_velocity_halo(&self, encoder: &mut wgpu::CommandEncoder, run: &slab_pass::SlabRun) {
        let velocity = &self.buffers.velocity;
        for field in [&velocity.x, &velocity.y, &velocity.z] {
            self.encode_field_halo(encoder, field, run, &self.advect_runs);
        }
    }

    /// Runs a pass with a chosen uniform group, for a slab's own bounds.
    fn run_with(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::ComputePipeline,
        uniform_group: &wgpu::BindGroup,
        bind_group: &wgpu::BindGroup,
    ) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: None,
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, uniform_group, &[]);
        pass.set_bind_group(1, bind_group, &[]);
        pass.dispatch_workgroups(
            self.grid.size[0].div_ceil(WORKGROUP.0),
            self.grid.size[1].div_ceil(WORKGROUP.1),
            self.grid.size[2].div_ceil(WORKGROUP.2),
        );
    }

    /// Uploads a volume into the live fields, with no stepping or readback.
    ///
    /// The slices must hold one value a cell.
    pub fn load_volume(&mut self, vol: &Volume) -> Result<(), SimError> {
        let cells = self.cells as usize;
        for found in [vol.density.len(), vol.temperature.len(), vol.velocity.len()] {
            if found != cells {
                return Err(SimError::DimensionMismatch {
                    expected: cells,
                    found,
                });
            }
        }
        self.upload_volume(vol);
        Ok(())
    }

    /// Runs the advection passes once and flips the parity.
    ///
    /// A test uses it to compare a slab split against a whole field for this
    /// pass alone, without the passes that are still bound whole.
    /// Runs only the curl and divergence passes, once a slab, for the tests.
    pub fn curl_divergence_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, p.substeps.max(1));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("curl and divergence only"),
            });
        self.encode_curl(&mut encoder);
        self.encode_divergence(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    /// Runs the force, curl, vorticity and confinement passes once each, once a
    /// slab, for the tests. The caller loads the volume first.
    pub fn forces_vorticity_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, 1);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("forces and vorticity only"),
            });
        self.encode_force_pass(&mut encoder);
        self.encode_curl(&mut encoder);
        self.encode_confinement(&mut encoder, &self.pipelines.vorticity);
        self.encode_confinement(&mut encoder, &self.pipelines.confinement);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    /// The divergence field, in grid order, for the tests.
    pub fn divergence_values(&self) -> Result<Vec<f32>, GpuError> {
        self.read_field(&self.buffers.levels[0].rhs)
    }

    /// The curl magnitude field, in grid order, for the tests.
    pub fn curl_magnitude_values(&self) -> Result<Vec<f32>, GpuError> {
        self.read_field(&self.buffers.curl_magnitude)
    }

    /// Reads one f32 field back, slab by slab, into grid order.
    fn read_field(&self, field: &field_list::FieldList) -> Result<Vec<f32>, GpuError> {
        let cells = self.cells as usize;
        let plan = field.slabs();
        let mut out = vec![0.0f32; cells];
        // One slab a staging round, so the copy stays under the device limit.
        for index in 0..plan.count {
            let (start, length) = plan.range(index, cells as u64);
            let bytes = length * 4;
            let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("field readback"),
                size: bytes.max(4),
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("field readback copy"),
                });
            encoder.copy_buffer_to_buffer(field.slab(index), 0, &staging, 0, bytes);
            let submission = self.queue.submit(Some(encoder.finish()));
            let floats = self.read_chunk(submission, &staging)?;
            let count = length as usize;
            out[start as usize..start as usize + count].copy_from_slice(&floats[..count]);
        }
        Ok(out)
    }

    pub fn advect_once(&mut self, p: &SimParams) -> Result<(), SimError> {
        self.prepare(p, p.substeps.max(1));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("advection only"),
            });
        self.encode_advect(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }

    fn prepare(&mut self, p: &SimParams, steps: u32) {
        let sub_dt = p.dt / steps as f32;
        let k = sub_dt / self.grid.cell_size;
        self.sweeps = openember_core::level_sweeps(p.pressure_iterations, p.projection_relax);
        self.fast_projection = p.fast_projection;
        self.pressure_tolerance = p.pressure_tolerance.max(0.0);
        let uniforms = Uniforms {
            nx: self.grid.size[0],
            ny: self.grid.size[1],
            nz: self.grid.size[2],
            mac: u32::from(p.mac_cormack),
            cell_size: self.grid.cell_size,
            dt: sub_dt,
            k,
            buoyancy: p.buoyancy,
            vorticity: p.vorticity,
            cooling: p.cooling,
            ambient: p.ambient_temperature,
            density_dissipation: p.density_dissipation,
            velocity_damping: p.velocity_damping,
            ignition: p.ignition_temperature,
            turbulence: p.turbulence,
            emit_noise: self.emit_noise,
            gravity: p.gravity,
            emit_heat: self.emit_heat,
            origin_x: self.emit_origin[0],
            origin_y: self.emit_origin[1],
            origin_z: self.emit_origin[2],
            origin_axis: self.emit_origin[3],
            emit_radius: self.emit_radius,
            burner_holes: p.burner_holes.clamp(1, 12),
            burner_spacing: p.burner_spacing,
            emit_phase: self.emit_phase,
            confinement: p.confinement,
            seed: p.turbulence_seed,
            // The pass reads the whole grid as one slab until the dispatch
            // loop hands it a range.
            slab_start_z: 0,
            slab_depth_z: self.grid.size[2],
            relax: p.projection_relax,
            subgrid_strength: p.subgrid_strength,
            subgrid_scale: p.subgrid_scale,
            subgrid_octaves: p.subgrid_octaves.clamp(1, 4),
            time: self.time * p.turbulence_time_scale.max(0.0),
            wind_x: p.wind[0],
            wind_y: p.wind[1],
            wind_z: p.wind[2],
            rk4: u32::from(p.rk4),
            reaction_sheet: p.reaction_sheet.max(0.0),
            sheet_thickness: p.sheet_thickness.max(0.02),
            pad_rk4_c: 0,
            flame_curl: p.flame_curl,
            flame_tear: p.flame_tear,
            pad_flame_c: 0,
            pad_flame_d: 0,
        };
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniforms));
        for (run, buffer) in self.advect_runs.iter().zip(&self.advect_uniforms) {
            let mut slab = uniforms;
            slab.slab_start_z = run.z_start;
            slab.slab_depth_z = run.depth;
            self.queue
                .write_buffer(buffer, 0, bytemuck::bytes_of(&slab));
        }
        for ((dims, runs), buffers) in self
            .level_dims
            .iter()
            .zip(&self.smooth_runs)
            .zip(&self.smooth_uniforms)
        {
            for (run, buffer) in runs.iter().zip(buffers) {
                self.queue.write_buffer(
                    buffer,
                    0,
                    bytemuck::bytes_of(&GridUniform {
                        nx: dims[0],
                        ny: dims[1],
                        nz: dims[2],
                        _pad: 0,
                        slab_start: run.z_start,
                        slab_depth: run.depth,
                        _pad2: 0,
                        relax: p.projection_relax,
                    }),
                );
            }
        }

        let noise_key = (
            p.turbulence_seed,
            p.turbulence_frequency,
            p.turbulence_octaves,
        );
        if p.turbulence != 0.0 && self.noise_seed != Some(noise_key) {
            let cells = self.cells as usize;
            self.noise_potential.resize(cells, [0.0; 3]);
            self.noise_field.resize(cells, [0.0; 3]);
            for host in &mut self.host_noise {
                host.resize(cells, 0.0);
            }
            noise::build_tuned(
                self.grid.size,
                p.turbulence_seed,
                p.turbulence_frequency,
                p.turbulence_octaves,
                &mut self.noise_potential,
                &mut self.noise_field,
            );
            let cells = self.cells as usize;
            for i in 0..cells {
                self.host_noise[0][i] = self.noise_field[i][0];
                self.host_noise[1][i] = self.noise_field[i][1];
                self.host_noise[2][i] = self.noise_field[i][2];
            }
            let cells = self.cells as u64;
            for (binding, host) in self.host_noise.iter().enumerate() {
                // Slab by slab, so a field cut into slabs writes each one and
                // not the whole noise into the first.
                write_field(&self.queue, &self.buffers.noise[binding], cells, host);
            }
            self.noise_seed = Some(noise_key);
        }
    }

    fn upload_volume(&mut self, vol: &Volume) {
        self.sanitized = false;
        let cells = self.cells as usize;
        for host in [&mut self.host_x, &mut self.host_y, &mut self.host_z] {
            host.resize(cells, 0.0);
        }
        for i in 0..cells {
            self.host_x[i] = vol.velocity[i][0];
            self.host_y[i] = vol.velocity[i][1];
            self.host_z[i] = vol.velocity[i][2];
        }
        let cells = self.cells as u64;
        let velocity = &self.buffers.velocity;
        write_field(&self.queue, &velocity.x, cells, &self.host_x);
        write_field(&self.queue, &velocity.y, cells, &self.host_y);
        write_field(&self.queue, &velocity.z, cells, &self.host_z);
        let scalars = &self.buffers.scalars;
        write_field(&self.queue, &scalars.density, cells, &vol.density);
        write_field(&self.queue, &scalars.temperature, cells, &vol.temperature);
    }

    /// Records the sanitize pass once for each slab.
    ///
    /// The pass only reads and writes the cell it is handed, so it needs no
    /// halo planes and only its own bounds.
    fn encode_sanitize(&self, encoder: &mut wgpu::CommandEncoder) {
        let velocity = &self.buffers.velocity;
        let scalars = &self.buffers.scalars;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.sanitize_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (15, scalars.density.slab(slab)),
                    (16, scalars.temperature.slab(slab)),
                    (17, scalars.fuel.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.sanitize,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    /// Records the turbulence pass once for each slab.
    ///
    /// The pass adds the noise of the same cell to the velocity, so it reads no
    /// neighbour and needs no halo planes.
    fn encode_turbulence(&self, encoder: &mut wgpu::CommandEncoder, clamped: bool) {
        let velocity = &self.buffers.velocity;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.turbulence_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (23, self.buffers.noise[0].slab(slab)),
                    (24, self.buffers.noise[1].slab(slab)),
                    (25, self.buffers.noise[2].slab(slab)),
                ],
            );
            let pipeline = if clamped {
                &self.pipelines.turbulence_clamped
            } else {
                &self.pipelines.turbulence
            };
            self.run_with(
                encoder,
                pipeline,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    /// Records the outflow, combustion and cooling passes once for each slab.
    ///
    /// The three passes read and write only the cell they are handed, so one
    /// dispatch runs all three in the order the step needs: the top plane
    /// loses what leaves, the fuel burns, then the flow cools and damps.
    fn encode_substep_before_pressure(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        p: &SimParams,
    ) {
        let started = now();
        self.encode_advect(encoder);
        self.pass_ms
            .add(ProfilePass::Advection, elapsed_ms(started));

        let started = now();
        // Sub-grid turbulence sits right after advection, so the flow it makes
        // travels with the smoke of this substep. Strength zero skips it. The
        // advection pass already applied the face boundary rule; sub-grid
        // turbulence writes velocity again, so that case re-clamps after it.
        if p.subgrid_strength != 0.0 {
            self.encode_subgrid(encoder);
            self.encode_boundaries(encoder);
        }

        self.encode_force_pass(encoder);
        self.pass_ms
            .add(ProfilePass::BuoyancyForces, elapsed_ms(started));

        // Keep the original dispatch order (vorticity before turbulence and
        // the boundary rule) so the default GPU output stays bit-identical.
        let started = now();
        if p.vorticity != 0.0 || p.confinement != 0.0 {
            self.encode_curl(encoder);
            self.encode_confinement(encoder, &self.pipelines.vorticity_confinement);
        }
        self.pass_ms
            .add(ProfilePass::Vorticity, elapsed_ms(started));

        let started = now();
        if p.turbulence != 0.0 {
            // The clamped turbulence pass applies the face rule, so no
            // separate boundary dispatch follows it.
            self.encode_turbulence(encoder, true);
        } else {
            self.encode_boundaries(encoder);
        }
        self.pass_ms
            .add(ProfilePass::BuoyancyForces, elapsed_ms(started));
    }

    fn encode_substep_after_pressure(&mut self, encoder: &mut wgpu::CommandEncoder, p: &SimParams) {
        // The combined gradient and scalar pass clamps the face velocity it
        // writes and runs the outflow, combustion and relax rows in the same
        // cell-local dispatch. The scalar step only scales velocity, so zero
        // face values stay zero and no boundary dispatch follows it.
        let started = now();
        if p.flame_curl > 0.0 || p.flame_tear > 0.0 {
            self.encode_sheet_combustion(encoder);
        } else {
            self.encode_gradient_scalars(encoder);
        }
        self.pass_ms
            .add(ProfilePass::TemperatureCombustion, elapsed_ms(started));
    }

    /// Records the thin-sheet flame path: pressure gradient, open-top outflow,
    /// a snapshot of temperature and velocity, the baroclinic swirl, sheet
    /// combustion and relax. The snapshots let every cell read the fields as
    /// they were when combustion started, as the CPU solver does, even when a
    /// slab seam needs halo planes.
    fn encode_sheet_combustion(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.encode_gradient(encoder);
        let velocity = &self.buffers.velocity;
        let scalars = &self.buffers.scalars;
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.sheet_outflow_layout,
                &[
                    (13, velocity.y.slab(slab)),
                    (15, scalars.density.slab(slab)),
                    (16, scalars.temperature.slab(slab)),
                    (17, scalars.fuel.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.scalars_outflow,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        let scratch = &self.buffers.scratch;
        copy_same_shape(encoder, &velocity.x, &scratch.a);
        copy_same_shape(encoder, &velocity.y, &scratch.b);
        copy_same_shape(encoder, &velocity.z, &scratch.c);
        copy_same_shape(encoder, &scalars.temperature, &scratch.d);
        for run in &self.advect_runs {
            for field in [&scratch.a, &scratch.b, &scratch.c, &scratch.d] {
                self.encode_field_halo(encoder, field, run, &self.advect_runs);
            }
        }
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.sheet_swirl_layout,
                &[
                    (37, scratch.a.slab(slab)),
                    (38, scratch.b.slab(slab)),
                    (39, scratch.c.slab(slab)),
                    (40, scratch.d.slab(slab)),
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (17, scalars.fuel.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.sheet_swirl,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.sheet_combust_layout,
                &[
                    (37, scratch.a.slab(slab)),
                    (38, scratch.b.slab(slab)),
                    (39, scratch.c.slab(slab)),
                    (40, scratch.d.slab(slab)),
                    (15, scalars.density.slab(slab)),
                    (16, scalars.temperature.slab(slab)),
                    (17, scalars.fuel.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.sheet_combust,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
        for run in &self.advect_runs {
            let slab = run.index;
            let group = bind_group(
                &self.device,
                &self.sheet_relax_layout,
                &[
                    (12, velocity.x.slab(slab)),
                    (13, velocity.y.slab(slab)),
                    (14, velocity.z.slab(slab)),
                    (15, scalars.density.slab(slab)),
                    (16, scalars.temperature.slab(slab)),
                ],
            );
            self.run_with(
                encoder,
                &self.pipelines.sheet_relax,
                &self.advect_groups[slab as usize],
                &group,
            );
        }
    }

    fn encode_substep(&mut self, encoder: &mut wgpu::CommandEncoder, p: &SimParams) {
        self.encode_substep_before_pressure(encoder, p);
        let started = now();
        // The divergence pass writes straight into the level 0 right-hand
        // side, so the Jacobi sweeps read it without a copy.
        self.encode_divergence(encoder);
        for run in &self.smooth_runs[0] {
            self.encode_field_halo(
                encoder,
                &self.buffers.levels[0].rhs,
                run,
                &self.smooth_runs[0],
            );
        }
        self.encode_projection(encoder);
        self.pass_ms
            .add(ProfilePass::PressureProjection, elapsed_ms(started));
        self.encode_substep_after_pressure(encoder, p);
    }

    /// Runs the fast single-level projection with a tolerance check after each
    /// sweep. Each sweep is submitted on its own so the residual reduction can
    /// be read back and compared with `pressure_tolerance` before the next one.
    fn run_fast_projection_tolerance(&mut self) -> Result<(), SimError> {
        let budget = self.sweeps.max(1);
        let started = now();
        for _ in 0..budget {
            // The residual pass atomically raises this one u32 from zero.
            self.queue
                .write_buffer(&self.residual_buffer, 0, &0u32.to_ne_bytes());
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("fast pressure sweep with residual"),
                });
            self.encode_smooth(&mut encoder, 0, 1);
            let pressure = &self.buffers.levels[0].pressure[0];
            let rhs = &self.buffers.levels[0].rhs;
            for run in &self.smooth_runs[0] {
                self.encode_field_halo(&mut encoder, pressure, run, &self.smooth_runs[0]);
                let group = bind_group(
                    &self.device,
                    &self.residual_layout,
                    &[
                        (0, pressure.slab(run.index)),
                        (1, rhs.slab(run.index)),
                        (2, &self.residual_buffer),
                    ],
                );
                self.run_mg(
                    &mut encoder,
                    &self.pipelines.residual,
                    &self.smooth_groups[0][run.index as usize],
                    &group,
                    self.level_dims[0],
                );
            }
            encoder.copy_buffer_to_buffer(&self.residual_buffer, 0, &self.residual_readback, 0, 4);
            let index = self.queue.submit(Some(encoder.finish()));
            let values = self
                .read_chunk(index, &self.residual_readback)
                .map_err(|error| SimError::Backend(error.to_string()))?;
            self.last_pressure_sweeps += 1;
            let residual = values
                .first()
                .copied()
                .filter(|value| value.is_finite())
                .unwrap_or(f32::INFINITY);
            self.last_pressure_residual = residual;
            if residual <= self.pressure_tolerance {
                break;
            }
        }
        self.pass_ms
            .add(ProfilePass::PressureProjection, elapsed_ms(started));
        Ok(())
    }

    /// Runs one substep on the tolerance path: pre-pressure passes, then each
    /// pressure sweep with a residual readback, then the post-pressure passes.
    fn substep_with_tolerance(
        &mut self,
        p: &SimParams,
        forces: Option<&[ForceSpec]>,
    ) -> Result<(), SimError> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("substep before pressure"),
            });
        if let Some(forces) = forces {
            self.encode_forces(&mut encoder, p, forces);
        }
        self.encode_substep_before_pressure(&mut encoder, p);
        let started = now();
        self.encode_divergence(&mut encoder);
        for run in &self.smooth_runs[0] {
            self.encode_field_halo(
                &mut encoder,
                &self.buffers.levels[0].rhs,
                run,
                &self.smooth_runs[0],
            );
        }
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        self.pass_ms
            .add(ProfilePass::PressureProjection, elapsed_ms(started));
        self.run_fast_projection_tolerance()?;

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("substep after pressure"),
            });
        self.encode_substep_after_pressure(&mut encoder, p);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        Ok(())
    }

    /// Runs every substep of the frame and the field texture copy. The standard
    /// path keeps one command buffer and the same dispatch order as before; the
    /// fast-tolerance path submits between pressure sweeps so it can stop early.
    fn run_substeps(
        &mut self,
        p: &SimParams,
        forces: Option<&[ForceSpec]>,
    ) -> Result<(), SimError> {
        self.reset_pressure_report();
        if self.fast_tolerance_active() {
            if !self.sanitized {
                let mut encoder =
                    self.device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("leading sanitize"),
                        });
                self.encode_sanitize(&mut encoder);
                let index = self.queue.submit(Some(encoder.finish()));
                self.wait(index)
                    .map_err(|error| SimError::Backend(error.to_string()))?;
            }
            for _ in 0..self.last_substeps {
                self.substep_with_tolerance(p, forces)?;
            }
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("trailing sanitize and fields"),
                });
            self.encode_sanitize(&mut encoder);
            self.encode_fields(&mut encoder);
            let index = self.queue.submit(Some(encoder.finish()));
            self.wait(index)
                .map_err(|error| SimError::Backend(error.to_string()))?;
            self.sanitized = true;
            return Ok(());
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("solver steps"),
            });
        if !self.sanitized {
            self.encode_sanitize(&mut encoder);
        }
        for _ in 0..self.last_substeps {
            if let Some(forces) = forces {
                self.encode_forces(&mut encoder, p, forces);
            }
            self.encode_substep(&mut encoder, p);
        }
        if self.fast_projection {
            self.last_pressure_sweeps += self.sweeps.max(1) * self.last_substeps;
        }
        self.encode_sanitize(&mut encoder);
        self.encode_fields(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        self.sanitized = true;
        Ok(())
    }

    /// Records the pressure projection for one substep.
    ///
    /// Small grids run the full V-cycle that every release before 0.27.0 used,
    /// with Jacobi sweeps before and after the coarse correction, so their
    /// numbers do not move. Grids of 256 cells and above first solve the
    /// pressure on the coarse chain, using the restricted right-hand side as
    /// the coarse source, then prolong that pressure into the fine level and
    /// run a short fine correction. The coarse solve does the long-range work
    /// at a fraction of the cells, and the fine level runs a fixed two-sweep
    /// correction instead of a full pre- and post-sweep pair at the configured
    /// count, which removes two full-grid sweeps from the default substep.
    fn encode_projection(&self, encoder: &mut wgpu::CommandEncoder) {
        // Fast path (switch on): warm-started single-level Jacobi at the
        // fine level only, skipping every coarse dispatch.
        if self.fast_projection {
            self.encode_smooth(encoder, 0, self.sweeps.max(1));
            return;
        }
        let [nx, ny, nz] = self.grid.size;
        let coarse_first = nx >= 256 && ny >= 256 && nz >= 256 && self.buffers.levels.len() > 1;
        if !coarse_first {
            if !self.pressure_warm_start {
                for index in 0..self.buffers.levels[0].pressure[0].buffers().len() as u32 {
                    encoder.clear_buffer(self.buffers.levels[0].pressure[0].slab(index), 0, None);
                }
            }
            self.encode_vcycle(encoder, 0);
            return;
        }
        // Start from zero fine pressure so the first restriction is a plain
        // average of the right-hand side into the coarse right-hand side,
        // unless the opt-in warm start keeps the previous pressure.
        if !self.pressure_warm_start {
            for index in 0..self.buffers.levels[0].pressure[0].buffers().len() as u32 {
                encoder.clear_buffer(self.buffers.levels[0].pressure[0].slab(index), 0, None);
            }
        }
        self.encode_restrict(encoder, 0);
        // A coarse level holds the correction of this V-cycle, not the
        // previous cycle's absolute pressure, so it always starts from zero
        // even when the fine level keeps a warm start. Issue #61 measured
        // that keeping a stale coarse guess makes repeated cycles diverge.
        for index in 0..self.buffers.levels[1].pressure[0].buffers().len() as u32 {
            encoder.clear_buffer(self.buffers.levels[1].pressure[0].slab(index), 0, None);
        }
        // The recursive chain now starts at level 1; level 0 is not smoothed
        // before the coarse solve.
        self.encode_vcycle_from(encoder, 1);
        // Interpolate the coarse pressure to the fine level, then run the
        // fine correction: two sweeps leave the result in pressure[0], which
        // the gradient pass reads. Two sweeps are the low-frequency answer
        // already placed by prolongation plus one high-frequency sweep each
        // way.
        self.encode_prolong(encoder, 0);
        self.encode_smooth(encoder, 0, 2);
    }

    fn encode_vcycle_from(&self, encoder: &mut wgpu::CommandEncoder, level: usize) {
        self.encode_smooth(encoder, level, self.sweeps);
        if level + 1 < self.buffers.levels.len() {
            self.encode_restrict(encoder, level);
            for index in 0..self.buffers.levels[level + 1].pressure[0].buffers().len() as u32 {
                encoder.clear_buffer(
                    self.buffers.levels[level + 1].pressure[0].slab(index),
                    0,
                    None,
                );
            }
            self.encode_vcycle_from(encoder, level + 1);
            self.encode_prolong(encoder, level);
        }
        self.encode_smooth(encoder, level, self.sweeps);
    }

    fn encode_vcycle(&self, encoder: &mut wgpu::CommandEncoder, level: usize) {
        self.encode_smooth(encoder, level, self.sweeps);
        if level + 1 < self.buffers.levels.len() {
            self.encode_restrict(encoder, level);
            for index in 0..self.buffers.levels[level + 1].pressure[0].buffers().len() as u32 {
                encoder.clear_buffer(
                    self.buffers.levels[level + 1].pressure[0].slab(index),
                    0,
                    None,
                );
            }
            self.encode_vcycle(encoder, level + 1);
            self.encode_prolong(encoder, level);
        }
        self.encode_smooth(encoder, level, self.sweeps);
    }

    /// Records the residual restriction once for each slab of a level.
    ///
    /// The coarse level is a different grid, and slab j of it holds the coarse
    /// planes of slab j of the fine level. The fine cells a coarse slab needs
    /// are that fine slab's own planes plus the one halo plane on each side, so
    /// the fine pressure takes its seam planes first. Both uniforms are the
    /// per-slab grids the Jacobi sweeps use, and the pair is bound here.
    fn encode_restrict(&self, encoder: &mut wgpu::CommandEncoder, level: usize) {
        let fine = &self.buffers.levels[level];
        let coarse = &self.buffers.levels[level + 1];
        let fine_runs = &self.smooth_runs[level];
        let coarse_runs = &self.smooth_runs[level + 1];
        for run in fine_runs {
            self.encode_field_halo(encoder, &fine.pressure[0], run, fine_runs);
            let target = coarse_run(coarse_runs, run.index);
            let group = bind_group(
                &self.device,
                &self.smooth_layout,
                &[
                    (0, fine.pressure[0].slab(run.index)),
                    (1, fine.rhs.slab(run.index)),
                    (2, coarse.rhs.slab(target.index)),
                ],
            );
            let uniform = self.pair_slab_group(level, run.index, target.index);
            self.run_mg(
                encoder,
                &self.pipelines.restrict,
                &uniform,
                &group,
                self.level_dims[level + 1],
            );
        }
        // The coarse right-hand side just took values in every plane, so its
        // seams are refreshed from the coarse slabs beside it.
        for run in coarse_runs {
            self.encode_field_halo(encoder, &coarse.rhs, run, coarse_runs);
        }
    }

    /// Records the coarse correction once for each slab of a level.
    ///
    /// Slab j of the coarse level feeds slab j of the fine one. The
    /// interpolation reads the coarse planes either side of that slab, so its
    /// seam planes come from the coarse slabs beside it first. The fine
    /// pressure then takes values in every plane, so its seams are refreshed
    /// from the fine slabs beside it last.
    fn encode_prolong(&self, encoder: &mut wgpu::CommandEncoder, level: usize) {
        let fine = &self.buffers.levels[level];
        let coarse = &self.buffers.levels[level + 1];
        let fine_runs = &self.smooth_runs[level];
        let coarse_runs = &self.smooth_runs[level + 1];
        for run in fine_runs {
            let source = coarse_run(coarse_runs, run.index);
            self.encode_field_halo(encoder, &coarse.pressure[0], source, coarse_runs);
            let group = bind_group(
                &self.device,
                &self.smooth_layout,
                &[
                    (0, coarse.pressure[0].slab(source.index)),
                    (1, coarse.pressure[0].slab(source.index)),
                    (2, fine.pressure[0].slab(run.index)),
                ],
            );
            let uniform = self.pair_slab_group(level, run.index, source.index);
            self.run_mg(
                encoder,
                &self.pipelines.prolong,
                &uniform,
                &group,
                self.level_dims[level],
            );
        }
        for run in fine_runs {
            self.encode_field_halo(encoder, &fine.pressure[0], run, fine_runs);
        }
    }

    /// The uniform pair of one fine slab and one coarse slab.
    fn pair_slab_group(&self, level: usize, fine: u32, coarse: u32) -> wgpu::BindGroup {
        let group = [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: self.smooth_uniforms[level][fine as usize].as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: self.smooth_uniforms[level + 1][coarse as usize].as_entire_binding(),
            },
        ];
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("restrict slab uniforms"),
            layout: &self.smooth_uniform_layout,
            entries: &group,
        })
    }

    /// Records the Jacobi sweeps once for each slab of a level.
    ///
    /// A sweep reads the pressure at its six neighbours, so each slab takes the
    /// two halo planes from the slabs beside it (from the field the sweep reads,
    /// so both parities get theirs) and its bind groups are built here for that
    /// slab. The shader skips the planes outside the slab it is handed.
    fn encode_smooth(&self, encoder: &mut wgpu::CommandEncoder, level: usize, sweeps: u32) {
        let pressure = &self.buffers.levels[level].pressure;
        let rhs = &self.buffers.levels[level].rhs;
        for sweep in 0..sweeps {
            let source = (sweep % 2) as usize;
            let target = 1 - source;
            for run in &self.smooth_runs[level] {
                self.encode_field_halo(encoder, &pressure[source], run, &self.smooth_runs[level]);
                let slab = run.index;
                let group = bind_group(
                    &self.device,
                    &self.smooth_layout,
                    &[
                        (0, pressure[source].slab(slab)),
                        (1, rhs.slab(slab)),
                        (2, pressure[target].slab(slab)),
                    ],
                );
                self.run_mg(
                    encoder,
                    &self.pipelines.smooth,
                    &self.smooth_groups[level][slab as usize],
                    &group,
                    self.level_dims[level],
                );
            }
        }
        // An odd sweep count leaves the newest pressure in pressure[1]. Copy
        // it back so restriction, prolongation, the gradient pass and the
        // next call always read the result of the last sweep (issue #60).
        if !sweeps.is_multiple_of(2) {
            copy_same_shape(encoder, &pressure[1], &pressure[0]);
        }
    }

    fn run_mg(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::ComputePipeline,
        uniform_group: &wgpu::BindGroup,
        bind_group: &wgpu::BindGroup,
        dims: [u32; 3],
    ) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: None,
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, uniform_group, &[]);
        pass.set_bind_group(1, bind_group, &[]);
        pass.dispatch_workgroups(
            dims[0].div_ceil(WORKGROUP.0),
            dims[1].div_ceil(WORKGROUP.1),
            dims[2].div_ceil(WORKGROUP.2),
        );
    }

    fn wait(&self, index: wgpu::SubmissionIndex) -> Result<(), GpuError> {
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| GpuError::Readback(error.to_string()))?;
        Ok(())
    }
}

/// The coarse slab that holds the coarse planes of a fine slab.
///
/// The two levels are planned together, so the slab index is the same. A
/// coarser level that fits one slab has only slab 0, and every fine slab maps
/// to it.
fn coarse_run(runs: &[slab_pass::SlabRun], index: u32) -> &slab_pass::SlabRun {
    runs.get(index as usize)
        .or_else(|| runs.last())
        .expect("a level always has a slab")
}

/// The planes a slab of each multigrid level holds.
///
/// The fine level takes what is left under the field limit. A coarser level
/// holds the coarse planes of one slab of the level below, so its depth is half
/// that level's: slab j of every level covers the same stretch of the grid, and
/// the fine planes a coarse slab needs are its own fine slab plus one halo
/// plane on each side. The halving needs an even depth, so the chain stops as
/// soon as a level's depth is odd or below two planes, and that level and all
/// the levels above it hold their whole grid in one slab.
fn level_planes(dims: &[[u32; 3]], limit: u64, plane: u64) -> Vec<u32> {
    let cells = u64::from(dims[0][0]) * u64::from(dims[0][1]) * u64::from(dims[0][2]);
    let fine = FieldList::plan(cells, 4, limit, plane);
    let mut depth = (fine.cells_per_slab / plane.max(1)) as u32;
    let mut whole = depth >= dims[0][2];
    let mut planes = Vec::with_capacity(dims.len());
    planes.push(depth.min(dims[0][2]).max(1));
    for dims in dims.iter().skip(1) {
        let nz = dims[2];
        let half = depth / 2;
        if whole || !depth.is_multiple_of(2) || half < 2 || half >= nz {
            whole = true;
            depth = nz;
        } else {
            depth = half;
        }
        planes.push(depth.min(nz).max(1));
    }
    planes
}

fn cfl_substeps(vol: &Volume, p: &SimParams, cell_size: f32) -> (u32, f32) {
    let max_speed = vol
        .velocity
        .iter()
        .map(|velocity| {
            (velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2])
                .sqrt()
        })
        .fold(0.0f32, f32::max);
    let peak = if max_speed.is_finite() && max_speed > 1.0e-6 {
        max_speed
    } else {
        0.0
    };
    (p.substeps_for_speed(peak, cell_size).0, peak)
}

impl Solver for GpuSolver {
    fn last_substeps(&self) -> u32 {
        self.last_substeps
    }

    fn last_peak_velocity(&self) -> f32 {
        self.last_peak_velocity
    }

    fn last_cfl(&self) -> f32 {
        self.last_cfl
    }

    fn step(&mut self, vol: &mut Volume, p: &SimParams) -> Result<(), SimError> {
        self.validate(vol, p)?;
        self.pass_ms.reset();
        let (steps, peak) = cfl_substeps(vol, p, self.grid.cell_size);
        self.last_substeps = steps;
        self.last_peak_velocity = peak;
        self.last_cfl = p.reached_cfl(peak, steps, self.grid.cell_size);
        self.time += p.dt;
        self.prepare(p, self.last_substeps);
        self.upload_volume(vol);
        self.run_substeps(p, None)?;

        let result = self
            .read_volume()
            .map_err(|error| SimError::Backend(error.to_string()))?;
        *vol = result;
        Ok(())
    }
}

fn field_texture(device: &wgpu::Device, label: &str, size: [u32; 3]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    density: &wgpu::Buffer,
    temperature: &wgpu::Buffer,
    velocity_y: &wgpu::Buffer,
    age: &wgpu::Buffer,
    noise: [&wgpu::Buffer; 3],
    field: &wgpu::Buffer,
    texture: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("emit bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: density.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: temperature.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: velocity_y.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: noise[0].as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: noise[1].as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: noise[2].as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: field.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::TextureView(texture),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: age.as_entire_binding(),
            },
        ],
    })
}

fn field_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    fields: [&wgpu::Buffer; 4],
    textures: [&wgpu::TextureView; 4],
) -> wgpu::BindGroup {
    let entries = [
        wgpu::BindGroupEntry {
            binding: 6,
            resource: fields[0].as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 9,
            resource: fields[1].as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 10,
            resource: fields[2].as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 11,
            resource: fields[3].as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 7,
            resource: wgpu::BindingResource::TextureView(textures[0]),
        },
        wgpu::BindGroupEntry {
            binding: 12,
            resource: wgpu::BindingResource::TextureView(textures[1]),
        },
        wgpu::BindGroupEntry {
            binding: 13,
            resource: wgpu::BindingResource::TextureView(textures[2]),
        },
        wgpu::BindGroupEntry {
            binding: 14,
            resource: wgpu::BindingResource::TextureView(textures[3]),
        },
    ];
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("field copy bind group"),
        layout,
        entries: &entries,
    })
}

fn storage_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn velocity_buffers(
    device: &wgpu::Device,
    label: &str,
    cells: u64,
    limit: u64,
    plane: u64,
) -> VelocityBuffers {
    VelocityBuffers {
        x: FieldList::new(device, &format!("{label} x"), cells, 4, limit, plane),
        y: FieldList::new(device, &format!("{label} y"), cells, 4, limit, plane),
        z: FieldList::new(device, &format!("{label} z"), cells, 4, limit, plane),
    }
}

fn scalar_buffers(
    device: &wgpu::Device,
    label: &str,
    cells: u64,
    limit: u64,
    plane: u64,
) -> ScalarBuffers {
    ScalarBuffers {
        density: FieldList::new(device, &format!("{label} density"), cells, 4, limit, plane),
        temperature: FieldList::new(
            device,
            &format!("{label} temperature"),
            cells,
            4,
            limit,
            plane,
        ),
        fuel: FieldList::new(device, &format!("{label} fuel"), cells, 4, limit, plane),
        age: FieldList::new(device, &format!("{label} age"), cells, 4, limit, plane),
    }
}

fn storage_layout(
    device: &wgpu::Device,
    label: &str,
    entries: &[StorageEntry],
) -> wgpu::BindGroupLayout {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = entries
        .iter()
        .map(|&(binding, read_only)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

fn copy_same_shape(
    encoder: &mut wgpu::CommandEncoder,
    from: &field_list::FieldList,
    to: &field_list::FieldList,
) {
    for index in 0..from.slabs().count {
        let source = from.slab(index);
        encoder.copy_buffer_to_buffer(source, 0, to.slab(index), 0, source.size());
    }
}

/// Writes one host field into every slab of a field list.
fn write_field(queue: &wgpu::Queue, field: &field_list::FieldList, cells: u64, host: &[f32]) {
    let plan = field.slabs();
    for index in 0..plan.count {
        let (start, length) = plan.range(index, cells);
        let from = start as usize;
        let to = (start + length) as usize;
        queue.write_buffer(field.slab(index), 0, bytemuck::cast_slice(&host[from..to]));
    }
}

fn bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    entries: &[(u32, &wgpu::Buffer)],
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry> = entries
        .iter()
        .map(|&(binding, buffer)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    uniform_layout: &wgpu::BindGroupLayout,
    storage_layout: &wgpu::BindGroupLayout,
    entry_point: &str,
) -> wgpu::ComputePipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry_point),
        bind_group_layouts: &[Some(uniform_layout), Some(storage_layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry_point),
        layout: Some(&layout),
        module: shader,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    })
}
