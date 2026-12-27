mod app;
mod blend_map;
mod burst_panel;
mod camera;
mod camera_bar;
mod capture;
mod collider_gizmo;
mod collider_panel;
mod colour_map;
mod colour_panel;
mod curve_editor;
mod document_ops;
mod domain_panel;
mod domains;
mod emitter_panel;
mod export_cli;
mod export_estimate;
mod export_fields;
mod export_panel;
mod export_run;
mod export_source;
mod export_util;
mod force_gizmo;
mod force_panel;
mod frame;
mod graph_canvas;
mod graph_panel;
mod graph_scene;
mod graph_toolbar;
mod graph_tree;
mod grid_panel;
mod helpers;
mod import_files;
mod import_panel;
mod key_list;
mod keyed_params;
mod layout;
mod library_card;
mod library_handoff;
mod library_state;
mod library_thumbs;
mod library_view;
mod look_map;
mod mask_gizmo;
mod mask_panel;
mod menu;
mod mesh_gizmo;
mod mesh_panel;
mod mesh_root;
mod midi_route;
mod minimap;
mod modulate;
mod modulator_panel;
mod multigrid;
mod node_details;
mod node_extra_panel;
mod oscillator_panel;
mod paint;
mod palette;
mod panels;
mod param_target;
mod particle_export;
mod particle_panel;
mod pass_kind;
mod preferences;
mod preset_source;
mod preview_channels;
mod profiler_panel;
mod project_file;
mod project_manager;
mod queue_panel;
mod ramp_editor;
mod render_settings_panel;
mod render_sync;
mod render_tab;
mod save_preset;
mod scene;
mod scene_map;
mod scene_panel;
mod scene_view;
mod second_solver;
mod shape_nodes_panel;
mod shortcuts;
mod sprite_map;
mod start_state;
mod startup;
mod statistics;
mod stats;
mod stats_overlay;
mod stats_run;
mod status_bar;
mod stepping;
mod subject_fit;
mod timeline_bar;
mod timeline_panel;
mod timeline_seek;
mod timing;
mod ui_shot;
mod variations_panel;
mod viewport_bar;
mod volume_ops;
mod window;

use std::process::ExitCode;

/// Prints an export failure. The missing-ffmpeg line is already a full
/// sentence, so it is printed as it is; every other failure is prefixed.
fn report_export_error(error: &str) {
    if error == openember_io::export::mp4::MISSING {
        eprintln!("openember: {error}");
    } else {
        eprintln!("openember: export failed: {error}");
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version")
        || args.first().map(String::as_str) == Some("-V")
    {
        println!("openember {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    // The app binary also forwards every headless CLI command, so one binary
    // is enough for the window, the render farm and the Blender bridge.
    const CLI_COMMANDS: [&str; 12] = [
        "blender",
        "doctor",
        "new",
        "run",
        "step",
        "set",
        "export",
        "render",
        "params",
        "preset",
        "benchmark",
        "profile",
    ];
    if let Some(first) = args.first().map(String::as_str)
        && CLI_COMMANDS.contains(&first)
    {
        return match openember_cli::execute(&args) {
            Ok(output) => {
                let want_json = args.iter().any(|arg| arg == "--json");
                if want_json {
                    let mut object = serde_json::Map::new();
                    object.insert("version".to_owned(), serde_json::json!(1));
                    object.insert("command".to_owned(), serde_json::json!(first));
                    object.insert("ok".to_owned(), serde_json::json!(true));
                    if let serde_json::Value::Object(fields) = output.value {
                        object.extend(fields);
                    }
                    println!("{}", serde_json::Value::Object(object));
                } else {
                    println!("{}", output.text);
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {}", error.message);
                ExitCode::FAILURE
            }
        };
    }
    if let Some(options) = ui_shot::parse(&args) {
        return match ui_shot::run(&options) {
            Ok(()) => {
                println!("wrote {}", options.path.display());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("openember: ui shot failed: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(frames) = stats_run::parse(&args) {
        return match stats_run::run(frames) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("openember: stats run failed: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(request) = export_cli::parse(&args) {
        return match request.and_then(|request| request.run()) {
            Ok(message) => {
                println!("{message}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                report_export_error(&error);
                ExitCode::FAILURE
            }
        };
    }
    if let Ok(kind) = std::env::var("OPENEMBER_EXPORT_RUN") {
        return match export_run::run_headless_export(&kind) {
            Ok(message) => {
                println!("{message}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                report_export_error(&error);
                ExitCode::FAILURE
            }
        };
    }
    match window::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("openember: {err}");
            ExitCode::FAILURE
        }
    }
}
