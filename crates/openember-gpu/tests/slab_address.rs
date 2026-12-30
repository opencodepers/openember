//! The slab address helper: a cell maps to its slab-local address, or to the
//! halo copy when it sits in the two-cell halo at a seam.
//!
//! The shader carries the same rule in `passes.wgsl` (`slab_address`), and the
//! rule is checked here against the arithmetic the Rust side mirrors. The GPU
//! test steps a small grid and compares the density against the value the
//! unsplit path gave, so a change in the three routed passes shows up.

use openember_core::{Grid, SimParams, Solver, Volume};

/// The address rule the shader uses: slab start `start`, `depth` planes, then
/// two planes of low halo and two of high halo.
fn slab_address(global_z: u32, start: u32, depth: u32, plane: u32, in_plane: u32) -> u32 {
    if global_z >= start && global_z < start + depth {
        return (global_z - start) * plane + in_plane;
    }
    let body = depth * plane;
    if global_z < start {
        return body + (start - 1 - global_z) * plane + in_plane;
    }
    body + plane + (global_z - start - depth) * plane + in_plane
}

#[test]
fn one_slab_is_the_identity() {
    // With no seam the helper returns the flat cell index, so nothing moves.
    let plane = 8;
    for z in 0..8 {
        for in_plane in 0..plane {
            let global = z * plane + in_plane;
            assert_eq!(
                slab_address(z, 0, 8, plane, in_plane),
                global,
                "z {z} must keep its flat address"
            );
        }
    }
}

#[test]
fn a_seam_maps_cells_to_the_slab_and_its_halo() {
    // A slab from z 4 with 4 planes, two halo planes below it.
    let plane = 4;
    assert_eq!(slab_address(4, 4, 4, plane, 1), 1, "first slab plane");
    assert_eq!(slab_address(7, 4, 4, plane, 1), 3 * plane + 1, "last plane");
    // The cell just below the seam is the first halo plane.
    assert_eq!(slab_address(3, 4, 4, plane, 1), 4 * plane + 1, "low halo");
    assert_eq!(slab_address(2, 4, 4, plane, 1), 5 * plane + 1, "low halo 2");
    // The cell just above the slab is the plane after the low halo.
    assert_eq!(
        slab_address(8, 4, 4, plane, 1),
        4 * plane + plane + 1,
        "high halo"
    );
    assert_eq!(
        slab_address(9, 4, 4, plane, 1),
        4 * plane + plane + plane + 1,
        "high halo 2"
    );
}

/// A seeded box, so the run is the same every time.
fn seeded() -> Volume {
    let size = 32u32;
    let cells = (size * size * size) as usize;
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                let inside = (8..24).contains(&x) && (8..24).contains(&y) && (4..20).contains(&z);
                if inside {
                    volume.density[index] = 0.6;
                    volume.temperature[index] = 0.5;
                    volume.velocity[index] = [0.05, 0.02, 0.06];
                }
            }
        }
    }
    volume
}

#[test]
fn the_three_passes_keep_the_density_of_the_unsplit_path() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = openember_gpu::headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let size = 32u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let mut volume = seeded();
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    for _ in 0..12 {
        solver.step(&mut volume, &params).expect("step");
    }
    // The checksum of the run before the slab address helper was introduced,
    // updated after the v0.59.0 issue #61 pressure fix moved the default flow
    // (was 2392.1367).
    let expected = 2333.6265f32;
    let mut sum = 0.0f32;
    for value in &volume.density {
        sum += value;
    }
    println!("density sum after twelve steps: {sum}");
    assert!(
        (sum - expected).abs() < 1.0e-2,
        "the density sum moved from {expected} to {sum}"
    );
}

#[test]
fn the_run_keeps_its_density_and_velocity_sums() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = openember_gpu::headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let size = 32u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let mut volume = seeded();
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    for _ in 0..12 {
        solver.step(&mut volume, &params).expect("step");
    }
    let mut density = 0.0f32;
    for value in &volume.density {
        density += value;
    }
    let mut velocity = 0.0f32;
    for cell in &volume.velocity {
        velocity += cell[0] + cell[1] + cell[2];
    }
    // The sums of the same seeded run before the forces, masks, inject,
    // collider and multigrid transfers read through their slab helper,
    // pinned after the v0.59.0 issue #61 pressure fix (were 2392.1367 and
    // -44307.55).
    println!("seed sums: density {density} velocity {velocity}");
    assert!(
        (density - 2333.6265).abs() < 1.0e-2,
        "the density sum moved to {density}"
    );
    assert!(
        (velocity + 10817.96).abs() < 1.0e-1,
        "the velocity sum moved to {velocity}"
    );
}
