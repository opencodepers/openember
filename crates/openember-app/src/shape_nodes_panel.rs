//! The inspector rows for the Primitive and the four shape nodes.
//!
//! Every row writes the node in the document, so a change saves with the scene.
//! The Primitive rows pick one of seven types; the shape nodes reshape whatever
//! shape is linked into them. The panel uses the Primer tokens only, and no
//! blue: shape nodes are drawn in the warning tone, like the mask is green.

use egui::{RichText, Ui};
use openember_graph::params::{
    BlendMode, ShapeBlendParams, ShapeKind, ShapeModifierParams, ShapeNoiseParams, ShapeParams,
    ShapeSource, ShapeTransformParams,
};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// True for the five node kinds this panel owns.
pub fn owns(kind: &NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Shape(_)
            | NodeKind::ShapeTransform(_)
            | NodeKind::ShapeBlend(_)
            | NodeKind::ShapeModifier(_)
            | NodeKind::ShapeNoise(_)
    )
}

/// Draws the rows of one shape node. Returns true when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let mut changed = false;
    match &mut node.kind {
        NodeKind::Shape(shape) => changed |= primitive_rows(ui, shape, tab),
        NodeKind::ShapeTransform(params) => changed |= transform_rows(ui, params, tab),
        NodeKind::ShapeBlend(params) => changed |= blend_rows(ui, params, tab),
        NodeKind::ShapeModifier(params) => changed |= modifier_rows(ui, params, tab),
        NodeKind::ShapeNoise(params) => changed |= noise_rows(ui, params, tab),
        _ => {}
    }
    changed
}

fn header(ui: &mut Ui, title: &str, hint: &str) {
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

fn label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme::FONT_LABEL)
            .color(theme::muted()),
    );
}

fn drag(
    ui: &mut Ui,
    text: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) {
    if !openember_ui::details::row_visible(ui, text) {
        return;
    }
    ui.horizontal(|ui| {
        label(ui, text);
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(value).speed(speed).range(range));
        openember_ui::details::chip(ui, text);
    });
}

