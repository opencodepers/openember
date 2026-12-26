//! The Collider inspector: geometry, the feel of a hit, and the preview.
//!
//! The rows write the document, so a change saves with the scene. A collider
//! with a Shape linked to it follows that shape; the rows then say so instead
//! of showing a size that does nothing.

use egui::{RichText, Ui};
use openember_graph::{ColliderKind, Graph, NodeId, NodeKind, PinKind};
use openember_ui::theme;

/// Draws the collider rows. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let pinned = pinned_shape(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let cylinder_node = matches!(node.kind, NodeKind::CylinderCollider(_));
    let params = match &mut node.kind {
        NodeKind::Collider(params) | NodeKind::CylinderCollider(params) => params,
        _ => return false,
    };
    let mut changed = false;
    let physics_tab = if cylinder_node { 1 } else { 2 };
    let visuals_tab = physics_tab + 1;
    let transform_tab = (!cylinder_node).then_some(1);
    if tab == visuals_tab {
        section(ui, "Visuals", "preview outline");
        if ui.checkbox(&mut params.preview, "Show collider").changed() {
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Collider color")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            if ui.color_edit_button_rgb(&mut params.colour).changed() {
                changed = true;
            }
        });
        if let Some(name) = pinned {
            ui.add(
                egui::Label::new(
                    RichText::new(format!("Follows the shape {name}"))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                )
                .wrap(),
            );
        }
        return changed;
    }
    if tab == physics_tab {
        section(ui, "Physics", "how smoke reacts on contact");
        changed |= row(ui, "Repulsion", &mut params.bounce, 0.01, 0.0..=1.0);
        changed |= row(ui, "Friction", &mut params.friction, 0.01, 0.0..=1.0);
        changed |= row(ui, "Gravity", &mut params.gravity, 0.01, 0.0..=4.0);
        changed |= row(ui, "Thickness", &mut params.thickness, 0.005, 0.0..=2.0);
        if ui
            .checkbox(&mut params.kill_on_contact, "Kill smoke on contact")
            .changed()
        {
            changed = true;
        }
        if ui
            .checkbox(&mut params.one_way, "Ignore collisions")
            .changed()
        {
            changed = true;
        }
        ui.label(
            RichText::new("Blocking direction (one-way and plane)")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Normal {}", ["X", "Y", "Z"][axis]),
                &mut params.normal[axis],
                0.05,
                -1.0..=1.0,
            );
        }
        return changed;
    }
    if transform_tab == Some(tab) {
        section(ui, "Transform", "placement of the collider");
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Position {}", ["X", "Y", "Z"][axis]),
                &mut params.position[axis],
                0.01,
                -5.0..=5.0,
            );
        }
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Rotation {}", ["X", "Y", "Z"][axis]),
                &mut params.rotation[axis],
                0.5,
                -360.0..=360.0,
            );
        }
        return changed;
    }
    section(ui, "General", "a solid the smoke cannot enter");
    if cylinder_node {
        changed |= row(ui, "Radius", &mut params.radius, 0.01, 0.01..=5.0);
        changed |= row(ui, "Height", &mut params.size[1], 0.01, 0.01..=10.0);
        changed |= row(ui, "Axis x", &mut params.axis[0], 0.05, -1.0..=1.0);
        changed |= row(ui, "Axis y", &mut params.axis[1], 0.05, -1.0..=1.0);
        changed |= row(ui, "Axis z", &mut params.axis[2], 0.05, -1.0..=1.0);
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Position {}", ["X", "Y", "Z"][axis]),
                &mut params.position[axis],
                0.01,
                -5.0..=5.0,
            );
        }
        for axis in 0..3 {
            changed |= row(
                ui,
                &format!("Rotation {}", ["X", "Y", "Z"][axis]),
                &mut params.rotation[axis],
                0.5,
                -360.0..=360.0,
            );
        }
    } else {
        changed |= kind_row(ui, id, &mut params.kind);
        match params.kind {
            ColliderKind::Box => {
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Size {}", ["X", "Y", "Z"][axis]),
                        &mut params.size[axis],
                        0.01,
                        0.01..=10.0,
                    );
                }
                if ui.checkbox(&mut params.open, "Open face").changed() {
                    changed = true;
                }
                if params.open {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Open side")
                                .size(theme::FONT_LABEL)
                                .color(theme::muted()),
                        );
                        egui::ComboBox::from_id_salt(("collider_open_side", id.to_string()))
                            .selected_text(open_side_label(params.side))
                            .show_ui(ui, |ui| {
                                for side in 0..6u32 {
                                    if ui
                                        .selectable_label(
                                            params.side == side,
                                            open_side_label(side),
                                        )
                                        .clicked()
                                    {
                                        params.side = side;
                                        changed = true;
                                    }
                                }
                            });
                    });
                }
            }
            ColliderKind::Sphere => {
                changed |= row(ui, "Radius", &mut params.radius, 0.01, 0.01..=5.0);
            }
            ColliderKind::Plane => {
                changed |= row(ui, "Half thickness", &mut params.radius, 0.01, 0.0..=2.0);
            }
            ColliderKind::Cylinder => {
                changed |= row(ui, "Radius", &mut params.radius, 0.01, 0.01..=5.0);
                changed |= row(ui, "Height", &mut params.size[1], 0.01, 0.01..=10.0);
            }
            ColliderKind::Mesh => {
                let path = params.mesh.get_or_insert_with(String::new);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mesh file")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    if ui
                        .add(egui::TextEdit::singleline(path).desired_width(170.0))
                        .changed()
                    {
                        changed = true;
                    }
                });
                changed |= row(ui, "Mesh scale", &mut params.mesh_scale, 0.01, 0.01..=10.0);
                if ui.checkbox(&mut params.inside, "Solid inside").changed() {
                    changed = true;
                }
                changed |= primitive_row(ui, id, params);
            }
        }
    }
    changed |= row(ui, "Thickness", &mut params.thickness, 0.005, 0.0..=2.0);
    changed
}

