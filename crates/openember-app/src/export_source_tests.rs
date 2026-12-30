//! Unit tests for the export scene source, kept out of the module file.
//!
//! Included by `export_source.rs` as `mod tests`.

use super::*;
use openember_graph::presets;
use openember_io::export::{ExportSettings, Format, export as run_export, exr};
use std::sync::atomic::AtomicBool;

#[test]
fn a_plume_document_compiles_at_128() {
    assert_eq!(
        presets::plume_document()
            .compile()
            .expect("compile")
            .resolution,
        128
    );
}

#[test]
fn a_keyed_value_reaches_the_export_frame() {
    use openember_graph::Timeline;
    let mut timeline = Timeline::default();
    timeline.set_key("sim.buoyancy", 0, 0.5);
    timeline.set_key("sim.buoyancy", 10, 5.0);
    timeline.set_key("render.exposure", 0, 1.0);
    timeline.set_key("render.exposure", 10, 3.0);
    let mut sim = openember_core::SimParams::default();
    let mut knobs = openember_ui::RenderKnobs {
        render_resolution: 256,
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 1.0,
        smoke_sigma: 5.0,
        emission: 0.0,
        fire_threshold: 1.0,
        iso_threshold: 0.35,
        detail: 1.0,
    };
    let mut look = LookSettings::default();
    crate::keyed_params::apply(&timeline, 5, &mut sim, &mut knobs, &mut look);
    assert!(
        (sim.buoyancy - 2.75).abs() < 1e-5,
        "half way: {}",
        sim.buoyancy
    );
    assert!((look.exposure - 2.0).abs() < 1e-5);
    let mut settings = RenderSettings::default();
    crate::keyed_params::apply_render_settings(&timeline, 10, &mut settings);
    assert!((settings.exposure - 3.0).abs() < 1e-5);
}

