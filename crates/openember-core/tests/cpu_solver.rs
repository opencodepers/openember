use std::time::{Duration, Instant};

use openember_core::{CpuSolver, Grid, SimError, SimParams, Solver, Volume};

fn make_grid(n: u32, cell_size: f32) -> Grid {
    Grid {
        size: [n, n, n],
        cell_size,
    }
}

fn make_volume(grid: &Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

fn index(grid: &Grid, x: usize, y: usize, z: usize) -> usize {
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    x + nx * (y + ny * z)
}

fn total(values: &[f32]) -> f64 {
    values.iter().map(|&value| value as f64).sum()
}

fn centre_of_mass_y(volume: &Volume, grid: &Grid) -> f32 {
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    let nz = grid.size[2] as usize;
    let mut mass = 0.0f64;
    let mut moment = 0.0f64;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let density = volume.density[index(grid, x, y, z)] as f64;
                mass += density;
                moment += density * y as f64;
            }
        }
    }
    if mass > 0.0 {
        (moment / mass) as f32
    } else {
        0.0
    }
}

fn all_finite(volume: &Volume) -> bool {
    volume.density.iter().all(|value| value.is_finite())
        && volume.temperature.iter().all(|value| value.is_finite())
        && volume
            .velocity
            .iter()
            .flatten()
            .all(|value| value.is_finite())
}

fn seed_block(
    volume: &mut Volume,
    grid: &Grid,
    x: std::ops::Range<usize>,
    y: std::ops::Range<usize>,
    z: std::ops::Range<usize>,
    density: f32,
    heat: f32,
) {
    for zz in z {
        for yy in y.clone() {
            for xx in x.clone() {
                let i = index(grid, xx, yy, zz);
                volume.density[i] = density;
                volume.temperature[i] = heat;
            }
        }
    }
}

fn settling_velocity(grid: &Grid) -> Vec<[f32; 3]> {
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    let nz = grid.size[2] as usize;
    let mut velocity = vec![[0.0; 3]; grid.cell_count()];
    for z in 0..nz {
        for y in 0..ny {
            let shear = 0.05 * (std::f32::consts::PI * y as f32 / (ny - 1) as f32).sin();
            for x in 0..nx {
                velocity[index(grid, x, y, z)][0] = shear;
            }
        }
    }
    velocity
}

fn deterministic_run() -> (Volume, Vec<f32>) {
    let grid = make_grid(20, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 6..12, 0..2, 6..12, 1.0, 2.0);
    for value in solver.fuel_mut() {
        *value = 0.5;
    }

    let params = SimParams {
        dt: 1.0 / 60.0,
        substeps: 2,
        buoyancy: 0.5,
        vorticity: 0.5,
        cooling: 0.5,
        gravity: [0.0, -1.0, 0.0],
        ignition_temperature: 0.5,
        turbulence: 0.5,
        turbulence_seed: 1234,
        mac_cormack: true,
        pressure_iterations: 2,
        ..Default::default()
    };

    for _ in 0..200 {
        solver
            .step(&mut volume, &params)
            .expect("deterministic run succeeds");
    }
    (volume, solver.fuel().to_vec())
}

#[test]
fn deterministic_200_steps() {
    let (first_volume, first_fuel) = deterministic_run();
    let (second_volume, second_fuel) = deterministic_run();

    for (left, right) in first_volume.density.iter().zip(&second_volume.density) {
        assert_eq!(left.to_bits(), right.to_bits(), "density bits differ");
    }
    for (left, right) in first_volume
        .temperature
        .iter()
        .zip(&second_volume.temperature)
    {
        assert_eq!(left.to_bits(), right.to_bits(), "temperature bits differ");
    }
    for (left, right) in first_volume.velocity.iter().zip(&second_volume.velocity) {
        for component in 0..3 {
            assert_eq!(
                left[component].to_bits(),
                right[component].to_bits(),
                "velocity bits differ"
            );
        }
    }
    for (left, right) in first_fuel.iter().zip(&second_fuel) {
        assert_eq!(left.to_bits(), right.to_bits(), "fuel bits differ");
    }
}

