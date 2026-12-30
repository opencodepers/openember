//! v0.45 solver tuning: projection presets, pressure in the middle, bounded
//! MacCormack and seeded sub-grid curl noise. Every control is deterministic
//! and the default path keeps the old solver numbers.

use openember_core::{CpuSolver, Grid, ProjectionPreset, SimParams, Solver, Volume};

fn grid(side: u32) -> Grid {
    Grid {
        size: [side; 3],
        cell_size: 2.16 / side as f32,
    }
}

fn seed(volume: &mut Volume, g: Grid) {
    let n = g.size[0] as usize;
    let cells = g.cell_count();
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
    assert!(cells > 0);
}

fn volume(g: Grid) -> Volume {
    let cells = g.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    seed(&mut volume, g);
    volume
}

fn run(g: Grid, params: &SimParams, steps: u32) -> Volume {
    let mut solver = CpuSolver::with_threads(g, 2).expect("solver builds");
    let mut volume = volume(g);
    for _ in 0..steps {
        solver.step(&mut volume, params).expect("step");
    }
    volume
}

/// FNV-1a 64 over the field bits, so the hash is the same on every platform.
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

fn tuning(mac: bool, subgrid_strength: f32, octaves: u32, preset: ProjectionPreset) -> SimParams {
    let mut params = SimParams {
        substeps: 2,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        turbulence_seed: 0x51ed_270b,
        mac_cormack: mac,
        subgrid_strength,
        subgrid_scale: 3.0,
        subgrid_octaves: octaves,
        ..SimParams::default()
    };
    preset.apply(&mut params);
    params
}

fn finite(volume: &Volume) -> bool {
    volume.density.iter().all(|v| v.is_finite())
        && volume.temperature.iter().all(|v| v.is_finite())
        && volume.velocity.iter().flatten().all(|v| v.is_finite())
}

#[test]
fn the_presets_have_real_counts_and_their_own_depth() {
    assert_eq!(ProjectionPreset::Draft.label(), "Fast");
    assert_eq!(ProjectionPreset::Normal.label(), "Balanced");
    assert_eq!(ProjectionPreset::High.label(), "Quality");
    assert_eq!(ProjectionPreset::High.key(), "quality");
    assert_eq!(
        ProjectionPreset::parse("quality"),
        Some(ProjectionPreset::High)
    );
    assert_eq!(
        ProjectionPreset::parse("accurate"),
        Some(ProjectionPreset::High)
    );
    assert_eq!(ProjectionPreset::Draft.sweeps(), 1);
    assert_eq!(ProjectionPreset::Normal.sweeps(), 2);
    assert_eq!(ProjectionPreset::High.sweeps(), 4);
    assert!(ProjectionPreset::Draft.iterations() < ProjectionPreset::Normal.iterations());
    assert!(ProjectionPreset::Normal.iterations() < ProjectionPreset::High.iterations());
}

#[test]
fn the_presets_produce_different_pressure_solves_and_more_depth_is_smoother() {
    let g = grid(16);
    let mut results = Vec::new();
    for preset in ProjectionPreset::ALL {
        let params = tuning(false, 0.0, 1, preset);
        let after = run(g, &params, 4);
        assert!(finite(&after));
        results.push((preset, hash_volume(&after)));
    }
    let hashes: Vec<u64> = results.iter().map(|(_, hash)| *hash).collect();
    assert_ne!(hashes[0], hashes[1], "Fast and Balanced must differ");
    assert_ne!(hashes[1], hashes[2], "Balanced and Quality must differ");

    // More sweeps lower the divergence left by the projection on the same
    // seeded step. The capped pressure keeps this true without a tolerance.
    let divergence = |volume: &Volume| -> f32 {
        let n = g.size[0] as usize;
        let mut peak = 0.0f32;
        for z in 1..n - 1 {
            for y in 1..n - 1 {
                for x in 1..n - 1 {
                    let i = x + n * (y + n * z);
                    let dv = (volume.velocity[i + 1][0] - volume.velocity[i - 1][0])
                        + (volume.velocity[i + n][1] - volume.velocity[i - n][1])
                        + (volume.velocity[i + n * n][2] - volume.velocity[i - n * n][2]);
                    peak = peak.max(dv.abs());
                }
            }
        }
        peak
    };
    let fast = divergence(&run(g, &tuning(false, 0.0, 1, ProjectionPreset::Draft), 1));
    let quality = divergence(&run(g, &tuning(false, 0.0, 1, ProjectionPreset::High), 1));
    assert!(
        quality <= fast,
        "Quality left more divergence than Fast: {quality} > {fast}"
    );
}

#[test]
fn a_custom_iteration_count_is_clamped_and_kept() {
    // A Custom count derives its own sweep depth from the count.
    assert_eq!(openember_core::level_sweeps(12, 0.9), 2);
    assert_eq!(openember_core::clamp_pressure_iterations(0), 1);
    assert_eq!(openember_core::clamp_pressure_iterations(999), 128);
    // The solver refuses zero iterations, so the controls clamp before use.
    let params = SimParams {
        pressure_iterations: openember_core::clamp_pressure_iterations(0),
        ..SimParams::default()
    };
    assert_eq!(params.pressure_iterations, 1);
    let _ = g0();
}

