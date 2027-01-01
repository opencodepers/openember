//! A headless picture of the app: one egui frame drawn with wgpu into an
//! offscreen texture and saved as a PNG. No window and no display server are
//! used. The frame goes through `State::draw_ui`, the same code the window
//! runs, so the file shows what a user would see.

use std::path::{Path, PathBuf};

use crate::app::{Parts, ShotView, State};

/// Width of a library thumbnail, in pixels.
const THUMB_WIDTH: u32 = 320;

/// What the command line asked for.
pub struct Options {
    /// Where the PNG goes.
    pub path: PathBuf,
    /// Pixels of the frame.
    pub size: [u32; 2],
    /// Which view to show.
    pub view: ShotView,
    /// Frame the solver must reach before the shot.
    pub frame: Option<u64>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            path: PathBuf::from("ui_shot.png"),
            size: [1600, 1000],
            view: ShotView::Viewport,
            frame: None,
        }
    }
}

/// Reads `--ui-shot <path> [--size <w>x<h>]
/// [--view viewport|graph|library|shortcuts|tip|render|variations] [--frame <n>]`.
/// None when the arguments do not ask for a shot.
pub fn parse(args: &[String]) -> Option<Options> {
    let mut options = Options::default();
    let mut asked = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--ui-shot" => {
                options.path = PathBuf::from(args.get(index + 1)?);
                asked = true;
                index += 2;
            }
            "--size" => {
                options.size = parse_size(args.get(index + 1)?)?;
                index += 2;
            }
            "--view" => {
                options.view = match args.get(index + 1)?.as_str() {
                    "viewport" => ShotView::Viewport,
                    "graph" => ShotView::Graph,
                    "library" => ShotView::Library,
                    "shortcuts" => ShotView::Shortcuts,
                    "keybindings" => ShotView::Keybindings,
                    "preferences" => ShotView::Preferences,
                    "interactive" => ShotView::Interactive,
                    "tip" => ShotView::Tip,
                    "menu" => ShotView::Menu,
                    "overlays" => ShotView::Overlays,
                    "materials" => ShotView::Materials,
                    "tree" => ShotView::Tree,
                    "filters" => ShotView::Filters,
                    "commands" => ShotView::Commands,
                    "parameters" => ShotView::Parameters,
                    "projects" => ShotView::Projects,
                    "import" => ShotView::Import,
                    "particles" => ShotView::Particles,
                    "oscillator" => ShotView::Oscillator,
                    "modulator-graph" => ShotView::ModulatorGraph,
                    "overrides" => ShotView::Overrides,
                    "render" => ShotView::Render,
                    "render-settings" => ShotView::RenderSettings,
                    "render-tab" => ShotView::RenderTab,
                    "render-ramps" => ShotView::RenderRamps,
                    "aov-export" => ShotView::AovExport,
                    "pass-motion" => ShotView::PassMotion,
                    "pass-six" => ShotView::PassSix,
                    "gradient" => ShotView::Gradient,
                    "domains" => ShotView::Domains,
                    "domain-single" => ShotView::DomainSingle,
                    "domain-list" => ShotView::DomainList,
                    "domain-order" => ShotView::DomainOrder,
                    "domain-boxes" => ShotView::DomainBoxes,
                    "lit-render" => ShotView::LitRender,
                    "freeze" => ShotView::Freeze,
                    "cast-shadows" => ShotView::CastShadows,
                    "particle-thresholds" => ShotView::ParticleThresholds,
                    "sprite-shadows" => ShotView::SpriteShadows,
                    "mesh-collider" => ShotView::MeshCollider,
                    "preview" => ShotView::Preview,
                    "variations" => ShotView::Variations,
                    "solver" => ShotView::Solver,
                    "solver-domain" => ShotView::SolverDomain,
                    "solver-running" => ShotView::SolverRunning,
                    "manager" => ShotView::Manager,
                    "preset-card" => ShotView::PresetCard,
                    "key-list" | "curve-editor" => ShotView::KeyList,
                    "timeline" => ShotView::Timeline,
                    "workbench" => ShotView::Workbench,
                    "grids" => ShotView::Grids,
                    "sizes" => ShotView::Sizes,
                    "export" => ShotView::Export,
                    "vdb-export" => ShotView::VdbExport,
                    "vdb-import" => ShotView::VdbImport,
                    "vdb-viewport" => ShotView::VdbViewport,
                    "vdb-sequence" => ShotView::VdbSequence,
                    "vdb-remap" => ShotView::VdbRemap,
                    "vdb-composite" => ShotView::VdbComposite,
                    "quality" => ShotView::Quality,
                    "shadows" => ShotView::Shadows,
                    "ramp" => ShotView::Ramp,
                    "shading" => ShotView::Shading,
                    "grade" => ShotView::Grade,
                    "node-set" => ShotView::NodeSet,
                    "burst-spot" => ShotView::BurstSpot,
                    "node-tabs" => ShotView::NodeTabs,
                    "fuel" => ShotView::Fuel,
                    "shade" => ShotView::Shade,
                    "camera-backplate" => ShotView::CameraBackplate,
                    "emitter-pressure" => ShotView::EmitterPressure,
                    "emitter-visuals" => ShotView::EmitterVisuals,
                    "mesh-animation" => ShotView::MeshAnimation,
                    "mesh-rendering" => ShotView::MeshRendering,
                    "force-wind" => ShotView::ForceWind,
                    "force-vortex" => ShotView::ForceVortex,
                    "force-drag" => ShotView::ForceDrag,
                    "force-turbulence" | "turbulence-force" => ShotView::TurbulenceForce,
                    "adaptive-substeps" => ShotView::AdaptiveSubsteps,
                    "emitter-curves" => ShotView::EmitterCurves,
                    "emitter-curve-editor" => ShotView::EmitterCurveEditor,
                    "force-falloff-shape" | "falloff-shape" => ShotView::ForceFalloffShape,
                    "collider-handles" | "collider-gizmo" => ShotView::ColliderHandles,
                    "emitter-curve-tools" | "curve-tools" => ShotView::EmitterCurveTools,
                    "collider-rows" => ShotView::ColliderRows,
                    "volume-blur" => ShotView::VolumeBlur,
                    "volume-remap" => ShotView::VolumeRemap,
                    "volume-transform" => ShotView::VolumeTransform,
                    "volume-blend" => ShotView::VolumeBlend,
                    "mesh-mask-velocity" => ShotView::MeshMaskVelocity,
                    "statistics" => ShotView::Statistics,
                    "profile" | "profiler" => ShotView::Profiler,
                    "bench-empty" => ShotView::BenchEmpty,
                    "bench-report" => ShotView::BenchReport,
                    "bench-running" => ShotView::BenchRunning,
                    "queue" => ShotView::Queue,
                    "queue-running" => ShotView::QueueRunning,
                    "queue-empty" => ShotView::QueueEmpty,
                    other => {
                        eprintln!(
                            "openember: unknown view {other}, use viewport, graph, library, \
                             shortcuts, tip, menu, overlays, tree, filters, commands, parameters, \
                             projects, import, particles, oscillator, render, render-tab, render-ramps, \
                             aov-export, variations, \
                             manager, preset-card, node-tabs, interactive, fuel, shade, \
                             camera-backplate, emitter-pressure or emitter-visuals"
                        );
                        return None;
                    }
                };
                index += 2;
            }
            "--frame" => {
                options.frame = args.get(index + 1)?.parse().ok();
                index += 2;
            }
            _ => index += 1,
        }
    }
    asked.then_some(options)
}