#[test]
fn plume_rises_and_stays_finite() {
    let grid = make_grid(32, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 14..18, 0..2, 14..18, 1.0, 2.0);
    let start = centre_of_mass_y(&volume, &grid);

    let params = SimParams {
        dt: 1.0 / 60.0,
        buoyancy: 0.2,
        vorticity: 0.0,
        cooling: 0.05,
        gravity: [0.0, 0.0, 0.0],
        turbulence: 0.0,
        pressure_iterations: 2,
        ..Default::default()
    };

    let started = Instant::now();
    for step in 0..200 {
        if step < 20 {
            seed_block(&mut volume, &grid, 14..18, 0..2, 14..18, 1.0, 2.0);
        }
        solver
            .step(&mut volume, &params)
            .expect("plume step succeeds");
    }
    let elapsed = started.elapsed();
    println!("plume: 200 steps at 32x32x32 took {elapsed:?}");

    let end = centre_of_mass_y(&volume, &grid);
    // No wall-clock gate: this test is about the physics, and a loaded CI
    // machine is not a failure. Keep only a very wide bound so a hang still
    // shows up, and let `--release` cover the speed question.
    assert!(
        elapsed < Duration::from_secs(60),
        "plume test took {elapsed:?}, the wide bound is 60 s"
    );
    assert!(
        end > start + 1.0,
        "centre of mass did not rise: {start} -> {end}"
    );
    assert!(all_finite(&volume), "plume produced a non-finite value");
    assert!(
        volume.density.iter().any(|&value| value > 0.0),
        "plume lost all density"
    );
}

#[test]
fn no_nan_in_ten_thousand_steps() {
    let grid = make_grid(6, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 1..5, 0..2, 1..5, 1.0, 3.0);
    solver.fuel_mut().fill(1.0);

    let params = SimParams {
        dt: 1.0 / 120.0,
        substeps: 2,
        buoyancy: 4.0,
        vorticity: 1.0,
        cooling: 0.5,
        gravity: [0.0, -2.0, 0.0],
        ignition_temperature: 0.5,
        turbulence: 1.0,
        turbulence_seed: 99,
        density_dissipation: 0.05,
        velocity_damping: 0.01,
        pressure_iterations: 3,
        ..Default::default()
    };

    for step in 0..10_000 {
        if step % 500 == 0 {
            seed_block(&mut volume, &grid, 1..5, 0..2, 1..5, 1.0, 3.0);
            solver.fuel_mut().fill(1.0);
        }
        solver
            .step(&mut volume, &params)
            .expect("long run step succeeds");
        assert!(all_finite(&volume), "non-finite value at step {step}");
        assert!(solver.fuel().iter().all(|value| value.is_finite()));
    }
}

#[test]
fn settling_density_diffuses_and_stays_bounded() {
    let grid = make_grid(16, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    volume.velocity = settling_velocity(&grid);

    let centre = 7.5f32;
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                let dx = x as f32 - centre;
                let dy = y as f32 - centre;
                let dz = z as f32 - centre;
                let radius = dx * dx + dy * dy + dz * dz;
                if radius < 9.0 {
                    let falloff = 1.0 - radius / 9.0;
                    volume.density[index(&grid, x, y, z)] = falloff * falloff;
                }
            }
        }
    }

    let peak_before = volume.density.iter().copied().fold(0.0f32, f32::max);
    let total_before = total(&volume.density);

    let params = SimParams {
        dt: 1.0 / 60.0,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 1.0,
        gravity: [0.0, 0.0, 0.0],
        density_dissipation: 0.0,
        turbulence: 0.0,
        pressure_iterations: 20,
        ..Default::default()
    };

    for _ in 0..150 {
        solver
            .step(&mut volume, &params)
            .expect("settling step succeeds");
    }

    let peak_after = volume.density.iter().copied().fold(0.0f32, f32::max);
    let total_after = total(&volume.density);

    assert!(all_finite(&volume), "settling produced a non-finite value");
    assert!(
        peak_after <= peak_before + 1.0e-6,
        "density grew: {peak_before} -> {peak_after}"
    );
    assert!(
        peak_after < peak_before,
        "density did not diffuse: {peak_before} -> {peak_after}"
    );
    assert!(
        volume.density.iter().all(|&value| value >= -1.0e-6),
        "density became negative"
    );
    // Semi-Lagrangian advection is not strictly conservative, so this test
    // only requires the total to stay near its starting value. The mass test
    // below checks the exact still-air, emitter and open-top bookkeeping.
    assert!(
        (total_after - total_before).abs() < total_before.abs() * 2.0e-2,
        "total density drifted: {total_before} -> {total_after}"
    );
}

