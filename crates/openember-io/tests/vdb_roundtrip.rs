//! OpenVDB round-trip tests: a volume written as VDB and read back, and a
//! file written by the independent OpenVDB-rs writer read by our reader.

use std::path::{Path, PathBuf};

use OpenVDB_rs::grid::{AnyGrid, FloatGrid, GridClass, Int32Grid, meta_names};
use OpenVDB_rs::io::{Compression, WriteOptions};
use OpenVDB_rs::math::{Coord, Transform, Vec3i};
use OpenVDB_rs::metadata::{MetaMap, MetaValue};
use openember_core::{Grid, Volume};
use openember_io::{
    VdbCompression, VdbField, VdbFieldData, VdbSlabWriter, VdbTransform, VdbUpAxis, decode_vdb,
    decode_vdb_with_transform, encode_vdb, encode_vdb_compact_with_transform,
    encode_vdb_with_options, read_vdb, read_vdb_with_transform, write_vdb,
    write_vdb_with_background, write_vdb_with_fields_transform, write_vdb_with_options,
};

fn temp_path(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test");
    std::fs::create_dir_all(&dir).expect("folder");
    dir.join(name)
}

fn plume(grid: Grid) -> Volume {
    let [nx, ny, nz] = grid.size;
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let fx = x as f32 / nx as f32;
                let fy = y as f32 / ny as f32;
                let fz = z as f32 / nz as f32;
                let plume =
                    (1.0 - ((fx - 0.5).powi(2) + (fz - 0.5).powi(2)).sqrt() * 5.0).max(0.0) * fy;
                let wave = (fx * 7.0).fract() * 0.25 - 0.125;
                volume.density[index] = plume * 2.5 + wave;
                volume.temperature[index] = plume * 6.0 + wave * 2.0;
            }
        }
    }
    volume
}

#[test]
fn density_and_temperature_survive_a_write_and_read() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let volume = plume(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    let decoded = decode_vdb(&bytes).expect("decode");
    assert_eq!(decoded.grid.size, [32, 32, 32]);
    assert!((decoded.grid.cell_size - grid.cell_size).abs() < 1.0e-7);
    assert_eq!(decoded.volume.density, volume.density, "density cells");
    assert_eq!(
        decoded.volume.temperature, volume.temperature,
        "temperature cells"
    );
    assert_eq!(decoded.volume.velocity, vec![[0.0; 3]; grid.cell_count()]);
    assert_eq!(decoded.density.name, "density");
    assert_eq!(decoded.density.grid_class, "fog volume");
    assert_eq!(decoded.density.grid_type, "Tree_float_5_4_3");
    assert_eq!(decoded.density.background, 0.0);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [31, 31, 31]);
    assert!(decoded.density.active_voxels > 0);
    let temperature = decoded.temperature.expect("temperature grid");
    assert_eq!(temperature.name, "temperature");
    assert_eq!(temperature.grid_class, "fog volume");
    assert_eq!(temperature.grid_type, "Tree_float_5_4_3");
    assert!(decoded.other_grids.is_empty());
}

