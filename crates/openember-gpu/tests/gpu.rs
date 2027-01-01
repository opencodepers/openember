//! GPU parity and performance checks.
//!
//! This target uses a custom harness so a missing adapter prints a clear
//! `SKIP` line instead of a test that looks like a pass. Run it with a Vulkan
//! device; lavapipe (a software Vulkan device) works headless.

use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, HeadlessGpu, headless};

fn main() {
    // Opt-in: a machine without a driver runs the rest of the suite instead.
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            println!("      the parity test did not run and did not pass");
            return;
        }
    };
    println!(
        "adapter: {} | {:?} | {:?}",
        gpu.adapter_info.name, gpu.adapter_info.backend, gpu.adapter_info.device_type
    );

    if let Err(error) = parity(gpu) {
        eprintln!("FAIL: parity: {error}");
        std::process::exit(1);
    }

    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("FAIL: second adapter request failed: {error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = parity_64(gpu) {
        eprintln!("FAIL: 64 parity: {error}");
        std::process::exit(1);
    }

    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("FAIL: second adapter request failed: {error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = large_parity(gpu) {
        eprintln!("FAIL: large parity: {error}");
        std::process::exit(1);
    }

    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("FAIL: second adapter request failed: {error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = performance(gpu) {
        eprintln!("FAIL: performance: {error}");
        std::process::exit(1);
    }
}

fn parity(gpu: HeadlessGpu) -> Result<(), String> {
    let grid = Grid {
        size: [32, 32, 32],
        cell_size: 0.05,
    };
    let params = SimParams {
        buoyancy: 2.0,
        vorticity: 0.5,
        cooling: 0.2,
        density_dissipation: 0.01,
        turbulence: 0.5,
        velocity_damping: 0.02,
        pressure_iterations: 8,
        turbulence_seed: 0x5EED_1234,
        ..SimParams::default()
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    let mut cpu = CpuSolver::new(grid).map_err(|error| error.to_string())?;
    let mut gpu_solver =
        GpuSolver::new(gpu.device, gpu.queue, grid).map_err(|error| error.to_string())?;

    let steps = 40;
    for _ in 0..steps {
        cpu.step(&mut cpu_volume, &params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &params)
            .map_err(|error| error.to_string())?;
    }

    let errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity: {steps} steps, {}^3, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        grid.size[0], errors.0, errors.1, errors.2
    );

    let tolerance = 1.0e-3;
    if errors.0 > tolerance || errors.1 > tolerance || errors.2 > tolerance {
        return Err(format!(
            "max error {:?} is above the per-step tolerance {tolerance:e}",
            errors
        ));
    }
    if !finite(&cpu_volume) || !finite(&gpu_volume) {
        return Err("a parity volume holds a non-finite value".to_string());
    }

    let mac_params = SimParams {
        mac_cormack: true,
        ..params
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    for _ in 0..12 {
        cpu.step(&mut cpu_volume, &mac_params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &mac_params)
            .map_err(|error| error.to_string())?;
    }
    let mac_errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity (MacCormack): 12 steps, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        mac_errors.0, mac_errors.1, mac_errors.2
    );
    if mac_errors.0 > tolerance || mac_errors.1 > tolerance || mac_errors.2 > tolerance {
        return Err(format!(
            "MacCormack max error {:?} is above the per-step tolerance {tolerance:e}",
            mac_errors
        ));
    }

    let fuel_params = SimParams {
        substeps: 2,
        turbulence: 0.0,
        vorticity: 0.0,
        ..params
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    let cells = grid.cell_count();
    let mut fuel = vec![0.0f32; cells];
    let [nx, ny, _] = grid.size;
    for z in 0..grid.size[2] {
        for x in 0..nx {
            for y in 0..4 {
                let i = (x + nx * (y + ny * z)) as usize;
                fuel[i] = 1.0;
                cpu_volume.temperature[i] = 3.0;
                gpu_volume.temperature[i] = 3.0;
            }
        }
    }
    cpu.fuel_mut().copy_from_slice(&fuel);
    gpu_solver
        .upload_fuel(&fuel)
        .map_err(|error| error.to_string())?;
    let steps = 16;
    for _ in 0..steps {
        cpu.step(&mut cpu_volume, &fuel_params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &fuel_params)
            .map_err(|error| error.to_string())?;
    }

    let fuel_errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity (fuel and combustion): {steps} steps, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        fuel_errors.0, fuel_errors.1, fuel_errors.2
    );
    if fuel_errors.0 > tolerance || fuel_errors.1 > tolerance || fuel_errors.2 > tolerance {
        return Err(format!(
            "fuel max error {:?} is above the per-step tolerance {tolerance:e}",
            fuel_errors
        ));
    }

    // 0.61.0: the same thin-sheet terms on both paths. A sheared hot fuel
    // slab drives curl from the baroclinic edge and tear from the speed
    // gradient, so both new passes run for every step.
    let sheet_params = SimParams {
        substeps: 2,
        turbulence: 0.0,
        vorticity: 0.0,
        flame_curl: 3.2,
        flame_tear: 12.0,
        reaction_sheet: 8.0,
        sheet_thickness: 0.12,
        ..params
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    let mut fuel = vec![0.0f32; cells];
    for z in 0..grid.size[2] {
        for x in 0..nx {
            for y in 0..(ny / 2) {
                let i = (x + nx * (y + ny * z)) as usize;
                let shear = 1.5 * (y as f32 / ny as f32 - 0.25);
                fuel[i] = 1.0;
                cpu_volume.temperature[i] = 3.0 + shear;
                gpu_volume.temperature[i] = 3.0 + shear;
                cpu_volume.velocity[i][0] = shear;
                gpu_volume.velocity[i][0] = shear;
            }
        }
    }
    cpu.fuel_mut().copy_from_slice(&fuel);
    gpu_solver
        .upload_fuel(&fuel)
        .map_err(|error| error.to_string())?;
    let sheet_steps = 8;
    for _ in 0..sheet_steps {
        cpu.step(&mut cpu_volume, &sheet_params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &sheet_params)
            .map_err(|error| error.to_string())?;
    }
    let sheet_errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity (flame curl and tear, sheet on): {sheet_steps} steps, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        sheet_errors.0, sheet_errors.1, sheet_errors.2
    );
    if sheet_errors.0 > tolerance || sheet_errors.1 > tolerance || sheet_errors.2 > tolerance {
        return Err(format!(
            "curl/tear max error {:?} is above the tolerance {tolerance:e}",
            sheet_errors
        ));
    }
    if !finite(&cpu_volume) || !finite(&gpu_volume) {
        return Err("a curl/tear parity volume holds a non-finite value".to_string());
    }
    Ok(())
}