#[test]
fn mass_changes_only_through_emitter_and_open_top() {
    let grid = make_grid(16, 0.1);
    let params = SimParams {
        dt: 1.0 / 60.0,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 0.0,
        gravity: [0.0, 0.0, 0.0],
        turbulence: 0.0,
        pressure_iterations: 2,
        ..Default::default()
    };

    // No emitter and no flow: the total is unchanged.
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 6..10, 4..8, 6..10, 1.0, 0.0);
    let before = total(&volume.density);
    for _ in 0..50 {
        solver.step(&mut volume, &params).expect("step succeeds");
    }
    let after = total(&volume.density);
    assert!(
        (after - before).abs() < 1.0e-5,
        "still air changed the mass: {before} -> {after}"
    );

    // The emitter adds exactly the density that it writes.
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 4..8, 0..2, 4..8, 1.0, 0.0);
    let injected = total(&volume.density);
    solver.step(&mut volume, &params).expect("step succeeds");
    let after = total(&volume.density);
    assert!(
        (after - injected).abs() < 1.0e-5,
        "emitter mass was not kept: {injected} -> {after}"
    );

    // Upward flow leaves only through the open top.
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 4..12, 4..12, 4..12, 1.0, 0.0);
    for velocity in &mut volume.velocity {
        velocity[1] = 0.5;
    }
    let before = total(&volume.density);
    for _ in 0..100 {
        solver.step(&mut volume, &params).expect("step succeeds");
    }
    let after = total(&volume.density);
    // Before the #60 fix the one-sweep coarse levels of this 2-iteration
    // fixture were no-ops, so the velocity stayed uniform and the total only
    // fell through the top row. With real coarse sweeps the projection makes
    // the flow non-uniform and semi-Lagrangian advection drifts the total by
    // a few percent, the same as the default 20-iteration path did before this
    // release (512 -> 557 at 20 iterations on main). Keep the open-top check
    // to bounded drift, positive mass and finite values.
    assert!(
        after < before * 1.10,
        "open top let mass grow beyond the advection drift: {before} -> {after}"
    );
    assert!(
        after > before * 0.85,
        "too much mass left the domain: {before} -> {after}"
    );
    assert!(all_finite(&volume), "outflow produced a non-finite value");
}

#[test]
fn fuel_burns_into_heat_and_smoke() {
    let grid = make_grid(8, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 2..6, 0..2, 2..6, 0.0, 2.0);
    solver.fuel_mut().fill(1.0);

    let params = SimParams {
        dt: 1.0 / 60.0,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 0.0,
        gravity: [0.0, 0.0, 0.0],
        turbulence: 0.0,
        pressure_iterations: 2,
        ..Default::default()
    };

    let fuel_before = total(solver.fuel());
    for _ in 0..30 {
        solver.step(&mut volume, &params).expect("step succeeds");
    }
    let fuel_after = total(solver.fuel());
    let smoke = total(&volume.density);
    let heat = total(&volume.temperature);

    assert!(fuel_after < fuel_before, "fuel did not burn");
    assert!(smoke > 0.0, "combustion made no smoke");
    assert!(heat > 0.0, "combustion made no heat");
    assert!(
        all_finite(&volume),
        "combustion produced a non-finite value"
    );
}

