//! Runs every menu preset through the app's source behavior, counts bright
//! connected regions and renders one still per preset.

use std::path::Path;
use std::time::Instant;

use openember_core::{Grid, Volume};
use openember_gpu::{GpuSolver, headless};
use openember_render::{RenderSettings, render_screenshot_gpu};
use openember_ui::ScenePreset;

const SIZE: u32 = 96;

fn steps(preset: ScenePreset) -> u64 {
    match preset {
        ScenePreset::Plume | ScenePreset::Chimney => 200,
        ScenePreset::Explosion | ScenePreset::Candle => 110,
    }
}

fn main() {
    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let only = std::env::args().nth(1);
    for preset in ScenePreset::ALL {
        if only.as_deref().is_none_or(|name| name == preset.name()) {
            run(&gpu, preset);
        }
    }
}

fn run(gpu: &openember_gpu::HeadlessGpu, preset: ScenePreset) {
    let grid = Grid {
        size: [SIZE; 3],
        cell_size: 2.16 / SIZE as f32,
    };
    let params = preset.params();
    let render = preset.render();
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let start = Instant::now();
    for frame in 0..steps(preset) {
        let [nx, ny, nz] = grid.size;
        let half = [nx as f32 * 0.5, ny as f32 * 0.5, nz as f32 * 0.5];
        for source in std::iter::once(preset.source(frame)).chain(preset.extra_source(frame)) {
            let origin = [
                (half[0] + source.origin[0] / grid.cell_size).clamp(1.0, nx as f32 - 2.0),
                (half[1] + source.origin[1] / grid.cell_size).clamp(1.0, ny as f32 - 2.0),
                (half[2] + source.origin[2] / grid.cell_size).clamp(1.0, nz as f32 - 2.0),
                source.axis as f32,
            ];
            solver.inject_source(&params, source.noise, source.heat, source.radius, origin);
        }
        solver.step_device(&params).expect("step");
    }
    let volume = solver.read_volume().expect("readback");
    let emission = render.emission > 0.0;
    let threshold = if emission {
        render.fire_threshold.max(0.8)
    } else {
        1.6
    };
    let (count, share, bright) = regions(&volume, grid, threshold, emission);
    let (height, width) = column(&volume, grid);
    println!(
        "{}: holes {}, regions {}, largest {:.1}%, bright {}, column {height:.2} m high, {width:.2} m wide, {:.1} s",
        preset.name(),
        params.burner_holes,
        count,
        share * 100.0,
        bright,
        start.elapsed().as_secs_f64()
    );
    let path = format!("assets/screenshots/preset_{}.png", preset.name());
    let settings = RenderSettings {
        exposure: render.exposure,
        white_point: render.white_point,
        bloom: render.bloom,
        bloom_threshold: render.bloom_threshold,
        smoke_sigma: render.smoke_sigma,
        emission: render.emission,
        fire_threshold: render.fire_threshold,
        zoom: 1.0,
        detail: render.detail,
        solid: match preset {
            ScenePreset::Candle => 1,
            ScenePreset::Chimney => 2,
            _ => 0,
        },
    };
    let start = Instant::now();
    render_screenshot_gpu(
        &gpu.device,
        &gpu.queue,
        grid,
        solver.density_texture(),
        solver.temperature_texture(),
        960,
        540,
        &settings,
        48,
        Path::new(&path),
    )
    .expect("still");
    println!("  still {path} in {:.1} s", start.elapsed().as_secs_f64());
}

/// Height where the layer peak falls to half the field peak, and the width
/// of that layer in metres.
fn column(volume: &Volume, grid: Grid) -> (f32, f32) {
    let [nx, ny, nz] = grid.size;
    let peak = volume.density.iter().copied().fold(0.0, f32::max);
    if peak <= 0.0 {
        return (0.0, 0.0);
    }
    let half = peak * 0.5;
    let mut top = 0;
    for y in 0..ny {
        let mut layer: f32 = 0.0;
        for z in 0..nz {
            for x in 0..nx {
                layer = layer.max(volume.density[(x + nx * (y + ny * z)) as usize]);
            }
        }
        if layer >= half {
            top = y;
        }
    }
    // Width at that height, measured against half of that layer's own peak.
    let mut layer_peak: f32 = 0.0;
    for z in 0..nz {
        for x in 0..nx {
            layer_peak = layer_peak.max(volume.density[(x + nx * (top + ny * z)) as usize]);
        }
    }
    let layer_half = layer_peak * 0.5;
    let (mut min_x, mut max_x, mut min_z, mut max_z) = (nx, 0, nz, 0);
    for z in 0..nz {
        for x in 0..nx {
            if volume.density[(x + nx * (top + ny * z)) as usize] >= layer_half {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_z = min_z.min(z);
                max_z = max_z.max(z);
            }
        }
    }
    let width = (max_x - min_x).max(max_z - min_z) as f32 * grid.cell_size;
    ((top as f32 + 0.5) * grid.cell_size, width)
}

/// Counts 6-connected regions of bright cells with at least 8 cells.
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
            for (dx, dy, dz) in [(1i32, 0, 0), (0, 1, 0), (0, 0, 1)] {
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