#[test]
fn a_file_with_a_background_survives_a_round_trip() {
    let grid = Grid {
        size: [24, 16, 20],
        cell_size: 0.125,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.375; cells],
        temperature: vec![-0.5; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    volume.density[5 + 24 * (3 + 16 * 4)] = 2.25;
    volume.temperature[5 + 24 * (3 + 16 * 4)] = 9.5;
    let path = temp_path("vdb-roundtrip-background.vdb");
    write_vdb_with_background(&path, &grid, &volume, 0.25).expect("write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.grid.size, [24, 16, 20]);
    assert!((decoded.grid.cell_size - 0.125).abs() < 1.0e-7);
    assert_eq!(decoded.volume.density, volume.density);
    assert_eq!(decoded.volume.temperature, volume.temperature);
    assert_eq!(decoded.density.background, 0.25);
    // The writer marks every voxel of a stored leaf active, including the
    // padding cells of leaves that cross the grid edge.
    assert_eq!(decoded.density.active_voxels, 18 * 512);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [23, 15, 19]);
}

#[test]
fn a_uniform_background_grid_reads_back_at_its_full_size() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let volume = Volume {
        density: vec![0.25; cells],
        temperature: vec![0.25; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let path = temp_path("vdb-roundtrip-uniform.vdb");
    write_vdb_with_background(&path, &grid, &volume, 0.25).expect("write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.grid.size, [32, 32, 32]);
    assert_eq!(decoded.volume.density, volume.density);
    assert_eq!(decoded.volume.temperature, volume.temperature);
    assert_eq!(decoded.density.active_voxels, 0);
}

#[test]
fn a_file_from_the_independent_openvdb_writer_is_read() {
    let mut density = FloatGrid::new(0.0).with_name("density");
    let mut temperature = FloatGrid::new(0.0).with_name("temperature");
    for z in 2..9 {
        for y in 3..11 {
            for x in 1..7 {
                let value = (x + 10 * y + 100 * z) as f32 / 97.0;
                density.set_value(&Coord::new(x, y, z), value);
                temperature.set_value(&Coord::new(x, y, z), value * 3.0);
            }
        }
    }
    let path = temp_path("vdb-openvdb-rs.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[density.into(), temperature.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("OpenVDB-rs write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.density.bbox_min, [1, 3, 2]);
    assert_eq!(decoded.density.bbox_max, [6, 10, 8]);
    assert_eq!(decoded.grid.size, [6, 8, 7]);
    let [nx, ny, nz] = decoded.grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let expected = ((x + 1) + 10 * (y + 3) + 100 * (z + 2)) as f32 / 97.0;
                assert!((decoded.volume.density[index] - expected).abs() < 1.0e-6);
                assert!((decoded.volume.temperature[index] - expected * 3.0).abs() < 1.0e-5);
            }
        }
    }
    assert_eq!(decoded.density.active_voxels, (6 * 8 * 7) as u64);
}

#[test]
fn a_density_only_file_is_accepted_and_a_wrong_type_is_refused() {
    let mut density = FloatGrid::new(0.0).with_name("density");
    density.set_value(&Coord::new(1, 1, 1), 2.0);
    let path = temp_path("vdb-density-only.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[density.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("write");
    let decoded = read_vdb(&path).expect("read density-only");
    assert!(decoded.temperature.is_none());
    assert!(decoded.volume.temperature.iter().all(|value| *value == 0.0));

    let mut wrong = Int32Grid::new(0).with_name("density");
    wrong.set_value(&Coord::new(0, 0, 0), 7);
    let path = temp_path("vdb-int-grid.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[wrong.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("write");
    let error = read_vdb(&path).expect_err("int grid is unsupported");
    assert!(error.to_string().contains("32-bit float"), "{error}");

    let path = temp_path("vdb-no-density.vdb");
    let mut heat = FloatGrid::new(0.0).with_name("heat");
    heat.set_value(&Coord::new(0, 0, 0), 1.0);
    OpenVDB_rs::io::write_file(&path, &[heat.into()], &OpenVDB_rs::metadata::MetaMap::new())
        .expect("write");
    let error = read_vdb(&path).expect_err("no density");
    assert!(error.to_string().contains("density"), "{error}");

    let error = decode_vdb(b"not a vdb file at all").expect_err("garbage");
    assert!(error.to_string().contains("decode"), "{error}");
}

fn swirl(grid: Grid) -> Volume {
    let [nx, ny, nz] = grid.size;
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let fx = x as f32 / nx as f32;
                let fy = y as f32 / ny as f32;
                let fz = z as f32 / nz as f32;
                let core = (1.0 - ((fx - 0.5).powi(2) + (fz - 0.5).powi(2)).sqrt() * 3.0).max(0.0);
                volume.density[index] = core * (1.0 - fy) * 2.0;
                volume.temperature[index] = core * (1.0 - fy) * 5.0;
                volume.velocity[index] = [
                    (fz - 0.5) * core * 4.0,
                    core * (1.0 - fy) * 2.0,
                    (0.5 - fx) * core * 4.0,
                ];
            }
        }
    }
    volume
}