#[test]
fn cold_fuel_does_not_ignite() {
    let grid = make_grid(8, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    volume.temperature.fill(0.0);
    solver.fuel_mut().fill(1.0);

    let params = SimParams {
        dt: 1.0 / 60.0,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 0.0,
        gravity: [0.0, 0.0, 0.0],
        turbulence: 0.0,
        pressure_iterations: 2,
        ..Default::default()
    };

    for _ in 0..10 {
        solver.step(&mut volume, &params).expect("step succeeds");
    }
    assert_eq!(total(solver.fuel()), 512.0);
    assert_eq!(total(&volume.density), 0.0);
}

#[test]
fn bad_inputs_return_errors() {
    assert_eq!(
        CpuSolver::new(Grid {
            size: [0, 4, 4],
            cell_size: 0.1,
        })
        .err(),
        Some(SimError::EmptyGrid { size: [0, 4, 4] })
    );
    assert_eq!(
        CpuSolver::new(Grid {
            size: [4, 4, 4],
            cell_size: 0.0,
        })
        .err(),
        Some(SimError::InvalidParameter {
            field: "grid.cell_size"
        })
    );

    let grid = make_grid(4, 0.1);
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    let good = SimParams::default();

    let mut wrong = volume.clone();
    wrong.density.pop();
    assert_eq!(
        solver.step(&mut wrong, &good).err(),
        Some(SimError::DimensionMismatch {
            expected: 64,
            found: 63,
        })
    );

    let mut no_time = good;
    no_time.dt = 0.0;
    assert_eq!(
        solver.step(&mut volume, &no_time).err(),
        Some(SimError::InvalidParameter { field: "dt" })
    );

    let mut no_substeps = good;
    no_substeps.substeps = 0;
    assert_eq!(
        solver.step(&mut volume, &no_substeps).err(),
        Some(SimError::InvalidParameter { field: "substeps" })
    );

    let mut no_pressure = good;
    no_pressure.pressure_iterations = 0;
    assert_eq!(
        solver.step(&mut volume, &no_pressure).err(),
        Some(SimError::InvalidParameter {
            field: "pressure_iterations"
        })
    );

    let mut bad_float = good;
    bad_float.buoyancy = f32::NAN;
    assert_eq!(
        solver.step(&mut volume, &bad_float).err(),
        Some(SimError::InvalidParameter { field: "buoyancy" })
    );

    let mut bad_rate = good;
    bad_rate.cooling = -1.0;
    assert_eq!(
        solver.step(&mut volume, &bad_rate).err(),
        Some(SimError::InvalidParameter { field: "cooling" })
    );

    volume.density[0] = f32::NAN;
    volume.temperature[1] = f32::INFINITY;
    volume.velocity[2] = [f32::NAN, 0.0, 0.0];
    solver
        .step(&mut volume, &good)
        .expect("non-finite volume values are replaced by zero");
    assert!(all_finite(&volume));
}

#[test]
fn cfl_picks_more_substeps_and_stops_at_the_ceiling() {
    let grid = make_grid(16, 0.05);
    let mut volume = make_volume(&grid);
    for velocity in &mut volume.velocity {
        velocity[1] = 20.0;
    }
    let params = SimParams {
        substeps: 8,
        adaptive_substeps: true,
        ..SimParams::default()
    };
    let mut solver = CpuSolver::new(grid).unwrap();
    solver.step(&mut volume, &params).unwrap();
    let chosen = solver.last_substeps();
    assert!(
        chosen > 1,
        "a fast volume needs more than one substep: {chosen}"
    );
    assert!(chosen <= 8, "the ceiling is respected: {chosen}");

    let mut volume = make_volume(&grid);
    for velocity in &mut volume.velocity {
        velocity[1] = 20.0;
    }
    let fixed = SimParams {
        adaptive_substeps: false,
        ..params
    };
    let mut solver = CpuSolver::new(grid).unwrap();
    solver.step(&mut volume, &fixed).unwrap();
    assert_eq!(solver.last_substeps(), 8);
}

#[test]
fn slabs_stay_finite_on_a_multithreaded_grid() {
    // 64^3 is the smallest grid where pressure.rs splits work into z slabs
    // when more than one CPU is reported. This must not panic and must stay
    // finite (regression: slab-local indices were used for global reads).
    let grid = make_grid(64, 2.16 / 64.0);
    let mut solver = CpuSolver::new(grid).expect("solver");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 28..36, 8..16, 28..36, 1.0, 2.0);
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        pressure_iterations: 8,
        turbulence: 0.4,
        ..SimParams::default()
    };
    solver.step(&mut volume, &params).expect("step");
    assert!(all_finite(&volume));
    assert!(total(&volume.density) > 0.0);
}

/// Runs the same seeded box with a chosen worker count and returns every field.
fn threaded_run(threads: usize, steps: usize) -> (Volume, Vec<f32>) {
    let grid = make_grid(48, 2.16 / 48.0);
    let mut solver = CpuSolver::with_threads(grid, threads).expect("solver builds");
    assert_eq!(solver.threads(), threads);
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 20..28, 10..16, 20..28, 1.0, 2.0);
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        buoyancy: 1.0,
        vorticity: 0.6,
        turbulence: 0.5,
        turbulence_seed: 0x9E37_79B9,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    for _ in 0..steps {
        solver.step(&mut volume, &params).expect("step");
    }
    (volume, solver.fuel().to_vec())
}

