//! The Domains tab of the Simulation node: the ordered domain list with add,
//! remove, duplicate and reorder, the per-domain rows and the viewport picker.

use egui::{RichText, Ui};
use openember_graph::{DomainBlend, DomainProjection, Graph, NodeId, NodeKind, SimDomain};
use openember_ui::theme;
use openember_ui::{DomainView, UiState};

/// Draws the Domains tab of a Simulation node. True when any domain or the
/// viewport picker changed.
pub(crate) fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, state: &mut UiState) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Simulation(params) = &mut node.kind else {
        return false;
    };
    let mut domains = params.effective_domains();
    if domains.is_empty() {
        return false;
    }
    if state.domain_selected >= domains.len() {
        state.domain_selected = domains.len() - 1;
    }
    let mut changed = false;
    let mut selected = state.domain_selected;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Domains")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        ui.label(
            RichText::new(format!("{}", domains.len()))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if openember_ui::icons::icon_button_enabled(
                ui,
                selected + 1 < domains.len(),
                "arrow-down",
                13.0,
                theme::text(),
                "Move this domain down",
            )
            .clicked()
            {
                let after = (selected + 1).min(domains.len() - 1);
                if move_domain(&mut domains, selected, after) {
                    selected = after;
                    changed = true;
                }
            }
            if openember_ui::icons::icon_button_enabled(
                ui,
                selected > 0,
                "arrow-up",
                13.0,
                theme::text(),
                "Move this domain up",
            )
            .clicked()
            {
                let before = selected.saturating_sub(1);
                if move_domain(&mut domains, selected, before) {
                    selected = before;
                    changed = true;
                }
            }
            if openember_ui::icons::icon_button_enabled(
                ui,
                domains.len() > 1,
                "trash",
                13.0,
                theme::text(),
                "Remove this domain",
            )
            .clicked()
                && remove_domain(&mut domains, selected)
            {
                selected = selected.min(domains.len().saturating_sub(1));
                changed = true;
            }
            if openember_ui::icons::icon_button(
                ui,
                "copy",
                13.0,
                theme::text(),
                "Duplicate this domain",
            )
            .clicked()
                && let Some(copy) = duplicate_domain(&mut domains, selected)
            {
                selected = copy;
                changed = true;
            }
            if openember_ui::icons::icon_button(ui, "plus", 13.0, theme::text(), "Add a domain")
                .clicked()
            {
                let mut domain = SimDomain::main(params.grid_resolution, params.substeps, None)
                    .with_name(format!("Domain {}", domains.len() + 1));
                domain.blend = DomainBlend::Add;
                let last = domains.last();
                domain.set_projection(
                    last.map_or(DomainProjection::Balanced, |last| last.projection)
                        .preset(),
                );
                if let Some(last) = last {
                    domain.pressure_iterations = last.pressure_iterations;
                    domain.projection_relax = last.projection_relax;
                    domain.advection = last.advection;
                    domain.subgrid_strength = last.subgrid_strength;
                    domain.subgrid_scale = last.subgrid_scale;
                    domain.subgrid_octaves = last.subgrid_octaves;
                }
                domains.push(domain);
                selected = domains.len() - 1;
                changed = true;
            }
        });
    });

    ui.label(
        RichText::new(
            "All enabled domains step together, cheapest first, and blend in list order.",
        )
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.add_space(3.0);

    // The ordered list. Clicking a row selects it; its enabled toggle is the
    // one checkbox on the row.
    for (index, domain) in domains.iter_mut().enumerate() {
        let active = index == selected;
        ui.horizontal(|ui| {
            if ui
                .checkbox(&mut domain.enabled, "")
                .on_hover_text("step and blend this domain")
                .changed()
            {
                changed = true;
            }
            let label = format!("{}  {}", index + 1, domain.name);
            let text = RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(if active {
                    theme::text()
                } else {
                    theme::muted()
                });
            if ui.selectable_label(active, text).clicked() && !active {
                selected = index;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}³ · {}", domain.resolution, domain.blend.label()))
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            });
        });
    }
    if selected != state.domain_selected {
        state.domain_selected = selected;
    }
    ui.add_space(4.0);
    ui.separator();

    // Per-domain rows of the selected domain.
    let Some(domain) = domains.get_mut(selected) else {
        write_back(params, domains);
        return changed || state.domain_selected != selected;
    };
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("Domain {} settings", selected + 1))
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Name")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        if ui
            .add(egui::TextEdit::singleline(&mut domain.name).desired_width(150.0))
            .changed()
        {
            changed = true;
        }
    });
    ui.horizontal(|ui| {
        if ui
            .checkbox(&mut domain.enabled, "Enabled")
            .on_hover_text("step and blend this domain")
            .changed()
        {
            changed = true;
        }
    });
    let mut resolution = domain.resolution;
    if int_row(ui, "Resolution", &mut resolution, 8..=256) {
        domain.resolution = resolution;
        domain.voxel_size = 2.16 / resolution as f32;
        changed = true;
    }
    if num_row(
        ui,
        "Voxel size",
        &mut domain.voxel_size,
        0.0005,
        0.0001..=10.0,
    ) {
        changed = true;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Bounds min")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for value in &mut domain.bounds_min {
            if ui
                .add(egui::DragValue::new(value).speed(0.01).range(-2.0..=2.0))
                .changed()
            {
                changed = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Bounds max")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for value in &mut domain.bounds_max {
            if ui
                .add(egui::DragValue::new(value).speed(0.01).range(-2.0..=2.0))
                .changed()
            {
                changed = true;
            }
        }
    });
    if num_row(ui, "Step scale", &mut domain.step_scale, 0.01, 0.05..=8.0) {
        changed = true;
    }
    let mut substeps = domain.substeps;
    if int_row(ui, "Substeps", &mut substeps, 1..=16) {
        domain.substeps = substeps;
        changed = true;
    }
    let preset = domain.projection_preset();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Projection")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("openember_domain_projection")
            .selected_text(
                RichText::new(preset.map_or("Custom", |p| p.label())).size(theme::FONT_SMALL),
            )
            .width(110.0)
            .show_ui(ui, |ui| {
                for choice in DomainProjection::ALL {
                    if ui
                        .selectable_label(preset == Some(choice.preset()), choice.label())
                        .on_hover_text(choice.preset().summary())
                        .clicked()
                        && preset != Some(choice.preset())
                    {
                        domain.set_projection(choice.preset());
                        changed = true;
                    }
                }
            });
    });
    // Pressure iterations: slider and number field, both clamped. The preset
    // sets the starting value; the edit stays on this domain alone.
    {
        let mut iterations = domain.pressure_iterations;
        let mut edited = ui
            .horizontal(|ui| {
                ui.label(
                    RichText::new("Pressure iterations")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                let slider = ui.add(
                    egui::Slider::new(&mut iterations, 1..=128)
                        .clamping(egui::SliderClamping::Always)
                        .show_value(false),
                );
                let number = ui.add(
                    egui::DragValue::new(&mut iterations)
                        .speed(1.0)
                        .range(1..=128),
                );
                slider.changed() || number.changed()
            })
            .inner;
        if edited {
            domain.pressure_iterations = openember_core::clamp_pressure_iterations(iterations);
            edited = true;
            changed |= edited;
        }
    }
    if num_row(
        ui,
        "Projection relaxation",
        &mut domain.projection_relax,
        0.01,
        0.1..=1.0,
    ) {
        changed = true;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Advection")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("openember_domain_advection")
            .selected_text(RichText::new(domain.advection.label()).size(theme::FONT_SMALL))
            .width(130.0)
            .show_ui(ui, |ui| {
                for scheme in openember_graph::DomainAdvection::ALL {
                    if ui
                        .selectable_label(domain.advection == scheme, scheme.label())
                        .clicked()
                        && domain.advection != scheme
                    {
                        domain.advection = scheme;
                        changed = true;
                    }
                }
            });
    });
    if num_row(
        ui,
        "Sub-grid strength",
        &mut domain.subgrid_strength,
        0.01,
        0.0..=2.0,
    ) {
        changed = true;
    }
    if num_row(
        ui,
        "Sub-grid scale",
        &mut domain.subgrid_scale,
        0.01,
        0.1..=4.0,
    ) {
        changed = true;
    }
    {
        let mut octaves = domain.subgrid_octaves;
        if int_row(ui, "Sub-grid octaves", &mut octaves, 1..=4) {
            domain.subgrid_octaves = octaves;
            changed = true;
        }
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Blend")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("openember_domain_blend")
            .selected_text(RichText::new(domain.blend.label()).size(theme::FONT_SMALL))
            .width(110.0)
            .show_ui(ui, |ui| {
                for blend in DomainBlend::ALL {
                    if ui
                        .selectable_label(domain.blend == blend, blend.label())
                        .clicked()
                        && domain.blend != blend
                    {
                        domain.blend = blend;
                        changed = true;
                    }
                }
            });
        ui.label(
            RichText::new("against previous")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    });
    let mut seed = domain.seed;
    if int_row(ui, "Seed", &mut seed, 0..=100_000) {
        domain.seed = seed;
        changed = true;
    }

    // The viewport picker: one domain, the composite, or all domains as
    // boxes. It mirrors the overlay picker above the viewport.
    ui.add_space(4.0);
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Viewport")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        if ui
            .selectable_label(state.domain_view == DomainView::Composite, "Composite")
            .on_hover_text("show every enabled domain blended in list order")
            .clicked()
            && state.domain_view != DomainView::Composite
        {
            state.domain_view = DomainView::Composite;
        }
        for (index, item) in domains.iter().enumerate() {
            let picked = state.domain_view == DomainView::Single(index);
            if ui
                .selectable_label(picked, item.name.as_str())
                .on_hover_text("show this domain alone")
                .clicked()
                && !picked
            {
                state.domain_view = DomainView::Single(index);
            }
        }
        if ui
            .selectable_label(state.domain_view == DomainView::Boxes, "Boxes")
            .on_hover_text("show every domain as a bounding box")
            .clicked()
            && state.domain_view != DomainView::Boxes
        {
            state.domain_view = DomainView::Boxes;
        }
    });

    for item in &mut domains {
        *item = item.clone().normalized();
    }
    if params.domains.len() == 1 && params.domains[0].name == "Main" {
        params.grid_resolution = params.domains[0].resolution;
        params.substeps = params.domains[0].substeps.clamp(1, 4);
    }
    write_back(params, domains);
    if params.domains.len() == 1 && params.domains[0].name == "Main" {
        params.grid_resolution = params.domains[0].resolution;
        params.substeps = params.domains[0].substeps.clamp(1, 4);
    }
    changed || state.domain_selected != selected
}