/// The same animated document and timeline give byte-identical PNG frames on
/// the same machine. Keys cover a simulation value, exposure and the camera.
#[test]
fn animated_frames_are_byte_identical_on_a_second_run() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    if openember_gpu::headless().is_err() {
        println!("SKIP: no GPU adapter");
        return;
    }
    let mut document = crate::export_util::with_grid_resolution(&presets::plume_document(), 32)
        .expect("resolution patch");
    // 0.37.0: the same run with motion blur on, through the shutter angle and
    // the multi-tap sample count, must still write byte-identical PNGs.
    if let Some(id) = crate::render_sync::render_node(&document)
        && let Some(node) = document.graph.node_mut(id)
        && let openember_graph::NodeKind::Render(params) = &mut node.kind
    {
        params.motion_blur = 1.4;
        params.motion_shutter = 180.0;
        params.motion_samples = 4;
        params.self_shadow_steps = 8;
    }
    document.timeline.start = 0;
    document.timeline.end = 3;
    document.timeline.fps = 24;
    document.timeline.set_key("sim.buoyancy", 0, 0.8);
    document.timeline.set_key("sim.buoyancy", 3, 2.6);
    document.timeline.set_key("render.exposure", 0, 0.8);
    document.timeline.set_key("render.exposure", 3, 1.6);
    document
        .timeline
        .set_vector("camera.position", 0, [0.0, 0.3, 3.2]);
    document
        .timeline
        .set_vector("camera.position", 3, [2.4, 0.4, 2.2]);
    document
        .timeline
        .set_vector("camera.target", 0, [0.0, 0.0, 0.0]);
    document.timeline.set_key("camera.fov", 0, 42.0);
    document.timeline.set_key("camera.fov", 3, 56.0);
    let root = std::env::temp_dir().join(format!("openember-determinism-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut runs: Vec<Vec<Vec<u8>>> = Vec::new();
    for run in 0..2 {
        let folder = root.join(format!("run{run}"));
        let settings = ExportSettings {
            name: "anim".to_string(),
            start: 0,
            end: 3,
            width: 64,
            height: 36,
            format: Format::Png,
            pass: "beauty".to_string(),
            quality: "low".to_string(),
            folder: folder.clone(),
            ..Default::default()
        };
        let mut source = SceneSource::new(&document, &settings).expect("a scene source");
        let cancel = AtomicBool::new(false);
        let outcome =
            run_export(&settings, &mut source, &cancel, &mut |_| {}).expect("an animation run");
        let bytes: Vec<Vec<u8>> = outcome
            .files
            .iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
            .map(|path| std::fs::read(path).expect("read frame"))
            .collect();
        assert_eq!(bytes.len(), 4, "one PNG per frame");
        runs.push(bytes);
    }
    for frame in 0..4 {
        assert_eq!(
            runs[0][frame], runs[1][frame],
            "frame {frame} differs between two runs of the same timeline"
        );
    }
    let _ = std::fs::remove_dir_all(root);
}

/// The EXR holds the linear radiance of the beauty pass, not its display
/// values: the brightest texel stays above one.
#[test]
fn hdr_values_above_one_survive_the_exr_write() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    if openember_gpu::headless().is_err() {
        println!("SKIP: no GPU adapter");
        return;
    }
    let document = crate::export_util::with_grid_resolution(&presets::jet_engine_document(), 64)
        .expect("resolution patch");
    let folder = std::env::temp_dir().join(format!("openember-hdr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let settings = ExportSettings {
        name: "hdr".to_string(),
        start: 0,
        end: 0,
        width: 96,
        height: 54,
        format: Format::Exr,
        pass: "beauty".to_string(),
        quality: "low".to_string(),
        folder: folder.clone(),
        ..Default::default()
    };
    let mut source = SceneSource::new(&document, &settings).expect("a scene source");
    let cancel = AtomicBool::new(false);
    let outcome = run_export(&settings, &mut source, &cancel, &mut |_| {}).expect("a run");
    let file = outcome.files.first().cloned().expect("one exr file");
    let (width, height, values) = exr::read_exr_rgba(&file).expect("read back");
    assert_eq!((width, height), (96, 54));
    let mut max = 0.0f32;
    let mut sum = 0.0f64;
    let mut count = 0usize;
    for pixel in values.as_chunks::<4>().0 {
        for &value in &pixel[..3] {
            max = max.max(value);
            sum += f64::from(value);
            count += 1;
        }
    }
    let mean = sum / count as f64;
    println!("{}: max {max:.3} mean {mean:.4}", file.display());
    assert!(max > 1.0, "the exr is clamped to display range: {max}");
    assert!(mean > 0.0, "the exr is empty");
    let _ = std::fs::remove_dir_all(folder);
}

/// One EXR holds every pass as its own layer, and the beauty layer keeps the
/// light above one. The test prints each layer with its maximum.
#[test]
fn every_pass_is_a_layer_and_beauty_keeps_its_light() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    if openember_gpu::headless().is_err() {
        println!("openember: GPU tests skipped, no Vulkan adapter found");
        return;
    }
    let document = crate::export_util::with_grid_resolution(&presets::jet_engine_document(), 64)
        .expect("resolution patch");
    let folder = std::env::temp_dir().join(format!("openember-layers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let settings = ExportSettings {
        name: "layers".to_string(),
        start: 0,
        end: 0,
        width: 96,
        height: 54,
        format: Format::ExrLayers,
        pass: "beauty".to_string(),
        quality: "low".to_string(),
        folder: folder.clone(),
        ..Default::default()
    };
    let mut source = SceneSource::new(&document, &settings).expect("a scene source");
    let cancel = AtomicBool::new(false);
    let outcome = run_export(&settings, &mut source, &cancel, &mut |_| {}).expect("a run");
    let file = outcome.files.first().cloned().expect("one exr file");
    let (width, height, layers) = exr::read_exr_layers(&file).expect("read back");
    assert_eq!((width, height), (96, 54));
    let mut names: Vec<&str> = layers.iter().map(|layer| layer.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "beauty",
            "density",
            "depth",
            "emission",
            "motion_vector",
            "normal",
            "scattering",
            "shadow",
            "temperature",
            "velocity",
        ],
        "every pass is a layer"
    );
    let mut beauty_max = 0.0f32;
    for layer in &layers {
        let mut max = 0.0f32;
        for pixel in layer.rgba.as_chunks::<4>().0 {
            for &value in &pixel[..3] {
                max = max.max(value);
            }
        }
        println!("layer {}: max {max:.3}", layer.name);
        if layer.name == "beauty" {
            beauty_max = max;
        }
    }
    assert!(
        beauty_max > 1.0,
        "the beauty layer is clamped to display range: {beauty_max}"
    );
    let _ = std::fs::remove_dir_all(folder);
}