/// The Primitive tab: one of seven types, its size and its turn.
fn primitive_rows(ui: &mut Ui, shape: &mut ShapeParams, tab: usize) -> bool {
    let mut changed = false;
    if tab == 1 {
        header(ui, "Transform", "where the shape sits in the box");
        for axis in 0..3 {
            drag(
                ui,
                &format!("Position {}", ["x", "y", "z"][axis]),
                &mut shape.position[axis],
                0.01,
                -10.0..=10.0,
            );
        }
        for axis in 0..3 {
            drag(
                ui,
                &format!("Rotation {}", ["x", "y", "z"][axis]),
                &mut shape.rotation[axis],
                0.5,
                -360.0..=360.0,
            );
        }
        drag(ui, "Scale", &mut shape.scale, 0.01, 0.01..=10.0);
        return true;
    }
    header(ui, "General", "type, size and what one cell adds");
    ui.horizontal(|ui| {
        label(ui, "Type");
        ui.add_space(theme::SPACE_8);
        let before = shape.kind;
        egui::ComboBox::from_id_salt("primitive_kind")
            .selected_text(shape.kind.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for kind in ShapeKind::ALL {
                    ui.selectable_value(&mut shape.kind, kind, kind.label());
                }
            });
        changed |= before != shape.kind;
    });
    match shape.kind {
        ShapeKind::Box => {
            for (axis, value) in ["Size x", "Size y", "Size z"]
                .into_iter()
                .zip(shape.size.iter_mut())
            {
                drag(ui, axis, value, 0.01, 0.01..=10.0);
            }
            changed |= true;
        }
        ShapeKind::Sphere => {
            drag(ui, "Radius", &mut shape.radius, 0.005, 0.001..=10.0);
            drag(ui, "Shell", &mut shape.shell, 0.005, 0.0..=5.0);
        }
        ShapeKind::Cylinder | ShapeKind::Capsule => {
            drag(ui, "Radius", &mut shape.radius, 0.005, 0.001..=10.0);
            drag(ui, "Height", &mut shape.height, 0.005, 0.01..=10.0);
            if shape.kind == ShapeKind::Cylinder {
                ui.checkbox(&mut shape.capped, "Capped");
                if !shape.capped {
                    drag(ui, "Wall", &mut shape.shell, 0.005, 0.0..=5.0);
                }
            }
        }
        ShapeKind::Cone => {
            drag(ui, "Base radius", &mut shape.radius, 0.005, 0.001..=10.0);
            drag(ui, "Height", &mut shape.height, 0.005, 0.01..=10.0);
        }
        ShapeKind::Torus => {
            drag(
                ui,
                "Ring radius",
                &mut shape.major_radius,
                0.005,
                0.01..=10.0,
            );
            drag(
                ui,
                "Tube radius",
                &mut shape.minor_radius,
                0.005,
                0.001..=5.0,
            );
        }
        ShapeKind::Ring => {
            drag(ui, "Inner radius", &mut shape.ring_inner, 0.005, 0.0..=10.0);
            drag(ui, "Band width", &mut shape.ring_width, 0.005, 0.001..=10.0);
            drag(
                ui,
                "Thickness",
                &mut shape.ring_thickness,
                0.002,
                0.005..=5.0,
            );
            drag(ui, "Noise", &mut shape.ring_noise, 0.01, 0.0..=1.0);
            drag(
                ui,
                "Noise cells",
                &mut shape.ring_noise_scale,
                0.1,
                1.0..=40.0,
            );
            let mut octaves = shape.ring_noise_octaves as f32;
            drag(ui, "Noise octaves", &mut octaves, 0.05, 1.0..=4.0);
            shape.ring_noise_octaves = octaves.round().clamp(1.0, 4.0) as u32;
            let mut seed = shape.ring_noise_seed as f32;
            drag(ui, "Noise seed", &mut seed, 1.0, 0.0..=9999.0);
            shape.ring_noise_seed = seed.round().clamp(0.0, 9999.0) as u32;
        }
        ShapeKind::Plane => {
            drag(ui, "Width", &mut shape.size[0], 0.01, 0.01..=10.0);
            drag(ui, "Depth", &mut shape.size[2], 0.01, 0.01..=10.0);
            drag(ui, "Thickness", &mut shape.shell, 0.002, 0.01..=1.0);
        }
    }
    ui.separator();
    drag(ui, "Density", &mut shape.density, 0.01, 0.0..=10.0);
    drag(ui, "Temperature", &mut shape.temperature, 0.01, 0.0..=10.0);
    drag(
        ui,
        "Emit velocity",
        &mut shape.emit_velocity,
        0.01,
        0.0..=20.0,
    );
    ui.label(
        RichText::new("Size is in metres. Position, rotation and scale are on Transform.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed |= true;
    changed
}

fn transform_rows(ui: &mut Ui, params: &mut ShapeTransformParams, _tab: usize) -> bool {
    header(
        ui,
        "Shape: Transform",
        "moves, turns and scales the shape on its input",
    );
    for axis in 0..3 {
        drag(
            ui,
            &format!("Position offset {}", ["x", "y", "z"][axis]),
            &mut params.offset[axis],
            0.005,
            -10.0..=10.0,
        );
    }
    for axis in 0..3 {
        drag(
            ui,
            &format!("Rotation {}", ["x", "y", "z"][axis]),
            &mut params.rotation[axis],
            0.5,
            -360.0..=360.0,
        );
    }
    drag(ui, "Scale", &mut params.scale, 0.01, 0.01..=10.0);
    label(ui, "Fallback shape");
    source_rows(ui, &mut params.shape);
    true
}

fn blend_rows(ui: &mut Ui, params: &mut ShapeBlendParams, _tab: usize) -> bool {
    header(
        ui,
        "Shape: Blend",
        "two shapes in one: link two Shape outputs, or set the second here",
    );
    ui.horizontal(|ui| {
        label(ui, "Mode");
        ui.add_space(theme::SPACE_8);
        for mode in BlendMode::ALL {
            ui.selectable_value(&mut params.mode, mode, mode.label());
        }
    });
    drag(ui, "Weight", &mut params.weight, 0.01, 0.0..=1.0);
    label(ui, "Second shape");
    source_rows(ui, &mut params.second);
    true
}

fn modifier_rows(ui: &mut Ui, params: &mut ShapeModifierParams, _tab: usize) -> bool {
    header(
        ui,
        "Shape: Modifier",
        "inflate or clip the surface, and sharpen its edge",
    );
    drag(ui, "Inflate (m)", &mut params.inflate, 0.002, -1.0..=1.0);
    drag(ui, "Sharpen", &mut params.sharpen, 0.05, 0.05..=8.0);
    ui.label(
        RichText::new("Sharpen raises the falloff curve: 1 keeps it, 3 makes the edge crisp.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    ui.checkbox(&mut params.clip_on, "Clip a region");
    if params.clip_on {
        source_rows(ui, &mut params.clip);
    }
    true
}

fn noise_rows(ui: &mut Ui, params: &mut ShapeNoiseParams, _tab: usize) -> bool {
    header(
        ui,
        "Shape: Noise",
        "moves the surface in and out, so the shape is not smooth",
    );
    drag(ui, "Scale", &mut params.frequency, 0.2, 0.1..=64.0);
    drag(ui, "Amplitude", &mut params.amplitude, 0.002, 0.0..=1.0);
    ui.horizontal(|ui| {
        label(ui, "Seed");
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(&mut params.seed).speed(1.0));
    });
    source_rows(ui, &mut params.shape);
    true
}

/// The small fallback shape of a shape node.
fn source_rows(ui: &mut Ui, source: &mut ShapeSource) {
    ui.horizontal(|ui| {
        label(ui, "Own shape");
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(format!("source_kind_{:?}", source.kind as u8))
            .selected_text(source.kind.label())
            .width(96.0)
            .show_ui(ui, |ui| {
                for kind in ShapeKind::ALL {
                    ui.selectable_value(&mut source.kind, kind, kind.label());
                }
            });
    });
    drag(ui, "Radius", &mut source.radius, 0.005, 0.001..=10.0);
    drag(ui, "Height", &mut source.height, 0.005, 0.01..=10.0);
}
