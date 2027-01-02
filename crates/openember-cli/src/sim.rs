//! Backend choice, seeding and simulation shared by the commands.

use openember_core::{CpuSolver, Grid, MAX_VOXELS, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, HeadlessGpu};
use openember_io::Scene;

use crate::CliError;

/// The CPU cap used when no GPU adapter is found.
pub const CPU_FALLBACK_RES: u32 = 32;

/// The exact graphics adapter a benchmark ran on.
#[derive(Clone, Debug, Default)]
pub struct Adapter {
    /// Adapter name as the driver reports it.
    pub name: String,
    /// PCI vendor id, or zero when unknown.
    pub vendor: u32,
    /// PCI device id, or zero when unknown.
    pub device: u32,
    /// Driver name.
    pub driver: String,
    /// Driver version and details.
    pub driver_info: String,
    /// Graphics API: Vulkan, Metal, Dx12 or Gl.
    pub backend: String,
    /// Discrete, integrated, virtual or CPU.
    pub device_type: String,
}

/// Which solver runs the steps, and why.
pub struct Backend {
    /// `gpu` or `cpu`.
    pub name: &'static str,
    /// Adapter name, or `CPU reference solver`.
    pub device: String,
    /// True when the CPU was used because no GPU adapter was found.
    pub fallback: bool,
    /// Extra sentence for text and JSON output.
    pub note: Option<String>,
    /// Full adapter record for a GPU run; none for the CPU solver.
    pub adapter: Option<Adapter>,
    /// Explicit CPU worker count, when the benchmark asked for one.
    pub threads: Option<usize>,
    gpu: Option<HeadlessGpu>,
}

/// A solver behind one interface.
pub enum Engine {
    /// The WGSL solver on a headless device.
    Gpu(Box<GpuSolver>),
    /// The reference CPU solver.
    Cpu(Box<CpuSolver>),
}

impl Engine {
    /// Worker threads the running solver reports.
    pub fn threads(&self) -> u32 {
        match self {
            Self::Gpu(solver) => solver.threads(),
            Self::Cpu(solver) => solver.threads() as u32,
        }
    }

    /// Substeps the solver chose on the last step.
    pub fn last_substeps(&self) -> u32 {
        match self {
            Self::Gpu(solver) => solver.last_substeps(),
            Self::Cpu(solver) => solver.last_substeps(),
        }
    }

    /// Peak cell velocity the solver measured on the last step, in m/s.
    pub fn last_peak_velocity(&self) -> f32 {
        match self {
            Self::Gpu(solver) => solver.last_peak_velocity(),
            Self::Cpu(solver) => solver.last_peak_velocity(),
        }
    }

    /// CFL number reached on the last step.
    pub fn last_cfl(&self) -> f32 {
        match self {
            Self::Gpu(solver) => solver.last_cfl(),
            Self::Cpu(solver) => solver.last_cfl(),
        }
    }

    /// Advances the volume while it stays on the device, when possible.
    pub fn step_device(&mut self, params: &SimParams) -> Result<(), CliError> {
        match self {
            Self::Gpu(solver) => solver
                .step_device(params)
                .map_err(|error| CliError::new("sim", error.to_string())),
            Self::Cpu(_) => Err(CliError::new("sim", "no device-only CPU path")),
        }
    }

    /// Advances the volume.
    pub fn step(&mut self, volume: &mut Volume, params: &SimParams) -> Result<(), CliError> {
        match self {
            Self::Gpu(solver) => solver
                .step(volume, params)
                .map_err(|error| CliError::new("sim", error.to_string())),
            Self::Cpu(solver) => solver
                .step(volume, params)
                .map_err(|error| CliError::new("sim", error.to_string())),
        }
    }

    /// Reads the internal fuel field after the last step.
    pub fn read_fuel(&self) -> Result<Vec<f32>, CliError> {
        match self {
            Self::Gpu(solver) => solver
                .read_fuel()
                .map_err(|error| CliError::new("sim", error.to_string())),
            Self::Cpu(solver) => Ok(solver.fuel().to_vec()),
        }
    }