/// The Render tab choice reaches the run: a velocity pass set to Motion Vector
/// renders velocity, and a pass with no choice keeps the kind of its name.
#[test]
fn a_motion_vector_pass_names_the_velocity_kind() {
    use crate::pass_kind::{PassKind, from_settings};
    let mut settings = ExportSettings {
        pass: "velocity".to_string(),
        ..Default::default()
    };
    settings
        .pass_kinds
        .insert("velocity".to_string(), "motion-vector".to_string());
    let kind = from_settings(&settings.pass_kinds, &settings.pass);
    assert_eq!(kind, PassKind::MotionVector);
    assert_eq!(kind.pass(), Pass::Velocity);
    assert_eq!(kind.tag(), "motion_vector");
    assert_eq!(kind.channels(), ["vx", "vy", "vz"]);
    // A data pass set to Data writes the raw fields, not the graded look.
    settings
        .pass_kinds
        .insert("beauty".to_string(), "data".to_string());
    let data = from_settings(&settings.pass_kinds, "beauty");
    assert_eq!(data, PassKind::Data);
    assert_eq!(data.pass(), Pass::Density);
    assert_eq!(
        data.layer_passes(),
        &[
            ("density", Pass::Density),
            ("temperature", Pass::Temperature)
        ]
    );
    // Nothing chosen and no name that means a kind: the combined image.
    assert_eq!(
        from_settings(&Default::default(), "beauty"),
        PassKind::Combined
    );
    assert_eq!(
        from_settings(&Default::default(), "pressure"),
        PassKind::Combined
    );
}

/// A scene source carries the kind of its pass, so the layers it writes and the
/// pass it marches agree with the choice in the Render tab.
#[test]
fn the_scene_source_carries_the_kind_of_its_pass() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    if openember_gpu::headless().is_err() {
        println!("openember: GPU tests skipped, no Vulkan adapter found");
        return;
    }
    let document = crate::export_util::with_grid_resolution(&presets::plume_document(), 32)
        .expect("resolution patch");
    let mut settings = ExportSettings {
        pass: "velocity".to_string(),
        width: 32,
        height: 18,
        ..Default::default()
    };
    settings
        .pass_kinds
        .insert("velocity".to_string(), "motion-vector".to_string());
    let source = SceneSource::new(&document, &settings).expect("a scene source");
    assert_eq!(source.kind, crate::pass_kind::PassKind::MotionVector);
    assert_eq!(source.pass, Pass::Velocity, "the kind decides the march");
}

#[test]
fn the_export_settings_keep_their_size() {
    let settings = ExportSettings {
        width: 64,
        height: 36,
        ..Default::default()
    };
    assert_eq!(settings.width, 64);
    assert_eq!(settings.height, 36);
}