#[test]
fn a_velocity_vector_grid_survives_a_write_and_read() {
    let grid = Grid {
        size: [16, 16, 16],
        cell_size: 0.125,
    };
    let volume = swirl(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode velocity");
    let decoded = decode_vdb(&bytes).expect("decode velocity");
    assert_eq!(decoded.grid.size, [16, 16, 16]);
    assert!((decoded.grid.cell_size - 0.125).abs() < 1.0e-7);
    assert_eq!(decoded.volume.density, volume.density);
    assert_eq!(decoded.volume.temperature, volume.temperature);
    assert_eq!(decoded.volume.velocity, volume.velocity, "velocity cells");
    let velocity = decoded.velocity.expect("velocity grid info");
    assert_eq!(velocity.name, "velocity");
    assert_eq!(velocity.grid_type, "Tree_vec3s_5_4_3");
    assert_eq!(velocity.grid_class, "unknown");
    assert!(velocity.active_voxels > 0);
    assert!(decoded.other_grids.is_empty());
}

#[test]
fn zip_and_blosc_compression_are_real_and_round_trip() {
    let grid = Grid {
        size: [24, 24, 24],
        cell_size: 0.05,
    };
    let volume = swirl(grid);
    let plain =
        encode_vdb_with_options(&grid, &volume, 0.0, VdbCompression::None).expect("plain encode");
    for (compression, expected) in [
        (VdbCompression::Zip, Compression::ZIP),
        (VdbCompression::Blosc, Compression::BLOSC),
    ] {
        let bytes =
            encode_vdb_with_options(&grid, &volume, 0.0, compression).expect("compressed encode");
        let decoded = decode_vdb(&bytes).expect("compressed decode");
        assert_eq!(decoded.volume.density, volume.density);
        assert_eq!(decoded.volume.temperature, volume.temperature);
        assert_eq!(decoded.volume.velocity, volume.velocity);
        let path = temp_path(&format!("vdb-compressed-{}.vdb", compression.name()));
        write_vdb_with_options(&path, &grid, &volume, 0.0, compression).expect("write");
        let metadata = OpenVDB_rs::io::read_grid_metadata(&path).expect("metadata");
        assert_eq!(metadata.len(), 3, "density, temperature and velocity");
        for grid_meta in &metadata {
            assert!(
                grid_meta.compression.contains(expected),
                "{} grid should carry {} compression, got {}",
                grid_meta.descriptor.grid_name,
                expected,
                grid_meta.compression
            );
        }
        let reread = read_vdb(&path).expect("reread compressed file");
        assert_eq!(reread.volume.velocity, volume.velocity);
        if compression == VdbCompression::Zip {
            // OpenVDB does not apply Zip to fog volumes, so the writer uses
            // the unknown class with Zip requested.
            assert_eq!(reread.density.grid_class, "unknown");
        } else {
            assert_eq!(reread.density.grid_class, "fog volume");
        }
        assert!(
            bytes.len() < plain.len(),
            "{} should shrink the plain file: {} vs {}",
            compression.name(),
            bytes.len(),
            plain.len()
        );
    }
}

#[test]
fn a_grid_over_128_cells_on_an_axis_round_trips() {
    let grid = Grid {
        size: [160, 160, 160],
        cell_size: 0.02,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 150..154 {
        for y in 150..154 {
            for x in 150..154 {
                let index = (x + 160 * (y + 160 * z)) as usize;
                volume.density[index] = 1.5 + (x - 150) as f32 * 0.25;
                volume.temperature[index] = 3.0 + (y - 150) as f32;
            }
        }
    }
    let path = temp_path("vdb-over-128.vdb");
    write_vdb(&path, &grid, &volume).expect("write >128");
    let decoded = read_vdb(&path).expect("read >128");
    assert_eq!(decoded.grid.size, [160, 160, 160]);
    assert!((decoded.grid.cell_size - 0.02).abs() < 1.0e-7);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [159, 159, 159]);
    for z in 150..154 {
        for y in 150..154 {
            for x in 150..154 {
                let index = (x + 160 * (y + 160 * z)) as usize;
                assert_eq!(decoded.volume.density[index], volume.density[index]);
                assert_eq!(decoded.volume.temperature[index], volume.temperature[index]);
            }
        }
    }
    assert_eq!(decoded.volume.density[0], 0.0);
    assert_eq!(
        decoded.volume.density[(159 + 160 * (159 + 160 * 159)) as usize],
        0.0
    );
    let too_big = Grid {
        size: [513, 4, 4],
        cell_size: 0.1,
    };
    let tiny = Volume {
        density: vec![0.0; too_big.cell_count()],
        temperature: vec![0.0; too_big.cell_count()],
        velocity: vec![[0.0; 3]; too_big.cell_count()],
    };
    let error = encode_vdb(&too_big, &tiny, 0.0).expect_err("513 cells is refused");
    assert!(error.to_string().contains("512"), "{error}");
}

#[test]
fn a_chunked_write_reads_back_past_the_old_256_limit() {
    let size = 300u32;
    let grid = Grid {
        size: [size; 3],
        cell_size: 0.01,
    };
    let path = temp_path("vdb-chunked-300.vdb");
    let mut writer = VdbSlabWriter::create(&path, grid, 0.0, VdbCompression::None, false)
        .expect("create chunked writer");
    assert_eq!(writer.slabs_written(), 0);
    let slab = (size * size) as usize;
    for z in 0..size {
        let mut density = vec![0.0f32; slab];
        let mut temperature = vec![0.0f32; slab];
        if (150..154).contains(&z) {
            for y in 100..110u32 {
                for x in 100..120u32 {
                    let index = (x + size * y) as usize;
                    density[index] = 2.5 + x as f32;
                    temperature[index] = 4.0 + y as f32;
                }
            }
        }
        writer
            .write_slab(z, &density, &temperature)
            .expect("write slab");
    }
    assert_eq!(writer.slabs_written(), size);
    let out = writer.finish().expect("finish chunked writer");
    let decoded = read_vdb(&out).expect("read 300^3");
    assert_eq!(decoded.grid.size, [300, 300, 300]);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [299, 299, 299]);
    assert_eq!(decoded.density.active_voxels, 4 * 10 * 20);
    assert_eq!(
        decoded.temperature.expect("temperature info").active_voxels,
        4 * 10 * 20
    );
    assert!(decoded.velocity.is_none());
    let index = |x: u32, y: u32, z: u32| (x + 300 * (y + 300 * z)) as usize;
    assert_eq!(decoded.volume.density[index(105, 104, 151)], 2.5 + 105.0);
    assert_eq!(
        decoded.volume.temperature[index(119, 109, 153)],
        4.0 + 109.0
    );
    assert_eq!(decoded.volume.density[index(99, 104, 151)], 0.0);
    assert_eq!(decoded.volume.density[index(105, 104, 149)], 0.0);
    assert_eq!(decoded.volume.density[index(299, 299, 299)], 0.0);
}

