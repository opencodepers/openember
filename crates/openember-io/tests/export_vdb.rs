//! A VDB sequence writes one real OpenVDB file per frame.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use openember_core::{Grid, Volume};
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

const GRID: Grid = Grid {
    size: [8, 8, 8],
    cell_size: 0.1,
};

struct Clouds {
    frame: u32,
}

impl FrameSource for Clouds {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        self.frame = index;
        let cells = GRID.cell_count();
        let volume = Volume {
            density: vec![0.5 + index as f32 * 0.1; cells],
            temperature: vec![1.0; cells],
            velocity: vec![[0.0, 0.0, 0.0]; cells],
        };
        Ok(Frame {
            width: 8,
            height: 8,
            volume: Some(volume),
            grid: Some(GRID),
            ..Frame::default()
        })
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-export-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_frame_becomes_a_vdb_file() {
    let folder = scratch("vdb");
    let settings = ExportSettings {
        start: 0,
        end: 1,
        width: 8,
        height: 8,
        format: Format::Vdb,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    let mut source = Clouds { frame: 0 };
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2);
    for path in &outcome.files {
        let bytes = std::fs::read(path).expect("read vdb");
        assert_eq!(&bytes[0..4], &[0x20, 0x42, 0x44, 0x56], "VDB magic");
        assert!(bytes.len() > 1000, "a tree is inside");
        assert_eq!(path.extension().unwrap(), "vdb");
    }
    // The two frames hold different density, so the files differ.
    let first = std::fs::read(&outcome.files[0]).expect("first");
    let second = std::fs::read(&outcome.files[1]).expect("second");
    assert_ne!(first, second);
    let _ = std::fs::remove_dir_all(folder);
}

/// A frame that carries one extra grid beside the main one.
struct TwoGrids;

impl FrameSource for TwoGrids {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        let cells = GRID.cell_count();
        let volume = Volume {
            density: vec![0.5; cells],
            temperature: vec![1.0; cells],
            velocity: vec![[0.0, 0.0, 0.0]; cells],
        };
        // A half-size grid of the same box: its voxels are twice as wide.
        let half = Grid {
            size: [4, 4, 4],
            cell_size: 0.2,
        };
        let half_cells = half.cell_count();
        let mut coarse = Volume {
            density: vec![0.0; half_cells],
            temperature: vec![0.0; half_cells],
            velocity: vec![[0.0, 0.0, 0.0]; half_cells],
        };
        coarse.density[21] = 1.0;
        let _ = index;
        Ok(Frame {
            width: 8,
            height: 8,
            volume: Some(volume),
            grid: Some(GRID),
            extras: vec![openember_io::export::ExtraVolume {
                name: "density".to_string(),
                grid: half,
                volume: coarse,
            }],
            ..Frame::default()
        })
    }
}

#[test]
fn an_extra_grid_writes_its_own_file_at_its_own_voxel_size() {
    use OpenVDB_rs::io::read_file;

    let folder = scratch("vdb-extra");
    let settings = ExportSettings {
        start: 0,
        end: 0,
        width: 8,
        height: 8,
        format: Format::Vdb,
        name: "scene".to_string(),
        folder: folder.clone(),
        extra_grids: vec!["density".to_string()],
        ..ExportSettings::default()
    };
    let mut source = TwoGrids;
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2, "the main grid and the extra one");
    let main = outcome
        .files
        .iter()
        .find(|path| path.file_name().unwrap() == "scene_0000.vdb")
        .expect("the main file keeps its name");
    let extra = outcome
        .files
        .iter()
        .find(|path| path.file_name().unwrap() == "scene_0000_density.vdb")
        .expect("the extra file is named after the grid");
    for path in [main, extra] {
        let bytes = std::fs::read(path).expect("read vdb");
        assert_eq!(&bytes[0..4], &[0x20, 0x42, 0x44, 0x56], "VDB magic");
    }
    // Read both back: each keeps its own voxel size and the bounds of its data.
    let (_meta, main_grids) = read_file(main).expect("read main");
    let (_meta, extra_grids) = read_file(extra).expect("read extra");
    let main_density = &main_grids[0];
    let extra_density = &extra_grids[0];
    let main_size = main_density.transform().voxel_size();
    let extra_size = extra_density.transform().voxel_size();
    println!("main voxel {main_size:?}, extra voxel {extra_size:?}");
    assert!(
        (main_size.x() - 0.1).abs() < 1.0e-6,
        "main voxel {main_size:?}"
    );
    assert!(
        (extra_size.x() - 0.2).abs() < 1.0e-6,
        "extra voxel {extra_size:?}"
    );
    // The extra grid's one lit cell sits inside its own 4³ index space, so its
    // box is one cell and it lies within the grid it was written from.
    let any: &OpenVDB_rs::grid::AnyGrid = extra_density;
    let OpenVDB_rs::grid::AnyGrid::Float(coarse) = any else {
        panic!("the extra density grid should be float");
    };
    let mut low = [i32::MAX; 3];
    let mut high = [i32::MIN; 3];
    for (coord, _value) in coarse.tree().active_voxels() {
        let xyz = [coord.x(), coord.y(), coord.z()];
        for axis in 0..3 {
            low[axis] = low[axis].min(xyz[axis]);
            high[axis] = high[axis].max(xyz[axis]);
        }
    }
    println!(
        "extra bounds {low:?} to {high:?}, meta {:?}",
        extra_density.metadata().get("file_bbox_max")
    );
    assert_eq!(low, [0, 0, 0], "the extra box starts at its own origin");
    // The extra file's own bounds are the 4³ grid's, not the main 8³ grid's.
    let bbox = |grid: &OpenVDB_rs::grid::AnyGrid| {
        grid.metadata()
            .get("file_bbox_max")
            .map(|value| format!("{value:?}"))
    };
    assert_eq!(bbox(extra_density), Some("Vec3i([3, 3, 3])".to_string()));
    assert_eq!(bbox(main_density), Some("Vec3i([7, 7, 7])".to_string()));
    let _ = std::fs::remove_dir_all(folder);
}

