//! v0.64.0 item 4: anisotropic restriction factor for thin grids.
//!
//! Issue #61 multiplied every restricted residual by h^2 = 4 on all axes.
//! That is right for standard 2:1 cubic levels, but on thin shaped grids an
//! axis that does not coarsen must keep factor 1. The restriction now weights
//! each axis separately, so the long axes can coarsen again without the
//! residual growing. Standard cubic grids keep their golden hashes.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn seeded(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    for z in 0..nz as usize {
        for y in 0..ny as usize {
            for x in 0..nx as usize {
                let i = x + nx as usize * (y + ny as usize * z);
                let fx = x as f32 / nx.max(1) as f32;
                let fy = y as f32 / ny.max(1) as f32;
                let fz = z as f32 / nz.max(1) as f32;
                volume.density[i] = 0.2 + 0.8 * fx;
                volume.temperature[i] = 0.5 + fy;
                volume.velocity[i] = [0.4 + 0.2 * fx, 0.1 * fy, -0.3 * fz];
            }
        }
    }
    volume
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    }
}

fn residual_after(grid: Grid, cycles: u32) -> f32 {
    let mut solver = CpuSolver::with_threads(grid, 2).expect("solver builds");
    solver.set_pressure_convergence(1.0e-12, cycles);
    let mut volume = seeded(grid);
    solver.step(&mut volume, &params()).expect("step");
    assert!(
        volume
            .velocity
            .iter()
            .all(|v| v.iter().all(|c| c.is_finite())),
        "velocity is not finite on {:?}",
        grid.size
    );
    solver.pressure_residual()
}

#[test]
fn thin_grids_strictly_lower_the_residual_with_more_cycles() {
    let grids = [
        Grid {
            size: [32, 1, 1],
            cell_size: 0.05,
        },
        Grid {
            size: [128, 8, 128],
            cell_size: 0.02,
        },
        Grid {
            size: [256, 16, 16],
            cell_size: 0.02,
        },
    ];
    for grid in grids {
        let one = residual_after(grid, 1);
        let eight = residual_after(grid, 8);
        println!(
            "V064_THIN grid={}x{}x{} one={one:.6e} eight={eight:.6e}",
            grid.size[0], grid.size[1], grid.size[2]
        );
        assert!(
            one.is_finite() && eight.is_finite(),
            "residual is not finite on {:?}: {one:e}, {eight:e}",
            grid.size
        );
        assert!(
            eight < one,
            "thin grid {:?} did not lower its residual: {one:e} -> {eight:e}",
            grid.size
        );
    }
}

fn cubic_seed(volume: &mut Volume, g: Grid) {
    let n = g.size[0] as usize;
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let i = x + n * (y + n * z);
                let dx = x as f32 - n as f32 * 0.5;
                let dy = y as f32 - n as f32 * 0.25;
                let dz = z as f32 - n as f32 * 0.5;
                let r2 = dx * dx + dy * dy + dz * dz;
                let falloff = (1.0 - r2 / ((n as f32 * 0.22).powi(2))).max(0.0);
                if falloff > 0.0 {
                    volume.density[i] = falloff;
                    volume.temperature[i] = 2.6 * falloff;
                    volume.velocity[i] = [0.6 * falloff, 1.8 * falloff, -0.4 * falloff];
                }
            }
        }
    }
}

fn hash_volume(volume: &Volume) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut feed = |value: u32| {
        for byte in value.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for value in &volume.density {
        feed(value.to_bits());
    }
    for value in &volume.temperature {
        feed(value.to_bits());
    }
    for value in &volume.velocity {
        for axis in value {
            feed(axis.to_bits());
        }
    }
    hash
}

#[test]
fn standard_cubic_default_hash_stays_bit_identical() {
    // Same grid, seed, tuning and step count as
    // solver_tuning::solver_golden_hashes_hold_for_default_and_the_new_schemes.
    let g = Grid {
        size: [16; 3],
        cell_size: 2.16 / 16.0,
    };
    let p = SimParams {
        substeps: 2,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        turbulence_seed: 0x51ed_270b,
        ..SimParams::default()
    };
    let cells = g.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    cubic_seed(&mut volume, g);
    let mut solver = CpuSolver::with_threads(g, 2).expect("solver builds");
    for _ in 0..8 {
        solver.step(&mut volume, &p).expect("step");
    }
    let hash = hash_volume(&volume);
    println!("V064_CUBIC_HASH {hash:#018x}");
    assert_eq!(
        hash, 0x6847_f2ec_fced_4c1b,
        "standard cubic golden hash changed: {hash:#018x}"
    );
}