fn g0() -> Grid {
    grid(8)
}

#[test]
fn the_same_controls_and_seed_are_bit_identical_and_a_new_seed_differs() {
    let g = grid(16);
    let params = tuning(true, 0.6, 3, ProjectionPreset::High);
    let first = run(g, &params, 6);
    let second = run(g, &params, 6);
    assert_eq!(hash_volume(&first), hash_volume(&second));
    assert_eq!(first.density, second.density);
    assert_eq!(first.temperature, second.temperature);
    assert_eq!(first.velocity, second.velocity);
    let mut other_seed = params;
    other_seed.turbulence_seed ^= 0x9e37_79b9;
    let third = run(g, &other_seed, 6);
    assert_ne!(hash_volume(&first), hash_volume(&third));
    // The octave count is real: one octave differs from three.
    let fewer = run(g, &tuning(true, 0.6, 1, ProjectionPreset::High), 6);
    assert_ne!(hash_volume(&first), hash_volume(&fewer));
}

#[test]
fn maccormack_stays_finite_and_bounded_on_a_fast_moving_scene() {
    let g = grid(20);
    let n = g.size[0] as usize;
    let mut volume = Volume {
        density: vec![0.0; g.cell_count()],
        temperature: vec![0.0; g.cell_count()],
        velocity: vec![[0.0; 3]; g.cell_count()],
    };
    // A sharp block with a fast velocity, so the correction wants to overshoot.
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let i = x + n * (y + n * z);
                if (4..12).contains(&x) && (4..12).contains(&y) && (4..12).contains(&z) {
                    volume.density[i] = 1.0;
                    volume.temperature[i] = 2.0;
                }
                volume.velocity[i] = [45.0, 12.0, -30.0];
            }
        }
    }
    let params = SimParams {
        dt: 1.0 / 30.0,
        substeps: 4,
        adaptive_substeps: true,
        buoyancy: 0.0,
        vorticity: 0.0,
        turbulence: 0.0,
        cooling: 0.0,
        gravity: [0.0; 3],
        wind: [0.0; 3],
        mac_cormack: true,
        pressure_iterations: 20,
        projection_relax: 1.0,
        ..SimParams::default()
    };
    let mut solver = CpuSolver::with_threads(g, 2).expect("solver builds");
    for step in 0..60 {
        solver.step(&mut volume, &params).expect("step");
        assert!(finite(&volume), "non-finite value at step {step}");
        let max_density = volume.density.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let max_heat = volume
            .temperature
            .iter()
            .fold(0.0f32, |m, v| m.max(v.abs()));
        let max_speed = volume
            .velocity
            .iter()
            .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
            .fold(0.0f32, f32::max);
        assert!(
            max_density < 4.0,
            "density blew up at step {step}: {max_density}"
        );
        assert!(max_heat < 8.0, "heat blew up at step {step}: {max_heat}");
        // The open top lets the fastest gas leave; nothing may gain energy
        // far above the starting speed.
        assert!(
            max_speed < 200.0,
            "velocity blew up at step {step}: {max_speed}"
        );
    }
}

#[test]
fn solver_golden_hashes_hold_for_default_and_the_new_schemes() {
    // v0.59.0 moved these hashes on purpose. Issues #60 and #61 fix the
    // multigrid smoother (odd sweeps kept their last update), the restricted
    // residual sign and h^2 scale, and the open-top prolongation weight.
    // Default, quality, MacCormack and sub-grid all run the corrected V-cycle;
    // fast additionally keeps its odd-sweep result, which used to be dropped.
    let g = grid(16);
    let cases: [(&str, SimParams, u64); 5] = [
        (
            "default",
            tuning(false, 0.0, 1, ProjectionPreset::Normal),
            0x6847_f2ec_fced_4c1b,
        ),
        (
            "fast",
            tuning(false, 0.0, 1, ProjectionPreset::Draft),
            0x05cf_1eb1_4a4e_52c3,
        ),
        (
            "quality",
            tuning(false, 0.0, 1, ProjectionPreset::High),
            0x1401_1a46_31d8_b2db,
        ),
        (
            "maccormack",
            tuning(true, 0.0, 1, ProjectionPreset::Normal),
            0x8a01_b209_be05_60bb,
        ),
        (
            "subgrid",
            tuning(false, 0.8, 3, ProjectionPreset::Normal),
            0xd753_ca37_3475_4f16,
        ),
    ];
    let mut seen = std::collections::HashSet::new();
    for (name, params, expected) in cases {
        let got = hash_volume(&run(g, &params, 8));
        assert!(seen.insert(got), "{name} shares a hash with another scheme");
        // The sub-grid field calls f32 sin/cos; glibc, Windows and macOS libm
        // can differ in the last bit of those, so the exact sub-grid golden
        // hash is recorded for Linux and the other systems still check that
        // the scheme is distinct and deterministic.
        if name != "subgrid" || cfg!(target_os = "linux") {
            assert_eq!(got, expected, "{name} solver hash changed: {got:#018x}");
        } else {
            let again = hash_volume(&run(g, &params, 8));
            assert_eq!(got, again, "{name} solver is not deterministic");
        }
    }
}