    /// Reads the internal smoke age field in seconds after the last step.
    pub fn read_age(&self) -> Result<Vec<f32>, CliError> {
        match self {
            Self::Gpu(solver) => solver
                .read_age()
                .map_err(|error| CliError::new("sim", error.to_string())),
            Self::Cpu(solver) => Ok(solver.age().to_vec()),
        }
    }

    /// Per-pass times of the last step, indexed by `ProfilePass::index`.
    pub fn profile_times(&self) -> [f32; openember_core::ProfilePass::COUNT] {
        match self {
            Self::Gpu(solver) => solver.profile_times(),
            Self::Cpu(solver) => solver.profile_times(),
        }
    }

    /// Pressure V-cycles the last step ran; zero on the fixed GPU path.
    pub fn pressure_cycles(&self) -> u32 {
        match self {
            Self::Gpu(_) => 0,
            Self::Cpu(solver) => solver.pressure_cycles(),
        }
    }

    /// Pressure residual at the end of the last projection, when measured.
    pub fn pressure_residual(&self) -> f32 {
        match self {
            Self::Gpu(_) => 0.0,
            Self::Cpu(solver) => solver.pressure_residual(),
        }
    }

    /// Turns the opt-in pressure warm start on or off.
    pub fn set_pressure_warm_start(&mut self, on: bool) {
        match self {
            Self::Gpu(solver) => solver.set_pressure_warm_start(on),
            Self::Cpu(solver) => solver.set_pressure_warm_start(on),
        }
    }

    /// Sets the CPU pressure convergence control. A GPU solver keeps its
    /// fixed sweep count from the projection preset.
    pub fn set_pressure_convergence(&mut self, tolerance: f32, max_cycles: u32) {
        if let Self::Cpu(solver) = self {
            solver.set_pressure_convergence(tolerance, max_cycles);
        }
    }
}

/// Checks the voxel budget, picks a backend and caps the resolution on a CPU
/// fallback. `OPENEMBER_CPU=1` forces the fallback path for CI.
pub fn select(requested: u32, allow_large: bool) -> Result<(Backend, u32), CliError> {
    if requested == 0 {
        return Err(CliError::usage("--res must be at least 1"));
    }
    let voxels = u64::from(requested).pow(3);
    if voxels > MAX_VOXELS && !allow_large {
        return Err(CliError::new(
            "budget",
            format!(
                "{requested}^3 needs {voxels} voxels, above the {MAX_VOXELS} limit; pass --allow-large to accept it"
            ),
        ));
    }

    let forced = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    if forced {
        let res = requested.min(CPU_FALLBACK_RES);
        let note = if res < requested {
            format!("OPENEMBER_CPU=1: CPU solver at {res}^3 instead of {requested}^3")
        } else {
            format!("OPENEMBER_CPU=1: CPU solver at {res}^3")
        };
        return Ok((
            Backend {
                name: "cpu",
                device: "CPU reference solver".to_owned(),
                fallback: true,
                note: Some(note),
                adapter: None,
                threads: None,
                gpu: None,
            },
            res,
        ));
    }

    match openember_gpu::headless() {
        Ok(gpu) => {
            let info = &gpu.adapter_info;
            let device = format!(
                "{} | {:?} | {:?}",
                info.name, info.backend, info.device_type
            );
            let adapter = Adapter {
                name: info.name.clone(),
                vendor: info.vendor,
                device: info.device,
                driver: info.driver.clone(),
                driver_info: info.driver_info.clone(),
                backend: format!("{:?}", info.backend),
                device_type: format!("{:?}", info.device_type),
            };
            Ok((
                Backend {
                    name: "gpu",
                    device,
                    fallback: false,
                    note: None,
                    adapter: Some(adapter),
                    threads: None,
                    gpu: Some(gpu),
                },
                requested,
            ))
        }
        Err(error) => {
            let res = requested.min(CPU_FALLBACK_RES);
            let note = format!(
                "no GPU adapter ({error}); CPU solver at {res}^3{}",
                if res < requested {
                    format!(" instead of {requested}^3")
                } else {
                    String::new()
                }
            );
            Ok((
                Backend {
                    name: "cpu",
                    device: "CPU reference solver".to_owned(),
                    fallback: true,
                    note: Some(note),
                    adapter: None,
                    threads: None,
                    gpu: None,
                },
                res,
            ))
        }
    }
}