#[test]
fn a_chunked_writer_checks_slab_order_and_writes_velocity() {
    let grid = Grid {
        size: [20, 16, 8],
        cell_size: 0.05,
    };
    let path = temp_path("vdb-chunked-velocity.vdb");
    let mut writer = VdbSlabWriter::create(&path, grid, 0.0, VdbCompression::Blosc, true)
        .expect("create chunked writer");
    let slab = 20 * 16;
    let out_of_order = writer
        .write_slab(1, &vec![0.0; slab], &vec![0.0; slab])
        .expect_err("slab 1 before slab 0 is refused");
    assert!(
        out_of_order.to_string().contains("out of order"),
        "{out_of_order}"
    );
    let wrong_len = writer
        .write_slab(0, &vec![0.0; slab - 1], &vec![0.0; slab])
        .expect_err("a short slab is refused");
    assert!(wrong_len.to_string().contains("expected"), "{wrong_len}");
    for z in 0..8u32 {
        let mut density = vec![0.0f32; slab];
        let mut temperature = vec![0.0f32; slab];
        let mut velocity = vec![[0.0f32; 3]; slab];
        if z == 4 {
            density[3 + 20 * 2] = 1.25;
            temperature[3 + 20 * 2] = 0.75;
            velocity[3 + 20 * 2] = [0.5, -0.25, 1.0];
        }
        writer.write_slab(z, &density, &temperature).expect("slab");
        writer
            .write_velocity_slab(z, &velocity)
            .expect("velocity slab");
    }
    let out = writer.finish().expect("finish");
    let decoded = read_vdb(&out).expect("read velocity volume");
    let info = decoded.velocity.expect("velocity grid");
    assert_eq!(info.active_voxels, 1);
    let index = (3 + 20 * (2 + 16 * 4)) as usize;
    assert_eq!(decoded.volume.density[index], 1.25);
    assert_eq!(decoded.volume.temperature[index], 0.75);
    assert_eq!(decoded.volume.velocity[index], [0.5, -0.25, 1.0]);
    // A chunked grid over the limit is refused with the documented number.
    let over = VdbSlabWriter::create(
        temp_path("vdb-chunked-over.vdb"),
        Grid {
            size: [600, 4, 4],
            cell_size: 0.1,
        },
        0.0,
        VdbCompression::None,
        false,
    );
    let error = over.err().expect("600 cells is refused");
    assert!(error.to_string().contains("512"), "{error}");
}