/// `1600x1000` to `[1600, 1000]`.
fn parse_size(text: &str) -> Option<[u32; 2]> {
    let (width, height) = text.split_once(['x', 'X'])?;
    let width: u32 = width.trim().parse().ok()?;
    let height: u32 = height.trim().parse().ok()?;
    (width > 0 && height > 0).then_some([width, height])
}

/// Draws one frame and writes it to `options.path`.
pub fn run(options: &Options) -> Result<(), String> {
    let gpu = openember_gpu::headless().map_err(|error| error.to_string())?;
    let software_adapter = openember_gpu::adapter_is_software(&gpu.adapter_info);
    let forced_cpu = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    let cpu_mode = software_adapter || forced_cpu;
    let cpu_notice = crate::startup::cpu_notice_for(software_adapter, forced_cpu);
    let parts = Parts {
        device: gpu.device,
        queue: gpu.queue,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        size: options.size,
        adapter_name: gpu.adapter_info.name,
        cpu_mode,
        cpu_notice,
        frame: options.frame,
    };
    let mut state = State::new_headless(parts, options.view).map_err(|error| error.to_string())?;
    // A capture must draw the frame it was asked for. Startup seeks to it, but
    // anything that rebuilds the scene afterwards can leave the shot at frame
    // zero, so the frame is set again here, at the very end.
    if let Some(target) = options.frame
        && let Ok(target) = u32::try_from(target)
        && state.ui.frame != u64::from(target)
    {
        state.seek(target);
    }
    if matches!(options.view, ShotView::Profiler) {
        // Fill the profiler ring and the 120-frame sparklines with measured
        // frames before the captured frame is drawn.
        state
            .warm_profiler(options.size[0], options.size[1], 40)
            .map_err(|error| error.to_string())?;
    }
    if matches!(
        options.view,
        ShotView::Library | ShotView::PresetCard | ShotView::Manager
    ) {
        // The saved preset of the shot needs its own picture, so warm after the
        // window has read the folder again.
        warm(&state)?;
    }
    let rgba = state
        .capture(options.size[0], options.size[1])
        .map_err(|error| error.to_string())?;
    write_png(&options.path, &rgba, options.size[0], options.size[1])?;
    // One line a table can be collected from, for example `low · 48³ · ...`.
    eprintln!("openember: {}", state.timing_line());
    Ok(())
}

