//! The solver options of 0.11.0, one test each.
//!
//! Every option is off by default. The seeded 32³ box gives the sums pinned
//! after the v0.59.0 issue #61 pressure fix (the restricted residual sign/h²
//! and open-top prolongation moves the default flow). Each option then runs on
//! its own, and on a field cut into slabs, and the fields stay finite. The
//! three projection presets each complete.

use openember_core::{Grid, ProjectionPreset, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

/// The density sum of the seeded run at 32³ over twelve steps after the
/// v0.59.0 issue #61 pressure fix (was 2392.1367).
const BASE_DENSITY: f32 = 2333.6265;
/// The velocity sum of the same run after the same fix (was -44307.55).
const BASE_VELOCITY: f32 = -10817.96;

fn grid(size: u32) -> Grid {
    Grid {
        size: [size, size, size],
        cell_size: 0.05,
    }
}

/// The seeded box of `slab_address.rs`: a warm dense block with a drift.
fn seeded(size: u32) -> Volume {
    let cells = (size as usize).pow(3);
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = x as usize + size as usize * (y as usize + size as usize * z as usize);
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

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    }
}

fn sums(volume: &Volume) -> (f32, f32, bool) {
    // Summed in f32, the way the sums were captured.
    let mut density = 0.0f32;
    let mut velocity = 0.0f32;
    let mut finite = true;
    for value in &volume.density {
        finite &= value.is_finite();
        density += *value;
    }
    for value in &volume.temperature {
        finite &= value.is_finite();
    }
    for cell in &volume.velocity {
        for axis in cell {
            finite &= axis.is_finite();
        }
        // Summed the way the captured sums were: three components, then added.
        velocity += cell[0] + cell[1] + cell[2];
    }
    (density, velocity, finite)
}

/// Runs the seeded box for `steps` steps and reports the sums.
fn run(p: SimParams, steps: u32, field_limit: Option<u64>) -> (f32, f32, bool) {
    let gpu = headless().expect("a device");
    let size = 32;
    let mut solver = match field_limit {
        Some(limit) => {
            GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid(size), limit)
        }
        None => GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid(size)),
    }
    .expect("solver");
    let mut volume = seeded(size);
    for _ in 0..steps {
        solver.step(&mut volume, &p).expect("step");
    }
    sums(&volume)
}

fn has_gpu() -> bool {
    openember_gpu::test_support::skip_without_gpu()
}

#[test]
fn every_option_at_its_default_gives_the_sums_of_before() {
    if has_gpu() {
        return;
    }
    let (density, velocity, finite) = run(params(), 12, None);
    println!("defaults: density {density:.4} velocity {velocity:.2}");
    assert!(finite);
    assert!(
        (density - BASE_DENSITY).abs() < 1.0e-2,
        "density sum {density} moved from {BASE_DENSITY}"
    );
    assert!(
        (velocity - BASE_VELOCITY).abs() < 1.0e-1,
        "velocity sum {velocity} moved from {BASE_VELOCITY}"
    );
}

#[test]
fn mac_cormack_off_gives_the_sums_and_on_stays_finite() {
    if has_gpu() {
        return;
    }
    let off = run(params(), 12, None);
    assert!(
        (off.0 - BASE_DENSITY).abs() < 1.0e-2,
        "mac off moved the sum"
    );
    let mut p = params();
    p.mac_cormack = true;
    let on = run(p, 12, None);
    println!("mac on: density {:.4} velocity {:.2}", on.0, on.1);
    assert!(on.2, "mac on left a field non-finite");
    assert!(on.0 > 0.0, "mac on lost the smoke");
    // The correction is a second-order term, so it moves the sum, not wipes it.
    assert!((on.0 - off.0).abs() > 1.0e-3, "mac on did nothing");
}

#[test]
fn mac_cormack_runs_on_a_field_cut_into_slabs() {
    if has_gpu() {
        return;
    }
    let mut p = params();
    p.mac_cormack = true;
    // 64 KB a field cuts 32³ down to a few planes a slab, so every backtrace
    // that lands near a seam reads the halo.
    let cut = run(p, 12, Some(64 * 1024));
    println!(
        "mac on a cut field: density {:.4} velocity {:.2}",
        cut.0, cut.1
    );
    assert!(cut.2, "mac on a cut field left a field non-finite");
    assert!(cut.0 > 0.0, "mac on a cut field lost the smoke");
}

#[test]
fn sub_grid_turbulence_off_gives_the_sums_and_on_stays_finite() {
    if has_gpu() {
        return;
    }
    let off = run(params(), 12, None);
    assert!(
        (off.0 - BASE_DENSITY).abs() < 1.0e-2,
        "the sub-grid default moved the sum"
    );
    let mut p = params();
    p.subgrid_strength = 0.6;
    p.subgrid_scale = 6.0;
    let on = run(p, 12, None);
    println!("sub-grid on: density {:.4} velocity {:.2}", on.0, on.1);
    assert!(on.2, "the sub-grid term left a field non-finite");
    assert!(on.0 > 0.0, "the sub-grid run lost the smoke");
}

#[test]
fn each_projection_preset_completes_and_stays_finite() {
    if has_gpu() {
        return;
    }
    for preset in ProjectionPreset::ALL {
        let mut p = params();
        preset.apply(&mut p);
        let (density, velocity, finite) = run(p, 8, None);
        println!(
            "{} ({}): density {density:.4} velocity {velocity:.2}",
            preset.label(),
            preset.summary()
        );
        assert!(finite, "{} left a field non-finite", preset.label());
        assert!(density > 0.0, "{} lost the smoke", preset.label());
        // The projection keeps the flow divergence free, so a preset that
        // breaks the solve shows as a runaway velocity sum.
        assert!(
            velocity.abs() < 1.0e6,
            "{} blew the velocity up: {velocity}",
            preset.label()
        );
    }
    // The three presets are three different solves, so they cannot give the
    // same numbers.
    let mut sums_of = Vec::new();
    for preset in ProjectionPreset::ALL {
        let mut p = params();
        preset.apply(&mut p);
        sums_of.push(run(p, 8, None).0);
    }
    assert!(
        sums_of[0] != sums_of[1] || sums_of[1] != sums_of[2],
        "the presets did not change the solve: {sums_of:?}"
    );
}

/// One 256³ step per projection preset, timed alone. Opt-in, because three
/// 256³ solvers take minutes on a software driver.
#[test]
fn the_256_cubed_step_time_of_each_preset_is_measured() {
    if has_gpu() {
        return;
    }
    if std::env::var("OPENEMBER_GPU_BIG_TESTS").is_err() {
        println!("SKIP: set OPENEMBER_GPU_BIG_TESTS=1 to time 256³");
        return;
    }
    let gpu = headless().expect("a device");
    for preset in ProjectionPreset::ALL {
        let grid = Grid {
            size: [256; 3],
            cell_size: 0.05,
        };
        let mut solver =
            GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
        let mut p = params();
        preset.apply(&mut p);
        p.substeps = 1;
        p.adaptive_substeps = false;
        // One warm step, so the buffer and pipeline setup is not counted.
        solver.step_device(&p).expect("warm step");
        let start = std::time::Instant::now();
        solver.step_device(&p).expect("step");
        let ms = start.elapsed().as_secs_f32() * 1000.0;
        println!(
            "256³ {} ({}): {ms:.1} ms a step",
            preset.label(),
            preset.summary()
        );
        assert!(ms > 0.0);
    }
}