fn level_set_grid(size: u32) -> FloatGrid {
    let mut grid = FloatGrid::new(8.0).with_name("levelset");
    grid.set_transform(Transform::linear(0.0625));
    grid.set_grid_class(GridClass::LevelSet);
    let radius = size as f32 * 0.325;
    let center = (size as f32 - 1.0) * 0.5;
    let mut min = Vec3i::new(i32::MAX, i32::MAX, i32::MAX);
    let mut max = Vec3i::new(i32::MIN, i32::MIN, i32::MIN);
    for z in 0..size as i32 {
        for y in 0..size as i32 {
            for x in 0..size as i32 {
                let dx = x as f32 - center;
                let dy = y as f32 - center;
                let dz = z as f32 - center;
                let distance = (dx * dx + dy * dy + dz * dz).sqrt() - radius;
                grid.set_value(&Coord::new(x, y, z), distance);
                min = min.min_elem(&Vec3i::new(x, y, z));
                max = max.max_elem(&Vec3i::new(x, y, z));
            }
        }
    }
    grid.metadata_mut()
        .insert(meta_names::FILE_BBOX_MIN, MetaValue::Vec3i(min));
    grid.metadata_mut()
        .insert(meta_names::FILE_BBOX_MAX, MetaValue::Vec3i(max));
    grid
}

fn write_level_set(path: &Path, grid: FloatGrid) {
    let options = WriteOptions {
        compression: Compression::BLOSC,
        write_grid_stats: false,
    };
    OpenVDB_rs::io::write_file_with_options(path, &[grid.into()], &MetaMap::new(), &options)
        .expect("write level set");
}

#[test]
fn a_level_set_file_is_decoded_as_a_scalar_field() {
    let grid = level_set_grid(16);
    let path = temp_path("vdb-level-set.vdb");
    write_level_set(&path, grid.clone());
    let decoded = read_vdb(&path).expect("read level set");
    assert_eq!(decoded.grid.size, [16, 16, 16]);
    assert!((decoded.grid.cell_size - 0.0625).abs() < 1.0e-7);
    assert_eq!(decoded.density.name, "levelset");
    assert_eq!(decoded.density.grid_class, "level set");
    assert_eq!(decoded.density.grid_type, "Tree_float_5_4_3");
    assert!(decoded.temperature.is_none());
    assert!(decoded.velocity.is_none());
    assert!(
        decoded.level_set.is_none(),
        "the primary grid is the level set"
    );
    assert!(decoded.other_grids.is_empty());
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                let index = (x + 16 * (y + 16 * z)) as usize;
                let expected = grid.get_value(&Coord::new(x, y, z));
                assert!(
                    (decoded.volume.density[index] - expected).abs() < 1.0e-6,
                    "level set at {x},{y},{z}"
                );
            }
        }
    }
    let inside = (8 + 16 * (8 + 16 * 8)) as usize;
    assert!(decoded.volume.density[inside] < 0.0, "inside is negative");
}

