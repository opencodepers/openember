//! The v0.32.0 VDB sample pack and the large 300^3 read-back proof.
//!
//! Run `cargo test -p openember-io --test v032_vdb_samples write_samples -- --ignored`
//! to regenerate `samples/vdb/`, and
//! `cargo test -p openember-io --test v032_vdb_samples write_proof_300 -- --ignored`
//! to write `/tmp/v032-vdb-proof/large_300_velocity.vdb` for the Blender and
//! OpenVDB Python read-back checks.

use std::path::{Path, PathBuf};

use openember_core::{Grid, Volume};
use openember_io::{VdbCompression, VdbSlabWriter, read_vdb, write_vdb_with_options};

fn samples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vdb")
}

fn empty(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

/// A 32^3 candle flame: a teardrop of smoke with a hot core, no velocity.
fn candle() -> (Grid, Volume) {
    let grid = Grid {
        size: [32, 32, 32],
        cell_size: 0.02,
    };
    let n = 32usize;
    let mut volume = empty(grid);
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let fx = x as f32 / 31.0;
                let fy = y as f32 / 31.0;
                let fz = z as f32 / 31.0;
                let centre_x = 0.5 + 0.04 * (fy * 5.0).sin();
                let centre_z = 0.5 + 0.03 * (fy * 4.0).cos();
                let taper = (0.28 * (1.0 - fy * 0.75)).max(0.02);
                let dx = (fx - centre_x) / taper;
                let dz = (fz - centre_z) / taper;
                let body = (1.0 - (dx * dx + dz * dz)).max(0.0);
                let lift = (fy * 1.20 - 0.06).clamp(0.0, 1.0);
                let density = body * lift * (0.9 + 0.1 * (fy * 11.0).sin());
                let core = body * body * (1.0 - fy * 0.65).max(0.0);
                let index = x + n * (y + n * z);
                volume.density[index] = density;
                volume.temperature[index] = core * 4.2;
            }
        }
    }
    (grid, volume)
}

/// A 48^3 twisting smoke plume with rising, swirling velocity.
fn plume() -> (Grid, Volume) {
    let grid = Grid {
        size: [48, 48, 48],
        cell_size: 0.025,
    };
    let n = 48usize;
    let mut volume = empty(grid);
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let fx = x as f32 / 47.0;
                let fy = y as f32 / 47.0;
                let fz = z as f32 / 47.0;
                let twist = fy * 5.0;
                let centre_x = 0.5 + 0.12 * (twist).sin() * fy;
                let centre_z = 0.5 + 0.12 * (twist).cos() * fy;
                let spread = 0.06 + 0.22 * fy;
                let dx = fx - centre_x;
                let dz = fz - centre_z;
                let body = (1.0 - (dx * dx + dz * dz) / (spread * spread)).max(0.0);
                let rise = (fy * 1.35).clamp(0.0, 1.0);
                let density = body * rise * (0.82 + 0.18 * (fy * 9.0).cos());
                let index = x + n * (y + n * z);
                volume.density[index] = density;
                volume.temperature[index] = body * rise * (0.6 + 3.4 * (1.0 - fy));
                if body > 0.01 {
                    volume.velocity[index] = [
                        -dz * 1.8 + 0.1 * (fy * 6.0).sin(),
                        0.9 * (0.4 + rise),
                        dx * 1.8 + 0.1 * (fy * 6.0).cos(),
                    ];
                }
            }
        }
    }
    (grid, volume)
}

/// A 32^3 vortex ring of smoke with tangential velocity.
fn vortex() -> (Grid, Volume) {
    let grid = Grid {
        size: [32, 32, 32],
        cell_size: 0.03,
    };
    let n = 32usize;
    let mut volume = empty(grid);
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let fx = x as f32 / 31.0 - 0.5;
                let fy = y as f32 / 31.0 - 0.5;
                let fz = z as f32 / 31.0 - 0.5;
                let radius = ((fx * fx + fz * fz).sqrt() - 0.28).abs();
                let ring = (1.0 - radius / 0.10).max(0.0);
                let tube = (1.0 - (fy * fy) / 0.018).max(0.0);
                let body = ring * tube;
                let index = x + n * (y + n * z);
                volume.density[index] = body * 0.95;
                volume.temperature[index] = body * (1.6 + 1.8 * (fy + 0.5));
                if body > 0.01 {
                    let inv = 1.0 / (fx * fx + fz * fz).sqrt().max(0.02);
                    volume.velocity[index] = [-fz * inv * 0.9, 0.25 * body, fx * inv * 0.9];
                }
            }
        }
    }
    (grid, volume)
}

#[test]
#[ignore]
fn write_samples() {
    let dir = samples_dir();
    std::fs::create_dir_all(&dir).expect("samples dir");
    let (grid, volume) = candle();
    write_vdb_with_options(
        &dir.join("candle_32.vdb"),
        &grid,
        &volume,
        0.0,
        VdbCompression::None,
    )
    .expect("candle");
    let (grid, volume) = plume();
    write_vdb_with_options(
        &dir.join("plume_48.vdb"),
        &grid,
        &volume,
        0.0,
        VdbCompression::None,
    )
    .expect("plume");
    let (grid, volume) = vortex();
    write_vdb_with_options(
        &dir.join("vortex_32.vdb"),
        &grid,
        &volume,
        0.0,
        VdbCompression::None,
    )
    .expect("vortex");
}