fn parity_64(gpu: HeadlessGpu) -> Result<(), String> {
    let grid = Grid {
        size: [64, 64, 64],
        cell_size: 0.03375,
    };
    let params = SimParams {
        substeps: 4,
        buoyancy: 2.0,
        vorticity: 0.5,
        cooling: 0.2,
        density_dissipation: 0.01,
        turbulence: 0.5,
        velocity_damping: 0.02,
        pressure_iterations: 8,
        turbulence_seed: 0x5EED_1234,
        ..SimParams::default()
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    let mut cpu = CpuSolver::new(grid).map_err(|error| error.to_string())?;
    let mut gpu_solver =
        GpuSolver::new(gpu.device, gpu.queue, grid).map_err(|error| error.to_string())?;

    let steps = 16;
    for _ in 0..steps {
        cpu.step(&mut cpu_volume, &params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &params)
            .map_err(|error| error.to_string())?;
    }
    let errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity: {steps} steps, 64^3, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        errors.0, errors.1, errors.2
    );
    let tolerance = 1.0e-3;
    if errors.0 > tolerance || errors.1 > tolerance || errors.2 > tolerance {
        return Err(format!(
            "max error {:?} is above the per-step tolerance {tolerance:e}",
            errors
        ));
    }
    Ok(())
}