/// A frame with density, fuel, age and velocity, to check field selection.
struct Fuelled;

impl FrameSource for Fuelled {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        let cells = GRID.cell_count();
        let volume = Volume {
            density: vec![0.0; cells],
            temperature: vec![0.0; cells],
            velocity: vec![[0.0, 0.0, 0.0]; cells],
        };
        let mut fuel = vec![0.0f32; cells];
        fuel[0] = 0.25 + index as f32 * 0.25;
        fuel[1] = 1.0;
        let mut age = vec![0.0f32; cells];
        age[0] = 2.5 + index as f32 * 0.5;
        age[2] = 4.0;
        Ok(Frame {
            width: 8,
            height: 8,
            volume: Some(volume),
            grid: Some(GRID),
            fuel: Some(fuel),
            age: Some(age),
            ..Frame::default()
        })
    }
}

#[test]
fn selected_fields_write_one_grid_each_and_round_trip_exactly() {
    let folder = scratch("vdb-fields");
    let settings = ExportSettings {
        start: 0,
        end: 1,
        width: 8,
        height: 8,
        format: Format::Vdb,
        folder: folder.clone(),
        vdb_fields: vec![
            openember_io::VdbField::Density,
            openember_io::VdbField::Fuel,
        ],
        ..ExportSettings::default()
    };
    let mut source = Fuelled;
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2, "one file per frame");
    for (frame, path) in outcome.files.iter().enumerate() {
        assert_eq!(
            path.parent(),
            Some(folder.as_path()),
            "files land in the destination folder"
        );
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(&format!("_{frame:04}.vdb"))
        );
        let decoded = openember_io::read_vdb(path).expect("read back");
        assert_eq!(decoded.grid.size, [8, 8, 8]);
        assert!((decoded.grid.cell_size - 0.1).abs() < 1.0e-6);
        assert!(
            decoded.temperature.is_none(),
            "unticked temperature grid is absent"
        );
        assert!(
            decoded.velocity.is_none(),
            "unticked velocity grid is absent"
        );
        let fuel = decoded.fuel_values.expect("fuel grid is present");
        assert_eq!(fuel[0], 0.25 + frame as f32 * 0.25, "fuel is bit exact");
        assert_eq!(fuel[1], 1.0);
        assert_eq!(decoded.volume.density, vec![0.0; GRID.cell_count()]);
    }
    let first = std::fs::read(&outcome.files[0]).expect("first");
    let second = std::fs::read(&outcome.files[1]).expect("second");
    assert_ne!(first, second, "each frame writes its own file");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn an_extra_grid_left_unticked_writes_no_file() {
    let folder = scratch("vdb-extra-off");
    let settings = ExportSettings {
        start: 0,
        end: 0,
        width: 8,
        height: 8,
        format: Format::Vdb,
        name: "scene".to_string(),
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    let mut source = TwoGrids;
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 1, "the main grid alone");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn selected_age_field_writes_an_age_grid_with_its_values() {
    let folder = scratch("vdb-age");
    let settings = ExportSettings {
        start: 0,
        end: 1,
        width: 8,
        height: 8,
        format: Format::Vdb,
        folder: folder.clone(),
        vdb_fields: vec![openember_io::VdbField::Density, openember_io::VdbField::Age],
        ..ExportSettings::default()
    };
    let mut source = Fuelled;
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2, "one file per frame");
    for (frame, path) in outcome.files.iter().enumerate() {
        let decoded = openember_io::read_vdb(path).expect("read back");
        assert!(decoded.fuel.is_none(), "unticked fuel grid is absent");
        assert!(
            decoded.temperature.is_none(),
            "unticked temperature grid is absent"
        );
        let age = decoded.age_values.expect("age grid is present");
        assert_eq!(age[0], 2.5 + frame as f32 * 0.5, "age is bit exact");
        assert_eq!(age[2], 4.0);
        assert_eq!(
            decoded.age.as_ref().map(|info| info.name.as_str()),
            Some("age")
        );
    }
    let _ = std::fs::remove_dir_all(folder);
}