#[test]
fn a_level_set_beside_density_is_decoded_separately() {
    let mut density = FloatGrid::new(0.0).with_name("density");
    density.set_transform(Transform::linear(0.0625));
    density.set_grid_class(GridClass::FogVolume);
    density.set_value(&Coord::new(2, 3, 4), 1.5);
    let mut level = FloatGrid::new(4.0).with_name("surface");
    level.set_transform(Transform::linear(0.0625));
    level.set_grid_class(GridClass::LevelSet);
    level.set_value(&Coord::new(2, 3, 4), -0.25);
    let path = temp_path("vdb-density-and-level-set.vdb");
    OpenVDB_rs::io::write_file_with_options(
        &path,
        &[AnyGrid::Float(density), AnyGrid::Float(level)],
        &MetaMap::new(),
        &WriteOptions {
            compression: Compression::NONE,
            write_grid_stats: true,
        },
    )
    .expect("write both");
    let decoded = read_vdb(&path).expect("read both");
    assert_eq!(decoded.grid.size, [1, 1, 1]);
    assert_eq!(decoded.density.name, "density");
    assert_eq!(decoded.density.grid_class, "fog volume");
    assert_eq!(decoded.volume.density, vec![1.5]);
    let extra = decoded.level_set.expect("separate level set");
    assert_eq!(extra.info.name, "surface");
    assert_eq!(extra.info.grid_class, "level set");
    assert_eq!(extra.values, vec![-0.25]);
}

/// A non-cubic grid at a unit scale other than 1.0 with Z-up must come back
/// unchanged when read with the same transform. Today's code ignores both
/// settings, so this fails before the feature exists.
#[test]
fn a_z_up_grid_at_a_unit_scale_round_trips_unchanged() {
    let grid = Grid {
        size: [8, 12, 6],
        cell_size: 0.125,
    };
    let [nx, ny, nz] = grid.size;
    let cells = grid.cell_count();
    let mut density = vec![0.0; cells];
    let mut temperature = vec![0.0; cells];
    let mut fuel = vec![0.0; cells];
    let mut velocity = vec![[0.0; 3]; cells];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                density[index] = (x + 10 * y + 100 * z) as f32;
                temperature[index] = 1000.0 + x as f32 + 10.0 * y as f32 + 100.0 * z as f32;
                fuel[index] = 0.25 * (x + 10 * y + 100 * z) as f32;
                velocity[index] = [0.25 * x as f32, 0.5 * y as f32, 0.75 * z as f32];
            }
        }
    }
    let transform = VdbTransform {
        unit_scale: 0.01,
        up_axis: VdbUpAxis::Z,
    };
    let path = temp_path("vdb-roundtrip-z-up-unit-scale.vdb");
    let fields = [
        VdbField::Density,
        VdbField::Temperature,
        VdbField::Fuel,
        VdbField::Velocity,
    ];
    write_vdb_with_fields_transform(
        &path,
        &grid,
        &VdbFieldData {
            fields: &fields,
            density: &density,
            temperature: &temperature,
            fuel: &fuel,
            age: &[],
            velocity: &velocity,
        },
        0.0,
        VdbCompression::None,
        transform,
    )
    .expect("write Z-up file at unit scale 0.01");
    let decoded =
        read_vdb_with_transform(&path, transform).expect("read back with the same transform");
    assert_eq!(decoded.grid.size, grid.size, "grid shape is unchanged");
    assert!(
        (decoded.grid.cell_size - grid.cell_size).abs() < 1.0e-6,
        "cell size is back in metres: {}",
        decoded.grid.cell_size
    );
    assert_eq!(
        decoded.volume.density, density,
        "density cells are unchanged"
    );
    assert_eq!(
        decoded.volume.temperature, temperature,
        "temperature cells are unchanged"
    );
    assert_eq!(
        decoded.fuel_values.as_deref(),
        Some(fuel.as_slice()),
        "fuel cells are unchanged"
    );
    assert_eq!(
        decoded.volume.velocity, velocity,
        "velocity cells are unchanged"
    );

    // A plain read sees the raw file: the Y and Z axes are swapped and the
    // stored voxel size is 0.125 / 0.01 = 12.5 units.
    let raw = read_vdb(&path).expect("raw read");
    assert_eq!(raw.grid.size, [8, 6, 12]);
    assert!((raw.grid.cell_size - 12.5).abs() < 1.0e-4);
}