fn large_parity(gpu: HeadlessGpu) -> Result<(), String> {
    let grid = Grid {
        size: [128, 128, 128],
        cell_size: 0.02,
    };
    let params = SimParams {
        substeps: 2,
        pressure_iterations: 8,
        turbulence: 0.5,
        vorticity: 0.2,
        ..SimParams::default()
    };
    let mut cpu_volume = seed_volume(grid);
    let mut gpu_volume = cpu_volume.clone();
    let mut cpu = CpuSolver::new(grid).map_err(|error| error.to_string())?;
    let mut gpu_solver =
        GpuSolver::new(gpu.device, gpu.queue, grid).map_err(|error| error.to_string())?;

    let steps = 2;
    for _ in 0..steps {
        cpu.step(&mut cpu_volume, &params)
            .map_err(|error| error.to_string())?;
        gpu_solver
            .step(&mut gpu_volume, &params)
            .map_err(|error| error.to_string())?;
    }
    let errors = compare(&cpu_volume, &gpu_volume);
    println!(
        "parity: {steps} steps, 128^3, max |density| {:.3e}, |temperature| {:.3e}, |velocity| {:.3e}",
        errors.0, errors.1, errors.2
    );
    let tolerance = 1.0e-3;
    if errors.0 > tolerance || errors.1 > tolerance || errors.2 > tolerance {
        return Err(format!(
            "max error {:?} is above the per-step tolerance {tolerance:e}",
            errors
        ));
    }
    Ok(())
}

fn performance(gpu: HeadlessGpu) -> Result<(), String> {
    let grid = Grid {
        size: [128, 128, 128],
        cell_size: 0.02,
    };
    let params = SimParams {
        substeps: 4,
        turbulence: 0.5,
        turbulence_seed: 0x5EED_1234,
        ..SimParams::default()
    };
    let software = gpu.adapter_info.device_type == wgpu::DeviceType::Cpu;
    let mut solver =
        GpuSolver::new(gpu.device, gpu.queue, grid).map_err(|error| error.to_string())?;

    let warmup = SimParams {
        substeps: 1,
        ..params
    };
    solver
        .step_retained(&warmup)
        .map_err(|error| error.to_string())?;

    let start = Instant::now();
    solver
        .step_retained(&params)
        .map_err(|error| error.to_string())?;
    let elapsed = start.elapsed();
    let millis = elapsed.as_secs_f64() * 1.0e3;

    println!(
        "performance: 128^3, 4 substeps, {:.3} ms ({:.1} ms per substep)",
        millis,
        millis / 4.0
    );
    if software {
        println!(
            "             software device ({}), not a hardware measurement",
            gpu.adapter_info.name
        );
        println!("             8 ms hardware target is not checked on this device");
    } else if millis <= 8.0 {
        println!("             within the 8 ms target");
    } else {
        return Err(format!(
            "one frame took {millis:.3} ms, above the 8 ms target"
        ));
    }
    Ok(())
}

fn seed_volume(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let [nx, ny, nz] = grid.size;
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let i = (x + nx * (y + ny * z)) as usize;
                let dx = x as f32 - nx as f32 * 0.5;
                let dy = y as f32 - 4.0;
                let dz = z as f32 - nz as f32 * 0.5;
                let falloff = (-(dx * dx + dy * dy + dz * dz) / 60.0).exp();
                volume.density[i] = falloff;
                volume.temperature[i] = falloff * 3.0;
                volume.velocity[i] = [
                    0.4 * (y as f32 / ny as f32),
                    0.2 * dz / nz as f32,
                    -0.3 * (x as f32 / nx as f32),
                ];
            }
        }
    }
    volume
}

fn compare(a: &Volume, b: &Volume) -> (f32, f32, f32) {
    let mut density = 0.0f32;
    let mut temperature = 0.0f32;
    let mut velocity = 0.0f32;
    for i in 0..a.density.len() {
        density = density.max((a.density[i] - b.density[i]).abs());
        temperature = temperature.max((a.temperature[i] - b.temperature[i]).abs());
        for component in 0..3 {
            velocity = velocity.max((a.velocity[i][component] - b.velocity[i][component]).abs());
        }
    }
    (density, temperature, velocity)
}

fn finite(volume: &Volume) -> bool {
    volume
        .density
        .iter()
        .chain(volume.temperature.iter())
        .all(|value| value.is_finite())
        && volume
            .velocity
            .iter()
            .all(|value| value.iter().all(|component| component.is_finite()))
}