/// Name of the box face an open collider removes.
fn open_side_label(side: u32) -> &'static str {
    match side {
        0 => "+X",
        1 => "-X",
        2 => "+Y",
        3 => "-Y",
        4 => "+Z",
        _ => "-Z",
    }
}

/// The collider kind, as a dropdown.
fn kind_row(ui: &mut Ui, id: NodeId, kind: &mut ColliderKind) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("collider_kind", id.to_string()))
            .selected_text(kind.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in [
                    ColliderKind::Box,
                    ColliderKind::Sphere,
                    ColliderKind::Plane,
                    ColliderKind::Cylinder,
                    ColliderKind::Mesh,
                ] {
                    if ui.selectable_label(*kind == each, each.label()).clicked() {
                        *kind = each;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// The primitive a mesh collider takes, when it has no OBJ file.
fn primitive_row(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ColliderParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Primitive")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("collider_primitive", id.to_string()))
            .selected_text(params.shape.kind.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in openember_graph::ShapeKind::ALL {
                    if ui
                        .selectable_label(params.shape.kind == each, each.label())
                        .clicked()
                    {
                        params.shape.kind = each;
                        changed = true;
                    }
                }
            });
    });
    changed |= row(
        ui,
        "Primitive size",
        &mut params.shape.size[0],
        0.01,
        0.01..=5.0,
    );
    changed |= row(
        ui,
        "Primitive radius",
        &mut params.shape.radius,
        0.01,
        0.01..=5.0,
    );
    changed |= row(
        ui,
        "Primitive height",
        &mut params.shape.height,
        0.01,
        0.01..=5.0,
    );
    changed
}

/// Name of the Shape node linked into this collider, when there is one.
fn pinned_shape(graph: &Graph, id: NodeId) -> Option<String> {
    let pin = openember_graph::PinRef::new(id, openember_graph::Pin::input(PinKind::Shape));
    graph
        .links_into(pin)
        .iter()
        .filter_map(|link| graph.node(link.from.node))
        .map(|node| node.name.clone())
        .next()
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
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(value).speed(speed).range(range))
            .changed()
    })
    .inner
}