/// A CPU backend at the requested size, used by the benchmark matrix.
pub fn cpu_backend(res: u32) -> (Backend, u32) {
    (
        Backend {
            name: "cpu",
            device: "CPU reference solver".to_owned(),
            fallback: false,
            note: None,
            adapter: None,
            threads: None,
            gpu: None,
        },
        res,
    )
}

/// Picks the CPU solver at the requested size after the voxel-budget check.
pub fn cpu_select(requested: u32, allow_large: bool) -> Result<(Backend, u32), CliError> {
    if requested == 0 {
        return Err(CliError::usage("--res must be at least 1"));
    }
    let voxels = u64::from(requested).pow(3);
    if voxels > MAX_VOXELS && !allow_large {
        return Err(CliError::new(
            "budget",
            format!(
                "{requested}^3 needs {voxels} voxels, above the {MAX_VOXELS} limit; pass --allow-large to accept it"
            ),
        ));
    }
    Ok(cpu_backend(requested))
}

/// Builds the chosen solver. A GPU that fails to build falls back to the CPU.
pub fn engine(backend: &mut Backend, grid: Grid) -> Result<Engine, CliError> {
    if let Some(gpu) = backend.gpu.take() {
        match GpuSolver::new(gpu.device, gpu.queue, grid) {
            Ok(solver) => return Ok(Engine::Gpu(Box::new(solver))),
            Err(error) => {
                backend.name = "cpu";
                backend.device = "CPU reference solver".to_owned();
                backend.fallback = true;
                backend.note = Some(format!("GPU solver failed ({error}); CPU solver used"));
            }
        }
    }
    let solver = match backend.threads {
        Some(threads) => CpuSolver::with_threads(grid, threads),
        None => CpuSolver::new(grid),
    };
    solver
        .map(|solver| Engine::Cpu(Box::new(solver)))
        .map_err(|error| CliError::new("sim", error.to_string()))
}

/// A grid with the same world size at every resolution.
pub fn grid(res: u32) -> Grid {
    Grid {
        size: [res; 3],
        cell_size: 2.16 / res as f32,
    }
}

/// A volume with all fields zeroed.
pub fn empty(grid: Grid) -> Volume {
    Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    }
}

/// Runs `warmup` steps, then `steps` steps. `each` sees every output step with
/// its 1-based frame number. Plume-like presets inject at the source every step.
pub fn simulate<F>(
    scene: &Scene,
    grid: Grid,
    solver: &mut Engine,
    warmup: u32,
    steps: u32,
    mut each: F,
) -> Result<(), CliError>
where
    F: FnMut(u32, &Volume) -> Result<(), CliError>,
{
    let params = scene.sim.to_params();
    let mut volume = empty(grid);
    let explosion = scene.preset == "explosion";
    if explosion {
        seed_explosion(&mut volume, grid);
    }
    for _ in 0..warmup {
        if !explosion {
            inject_plume(&mut volume, grid, &params);
        }
        solver.step(&mut volume, &params)?;
    }
    for index in 0..steps {
        if !explosion {
            inject_plume(&mut volume, grid, &params);
        }
        solver.step(&mut volume, &params)?;
        each(index + 1, &volume)?;
    }
    Ok(())
}