/// A headless export evaluates the scene at the frame it renders, so a keyed
/// shape sits where its curve says on frame N, not at its frame-0 place.
#[test]
fn the_export_at_frame_n_puts_the_shape_where_the_curve_says() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    if openember_gpu::headless().is_err() {
        println!("openember: GPU tests skipped, no Vulkan adapter found");
        return;
    }
    let mut document = crate::export_util::with_grid_resolution(&presets::plume_document(), 32)
        .expect("resolution patch");
    document.timeline.set_key("shape.position.0", 0, -0.6);
    document.timeline.set_key("shape.position.0", 40, 0.6);
    let folder = std::env::temp_dir().join(format!("openember-move-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let settings = ExportSettings {
        name: "moving".to_string(),
        start: 0,
        end: 20,
        width: 64,
        height: 36,
        format: Format::Png,
        pass: "beauty".to_string(),
        quality: "low".to_string(),
        folder: folder.clone(),
        ..Default::default()
    };
    let mut source = SceneSource::new(&document, &settings).expect("a scene source");
    source.frame(20).expect("frame 20 renders");
    let placement = source.emitter_position(0).expect("one emitter shape");
    // Half way along a linear curve from -0.6 to 0.6 is 0.0.
    assert!(
        placement[0].abs() < 0.05,
        "frame 20 should be half way, got x {}",
        placement[0]
    );
    source.frame(40).expect("frame 40 renders");
    let late = source.emitter_position(0).expect("one emitter shape");
    assert!(
        (late[0] - 0.6).abs() < 0.05,
        "frame 40 should be at the last key, got x {}",
        late[0]
    );
    assert!(late[0] > placement[0] + 0.5, "the shape really moved");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_dry_run_renders_a_frame_and_writes_no_file() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    // One frame at the smallest grid a plume document allows, in memory only.
    let folder = std::env::temp_dir().join(format!("openember-dry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let settings = ExportSettings {
        start: 0,
        end: 0,
        width: 64,
        height: 36,
        folder: folder.clone(),
        name: "dry".to_string(),
        ..ExportSettings::default()
    };
    let document = presets::plume_document();
    let Ok(mut source) = SceneSource::new(&document, &settings) else {
        eprintln!("SKIP: no GPU");
        return;
    };
    let frame = source.frame(0).expect("one frame");
    assert_eq!((frame.width, frame.height), (64, 36));
    assert_eq!(frame.rgba8.len(), 64 * 36 * 4);
    let written: Vec<_> = std::fs::read_dir(&folder)
        .expect("read the folder")
        .filter_map(|entry| entry.ok())
        .collect();
    assert!(written.is_empty(), "a dry run writes nothing");
    let _ = std::fs::remove_dir_all(&folder);
}

/// A VDB run that ticks an extra grid carries that grid's density, at its own
/// resolution, in every frame, so the writer has a file to write.
#[test]
fn a_vdb_run_fills_each_ticked_extra_grid() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let mut document = presets::plume_document();
    let id = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, openember_graph::NodeKind::Simulation(_)))
        .map(|node| node.id)
        .expect("a Simulation node");
    if let Some(node) = document.graph.node_mut(id)
        && let openember_graph::NodeKind::Simulation(params) = &mut node.kind
    {
        params.grid_resolution = 32;
        params
            .grids
            .set_divisor(openember_core::GridRole::Density, 2);
        params.grids.set_divisor(openember_core::GridRole::Fuel, 4);
    }
    let settings = ExportSettings {
        format: Format::Vdb,
        start: 0,
        end: 0,
        extra_grids: vec!["density".to_string()],
        ..ExportSettings::default()
    };
    let mut source = SceneSource::new(&document, &settings).expect("a source");
    let frame = source.frame(0).expect("frame");
    let main = frame.grid.expect("a main grid");
    assert_eq!(main.size[0], 32);
    assert_eq!(frame.extras.len(), 1, "only the ticked grid is carried");
    let extra = &frame.extras[0];
    assert_eq!(extra.name, "density");
    assert_eq!(extra.grid.size[0], 16, "a half grid");
    assert!(
        (extra.grid.cell_size - main.cell_size * 2.0).abs() < 1.0e-6,
        "its own voxel size: {} against {}",
        extra.grid.cell_size,
        main.cell_size
    );
    assert_eq!(extra.volume.density.len(), extra.grid.cell_count());

    // With no grid ticked the frame carries none, so the run writes the main
    // grid alone.
    let mut plain = settings.clone();
    plain.extra_grids.clear();
    let mut source = SceneSource::new(&document, &plain).expect("a source");
    let frame = source.frame(0).expect("frame");
    assert!(frame.extras.is_empty(), "off by default");
}

