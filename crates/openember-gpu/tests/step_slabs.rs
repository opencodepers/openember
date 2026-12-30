//! A whole step, run two ways: the direct path where every field is one
//! buffer, and the slab path where every field is a list of buffers.
//!
//! The slab path is not a guess: the test runs the same seeded box through both
//! and compares the fields cell by cell, so a seam that loses a plane, a halo
//! that is never copied or a pass that still binds the first slab shows up.
//!
//! The 256³ and 512³ runs measure and prove the sizes the slab path is for. The
//! 512³ one is opt-in with `OPENEMBER_GPU_BIG_TESTS=1`, because it takes minutes
//! on a software driver.

use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

/// A seeded box: a warm dense ball with a swirl, so every pass has work.
fn seeded(size: u32) -> Volume {
    let cells = (size as usize).pow(3);
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let low = size / 4;
    let high = size * 3 / 4;
    for z in low..high {
        for y in low..high {
            for x in low..high {
                let index = x as usize + size as usize * (y as usize + size as usize * z as usize);
                volume.density[index] = 0.6;
                volume.temperature[index] = 0.5;
                volume.velocity[index] = [0.05, 0.02, 0.06];
            }
        }
    }
    volume
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        cooling: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        ignition_temperature: 1.0e9,
        buoyancy: 0.0,
        vorticity: 0.0,
        confinement: 0.0,
        turbulence: 0.0,
        ..SimParams::default()
    }
}

fn sums(volume: &Volume) -> (f32, f32) {
    let density = volume.density.iter().sum();
    let velocity = volume
        .velocity
        .iter()
        .map(|cell| cell[0] + cell[1] + cell[2])
        .sum();
    (density, velocity)
}

#[test]
fn a_grid_steps_the_same_in_slabs_as_in_one_piece() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let size = 32u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    // The direct path: every field is one buffer, as it was before the slabs.
    let mut direct = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("direct");
    // The slab path: a limit of 64 KB a field cuts 32³ into several slabs.
    let mut cut =
        GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid, 64 * 1024)
            .expect("slabbed");
    assert!(
        cut.field_slabs() > 1,
        "the forced limit must cut the grid, got {} slab(s)",
        cut.field_slabs()
    );
    assert_eq!(direct.field_slabs(), 1, "the direct path stays one slab");

    let mut one = seeded(size);
    let mut many = one.clone();
    for _ in 0..12 {
        direct.step(&mut one, &params()).expect("direct step");
        cut.step(&mut many, &params()).expect("slab step");
    }

    let (direct_density, direct_velocity) = sums(&one);
    let (slab_density, slab_velocity) = sums(&many);
    println!("direct: density {direct_density} velocity {direct_velocity}");
    println!("slabs:  density {slab_density} velocity {slab_velocity}");
    // The same passes in the same order on the same values: the two paths agree
    // to the last bit, not only to a tolerance.
    assert_eq!(
        direct_density, slab_density,
        "the density sums differ: {direct_density} against {slab_density}"
    );
    assert_eq!(
        direct_velocity, slab_velocity,
        "the velocity sums differ: {direct_velocity} against {slab_velocity}"
    );
    // The whole fields, not only their sums: a slab that lost a plane or read a
    // stale halo would still sum near the same total.
    let mut worst = 0.0f32;
    for (one, many) in one.density.iter().zip(&many.density) {
        worst = worst.max((one - many).abs());
    }
    for (one, many) in one.velocity.iter().zip(&many.velocity) {
        for axis in 0..3 {
            worst = worst.max((one[axis] - many[axis]).abs());
        }
    }
    println!("largest cell difference: {worst}");
    assert_eq!(
        worst, 0.0,
        "a cell differs by {worst} between the direct and the slab path"
    );
}

/// The sums the ping-pong solver gave on this box: the fields hold one copy
/// now, and the numbers must not move.
#[test]
fn one_copy_of_the_fields_gives_the_sums_ping_pong_gave() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let size = 32u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut direct = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("direct");
    let mut cut =
        GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid, 64 * 1024)
            .expect("slabbed");
    assert!(cut.field_slabs() > 1, "the forced limit must cut the grid");
    let mut one = seeded(size);
    let mut many = one.clone();
    for _ in 0..12 {
        direct.step(&mut one, &params()).expect("direct step");
        cut.step(&mut many, &params()).expect("slab step");
    }
    let (density, velocity) = sums(&one);
    let (cut_density, cut_velocity) = sums(&many);
    println!("one copy: density {density} velocity {velocity}");
    println!("cut:      density {cut_density} velocity {cut_velocity}");
    // The twelve-step sums the ping-pong solver recorded before 0.9.0, on this
    // same seeded box and these same parameters, updated after the v0.59.0
    // issue #61 pressure fix moved the default flow (were 2384.1301 and
    // -44626.453).
    let (ping_pong_density, ping_pong_velocity) = (2324.0547f32, -10882.079f32);
    assert!(
        (density - ping_pong_density).abs() < 1.0e-2,
        "the density sum moved from {ping_pong_density} to {density}"
    );
    assert!(
        (velocity - ping_pong_velocity).abs() < 1.0e-1,
        "the velocity sum moved from {ping_pong_velocity} to {velocity}"
    );
    assert_eq!(
        cut_density, density,
        "the cut grid sums a different density"
    );
    assert_eq!(
        cut_velocity, velocity,
        "the cut grid sums a different velocity"
    );
}

/// The step time of a grid, printed so a release build can quote it.
fn time_steps(size: u32, steps: u32) -> f32 {
    let gpu = headless().expect("a device");
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    println!(
        "{size}³: {} field slab(s), {} pressure slab(s), {} MB a buffer",
        solver.field_slabs(),
        solver.pressure_slabs(),
        solver.buffer_limit() / (1024 * 1024)
    );
    let params = params();
    // One warm step, so pipeline and buffer setup is not counted.
    solver.step_device(&params).expect("warm step");
    let start = std::time::Instant::now();
    for _ in 0..steps {
        solver.step_device(&params).expect("step");
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / steps as f32;
    println!("{size}³: {ms:.1} ms a step");
    ms
}

#[test]
fn the_256_cubed_step_time_is_measured() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    if headless().is_err() {
        println!("SKIP: no GPU");
        return;
    }
    let ms = time_steps(256, 3);
    assert!(ms > 0.0);
}

#[test]
fn a_512_cubed_grid_steps_without_an_allocation_failure() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    if std::env::var("OPENEMBER_GPU_BIG_TESTS").is_err() {
        println!("SKIP: set OPENEMBER_GPU_BIG_TESTS=1 to run the 512³ grid");
        return;
    }
    if headless().is_err() {
        println!("SKIP: no GPU");
        return;
    }
    let gpu = headless().expect("a device");
    let size = 512u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut solver =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("a 512³ grid builds");
    println!(
        "512³: {} field slab(s), {} pressure slab(s), {} MB a buffer",
        solver.field_slabs(),
        solver.pressure_slabs(),
        solver.buffer_limit() / (1024 * 1024)
    );
    let params = params();
    let start = std::time::Instant::now();
    for step in 0..2 {
        solver.step_device(&params).expect("step");
        println!(
            "512³ step {} took {:.1} s",
            step + 1,
            start.elapsed().as_secs_f32()
        );
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0 / 2.0;
    println!("512³: {ms:.0} ms a step");
}