/// A small smoke source at the bottom centre, in x-major order.
pub fn inject_plume(volume: &mut Volume, grid: Grid, sim: &SimParams) {
    let [nx, ny, nz] = grid.size;
    let center_x = nx as f32 * 0.5;
    let center_z = nz as f32 * 0.5;
    let holes = sim.burner_holes.clamp(1, 12);
    let cols = (holes as f32).sqrt().ceil() as u32;
    let rows = holes.div_ceil(cols);
    let spacing = sim.burner_spacing / grid.cell_size;
    let radius = (0.055 / grid.cell_size).max(1.2);
    let radius_squared = radius * radius;
    for z in 0..nz {
        for x in 0..nx {
            let mut falloff = 0.0;
            for h in 0..holes {
                let (col, row) = if holes == 3 {
                    let angle = h as f32 * std::f32::consts::TAU / 3.0;
                    (angle.cos() * 0.5, angle.sin() * 0.5)
                } else {
                    (
                        (h % cols) as f32 - (cols - 1) as f32 * 0.5,
                        (h / cols) as f32 - (rows - 1) as f32 * 0.5,
                    )
                };
                let dx = x as f32 - (center_x + col * spacing);
                let dz = z as f32 - (center_z + row * spacing);
                let distance = dx * dx + dz * dz;
                if distance < radius_squared {
                    falloff = 1.0 - distance / radius_squared;
                    break;
                }
            }
            if falloff <= 0.0 {
                continue;
            }
            for y in 0..3 {
                let i = (x + nx * (y + ny * z)) as usize;
                volume.density[i] = (volume.density[i] + 0.7 * falloff).min(2.8);
                volume.temperature[i] = volume.temperature[i].max(0.9 * (0.25 + 0.75 * falloff));
                volume.velocity[i][1] += 0.3 * falloff;
            }
        }
    }
}

/// A hot, dense sphere at the centre with a radial velocity.
pub fn seed_explosion(volume: &mut Volume, grid: Grid) {
    let [nx, ny, nz] = grid.size;
    let center = [nx as f32 * 0.5, ny as f32 * 0.5, nz as f32 * 0.5];
    let radius = (0.35 / grid.cell_size).max(2.0);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let d = [
                    x as f32 - center[0],
                    y as f32 - center[1],
                    z as f32 - center[2],
                ];
                let distance = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if distance >= radius {
                    continue;
                }
                let i = (x + nx * (y + ny * z)) as usize;
                volume.density[i] = 2.5;
                volume.temperature[i] = 6.0;
                let speed = 3.0 * (1.0 - distance / radius);
                if distance > 0.0 {
                    volume.velocity[i] = [
                        d[0] / distance * speed,
                        d[1] / distance * speed,
                        d[2] / distance * speed,
                    ];
                }
            }
        }
    }
}

/// A compact summary of a volume.
pub fn summary(volume: &Volume) -> Summary {
    let mut max = 0.0f32;
    let mut min = f32::INFINITY;
    let mut sum = 0.0f64;
    let mut nonzero = 0usize;
    let mut peak_temperature = 0.0f32;
    for (index, &density) in volume.density.iter().enumerate() {
        max = max.max(density);
        min = min.min(density);
        sum += f64::from(density);
        if density > 0.0 {
            nonzero += 1;
        }
        peak_temperature = peak_temperature.max(volume.temperature[index]);
    }
    if volume.density.is_empty() {
        min = 0.0;
    }
    Summary {
        cells: volume.density.len(),
        nonzero,
        density_max: max,
        density_min: min,
        density_mean: if volume.density.is_empty() {
            0.0
        } else {
            (sum / volume.density.len() as f64) as f32
        },
        temperature_max: peak_temperature,
    }
}

/// Numbers from [`summary`].
pub struct Summary {
    /// Cell count.
    pub cells: usize,
    /// Cells with density above zero.
    pub nonzero: usize,
    /// Largest density.
    pub density_max: f32,
    /// Smallest density.
    pub density_min: f32,
    /// Mean density.
    pub density_mean: f32,
    /// Largest temperature.
    pub temperature_max: f32,
}