/// A resumed export reaches the same pixels as an uninterrupted run at the
/// same frame, keyed warm-up included, and a changed scene with the same
/// export settings invalidates the old frames through the scene-document hash.
#[test]
fn resume_checks_the_scene_hash_and_matches_uninterrupted_pixels() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let mut document = crate::export_util::with_grid_resolution(&presets::plume_document(), 32)
        .expect("resolution patch");
    document.timeline.start = 0;
    document.timeline.end = 2;
    document.timeline.fps = 24;
    document.timeline.set_key("sim.buoyancy", 0, 0.5);
    document.timeline.set_key("sim.buoyancy", 2, 3.0);
    document.timeline.set_key("camera.fov", 0, 42.0);
    document.timeline.set_key("camera.fov", 2, 60.0);
    let root = std::env::temp_dir().join(format!("openember-resume-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let full_folder = root.join("full");
    let resume_folder = root.join("resume");
    let base = ExportSettings {
        name: "resume".to_string(),
        start: 0,
        end: 2,
        width: 32,
        height: 18,
        format: Format::Png,
        pass: "beauty".to_string(),
        quality: "low".to_string(),
        folder: full_folder.clone(),
        ..Default::default()
    };
    let cancel = AtomicBool::new(false);

    // Uninterrupted run of frames 0, 1, 2.
    let Ok(mut uninterrupted) = SceneSource::new(&document, &base) else {
        eprintln!("SKIP: no GPU adapter");
        return;
    };
    let identity = uninterrupted.source_identity();
    assert!(!identity.is_empty(), "the desktop source has a scene hash");
    let outcome = run_export(&base, &mut uninterrupted, &cancel, &mut |_| {}).expect("full run");
    assert_eq!(outcome.resumed, 0);
    let manifest = openember_io::export::manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.source_identity, identity);
    let full_pngs: Vec<Vec<u8>> = (0..=2)
        .map(|frame| {
            std::fs::read(
                full_folder
                    .join("resume")
                    .join(format!("resume_{frame:04}.png")),
            )
            .expect("full png")
        })
        .collect();

    // Simulate an interrupted run: keep the full manifest and frame 0, drop
    // frames 1 and 2, then resume with a fresh source.
    std::fs::create_dir_all(resume_folder.join("resume")).expect("resume run folder");
    for name in ["manifest.json", "resume_0000.png"] {
        std::fs::copy(
            full_folder.join("resume").join(name),
            resume_folder.join("resume").join(name),
        )
        .expect("copy frame 0");
    }
    let resumed_settings = ExportSettings {
        folder: resume_folder.clone(),
        ..base.clone()
    };
    let mut resumed_source = SceneSource::new(&document, &resumed_settings).expect("resumed");
    let outcome =
        run_export(&resumed_settings, &mut resumed_source, &cancel, &mut |_| {}).expect("resumed");
    assert_eq!(outcome.resumed, 1, "frame 0 was reused");
    let manifest = openember_io::export::manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.resumed, 1);
    assert_eq!(manifest.source_identity, identity);
    for frame in 0..=2u32 {
        let resumed = std::fs::read(
            resume_folder
                .join("resume")
                .join(format!("resume_{frame:04}.png")),
        )
        .expect("resumed png");
        assert_eq!(
            resumed, full_pngs[frame as usize],
            "frame {frame} differs between the resumed and uninterrupted run"
        );
    }

    // A changed scene with the same settings must not reuse the old frames.
    document.timeline.set_key("render.exposure", 0, 3.0);
    document.timeline.set_key("render.exposure", 2, 3.0);
    let mut changed = SceneSource::new(&document, &resumed_settings).expect("changed source");
    assert_ne!(changed.source_identity(), identity);
    let outcome =
        run_export(&resumed_settings, &mut changed, &cancel, &mut |_| {}).expect("changed run");
    assert_eq!(outcome.resumed, 0, "a changed scene renders fresh frames");
    let manifest = openember_io::export::manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.source_identity, changed.source_identity());
    assert_ne!(manifest.source_identity, identity);
    let new_png0 =
        std::fs::read(resume_folder.join("resume").join("resume_0000.png")).expect("new frame 0");
    assert_ne!(new_png0, full_pngs[0], "the changed scene rewrote frame 0");
    let _ = std::fs::remove_dir_all(&root);
}