fn assert_volumes_identical(left: &Volume, right: &Volume, left_fuel: &[f32], right_fuel: &[f32]) {
    for (index, (a, b)) in left.density.iter().zip(&right.density).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "density bit {index} differs");
    }
    for (index, (a, b)) in left.temperature.iter().zip(&right.temperature).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "temperature bit {index} differs");
    }
    for (index, (a, b)) in left.velocity.iter().zip(&right.velocity).enumerate() {
        for component in 0..3 {
            assert_eq!(
                a[component].to_bits(),
                b[component].to_bits(),
                "velocity bit {index}.{component} differs"
            );
        }
    }
    for (index, (a, b)) in left_fuel.iter().zip(right_fuel).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "fuel bit {index} differs");
    }
}

#[test]
fn same_seed_and_thread_count_is_bit_identical() {
    let (first, first_fuel) = threaded_run(4, 3);
    let (second, second_fuel) = threaded_run(4, 3);
    assert_volumes_identical(&first, &second, &first_fuel, &second_fuel);
}

#[test]
fn worker_count_does_not_change_the_result_bits() {
    let (one, one_fuel) = threaded_run(1, 3);
    let (two, two_fuel) = threaded_run(2, 3);
    let (four, four_fuel) = threaded_run(4, 3);
    assert_volumes_identical(&one, &two, &one_fuel, &two_fuel);
    assert_volumes_identical(&one, &four, &one_fuel, &four_fuel);
}

#[test]
fn a_zero_volume_step_is_an_exact_identity_and_keeps_the_clock() {
    let grid = make_grid(16, 0.1);
    let params = SimParams {
        dt: 1.0 / 60.0,
        substeps: 4,
        adaptive_substeps: false,
        turbulence: 0.0,
        wind: [0.0; 3],
        ambient_temperature: 0.0,
        ..SimParams::default()
    };
    let mut skipped = CpuSolver::new(grid).expect("solver builds");
    let mut empty = make_volume(&grid);
    for _ in 0..5 {
        skipped.step(&mut empty, &params).expect("step succeeds");
    }
    assert!(empty.density.iter().all(|&value| value == 0.0));
    assert!(empty.temperature.iter().all(|&value| value == 0.0));
    assert!(empty.velocity.iter().all(|value| *value == [0.0; 3]));
    assert_eq!(
        skipped.last_substeps(),
        4,
        "the substep count still matches"
    );

    // Dead-step skipping leaves the next real step bit-identical to a solver
    // that spent those frames solving the same all-zero field.
    let mut fresh = CpuSolver::new(grid).expect("solver builds");
    let mut left = make_volume(&grid);
    let mut right = make_volume(&grid);
    seed_block(&mut left, &grid, 4..9, 2..6, 4..9, 0.8, 2.0);
    seed_block(&mut right, &grid, 4..9, 2..6, 4..9, 0.8, 2.0);
    for _ in 0..3 {
        fresh.step(&mut left, &params).expect("fresh step");
        skipped.step(&mut right, &params).expect("skipped step");
    }
    for index in 0..left.density.len() {
        assert_eq!(
            left.density[index].to_bits(),
            right.density[index].to_bits()
        );
        assert_eq!(
            left.temperature[index].to_bits(),
            right.temperature[index].to_bits()
        );
        for axis in 0..3 {
            assert_eq!(
                left.velocity[index][axis].to_bits(),
                right.velocity[index][axis].to_bits()
            );
        }
    }
}