/// Renders the thumbnails that are not in the cache yet, so the grid is full.
fn warm(state: &State) -> Result<(), String> {
    let mut pending: Vec<(String, openember_graph::Document)> = Vec::new();
    for preset in state.library.presets() {
        let Ok(document) = state.library.document(&preset.id) else {
            continue;
        };
        let key = openember_library::thumbnail_key(&document);
        if !openember_library::thumbnail_path(&key).exists() {
            pending.push((key, document));
        }
    }
    // The manager has its own pictures for the recent project files.
    state
        .project_manager
        .warm(&state.recents)
        .map_err(|error| error.to_string())?;
    if pending.is_empty() {
        return Ok(());
    }
    let started = std::time::Instant::now();
    let count = pending.len();
    openember_library::render_thumbnails(&pending, THUMB_WIDTH, |key, rgba| {
        let path = openember_library::thumbnail_path(key);
        if let Err(error) = write_png(&path, &rgba, THUMB_WIDTH, THUMB_WIDTH * 9 / 16) {
            eprintln!("openember: cannot write {}: {error}", path.display());
        }
    })?;
    eprintln!(
        "openember: warmed {count} thumbnails in {:.2}s",
        started.elapsed().as_secs_f32()
    );
    Ok(())
}

/// Writes RGBA8 pixels as a PNG.
pub(crate) fn write_png(path: &Path, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|error| error.to_string())?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
    writer
        .write_image_data(rgba)
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_argument_is_read() {
        assert_eq!(parse_size("1600x1000"), Some([1600, 1000]));
        assert_eq!(parse_size("400X300"), Some([400, 300]));
        assert_eq!(parse_size("wide"), None);
        assert_eq!(parse_size("0x10"), None);
    }

    #[test]
    fn the_shot_flags_are_read() {
        let args: Vec<String> = [
            "--ui-shot",
            "/tmp/shot.png",
            "--size",
            "640x480",
            "--view",
            "graph",
            "--frame",
            "60",
        ]
        .iter()
        .map(|value| value.to_string())
        .collect();
        let options = parse(&args).expect("a shot");
        assert_eq!(options.path, PathBuf::from("/tmp/shot.png"));
        assert_eq!(options.size, [640, 480]);
        assert_eq!(options.view, ShotView::Graph);
        assert_eq!(options.frame, Some(60));
        assert!(parse(&[]).is_none());
    }

    #[test]
    fn the_interactive_view_is_read() {
        let args: Vec<String> = ["--ui-shot", "/tmp/shot.png", "--view", "interactive"]
            .iter()
            .map(|value| value.to_string())
            .collect();
        let options = parse(&args).expect("a shot");
        assert_eq!(options.view, ShotView::Interactive);
    }

    #[test]
    fn the_frame_option_changes_the_shot() {
        if openember_gpu::test_support::skip_without_gpu() {
            return;
        }
        if openember_gpu::headless().is_err() {
            return;
        }
        let mut shots = Vec::new();
        for frame in [5u64, 60] {
            let path = std::env::temp_dir().join(format!(
                "openember-frame-{}-{frame}.png",
                std::process::id()
            ));
            let options = Options {
                path: path.clone(),
                size: [240, 180],
                view: ShotView::Viewport,
                frame: Some(frame),
            };
            run(&options).expect("a shot");
            shots.push(std::fs::read(path).expect("the png bytes"));
        }
        assert_ne!(
            shots[0], shots[1],
            "frame 5 and frame 60 must not be the same picture"
        );
    }

    #[test]
    fn the_capture_writes_a_png_of_the_requested_size() {
        if openember_gpu::test_support::skip_without_gpu() {
            return;
        }
        if openember_gpu::headless().is_err() {
            return;
        }
        let path =
            std::env::temp_dir().join(format!("openember-ui-shot-{}.png", std::process::id()));
        let options = Options {
            path: path.clone(),
            size: [400, 300],
            frame: None,
            view: ShotView::Viewport,
        };
        run(&options).expect("a shot");
        let bytes = std::fs::read(&path).expect("the png");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        assert_eq!((width, height), (400, 300));
        let _ = std::fs::remove_file(&path);
    }
}