/// Writes the two sample files in `examples/`. Run once after changing a sample:
/// `cargo test -p openember-io --test vdb_roundtrip write_examples -- --ignored`.
#[test]
#[ignore]
fn write_examples() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    std::fs::create_dir_all(&dir).expect("examples dir");
    let velocity_grid = Grid {
        size: [24, 24, 24],
        cell_size: 0.09,
    };
    let velocity_volume = swirl(velocity_grid);
    write_vdb(&dir.join("velocity.vdb"), &velocity_grid, &velocity_volume).expect("velocity");
    write_level_set(&dir.join("levelset.vdb"), level_set_grid(32));
}

#[test]
fn the_example_files_read_with_the_expected_grids() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let plume = read_vdb(&dir.join("plume.vdb")).expect("plume.vdb");
    assert_eq!(plume.grid.size, [32, 32, 32]);
    assert_eq!(plume.density.name, "density");
    assert_eq!(plume.density.grid_class, "fog volume");
    assert!(plume.temperature.is_some());
    assert!(plume.velocity.is_none());

    let velocity = read_vdb(&dir.join("velocity.vdb")).expect("velocity.vdb");
    assert_eq!(velocity.grid.size, [24, 24, 24]);
    assert_eq!(velocity.velocity.expect("velocity info").name, "velocity");
    assert!(velocity.volume.velocity.iter().any(|v| v != &[0.0; 3]));
    assert!(velocity.volume.density.iter().any(|v| *v > 0.0));

    let level = read_vdb(&dir.join("levelset.vdb")).expect("levelset.vdb");
    assert_eq!(level.grid.size, [32, 32, 32]);
    assert_eq!(level.density.grid_class, "level set");
    assert_eq!(level.density.name, "levelset");
    assert!(level.volume.density.iter().any(|v| *v < 0.0));
}

#[test]
fn extreme_unit_scales_are_rejected_instead_of_writing_unusable_transforms() {
    let grid = Grid {
        size: [1, 1, 1],
        cell_size: 0.1,
    };
    let tiny = VdbTransform {
        unit_scale: 1.0e-40,
        up_axis: VdbUpAxis::Y,
    };
    let error = encode_vdb_compact_with_transform(&grid, &[0.0], &[0.0], 0.0, tiny)
        .expect_err("tiny unit scale must not encode an infinite voxel size");
    assert!(
        matches!(error, openember_io::ExportError::VdbEncode { .. }),
        "unexpected error: {error:?}"
    );

    let large_grid = Grid {
        size: [1, 1, 1],
        cell_size: 12.5,
    };
    let bytes = encode_vdb(&large_grid, &plume(large_grid), 0.0).expect("default encode");
    let huge = VdbTransform {
        unit_scale: 3.0e38,
        up_axis: VdbUpAxis::Y,
    };
    let error = decode_vdb_with_transform(&bytes, huge)
        .expect_err("huge unit scale must not decode an infinite cell size");
    assert!(
        matches!(error, openember_io::ExportError::VdbUnsupported { .. }),
        "unexpected error: {error:?}"
    );
}

#[test]
fn import_rejects_non_finite_zero_and_underflowing_unit_scales() {
    let grid = Grid {
        size: [1, 1, 1],
        cell_size: 0.1,
    };
    let bytes = encode_vdb(&grid, &plume(grid), 0.0).expect("default encode");
    for (unit_scale, label) in [
        (f32::NAN, "NaN"),
        (f32::INFINITY, "infinity"),
        (f32::NEG_INFINITY, "negative infinity"),
        (0.0, "zero"),
        (-0.01, "negative"),
    ] {
        let transform = VdbTransform {
            unit_scale,
            up_axis: VdbUpAxis::Y,
        };
        let error = decode_vdb_with_transform(&bytes, transform)
            .expect_err(&format!("{label} unit scale must be rejected"));
        assert!(
            matches!(error, openember_io::ExportError::VdbUnsupported { .. }),
            "{label}: unexpected error {error:?}"
        );
    }
    // A positive unit scale so tiny that the scaled voxel size underflows to
    // zero is rejected by the same finite/positive check as the export.
    let underflow = VdbTransform {
        unit_scale: 1.0e-45,
        up_axis: VdbUpAxis::Y,
    };
    let error = decode_vdb_with_transform(&bytes, underflow)
        .expect_err("zero scaled voxel size must be rejected");
    assert!(
        matches!(error, openember_io::ExportError::VdbUnsupported { .. }),
        "underflow: unexpected error {error:?}"
    );
}