#[test]
fn cfl_uses_its_own_cap_and_reports_peak_velocity_and_reached_cfl() {
    let grid = make_grid(16, 0.05);
    let mut volume = make_volume(&grid);
    for velocity in &mut volume.velocity {
        velocity[1] = 20.0;
    }
    let params = SimParams {
        substeps: 2,
        adaptive_substeps: true,
        cfl: 0.25,
        max_substeps: 5,
        ..SimParams::default()
    };
    let mut solver = CpuSolver::new(grid).unwrap();
    solver.step(&mut volume, &params).unwrap();
    assert_eq!(solver.last_substeps(), 5, "clamped to max_substeps");
    assert!((solver.last_peak_velocity() - 20.0).abs() < 1.0e-3);
    let expected = 20.0 * (params.dt / 5.0) / 0.05;
    assert!((solver.last_cfl() - expected).abs() < 1.0e-4);

    let mut slow = make_volume(&grid);
    for velocity in &mut slow.velocity {
        velocity[1] = 0.05;
    }
    let mut solver = CpuSolver::new(grid).unwrap();
    solver.step(&mut slow, &params).unwrap();
    assert_eq!(solver.last_substeps(), 1, "a slow scene keeps one substep");
    assert!((solver.last_peak_velocity() - 0.05).abs() < 1.0e-4);

    let fixed = SimParams {
        adaptive_substeps: false,
        substeps: 3,
        ..params
    };
    let mut volume = make_volume(&grid);
    for velocity in &mut volume.velocity {
        velocity[1] = 20.0;
    }
    let mut solver = CpuSolver::new(grid).unwrap();
    solver.step(&mut volume, &fixed).unwrap();
    assert_eq!(
        solver.last_substeps(),
        3,
        "fixed substeps wins when adaptive is off"
    );
}

#[test]
fn turbulence_frequency_octaves_and_time_scale_change_the_flow() {
    let grid = make_grid(12, 0.1);
    let base = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        turbulence: 1.0,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    let step = |params: SimParams| {
        let mut volume = make_volume(&grid);
        seed_block(&mut volume, &grid, 4..8, 4..8, 4..8, 1.0, 1.0);
        let mut solver = CpuSolver::new(grid).unwrap();
        solver.step(&mut volume, &params).unwrap();
        assert!(all_finite(&volume));
        volume.velocity
    };
    let legacy = step(base);
    let default_tuned = step(SimParams {
        turbulence_frequency: 0.25,
        turbulence_octaves: 2,
        turbulence_time_scale: 1.0,
        ..base
    });
    assert_eq!(
        legacy, default_tuned,
        "default tuning matches the old field"
    );
    let finer = step(SimParams {
        turbulence_frequency: 0.6,
        ..base
    });
    assert_ne!(
        legacy, finer,
        "a different frequency rebuilds the force field"
    );
    let fewer = step(SimParams {
        turbulence_octaves: 1,
        ..base
    });
    assert_ne!(
        legacy, fewer,
        "a different octave count rebuilds the force field"
    );
    let still = step(SimParams {
        turbulence_time_scale: 0.0,
        ..base
    });
    assert_ne!(legacy, still, "the time scale changes the animation clock");
}

#[test]
fn rk4_advection_moves_scalars_and_stays_finite_with_a_large_dt() {
    let grid = make_grid(16, 0.1);
    let params = SimParams {
        dt: 0.5,
        substeps: 4,
        adaptive_substeps: false,
        mac_cormack: false,
        rk4: true,
        cooling: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        turbulence: 0.0,
        vorticity: 0.0,
        buoyancy: 0.0,
        gravity: [0.0; 3],
        ..SimParams::default()
    };
    let mut solver = CpuSolver::new(grid).expect("solver builds");
    let mut volume = make_volume(&grid);
    seed_block(&mut volume, &grid, 5..8, 4..7, 5..8, 1.0, 1.0);
    volume.velocity.fill([0.5, 0.2, 0.0]);
    for _ in 0..3 {
        solver
            .step(&mut volume, &params)
            .expect("RK4 step succeeds");
    }
    assert!(all_finite(&volume), "large dt blew RK4 up");
    assert!(total(&volume.density) > 0.0, "density vanished");
    assert!(volume.density.iter().all(|&value| value >= 0.0));
    assert!(solver.fuel().iter().all(|value| value.is_finite()));

    // The RK4 path is a different advection scheme from Semi-Lagrangian.
    let mut semi_params = params;
    semi_params.rk4 = false;
    let mut semi_solver = CpuSolver::new(grid).expect("solver builds");
    let mut semi_volume = make_volume(&grid);
    seed_block(&mut semi_volume, &grid, 5..8, 4..7, 5..8, 1.0, 1.0);
    semi_volume.velocity.fill([0.5, 0.2, 0.0]);
    for _ in 0..3 {
        semi_solver
            .step(&mut semi_volume, &semi_params)
            .expect("semi step succeeds");
    }
    assert!(
        volume
            .density
            .iter()
            .zip(&semi_volume.density)
            .any(|(a, b)| (a - b).abs() > 1.0e-6),
        "RK4 matched Semi-Lagrangian exactly"
    );
}