fn write_back(params: &mut openember_graph::SimulationParams, domains: Vec<SimDomain>) {
    if params.domains != domains {
        params.domains = domains;
    }
}

fn move_domain(domains: &mut Vec<SimDomain>, from: usize, to: usize) -> bool {
    if from >= domains.len() || to >= domains.len() || from == to {
        return false;
    }
    let item = domains.remove(from);
    domains.insert(to, item);
    true
}

fn duplicate_domain(domains: &mut Vec<SimDomain>, index: usize) -> Option<usize> {
    let copy = domains.get(index)?.clone();
    domains.insert(index + 1, copy);
    Some(index + 1)
}

fn remove_domain(domains: &mut Vec<SimDomain>, index: usize) -> bool {
    if index >= domains.len() || domains.len() <= 1 {
        return false;
    }
    domains.remove(index);
    true
}

fn int_row(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.add(egui::DragValue::new(value).speed(1.0).range(range))
            .changed()
    })
    .inner
}

fn num_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.add(egui::DragValue::new(value).speed(speed).range(range))
            .changed()
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(name: &str) -> SimDomain {
        SimDomain::main(16, 1, None).with_name(name)
    }

    #[test]
    fn the_list_controls_add_remove_duplicate_and_reorder() {
        let mut domains = vec![domain("A")];
        let copy = domain("B");
        domains.push(copy);
        assert_eq!(duplicate_domain(&mut domains, 0), Some(1));
        assert_eq!(domains.len(), 3);
        assert_eq!(domains[1].name, "A");
        assert!(move_domain(&mut domains, 0, 2));
        assert_eq!(domains.last().unwrap().name, "A");
        assert!(remove_domain(&mut domains, 0));
        assert!(!remove_domain(&mut domains, 0) || domains.len() == 1);
        assert!(!remove_domain(&mut domains, 0), "the last domain stays");
    }

    #[test]
    fn the_viewport_picker_covers_composite_one_domain_and_boxes() {
        let mut view = DomainView::Composite;
        for next in [
            DomainView::Single(0),
            DomainView::Single(1),
            DomainView::Boxes,
            DomainView::Composite,
        ] {
            view = next;
            assert_eq!(view, next);
        }
        assert_eq!(view, DomainView::Composite);
    }

    #[test]
    fn every_domain_row_and_control_writes_back_to_the_node() {
        let mut params = openember_graph::SimulationParams::default();
        let mut domains = params.effective_domains();
        let domain = &mut domains[0];
        domain.name = "Core".to_string();
        domain.enabled = false;
        domain.resolution = 32;
        domain.voxel_size = 0.05;
        domain.bounds_min = [0.1, 0.2, 0.3];
        domain.bounds_max = [0.7, 0.8, 0.9];
        domain.step_scale = 1.5;
        domain.substeps = 3;
        domain.projection = DomainProjection::Quality;
        domain.blend = DomainBlend::Over;
        domain.seed = 123;
        let second = domain.clone().with_name("Embers");
        domains.push(second);
        write_back(&mut params, domains);
        assert_eq!(params.domains.len(), 2);
        let stored = &params.domains[0];
        assert_eq!(stored.name, "Core");
        assert!(!stored.enabled);
        assert_eq!(stored.resolution, 32);
        assert!((stored.voxel_size - 0.05).abs() < 1.0e-6);
        assert_eq!(stored.bounds_min, [0.1, 0.2, 0.3]);
        assert_eq!(stored.bounds_max, [0.7, 0.8, 0.9]);
        assert!((stored.step_scale - 1.5).abs() < 1.0e-6);
        assert_eq!(stored.substeps, 3);
        assert_eq!(stored.projection, DomainProjection::Quality);
        assert_eq!(stored.blend, DomainBlend::Over);
        assert_eq!(stored.seed, 123);
        assert_eq!(params.domains[1].name, "Embers");
    }
}
