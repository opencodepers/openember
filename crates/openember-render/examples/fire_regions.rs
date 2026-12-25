//! Runs a 128-cubed fire or plume, counts bright connected regions, and
//! renders the fire through the app renderer path.

use std::path::Path;
use std::time::Instant;

use openember_core::{Grid, SimParams, Volume};
use openember_gpu::{GpuSolver, headless};
use openember_render::{RenderSettings, render_screenshot_gpu};

const SIZE: u32 = 128;
const STEPS: usize = 110;

fn main() {
    let fire = std::env::args().any(|arg| arg == "fire");
    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let grid = Grid {
        size: [SIZE; 3],
        cell_size: 2.16 / SIZE as f32,
    };
    let (params, noise, heat, settings) = if fire {
        (
            SimParams {
                substeps: 2,
                adaptive_substeps: false,
                buoyancy: 1.5,
                vorticity: 3.2,
                cooling: 0.45,
                turbulence: 5.0,
                velocity_damping: 0.1,
                pressure_iterations: 24,
                gravity: [0.0, 0.0, 0.0],
                burner_holes: 4,
                burner_spacing: 0.30,
                confinement: 3.0,
                ..SimParams::default()
            },
            0.9,
            6.0,
            RenderSettings {
                exposure: 1.8,
                white_point: 6.0,
                bloom: 0.18,
                bloom_threshold: 0.8,
                smoke_sigma: 4.5,
                emission: 1.0,
                fire_threshold: 0.9,
                zoom: 1.0,
                detail: 1.0,
                solid: 0,
            },
        )
    } else {
        (
            SimParams {
                substeps: 2,
                adaptive_substeps: false,
                buoyancy: 2.0,
                vorticity: 0.8,
                cooling: 0.6,
                turbulence: 1.2,
                pressure_iterations: 16,
                gravity: [0.0, 0.0, 0.0],
                burner_holes: 1,
                burner_spacing: 0.22,
                ..SimParams::default()
            },
            0.55,
            0.9,
            RenderSettings {
                exposure: 2.4,
                white_point: 6.0,
                bloom: 0.12,
                bloom_threshold: 1.0,
                smoke_sigma: 6.0,
                emission: 0.0,
                fire_threshold: 1.6,
                zoom: 2.4,
                detail: 1.0,
                solid: 0,
            },
        )
    };

    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let start = Instant::now();
    for _ in 0..STEPS {
        solver.inject_burner(&params, noise, heat);
        solver.step_device(&params).expect("step");
    }
    let volume = solver.read_volume().expect("readback");
    println!(
        "{}: {} device steps in {:.1} s",
        if fire { "fire" } else { "plume" },
        STEPS,
        start.elapsed().as_secs_f64()
    );
    for threshold in [settings.fire_threshold, 1.5, 2.0, 2.5] {
        let (count, share, bright) = regions(&volume, grid, threshold, fire);
        println!(
            "{} threshold {threshold:.1}: bright cells {bright}, regions {count}, largest share {:.1}%",
            if fire { "emission" } else { "density" },
            share * 100.0
        );
    }

    if fire {
        let path = "assets/screenshots/plume_fire_128.png";
        let start = Instant::now();
        render_screenshot_gpu(
            &gpu.device,
            &gpu.queue,
            grid,
            solver.density_texture(),
            solver.temperature_texture(),
            1280,
            720,
            &settings,
            64,
            Path::new(path),
        )
        .expect("still");
        println!(
            "1280x720, 64 samples in {:.1} s -> {path}",
            start.elapsed().as_secs_f64()
        );
    }
}

/// Counts 6-connected regions of bright emission with at least 8 cells.
fn regions(volume: &Volume, grid: Grid, threshold: f32, emission: bool) -> (usize, f32, usize) {
    let [nx, ny, nz] = grid.size;
    let cells = (nx * ny * nz) as usize;
    let mut mask = vec![false; cells];
    let mut bright = 0;
    for ((slot, temperature), density) in mask
        .iter_mut()
        .zip(volume.temperature.iter())
        .zip(volume.density.iter())
    {
        let lit = if emission {
            *temperature > threshold && *density > 0.05
        } else {
            *density > threshold
        };
        if lit {
            *slot = true;
            bright += 1;
        }
    }
    let mut seen = vec![false; cells];
    let mut queue = Vec::new();
    let mut count = 0;
    let mut largest = 0;
    for start in 0..cells {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        queue.clear();
        queue.push(start);
        let mut size = 0;
        while let Some(index) = queue.pop() {
            size += 1;
            let x = index % nx as usize;
            let y = (index / nx as usize) % ny as usize;
            let z = index / (nx * ny) as usize;
            for (dx, dy, dz) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                for sign in [-1i32, 1] {
                    let nx2 = x as i32 + dx * sign;
                    let ny2 = y as i32 + dy * sign;
                    let nz2 = z as i32 + dz * sign;
                    if nx2 < 0
                        || ny2 < 0
                        || nz2 < 0
                        || nx2 >= nx as i32
                        || ny2 >= ny as i32
                        || nz2 >= nz as i32
                    {
                        continue;
                    }
                    let next =
                        nx2 as usize + nx as usize * (ny2 as usize + ny as usize * nz2 as usize);
                    if mask[next] && !seen[next] {
                        seen[next] = true;
                        queue.push(next);
                    }
                }
            }
        }
        if size >= 8 {
            count += 1;
            largest = largest.max(size);
        }
    }
    let share = if bright == 0 {
        0.0
    } else {
        largest as f32 / bright as f32
    };
    (count, share, bright)
}
