//! The Import node: an OBJ mesh and a VDB volume from disk, with a Reload
//! button and one plain line for a file that cannot be read.

use egui::{DragValue, RichText, TextEdit, Ui};
use openember_graph::params::{MeshFlowParams, MeshMode, MeshPlayback};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the import rows. `tab` is 0 for Import (files) and 1 for Output
/// (sampling, scale, threshold and reload). True when the document changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Import(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    let mut reload = false;

    match tab {
        0 => {
            section(ui, "Asset", "a mesh and a volume read from disk");
            if params.use_mesh {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mesh path")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    if ui
                        .add(TextEdit::singleline(&mut params.mesh.path).desired_width(190.0))
                        .changed()
                    {
                        changed = true;
                        reload = true;
                    }
                });
            }
            if params.use_volume {
                ui.horizontal(|ui| {
                    openember_ui::icons::icon(ui, "upload", 14.0, theme::notice());
                    ui.label(
                        RichText::new("Volume path")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    if ui
                        .add(TextEdit::singleline(&mut params.volume.path).desired_width(190.0))
                        .changed()
                    {
                        changed = true;
                        reload = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Volume source")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    for source in openember_graph::VdbSource::ALL {
                        let active = params.volume.source == source;
                        openember_ui::icons::icon(
                            ui,
                            match source {
                                openember_graph::VdbSource::Density
                                | openember_graph::VdbSource::Fuel => "flame",
                                openember_graph::VdbSource::Temperature => "beaker",
                            },
                            14.0,
                            if active {
                                theme::accent()
                            } else {
                                theme::muted()
                            },
                        );
                        if ui
                            .selectable_label(active, source.label())
                            .on_hover_text(format!(
                                "read the mapped grid and seed the simulation's {} field",
                                source.name()
                            ))
                            .clicked()
                            && !active
                        {
                            params.volume.source = source;
                            changed = true;
                            reload = true;
                        }
                        ui.add_space(theme::SPACE_8);
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui
                    .button("Reload")
                    .on_hover_text("read both files again")
                    .clicked()
                {
                    reload = true;
                }
                ui.label(
                    RichText::new("files are read from the scene folder")
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            });
        }
        2 => {
            section(ui, "Transform", "scale and offset of the imported data");
            if params.use_mesh {
                changed |= row(ui, "Scale", &mut params.mesh.scale, 0.01, 0.01..=20.0);
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Position offset {}", ["X", "Y", "Z"][axis]),
                        &mut params.mesh.offset[axis],
                        0.02,
                        -10.0..=10.0,
                    );
                }
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Mesh rotation {}", ["X", "Y", "Z"][axis]),
                        &mut params.mesh.rotation[axis],
                        1.0,
                        -180.0..=180.0,
                    );
                }
            }
            if params.use_volume {
                changed |= row(
                    ui,
                    "Volume scale",
                    &mut params.volume.scale,
                    0.01,
                    0.01..=8.0,
                );
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Position offset {}", ["X", "Y", "Z"][axis]),
                        &mut params.volume.offset[axis],
                        0.02,
                        -10.0..=10.0,
                    );
                }
            }
        }
        4 => {
            section(ui, "Simulation", "mesh use, sampling and volume threshold");
            if params.use_mesh {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mode")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    for mode in [MeshMode::Emit, MeshMode::Collide] {
                        if ui
                            .selectable_label(params.mesh.mode == mode, mode.label())
                            .clicked()
                        {
                            params.mesh.mode = mode;
                            changed = true;
                        }
                    }
                });
                changed |= row(
                    ui,
                    "Samples",
                    &mut params.mesh.samples,
                    50.0,
                    0.0..=200_000.0,
                );
                if params.triangles > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{} triangles · {:.2} × {:.2} × {:.2} m · parsed {} bytes · {} runtime bytes",
                            params.triangles,
                            params.extent()[0],
                            params.extent()[1],
                            params.extent()[2],
                            params.source_bytes,
                            params.runtime_bytes()
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                }
            }
            if params.use_volume {
                changed |= row(
                    ui,
                    "Threshold",
                    &mut params.volume.threshold,
                    0.005,
                    0.0..=1.0,
                );
                if params.volume.size[0] > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{}×{}×{} cells · {} {:.3} to {:.3}",
                            params.volume.size[0],
                            params.volume.size[1],
                            params.volume.size[2],
                            params.volume.field_map.grid_for(params.volume.source),
                            params.volume.minimum,
                            params.volume.maximum
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                }
            }
        }
        6 => {
            section(ui, "Control", "which imported assets take part");
            ui.horizontal(|ui| {
                changed |= ui.checkbox(&mut params.use_mesh, "Mesh").changed();
                changed |= ui.checkbox(&mut params.use_volume, "Volume").changed();
            });
            if params.use_mesh {
                changed |= flow_preview(ui, &mut params.flow);
            }
        }
        _ => {
            changed |= flow_panel(ui, &mut params.flow, tab);
        }
    }

    if let Some(error) = &params.mesh_error {
        ui.label(
            RichText::new(error.as_str())
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    }
    if let Some(error) = &params.volume.error {
        ui.label(
            RichText::new(error.as_str())
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    }
    if reload {
        params.reload = true;
        changed = true;
    }
    changed
}

/// The shared Animations, Playback, Rendering and Mask tabs of a mesh import.
///
/// Also used by the Mesh Import node, so both nodes show the same rows and
/// save the same fields.
pub(crate) fn flow_panel(ui: &mut Ui, flow: &mut MeshFlowParams, tab: usize) -> bool {
    let mut changed = false;
    match tab {
        1 => {
            section(ui, "Animations", "OBJ frame sequence read from disk");
            let mut frames = flow.animation_frames as f32;
            if row(ui, "Frame count", &mut frames, 1.0, 0.0..=240.0) {
                flow.animation_frames = frames.max(0.0).round() as u32;
                changed = true;
            }
            let mut first = flow.first_frame as f32;
            if row(ui, "First frame", &mut first, 1.0, 0.0..=9999.0) {
                flow.first_frame = first.max(0.0).round() as u32;
                changed = true;
            }
            let mut padding = flow.frame_padding as f32;
            if row(ui, "Frame padding", &mut padding, 1.0, 1.0..=8.0) {
                flow.frame_padding = padding.round().clamp(1.0, 8.0) as u32;
                changed = true;
            }
            changed |= row(ui, "Frame rate", &mut flow.animation_fps, 0.5, 1.0..=120.0);
            if flow.animated() {
                ui.label(
                    RichText::new(format!(
                        "Reads {}_0000 style files, {} in the set; put {{frame}} in the path to place the number yourself.",
                        path_stem_hint(),
                        flow.animation_frames
                    ))
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
                );
            } else {
                ui.label(
                    RichText::new("Set Frame count above 1 to read an OBJ sequence.")
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            }
            if flow.frames_loaded > 0 {
                ui.label(
                    RichText::new(format!("{} frames read", flow.frames_loaded))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
            }
        }
        3 => {
            section(ui, "Playback", "how the sequence advances with scene time");
            changed |= ui
                .checkbox(&mut flow.playback_enabled, "Playback")
                .changed();
            changed |= row(
                ui,
                "Playback rate",
                &mut flow.playback_rate,
                0.05,
                -8.0..=8.0,
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Mode")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                for mode in MeshPlayback::ALL {
                    if ui
                        .selectable_label(flow.playback_mode == mode, mode.label())
                        .clicked()
                        && flow.playback_mode != mode
                    {
                        flow.playback_mode = mode;
                        changed = true;
                    }
                }
            });
            changed |= row(
                ui,
                "Playback offset",
                &mut flow.playback_offset,
                0.05,
                -60.0..=60.0,
            );
            changed |= row(ui, "Preview time", &mut flow.preview_time, 0.02, 0.0..=60.0);
            ui.label(
                RichText::new(flow.frame_summary())
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
        5 => {
            section(ui, "Rendering", "how the mesh is drawn in the viewport");
            changed |= ui
                .checkbox(&mut flow.show_in_viewport, "Show in viewport")
                .changed();
            changed |= ui.checkbox(&mut flow.shaded, "Shaded fill").changed();
            changed |= ui.checkbox(&mut flow.wireframe, "Wireframe").changed();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Mesh color")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                changed |= ui.color_edit_button_rgb(&mut flow.mesh_color).changed();
            });
            changed |= row(ui, "Opacity", &mut flow.opacity, 0.01, 0.0..=1.0);
        }
        6 => {
            section(ui, "Control", "preview scrub while the timeline is paused");
            changed |= flow_preview(ui, flow);
        }
        7 => {
            section(ui, "Mask", "channels the mesh may write");
            changed |= ui
                .checkbox(&mut flow.mask_velocity, "Velocity gate")
                .on_hover_text("gate the injected velocity by the X, Y and Z boxes")
                .changed();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Velocity")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_enabled_ui(flow.mask_velocity, |ui| {
                    for axis in 0..3 {
                        changed |= ui
                            .checkbox(&mut flow.mask.velocity[axis], ["X", "Y", "Z"][axis])
                            .changed();
                    }
                });
            });
            changed |= ui
                .checkbox(&mut flow.mask.temperature, "Temperature")
                .changed();
            changed |= ui.checkbox(&mut flow.mask.density, "Smoke mask").changed();
            ui.label(
                RichText::new("Smoke, Temperature and Velocity gate what a mesh emitter injects.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        _ => {}
    }
    changed
}

/// Playback scrub rows shared by both import nodes' Control tab.
fn flow_preview(ui: &mut Ui, flow: &mut MeshFlowParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui.button("Previous frame").clicked() && flow.animated() {
            let step = 1.0 / flow.animation_fps.max(1.0);
            flow.preview_time = (flow.preview_time - step).max(0.0);
            changed = true;
        }
        if ui.button("Next frame").clicked() && flow.animated() {
            let step = 1.0 / flow.animation_fps.max(1.0);
            flow.preview_time += step;
            changed = true;
        }
        if ui.button("Reset").clicked() {
            flow.preview_time = 0.0;
            changed = true;
        }
    });
    ui.label(
        RichText::new(flow.frame_summary())
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    changed
}

fn path_stem_hint() -> &'static str {
    "name"
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut impl egui::emath::Numeric,
    speed: f64,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed = ui
            .add(
                DragValue::new(value)
                    .speed(speed)
                    .range(*range.start()..=*range.end()),
            )
            .changed();
        openember_ui::details::chip(ui, label);
    });
    changed
}
