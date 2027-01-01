//! The solver the desktop app runs: the device solver on a hardware GPU, or
//! the CPU reference solver when no suitable GPU adapter is present.
//!
//! Both backends sit behind one type so the stepping, painting and panel code
//! has one path. The CPU backend keeps its volume and fuel on the host and
//! uploads snapshots to the renderer each frame, the same way the CLI's CPU
//! solver and the browser engine do.

use openember_core::{CpuSolver, Grid, ProfilePass, SimError, SimParams, Solver, Volume};
use openember_gpu::GpuSolver;

/// A solver that is either the device solver or the CPU reference solver.
#[allow(clippy::large_enum_variant)]
pub(crate) enum AppSolver {
    /// WGSL solver on the GPU device.
    Gpu(GpuSolver),
    /// CPU reference solver with its volume and fuel on the host.
    Cpu(CpuThread),
}

/// The CPU reference solver and the fields it owns.
pub(crate) struct CpuThread {
    /// The reference solver.
    pub solver: CpuSolver,
    /// The host volume the solver steps.
    pub volume: Volume,
    /// Grid the volume and solver are sized for.
    pub grid: Grid,
}

impl AppSolver {
    /// Builds the backend the app should use. `cpu` forces the CPU solver.
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        grid: Grid,
        cpu: bool,
    ) -> Result<Self, SimError> {
        if cpu {
            let solver = CpuSolver::new(grid)?;
            let cells = grid.cell_count();
            Ok(Self::Cpu(CpuThread {
                solver,
                volume: Volume {
                    density: vec![0.0; cells],
                    temperature: vec![0.0; cells],
                    velocity: vec![[0.0; 3]; cells],
                },
                grid,
            }))
        } else {
            Ok(Self::Gpu(
                GpuSolver::new(device, queue, grid)
                    .map_err(|error| SimError::Backend(error.to_string()))?,
            ))
        }
    }

    /// The grid the solver runs on.
    pub fn grid(&self) -> Grid {
        match self {
            Self::Gpu(solver) => solver.grid(),
            Self::Cpu(cpu) => cpu.grid,
        }
    }

    /// Bytes per cell used by the solver fields.
    pub fn bytes_per_cell(&self) -> f64 {
        match self {
            Self::Gpu(solver) => solver.bytes_per_cell(),
            Self::Cpu(_) => 128.0,
        }
    }

    /// Device buffer limit, or a large host budget for the CPU solver.
    pub fn buffer_limit(&self) -> u64 {
        match self {
            Self::Gpu(solver) => solver.buffer_limit(),
            Self::Cpu(_) => 4 * 1024 * 1024 * 1024,
        }
    }

    /// Number of injection slabs and their size, for the stats overlay.
    pub fn inject_plan(&self) -> (u32, u64) {
        match self {
            Self::Gpu(solver) => {
                let plan = solver.inject_plan();
                (plan.count, plan.bytes(24))
            }
            Self::Cpu(_) => (0, 0),
        }
    }

    /// Debug line for the largest field slab, when the GPU solver runs.
    pub fn field_slabs(&self) -> Option<(u32, String, u64)> {
        match self {
            Self::Gpu(solver) => {
                let plans = solver.field_plans();
                let widest = plans.widest()?;
                Some((
                    plans.slab_count(),
                    widest.name.to_string(),
                    widest.slab_bytes(),
                ))
            }
            Self::Cpu(_) => None,
        }
    }

    /// Substeps the solver chose on the last step.
    pub fn last_substeps(&self) -> u32 {
        match self {
            Self::Gpu(solver) => solver.last_substeps(),
            Self::Cpu(cpu) => cpu.solver.last_substeps(),
        }
    }

    /// Worker threads the solver used.
    pub fn threads(&self) -> u32 {
        match self {
            Self::Gpu(solver) => Solver::threads(solver),
            Self::Cpu(cpu) => cpu.solver.threads() as u32,
        }
    }

    /// Peak cell velocity on the last step.
    pub fn last_peak_velocity(&self) -> f32 {
        match self {
            Self::Gpu(solver) => solver.last_peak_velocity(),
            Self::Cpu(cpu) => cpu.solver.last_peak_velocity(),
        }
    }

    /// CFL number reached on the last step.
    pub fn last_cfl(&self) -> f32 {
        match self {
            Self::Gpu(solver) => solver.last_cfl(),
            Self::Cpu(cpu) => cpu.solver.last_cfl(),
        }
    }

    /// Per-pass times of the last step.
    pub fn profile_times(&self) -> [f32; ProfilePass::COUNT] {
        match self {
            Self::Gpu(solver) => solver.profile_times(),
            Self::Cpu(cpu) => cpu.solver.profile_times(),
        }
    }

    /// Volume on the host: a copy from the device, or the CPU volume itself.
    pub fn read_volume(&self) -> Result<Volume, openember_gpu::GpuError> {
        match self {
            Self::Gpu(solver) => solver.read_volume(),
            Self::Cpu(cpu) => Ok(cpu.volume.clone()),
        }
    }

    /// Fuel field on the host.
    pub fn read_fuel(&self) -> Result<Vec<f32>, openember_gpu::GpuError> {
        match self {
            Self::Gpu(solver) => solver.read_fuel(),
            Self::Cpu(cpu) => Ok(cpu.solver.fuel().to_vec()),
        }
    }

    /// Pressure field on the host.
    pub fn pressure(&self) -> Result<Vec<f32>, openember_gpu::GpuError> {
        match self {
            Self::Gpu(solver) => solver.pressure(),
            Self::Cpu(cpu) => Ok(cpu.solver.pressure().to_vec()),
        }
    }

    /// Replaces the density field, used by volume imports.
    pub fn upload_density(&mut self, values: &[f32]) -> Result<(), SimError> {
        match self {
            Self::Gpu(solver) => solver.upload_density(values),
            Self::Cpu(cpu) => {
                if values.len() == cpu.volume.density.len() {
                    cpu.volume.density.copy_from_slice(values);
                }
                Ok(())
            }
        }
    }

    /// Replaces the temperature field, used by volume imports.
    pub fn upload_temperature(&mut self, values: &[f32]) -> Result<(), SimError> {
        match self {
            Self::Gpu(solver) => solver.upload_temperature(values),
            Self::Cpu(cpu) => {
                if values.len() == cpu.volume.temperature.len() {
                    cpu.volume.temperature.copy_from_slice(values);
                }
                Ok(())
            }
        }
    }

    /// Replaces the fuel field, used by volume imports.
    pub fn upload_fuel(&mut self, values: &[f32]) -> Result<(), SimError> {
        match self {
            Self::Gpu(solver) => solver.upload_fuel(values),
            Self::Cpu(cpu) => {
                let fuel = cpu.solver.fuel_mut();
                if values.len() == fuel.len() {
                    fuel.copy_from_slice(values);
                }
                Ok(())
            }
        }
    }

    /// Injects one frame of the classic preset burner.
    pub fn inject_source(
        &mut self,
        sim: &SimParams,
        noise: f32,
        heat: f32,
        radius: f32,
        origin: [f32; 4],
    ) {
        match self {
            Self::Gpu(solver) => solver.inject_source(sim, noise, heat, radius, origin),
            Self::Cpu(cpu) => {
                let grid = cpu.grid;
                let [nx, ny, nz] = grid.size;
                let cell = grid.cell_size;
                let side = origin[3] as u32 == 1;
                let (depth_axis, depth) = if side {
                    (0usize, origin[0])
                } else {
                    (1usize, origin[1])
                };
                let depth_base = depth.floor();
                let (u_axis, center_u, center_v) = if side {
                    (1usize, origin[1], origin[2])
                } else {
                    (0usize, origin[0], origin[2])
                };
                let r = (radius / cell).max(1.0);
                let r2 = r * r;
                let mut added = vec![0.0f32; grid.cell_count()];
                let mut heights = vec![0.0f32; grid.cell_count()];
                for z in 0..nz {
                    for y in 0..ny {
                        for x in 0..nx {
                            let coords = [x as f32, y as f32, z as f32];
                            let d = coords[depth_axis];
                            if d < depth_base || d >= depth_base + 3.0 {
                                continue;
                            }
                            let du = coords[u_axis] - center_u;
                            let dv = coords[2] - center_v;
                            let dist = du * du + dv * dv;
                            if dist >= r2 {
                                continue;
                            }
                            let falloff = 1.0 - dist / r2;
                            let hash = (x.wrapping_mul(73856093)
                                ^ y.wrapping_mul(19349663)
                                ^ z.wrapping_mul(83492791))
                                as f32
                                / u32::MAX as f32;
                            let jitter = (1.0 + noise * (hash - 0.5) * 1.4).clamp(0.05, 2.4);
                            let strength = (heat / 0.9).clamp(0.5, 4.0);
                            let i =
                                x as usize + nx as usize * (y as usize + ny as usize * z as usize);
                            added[i] = 0.7 * falloff * jitter * strength;
                            heights[i] = heat * (0.25 + 0.75 * falloff) * jitter.max(0.3);
                        }
                    }
                }
                let lift = if side { 0.02 } else { 0.3 } * (heat / 1.5).clamp(0.3, 3.0);
                let fuel = cpu.solver.fuel_mut();
                for i in 0..added.len() {
                    if added[i] <= 0.0 && heights[i] <= 0.0 {
                        continue;
                    }
                    cpu.volume.density[i] = (2.8f32).min(cpu.volume.density[i] + added[i]);
                    cpu.volume.temperature[i] = cpu.volume.temperature[i].max(heights[i]);
                    cpu.volume.velocity[i][1] += lift * (added[i] / 2.8).clamp(0.0, 1.0);
                    fuel[i] = (fuel[i] + added[i] * 0.5).min(4.0);
                }
            }
        }
    }

    /// Steps the device solver once without readback, or the CPU solver once.
    pub fn step_device(&mut self, sim: &SimParams) -> Result<(), SimError> {
        match self {
            Self::Gpu(solver) => solver.step_device(sim),
            Self::Cpu(cpu) => {
                cpu.solver.step(&mut cpu.volume, sim)?;
                Ok(())
            }
        }
    }
}
