//! The Shape node's mesh rows: mode, path, samples, placement and fuel.
//!
//! The panel is only shown for a Shape node. Every row writes the document, so
//! the next viewport frame recompiles the emitter or the collider.

use egui::{DragValue, RichText, TextEdit, Ui};
use openember_graph::params::MeshMode;
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Rows for the selected Shape's mesh. True when the document changed.
pub(crate) fn mesh_panel(ui: &mut Ui, graph: &mut Graph, id: NodeId) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Shape(shape) = &mut node.kind else {
        return false;
    };
    let error = shape.mesh_error.clone();
    let mesh = &mut shape.mesh;
    let mut changed = false;

    ui.separator();
    ui.label(
        RichText::new("Mesh")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        ui.label(RichText::new("Mode").color(theme::muted()));
        for mode in [MeshMode::Emit, MeshMode::Collide] {
            if ui
                .selectable_label(mesh.mode == mode, mode.label())
                .clicked()
            {
                mesh.mode = mode;
                changed = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Path").color(theme::muted()));
        if ui
            .add(TextEdit::singleline(&mut mesh.path).desired_width(170.0))
            .changed()
        {
            changed = true;
        }
    });
    changed |= row(ui, "Samples", &mut mesh.samples, 50.0, 0.0..=200_000.0);
    for axis in 0..3 {
        let label = ["Offset x", "Offset y", "Offset z"][axis];
        changed |= float(ui, label, &mut mesh.offset[axis]);
    }
    for axis in 0..3 {
        let label = ["Mesh rotation x", "Mesh rotation y", "Mesh rotation z"][axis];
        changed |= row(ui, label, &mut mesh.rotation[axis], 1.0, -180.0..=180.0);
    }
    changed |= row(ui, "Scale", &mut mesh.scale, 0.01, 0.01..=20.0);
    changed |= row(ui, "Density", &mut mesh.density, 0.01, 0.0..=1.0);
    changed |= float(ui, "Temperature", &mut mesh.temperature);

    ui.horizontal(|ui| {
        if ui.button("Clear mesh").clicked() {
            mesh.path.clear();
            changed = true;
        }
        ui.label(
            RichText::new(if mesh.mode == MeshMode::Emit {
                "emits from the surface"
            } else {
                "solid: the inside is blocked"
            })
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
        );
    });
    // The file check is direct, so the line shows the moment a path is wrong.
    let missing = !mesh.path.is_empty() && !std::path::Path::new(&mesh.path).exists();
    if missing {
        ui.label(
            RichText::new(format!("mesh not found: {}", mesh.path))
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    } else if let Some(error) = error {
        ui.label(
            RichText::new(error)
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    }
    changed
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
        ui.label(RichText::new(label).color(theme::muted()));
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

fn float(ui: &mut Ui, label: &str, value: &mut f32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(theme::muted()));
        changed = ui.add(DragValue::new(value).speed(0.01)).changed();
    });
    openember_ui::details::chip(ui, label);
    changed
}
