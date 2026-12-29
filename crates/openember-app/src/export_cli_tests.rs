//! Tests of the export flags, through the real exporter and a fake source.

use super::*;
use openember_io::export::{
    Aov, AovImage, ExportSettings, Format, Frame, FrameSource, Progress, export,
};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

struct Fake {
    width: u32,
    height: u32,
}

impl FrameSource for Fake {
    fn frame(&mut self, _index: u32) -> Result<Frame, openember_io::export::ExportFailure> {
        let pixels = (self.width * self.height * 4) as usize;
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgba8: vec![200; pixels],
            aovs: Aov::ALL
                .iter()
                .enumerate()
                .map(|(index, aov)| AovImage {
                    name: aov.name().to_string(),
                    width: self.width,
                    height: self.height,
                    rgba8: vec![((index + 1) * 37 + _index as usize) as u8; pixels],
                })
                .collect(),
            ..Default::default()
        })
    }
}

fn request(kind: &str, flags: &[&str], folder: &std::path::Path) -> Request {
    let mut request = Request::defaults(kind).expect("a format");
    request.settings.folder = folder.to_path_buf();
    let args: Vec<String> = flags.iter().map(|flag| flag.to_string()).collect();
    apply_flags(&mut request, &args).expect("flags");
    request
}

fn run(settings: &ExportSettings) -> Vec<String> {
    let cancel = AtomicBool::new(false);
    let mut source = Fake {
        width: settings.width,
        height: settings.height,
    };
    let outcome = export(settings, &mut source, &cancel, &mut |_: Progress| {}).expect("run");
    let mut names: Vec<String> = outcome
        .files
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

#[test]
fn a_sequence_writes_one_file_per_frame() {
    let root = std::env::temp_dir().join(format!("openember-cli-seq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "sequence",
        &[
            "--start",
            "1",
            "--end",
            "4",
            "--pattern",
            "shot_{frame:04}.png",
        ],
        &root,
    );
    assert_eq!(request.settings.format, Format::Png);
    let names = run(&request.settings);
    assert_eq!(
        names,
        vec![
            "shot_0001.png".to_string(),
            "shot_0002.png".into(),
            "shot_0003.png".into(),
            "shot_0004.png".into(),
        ]
    );
    let folder = request.settings.run_folder();
    assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 5);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_flipbook_writes_one_atlas_a_sidecar_and_a_manifest() {
    let root = std::env::temp_dir().join(format!("openember-cli-flip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "flipbook",
        &[
            "--start",
            "1",
            "--end",
            "4",
            "--columns",
            "2",
            "--rows",
            "2",
        ],
        &root,
    );
    assert_eq!(request.settings.format, Format::Flipbook);
    assert_eq!(request.settings.frames(), 4);
    let names = run(&request.settings);
    assert_eq!(
        names,
        vec![
            "plume_4x4_0001.json".to_string(),
            "plume_4x4_0001.png".into(),
        ],
        "one atlas and one sidecar"
    );
    let folder = request.settings.run_folder();
    assert!(folder.join("manifest.json").is_file());
    assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 3);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_short_flipbook_keeps_the_grid_and_says_the_count() {
    let root = std::env::temp_dir().join(format!("openember-cli-grid-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "flipbook",
        &[
            "--start",
            "1",
            "--end",
            "3",
            "--columns",
            "2",
            "--rows",
            "2",
            "--size",
            "4x2",
        ],
        &root,
    );
    let names = run(&request.settings);
    assert_eq!(names.len(), 2);
    let folder = request.settings.run_folder();
    let bytes = std::fs::read(folder.join("plume_4x4_0001.png")).expect("atlas");
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!((width, height), (8, 4), "two cells across, two down");
    let sidecar = std::fs::read_to_string(folder.join("plume_4x4_0001.json")).expect("json");
    let packed: String = sidecar.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(packed.contains("\"count\":3"), "{packed}");
    assert!(packed.contains("\"columns\":2"), "{packed}");
    assert!(packed.contains("\"rows\":2"), "{packed}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_out_path_is_used_exactly() {
    let mut request = Request::defaults("sequence").expect("a format");
    let args = vec![
        "--out".to_string(),
        "/tmp/openember-out/seq".to_string(),
        "--end".to_string(),
        "2".to_string(),
    ];
    apply_flags(&mut request, &args).expect("flags");
    assert_eq!(request.settings.folder, PathBuf::from("/tmp/openember-out"));
    assert_eq!(
        request.settings.run_folder(),
        PathBuf::from("/tmp/openember-out/seq")
    );

    let mut flip = Request::defaults("flipbook").expect("a format");
    let args = vec![
        "--out".to_string(),
        "/tmp/openember-out/atlas.png".to_string(),
    ];
    apply_flags(&mut flip, &args).expect("flags");
    assert_eq!(flip.settings.pattern, "{name}.{ext}");
    assert_eq!(flip.settings.folder, PathBuf::from("/tmp/openember-out"));
    assert_eq!(
        flip.settings.run_folder(),
        PathBuf::from("/tmp/openember-out/atlas")
    );
    assert_eq!(flip.settings.name, "atlas");
}

#[test]
fn a_bad_number_names_the_flag() {
    let mut request = Request::defaults("sequence").expect("a format");
    let args = vec!["--columns".to_string(), "four".to_string()];
    let error = apply_flags(&mut request, &args).expect_err("an error");
    assert!(error.contains("--columns"), "{error}");
}

#[test]
fn a_project_flag_loads_the_ember_document_and_keeps_the_run_flags() {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/samples/campfire-night.ember");
    let mut request = Request::defaults("mp4").expect("a format");
    let args = vec![
        "--project".to_string(),
        project.display().to_string(),
        "--out".to_string(),
        "/tmp/openember-out/launch-clip.mp4".to_string(),
        "--start".to_string(),
        "0".to_string(),
        "--end".to_string(),
        "599".to_string(),
        "--fps".to_string(),
        "60".to_string(),
        "--size".to_string(),
        "1920x1080".to_string(),
    ];
    apply_flags(&mut request, &args).expect("flags");
    assert_eq!(request.document.name, "campfire-night");
    assert_eq!(request.settings.format, Format::Mp4);
    assert_eq!(request.settings.frames(), 600);
    assert_eq!(request.settings.fps, 60);
    assert_eq!(
        (request.settings.width, request.settings.height),
        (1920, 1080)
    );
    assert_eq!(request.settings.name, "launch-clip");
    assert_eq!(
        request.settings.run_folder(),
        std::path::Path::new("/tmp/openember-out/launch-clip")
    );
    let bad = Request::defaults("mp4").expect("a format");
    let mut bad = bad;
    assert!(
        apply_flags(
            &mut bad,
            &[
                "--project".to_string(),
                "/tmp/does-not-exist.ember".to_string()
            ]
        )
        .is_err()
    );
}

#[test]
fn the_aov_flag_repeats_and_all_expands_once() {
    let root = std::env::temp_dir().join(format!("openember-aov-flags-{}", std::process::id()));
    let request = request(
        "sequence",
        &[
            "--start",
            "1",
            "--end",
            "2",
            "--aov",
            "velocity",
            "--aov",
            "six_point",
            "--aov",
            "all",
            "--aov",
            "velocity",
        ],
        &root,
    );
    assert_eq!(
        request.settings.resolved_aovs(),
        vec![
            Aov::Velocity,
            Aov::SixPoint,
            Aov::Beauty,
            Aov::Emission,
            Aov::Density,
            Aov::Temperature,
            Aov::MotionVector,
            Aov::Depth,
            Aov::Normal,
            Aov::Shadow,
            Aov::Scattering,
            Aov::Fuel,
            Aov::Pressure,
        ],
        "first ask position is kept and repeats are dropped"
    );
    let mut bad = Request::defaults("sequence").expect("a format");
    let error = apply_flags(&mut bad, &["--aov".to_string(), "sparkle".to_string()])
        .expect_err("unknown AOV");
    assert!(error.contains("sparkle"), "{error}");
    assert!(error.contains("six-point"), "{error}");
}

#[test]
fn aov_sequences_write_beside_the_beauty_and_are_listed_in_the_manifest() {
    let root = std::env::temp_dir().join(format!("openember-aov-seq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "sequence",
        &[
            "--start",
            "1",
            "--end",
            "2",
            "--pattern",
            "shot_{frame:04}.png",
            "--aov",
            "all",
        ],
        &root,
    );
    let names = run(&request.settings);
    for aov in Aov::ALL {
        for frame in [1, 2] {
            let name = format!("shot_{frame:04}_{}.png", aov.name());
            assert!(names.contains(&name), "missing {name} in {names:?}");
        }
    }
    assert!(names.contains(&"shot_0001.png".to_string()));
    let folder = request.settings.run_folder();
    let manifest =
        openember_io::export::manifest::read(&folder.join("manifest.json")).expect("manifest");
    assert_eq!(manifest.aovs.len(), Aov::ALL.len());
    for entry in &manifest.aovs {
        assert!(Aov::from_name(&entry.name).is_some(), "{}", entry.name);
        assert_eq!(entry.frames, 2, "{} frames", entry.name);
        assert_eq!(entry.paths.len(), 2, "{} paths", entry.name);
        for path in &entry.paths {
            assert!(folder.join(path).is_file(), "{path} exists");
            assert!(path.contains(&entry.name), "{path} names the AOV");
        }
        let files: Vec<_> = manifest
            .files
            .iter()
            .filter(|file| file.path == entry.paths[0] || file.path == entry.paths[1])
            .collect();
        assert_eq!(files.len(), 2, "AOV files are in the file list too");
        assert!(files.iter().all(|file| file.frame.is_some()));
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn aov_files_are_byte_identical_across_two_runs_of_the_same_source() {
    let root = std::env::temp_dir().join(format!("openember-aov-bytes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let flags = [
        "--start",
        "0",
        "--end",
        "1",
        "--pattern",
        "shot_{frame:04}.png",
        "--aov",
        "all",
    ];
    let first = request("sequence", &flags, &root.join("first"));
    let second = request("sequence", &flags, &root.join("second"));
    run(&first.settings);
    run(&second.settings);
    let left = first.settings.run_folder();
    let right = second.settings.run_folder();
    for aov in Aov::ALL {
        for frame in [0u32, 1] {
            let name = openember_io::export::naming::aov_file_name(
                &first.settings.pattern,
                &first.settings.name,
                aov.name(),
                frame,
            );
            let a = std::fs::read(left.join(&name)).expect("first run AOV");
            let b = std::fs::read(right.join(&name)).expect("second run AOV");
            assert!(!a.is_empty(), "{name} is empty");
            assert_eq!(a, b, "{name} differs between two runs");
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The real scene source on the device: two exports of the same scene give
/// byte-identical AOV sequences, and every AOV image is a real picture.
#[test]
fn a_scene_aov_sequences_are_byte_identical_across_two_runs() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    if openember_gpu::headless().is_err() {
        println!("SKIP: no GPU adapter for the scene AOV test");
        return;
    }
    let root = std::env::temp_dir().join(format!("openember-aov-scene-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let document =
        crate::export_util::with_grid_resolution(&openember_graph::presets::plume_document(), 32)
            .expect("small grid");
    let mut settings = Request::defaults("sequence")
        .expect("sequence defaults")
        .settings;
    settings.start = 1;
    settings.end = 1;
    settings.width = 8;
    settings.height = 8;
    settings.quality = "low".to_string();
    settings.name = "aovscene".to_string();
    settings.pattern = "{name}_{frame:04}.{ext}".to_string();
    settings.aovs = openember_io::export::expand_aovs(&["all".to_string()]).expect("all");
    let mut bytes = Vec::new();
    for run in ["first", "second"] {
        let mut settings = settings.clone();
        settings.folder = root.join(run);
        let mut source =
            crate::export_source::SceneSource::new(&document, &settings).expect("scene source");
        let cancel = AtomicBool::new(false);
        let outcome = export(&settings, &mut source, &cancel, &mut |_: Progress| {})
            .expect("real scene export");
        let folder = outcome.folder;
        let manifest =
            openember_io::export::manifest::read(&folder.join("manifest.json")).expect("manifest");
        assert_eq!(manifest.aovs.len(), Aov::ALL.len());
        let mut round = Vec::new();
        for entry in &manifest.aovs {
            assert_eq!(entry.frames, 1);
            let path = folder.join(&entry.paths[0]);
            let data = std::fs::read(&path).expect("AOV file");
            assert!(data.len() > 64, "{} is a real PNG", entry.name);
            assert!(
                data.starts_with(&[0x89, b'P', b'N', b'G']),
                "{} is PNG",
                entry.name
            );
            round.push((entry.name.clone(), data));
        }
        bytes.push(round);
    }
    assert_eq!(
        bytes[0], bytes[1],
        "two runs of the same scene must write the same AOV bytes"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_mp4_without_ffmpeg_prints_one_plain_error() {
    let request = crate::export_run::Request::defaults("mp4").expect("mp4 defaults");
    let folder = std::env::temp_dir().join(format!("openember-mp4-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("temp dir");
    let mut request = request;
    request.settings.folder = folder.clone();
    if openember_io::export::mp4::available() {
        // The missing-binary message can only be observed when ffmpeg is not
        // on PATH, so this test skips on a machine that has ffmpeg. CI runners
        // have none and run the assertions below.
        let _ = std::fs::remove_dir_all(&folder);
        return;
    }
    let result = request.run();
    let error = result.expect_err("no ffmpeg means a clear error");
    assert_eq!(error, openember_io::export::mp4::MISSING);
    assert_eq!(error, "mp4 export needs ffmpeg; install it and try again");
    let left: Vec<_> = std::fs::read_dir(&folder).expect("dir").collect();
    assert!(left.is_empty(), "no folder and no empty file is written");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_fields_flag_chooses_vdb_grids() {
    let mut request = Request::defaults("vdb").expect("the VDB format");
    apply_flags(
        &mut request,
        &["--fields".to_string(), "density,fuel".to_string()],
    )
    .expect("valid fields");
    assert_eq!(
        request.settings.vdb_fields,
        [
            openember_io::VdbField::Density,
            openember_io::VdbField::Fuel
        ]
    );
    let error = apply_flags(
        &mut request,
        &["--fields".to_string(), "density,smoke".to_string()],
    )
    .expect_err("unknown field");
    assert!(error.contains("smoke"), "{error}");
}

#[test]
fn unit_scale_and_up_axis_flags_set_the_vdb_transform() {
    let mut request = Request::defaults("vdb").expect("the VDB format");
    apply_flags(
        &mut request,
        &[
            "--unit-scale".to_string(),
            "0.01".to_string(),
            "--up-axis".to_string(),
            "z".to_string(),
        ],
    )
    .expect("valid transform");
    assert_eq!(request.settings.vdb_unit_scale, 0.01);
    assert_eq!(request.settings.vdb_up_axis, openember_io::VdbUpAxis::Z);
    let error = apply_flags(
        &mut request,
        &["--unit-scale".to_string(), "0".to_string()],
    )
    .expect_err("zero scale");
    assert!(error.contains("--unit-scale"), "{error}");
    let error = apply_flags(
        &mut request,
        &["--up-axis".to_string(), "x".to_string()],
    )
    .expect_err("bad axis");
    assert!(error.contains("--up-axis"), "{error}");
}