/// Writes the large 300^3 proof file with density, temperature and velocity
/// across many leaf chunks and every slab, for the independent readers.
#[test]
#[ignore]
fn write_proof_300() {
    let dir = PathBuf::from("/tmp/v032-vdb-proof");
    std::fs::create_dir_all(&dir).expect("proof dir");
    let size = 300u32;
    let grid = Grid {
        size: [size; 3],
        cell_size: 0.01,
    };
    let path = dir.join("large_300_velocity.vdb");
    let mut writer = VdbSlabWriter::create(&path, grid, 0.0, VdbCompression::None, true)
        .expect("chunked writer");
    let slab = (size * size) as usize;
    let mut active = 0u64;
    let mut density_min = f32::INFINITY;
    let mut density_max = f32::NEG_INFINITY;
    let mut temperature_min = f32::INFINITY;
    let mut temperature_max = f32::NEG_INFINITY;
    let mut velocity_min = [f32::INFINITY; 3];
    let mut velocity_max = [f32::NEG_INFINITY; 3];
    for z in 0..size {
        let mut density = vec![0.0f32; slab];
        let mut temperature = vec![0.0f32; slab];
        let mut velocity = vec![[0.0f32; 3]; slab];
        let zf = z as f32;
        let bend = zf * 0.045;
        let centre_x = 150.0 + 55.0 * bend.sin();
        let centre_y = 150.0 + 55.0 * bend.cos();
        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - centre_x;
                let dy = y as f32 - centre_y;
                let r2 = dx * dx + dy * dy;
                // Two bands: a core and a wider halo, split over many chunks.
                if r2 <= 12.0 * 12.0 {
                    let band = if r2 <= 6.0 * 6.0 { 1.0 } else { 0.35 };
                    let index = (x + size * y) as usize;
                    let d = (0.5 + band * 1.75 + 0.01 * zf).max(0.01);
                    let t = (1.0 + 0.01 * zf + band * 2.0).max(0.01);
                    density[index] = d;
                    temperature[index] = t;
                    velocity[index] = [
                        0.25 * bend.cos() + 0.001 * dx,
                        0.25 * bend.sin() + 0.001 * dy,
                        0.5 + 0.001 * zf,
                    ];
                    active += 1;
                    density_min = density_min.min(d);
                    density_max = density_max.max(d);
                    temperature_min = temperature_min.min(t);
                    temperature_max = temperature_max.max(t);
                    for axis in 0..3 {
                        velocity_min[axis] = velocity_min[axis].min(velocity[index][axis]);
                        velocity_max[axis] = velocity_max[axis].max(velocity[index][axis]);
                    }
                }
            }
        }
        writer.write_slab(z, &density, &temperature).expect("slab");
        writer
            .write_velocity_slab(z, &velocity)
            .expect("velocity slab");
    }
    let out = writer.finish().expect("finish");
    let decoded = read_vdb(&out).expect("own reader reads the 300^3 file");
    assert_eq!(decoded.grid.size, [300, 300, 300]);
    assert_eq!(decoded.density.active_voxels, active);
    assert_eq!(
        decoded.temperature.expect("temperature").active_voxels,
        active
    );
    assert_eq!(decoded.velocity.expect("velocity").active_voxels, active);
    let mut read_min = [f32::INFINITY; 3];
    let mut read_max = [f32::NEG_INFINITY; 3];
    let mut read_nonzero = 0u64;
    for value in &decoded.volume.velocity {
        if value.iter().any(|axis| *axis != 0.0) {
            read_nonzero += 1;
        }
        for axis in 0..3 {
            read_min[axis] = read_min[axis].min(value[axis]);
            read_max[axis] = read_max[axis].max(value[axis]);
        }
    }
    assert_eq!(
        read_nonzero, active,
        "every active velocity voxel reads back"
    );
    println!(
        "proof {} bytes={} active={active} density=[{density_min},{density_max}] temperature=[{temperature_min},{temperature_max}] velocity_min={velocity_min:?} velocity_max={velocity_max:?}",
        out.display(),
        std::fs::metadata(&out).expect("meta").len()
    );
    println!(
        "own_reader active_velocity={read_nonzero} velocity_min={read_min:?} velocity_max={read_max:?}"
    );
}

#[test]
fn the_sample_pack_has_three_small_scenes() {
    let dir = samples_dir();
    let candle = read_vdb(&dir.join("candle_32.vdb")).expect("candle_32.vdb");
    assert_eq!(candle.grid.size, [32, 32, 32]);
    assert_eq!(candle.grid.cell_size, 0.02);
    assert_eq!(candle.density.name, "density");
    assert!(candle.temperature.is_some());
    assert!(candle.velocity.is_none(), "candle has no velocity");
    assert!(candle.density.active_voxels > 500);
    let candle_max = candle.volume.density.iter().copied().fold(0.0f32, f32::max);
    assert!(candle_max > 0.8 && candle_max <= 1.0, "{candle_max}");

    let plume = read_vdb(&dir.join("plume_48.vdb")).expect("plume_48.vdb");
    assert_eq!(plume.grid.size, [48, 48, 48]);
    assert_eq!(plume.grid.cell_size, 0.025);
    assert!(plume.temperature.is_some());
    let velocity = plume.velocity.expect("plume velocity");
    assert!(velocity.active_voxels > 1000);
    assert_eq!(velocity.name, "velocity");

    let vortex = read_vdb(&dir.join("vortex_32.vdb")).expect("vortex_32.vdb");
    assert_eq!(vortex.grid.size, [32, 32, 32]);
    assert_eq!(vortex.grid.cell_size, 0.03);
    assert!(vortex.temperature.is_some());
    let velocity = vortex.velocity.expect("vortex velocity");
    assert!(velocity.active_voxels > 100);
    assert_eq!(velocity.grid_type, "Tree_vec3s_5_4_3");

    for name in ["candle_32.vdb", "plume_48.vdb", "vortex_32.vdb"] {
        let bytes = std::fs::metadata(dir.join(name)).expect("sample").len();
        assert!(bytes < 1_500_000, "{name} stays small: {bytes} bytes");
    }
}
