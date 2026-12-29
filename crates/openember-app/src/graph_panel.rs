//! The Node Info panel: the rows of the selected node and of the scene.

use egui::{RichText, Ui};
use openember_graph::{Document, NodeId};
use openember_ui::theme::{self, Theme};

/// Draws the rows of the selected node, in a scroll area. True when a value of
/// the selected node changed.
pub(crate) fn inspector(
    ui: &mut Ui,
    document: &mut Document,
    theme: Theme,
    selected: &mut Option<NodeId>,
    state: &mut openember_ui::UiState,
    grid: openember_core::Grid,
    grid_budget: u64,
) -> bool {
    let mut force_changed = false;
    let mut mesh_changed = false;
    let mut shape_changed = false;
    let mut mask_changed = false;
    egui::ScrollArea::vertical()
        .id_salt("openember_node_info_rows")
        .auto_shrink([false, false])
        .vertical_scroll_offset(state.details_scroll.max(0.0))
        .show(ui, |ui| {
            ui.add_space(4.0);
            let id = *selected;
            // A filter that is set hides the header too, so the rows it keeps
            // start at the top of the panel.
            if !openember_ui::details::filtering(ui.ctx()) {
                node_header(ui, document, id);
                state.node_tab = node_tab_bar(ui, document, id, state.node_tab);
            }

            // The Domain tab leads with the Domains list and its per-domain
            // rows, then the node's field grids, before the other tab rows.
            if !openember_ui::details::filtering(ui.ctx())
                && let Some(id) = id
                && state.node_tab == 0
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Simulation(_))
                )
            {
                shape_changed |= crate::domain_panel::panel(ui, &mut document.graph, id, state);
                ui.separator();
                let _ = crate::grid_panel::panel_with_budget(
                    ui,
                    &mut document.graph,
                    id,
                    grid,
                    grid_budget,
                );
                ui.separator();
            }

            let original_tab = state.node_tab;
            let draw_tabs: Vec<usize> = if openember_ui::details::filtering(ui.ctx())
                && let Some(id) = id
                && let Some(node) = document.graph.node(id)
            {
                (0..node_tabs(&node.kind).len().max(1)).collect()
            } else {
                vec![state.node_tab]
            };
            for tab in draw_tabs {
                state.node_tab = tab;
                if let Some(id) = id {
                    force_changed |= crate::force_panel::force_panel(
                        ui,
                        id,
                        &mut document.graph,
                        &mut document.timeline,
                        state.frame as u32,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Emitter(_))
                    )
                {
                    shape_changed |=
                        crate::emitter_panel::panel(ui, &mut document.graph, id, state.node_tab);
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Collider(_))
                            | Some(openember_graph::NodeKind::CylinderCollider(_))
                    )
                {
                    shape_changed |=
                        crate::collider_panel::panel(ui, &mut document.graph, id, state.node_tab);
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Modulator(_))
                            | Some(openember_graph::NodeKind::ModConstant(_))
                            | Some(openember_graph::NodeKind::ModCycle(_))
                            | Some(openember_graph::NodeKind::ModCombine(_))
                            | Some(openember_graph::NodeKind::ModAdsr(_))
                    )
                {
                    shape_changed |= crate::modulator_panel::panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.frame as f32,
                        &document.timeline,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::ColourRamp(_))
                            | Some(openember_graph::NodeKind::GradientMap(_))
                            | Some(openember_graph::NodeKind::ColourAdjust(_))
                            | Some(openember_graph::NodeKind::Colour(_))
                            | Some(openember_graph::NodeKind::ColourSelector(_))
                    )
                {
                    shape_changed |=
                        crate::colour_panel::panel(ui, &mut document.graph, id, state.node_tab);
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::PointLight(_))
                            | Some(openember_graph::NodeKind::SpotLight(_))
                            | Some(openember_graph::NodeKind::DirectionalLight(_))
                            | Some(openember_graph::NodeKind::Ambient(_))
                            | Some(openember_graph::NodeKind::VolumeLight(_))
                            | Some(openember_graph::NodeKind::Camera(_))
                            | Some(openember_graph::NodeKind::CameraLookAt(_))
                            | Some(openember_graph::NodeKind::ToneCurve(_))
                            | Some(openember_graph::NodeKind::Skybox(_))
                            | Some(openember_graph::NodeKind::Ground(_))
                            | Some(openember_graph::NodeKind::VolumeShade(_))
                            | Some(openember_graph::NodeKind::Blur(_))
                            | Some(openember_graph::NodeKind::Remap(_))
                            | Some(openember_graph::NodeKind::Transform(_))
                            | Some(openember_graph::NodeKind::Blend(_))
                            | Some(openember_graph::NodeKind::VolumeBlur(_))
                            | Some(openember_graph::NodeKind::VolumeRemap(_))
                            | Some(openember_graph::NodeKind::VolumeTransform(_))
                            | Some(openember_graph::NodeKind::VolumeBlend(_))
                            | Some(openember_graph::NodeKind::MeshImport(_))
                            | Some(openember_graph::NodeKind::VdbImport(_))
                            | Some(openember_graph::NodeKind::CameraImport(_))
                            | Some(openember_graph::NodeKind::MidiImport(_))
                    )
                {
                    shape_changed |=
                        crate::scene_panel::panel(ui, &mut document.graph, id, state.node_tab);
                }
                if let Some(id) = id
                    && document
                        .graph
                        .node(id)
                        .is_some_and(|node| crate::node_extra_panel::owns(&node.kind))
                {
                    shape_changed |= crate::node_extra_panel::panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.node_tab,
                        &mut state.look,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::ParticleEmitter(_))
                    )
                {
                    shape_changed |= crate::particle_panel::panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.node_tab,
                        &mut document.timeline,
                        state.frame as u32,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Burst(_))
                    )
                {
                    shape_changed |= crate::burst_panel::burst_panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::ExportParticles(_))
                    )
                {
                    shape_changed |= crate::burst_panel::export_panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Import(_))
                    )
                {
                    shape_changed |=
                        crate::import_panel::panel(ui, &mut document.graph, id, state.node_tab);
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Oscillator(_))
                    )
                {
                    shape_changed |= crate::oscillator_panel::panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.frame as f32,
                        60.0,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(kind) if crate::shape_nodes_panel::owns(kind)
                    )
                {
                    shape_changed |= crate::shape_nodes_panel::panel(
                        ui,
                        &mut document.graph,
                        id,
                        state.node_tab,
                    );
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::Shape(_))
                    )
                {
                    if state.node_tab == 0 {
                        mesh_changed |= crate::mesh_panel::mesh_panel(ui, &mut document.graph, id);
                    }
                    if state.node_tab == 1 {
                        shape_changed |= crate::keyed_params::shape_key_rows(
                            ui,
                            &mut document.timeline,
                            state.frame as u32,
                            &mut document.graph,
                            id,
                        );
                    }
                }
                if let Some(id) = id
                    && matches!(
                        document.graph.node(id).map(|node| &node.kind),
                        Some(openember_graph::NodeKind::VolumeMask(_))
                    )
                {
                    mask_changed |= crate::mask_panel::mask_panel(
                        ui,
                        &mut document.timeline,
                        state.frame as u32,
                        &mut document.graph,
                        id,
                        state.node_tab,
                    );
                }
                if let Some(id) = id {
                    shape_changed |= crate::keyed_params::node_key_rows(
                        ui,
                        &mut document.timeline,
                        state.frame as u32,
                        &mut document.graph,
                        id,
                    );
                }
                crate::keyed_params::panel(
                    ui,
                    &mut document.timeline,
                    state.frame as u32,
                    &mut state.sim,
                    &mut state.render,
                );
                crate::keyed_params::collider_panel(
                    ui,
                    &mut document.timeline,
                    state.frame as u32,
                    &mut document.graph,
                );
            }
            state.node_tab = original_tab;
            ui.add_space(6.0);
        });
    let _ = theme;
    // A node kind can change under the same selection (a switch from one
    // kind to another), so the active tab is kept inside the strip.
    if let Some(id) = *selected
        && let Some(node) = document.graph.node(id)
    {
        let count = node_tabs(&node.kind).len().max(1);
        if state.node_tab >= count {
            state.node_tab = 0;
        }
    }
    force_changed || mesh_changed || shape_changed || mask_changed
}

/// The row labels the timeline holds a key on: the keyed paths mapped to the
/// names the rows show, so the key filter and the rows agree.
pub(crate) fn keyed_labels(document: &Document) -> Vec<String> {
    let keyed = document.timeline.keyed_paths();
    let mut labels = crate::node_details::keyed_labels(&crate::keyed_params::SIM, &keyed);
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::EMITTER,
        &keyed,
    ));
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::RENDER,
        &keyed,
    ));
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::PARTICLE,
        &keyed,
    ));
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::PARTICLE_INT,
        &keyed,
    ));
    labels
}

/// The EmberGen parameter tabs of a node kind, in EmberGen 0.5 order.
///
/// A node whose EmberGen page lists no tabs returns an empty slice and draws
/// all of its rows in one panel with no tab strip.
pub(crate) fn node_tabs(kind: &openember_graph::NodeKind) -> &'static [&'static str] {
    use openember_graph::{ForceKind, NodeKind};
    match kind {
        NodeKind::Simulation(_) => &[
            "Domain",
            "Simulation",
            "Time Control",
            "Solver",
            "Combustion",
            "Dissipation",
            "Diffusion",
            "Vorticity",
            "Force",
            "Wind",
            "Shredding",
            "Mask",
        ],
        NodeKind::Emitter(_) => &[
            "Activity",
            "Transform",
            "Emission",
            "Pressure",
            "Forces",
            "Visuals",
        ],
        NodeKind::ParticleEmitter(_) => &[
            "Emission",
            "Transform",
            "Freeze",
            "Life",
            "Initial forces",
            "Active forces",
            "Collisions",
            "Shape",
            "Rendering",
            "Injection",
        ],
        NodeKind::Burst(_) => &["Main", "Transform", "Positions", "Shapes"],
        NodeKind::ExportParticles(_) => &["Export", "Controls"],
        NodeKind::Modulator(_) => &["Modulator", "Output"],
        NodeKind::ModConstant(_) => &["Constant", "Output"],
        NodeKind::ModCycle(_) => &["Cycle", "Output"],
        NodeKind::ModCombine(_) => &["Combine", "Output"],
        NodeKind::ModAdsr(_) => &["ADSR", "Output"],
        NodeKind::Oscillator(_) => &["Oscillator", "Output"],
        NodeKind::Import(_) => &[
            "Asset",
            "Animations",
            "Transform",
            "Playback",
            "Simulation",
            "Rendering",
            "Control",
            "Mask",
        ],
        NodeKind::Shape(_) => &["General", "Transform"],
        NodeKind::ShapeTransform(_)
        | NodeKind::ShapeBlend(_)
        | NodeKind::ShapeModifier(_)
        | NodeKind::ShapeNoise(_) => &[],
        NodeKind::Force(params) => match params.kind {
            ForceKind::Line => &["General", "Transform", "Chaos", "Masking"],
            ForceKind::VectorField => &["Asset", "Transform"],
            ForceKind::Vorticles => &[
                "Main",
                "Transform",
                "Position",
                "Orientation",
                "Life",
                "Force",
                "Size",
            ],
            ForceKind::Wind
            | ForceKind::Vortex
            | ForceKind::Drag
            | ForceKind::Turbulence
            | ForceKind::Toroidal
            | ForceKind::Point => &["General", "Transform"],
        },
        NodeKind::Collider(_) => &["General", "Transform", "Physics", "Visuals"],
        NodeKind::CylinderCollider(_) => &["General", "Physics", "Visuals"],
        NodeKind::VolumeMask(_) => &["Visual", "Particles"],
        NodeKind::ColourRamp(_) => &[],
        NodeKind::GradientMap(_) => &[],
        NodeKind::ColourAdjust(_) => &[],
        NodeKind::Colour(_) => &[],
        NodeKind::ColourSelector(_) => &[],
        NodeKind::PointLight(_)
        | NodeKind::SpotLight(_)
        | NodeKind::DirectionalLight(_)
        | NodeKind::Ambient(_)
        | NodeKind::VolumeLight(_) => &[],
        NodeKind::Camera(_) => &["General", "Transform", "Display", "Preview", "Backplate"],
        NodeKind::CameraLookAt(_) => &[],
        NodeKind::ToneCurve(_) => &[],
        NodeKind::Skybox(_) => &[],
        NodeKind::Ground(_) => &[],
        NodeKind::VolumeShade(_) => &[
            "Lighting",
            "Scattering",
            "AO (adv)",
            "Emissive Masking",
            "Flames",
            "Smoke",
            "Fuel",
            "Rendering",
        ],
        NodeKind::Blur(_) => &["Post Process"],
        NodeKind::Remap(_) => &["Post Modulation"],
        NodeKind::Transform(_) => &["Post Process"],
        NodeKind::Blend(_) => &["Post Process"],
        NodeKind::VolumeBlur(_) => &["Post Process"],
        NodeKind::VolumeRemap(_) => &["Post Modulation"],
        NodeKind::VolumeTransform(_) => &["Transform", "Slicing Mask"],
        NodeKind::VolumeBlend(_) => &["Blend"],
        NodeKind::MeshImport(_) => &[
            "Asset",
            "Animations",
            "Transform",
            "Playback",
            "Simulation",
            "Rendering",
            "Control",
            "Mask",
        ],
        NodeKind::VdbImport(_) => &["Asset"],
        NodeKind::CameraImport(_) => &["Asset", "Transform", "Display"],
        NodeKind::MidiImport(_) => &["MIDI", "Output"],
        NodeKind::Render(_) => &["Render", "Output", "Look"],
    }
}

/// Draws the parameter tab strip above the rows. Returns the active tab, reset
/// to the first when the selected node changed shape or has no tabs.
fn node_tab_bar(
    ui: &mut Ui,
    document: &Document,
    selected: Option<NodeId>,
    current: usize,
) -> usize {
    let Some(kind) = selected
        .and_then(|id| document.graph.node(id))
        .map(|node| &node.kind)
    else {
        return 0;
    };
    let tabs = node_tabs(kind);
    if tabs.len() < 2 {
        return 0;
    }
    let mut active = current.min(tabs.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (index, label) in tabs.iter().enumerate() {
            let picked = active == index;
            let text = RichText::new(*label)
                .size(theme::FONT_SMALL)
                .color(if picked {
                    theme::text()
                } else {
                    theme::muted()
                });
            if ui.selectable_label(picked, text).clicked() {
                active = index;
            }
            let _ = &active;
        }
    });
    ui.separator();
    active
}

/// The selected node: its name, its type and its summary.
fn node_header(ui: &mut Ui, document: &mut Document, selected: Option<NodeId>) {
    let Some(id) = selected else {
        return;
    };
    let Some(node) = document.graph.node(id) else {
        return;
    };
    let kind = node.kind.label();
    let summary = node.kind.summary();
    let mut name = node.name.clone();
    ui.label(
        RichText::new(format!("Inspector · {id}"))
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        ui.label(RichText::new("Name").color(theme::muted()));
        ui.add_space(theme::SPACE_8);
        if ui.text_edit_singleline(&mut name).changed() {
            document.graph.set_name(id, &name);
        }
    });
    ui.label(RichText::new(kind).color(theme::muted()));
    ui.label(
        RichText::new(summary)
            .size(theme::FONT_SMALL)
            .color(theme::text()),
    );
    ui.separator();
}

#[cfg(test)]
mod tests {
    use super::node_tabs;
    use openember_graph::NodeKind;

    #[test]
    fn the_modulator_nodes_have_their_own_tab_and_the_output_tab() {
        for (kind, main) in [
            (NodeKind::Modulator(Default::default()), "Modulator"),
            (NodeKind::ModConstant(Default::default()), "Constant"),
            (NodeKind::ModCycle(Default::default()), "Cycle"),
            (NodeKind::ModCombine(Default::default()), "Combine"),
            (NodeKind::ModAdsr(Default::default()), "ADSR"),
        ] {
            assert_eq!(node_tabs(&kind), &[main, "Output"], "{}", kind.label());
        }
    }

    #[test]
    fn v034_closed_parity_rows_keep_their_documented_tabs() {
        use openember_graph::params::{ForceKind, ForceParams};
        // The 13 rows that were still known differences at v0.33.0. Each
        // close reason in docs/PARITY.md names the OpenEmber side checked here.
        for (kind, tabs) in [
            (
                NodeKind::Modulator(Default::default()),
                &["Modulator", "Output"][..],
            ),
            (
                NodeKind::ModConstant(Default::default()),
                &["Constant", "Output"][..],
            ),
            (
                NodeKind::ModCycle(Default::default()),
                &["Cycle", "Output"][..],
            ),
            (
                NodeKind::ModCombine(Default::default()),
                &["Combine", "Output"][..],
            ),
            (
                NodeKind::ModAdsr(Default::default()),
                &["ADSR", "Output"][..],
            ),
            (
                NodeKind::Oscillator(Default::default()),
                &["Oscillator", "Output"][..],
            ),
            (NodeKind::GradientMap(Default::default()), &[][..]),
            (NodeKind::ColourAdjust(Default::default()), &[][..]),
            (NodeKind::ToneCurve(Default::default()), &[][..]),
            (NodeKind::VdbImport(Default::default()), &["Asset"][..]),
            (
                NodeKind::CameraImport(Default::default()),
                &["Asset", "Transform", "Display"][..],
            ),
            (
                NodeKind::MidiImport(Default::default()),
                &["MIDI", "Output"][..],
            ),
        ] {
            assert_eq!(node_tabs(&kind), tabs, "{}", kind.label());
        }
        let force = |kind| {
            node_tabs(&NodeKind::Force(ForceParams {
                kind,
                ..ForceParams::default()
            }))
            .to_vec()
        };
        assert_eq!(
            force(ForceKind::Line),
            ["General", "Transform", "Chaos", "Masking"]
        );
        assert_eq!(force(ForceKind::VectorField), ["Asset", "Transform"]);
        assert_eq!(
            force(ForceKind::Vorticles),
            [
                "Main",
                "Transform",
                "Position",
                "Orientation",
                "Life",
                "Force",
                "Size"
            ]
        );
        for kind in [
            ForceKind::Wind,
            ForceKind::Vortex,
            ForceKind::Drag,
            ForceKind::Turbulence,
            ForceKind::Toroidal,
            ForceKind::Point,
        ] {
            assert_eq!(force(kind), ["General", "Transform"], "{kind:?}");
        }
    }

    #[test]
    fn v034_parity_ledger_has_no_open_rows() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/PARITY.md");
        let ledger = std::fs::read_to_string(&path).expect("docs/PARITY.md exists");
        assert!(
            !ledger.contains("| Known difference |"),
            "no parity row may stay a known difference"
        );
        assert_eq!(ledger.matches("Closed in 0.34.0:").count(), 13);
        for node in [
            "| Modulator |",
            "| Modulator: Constant |",
            "| Modulator: Cycle |",
            "| Modulator: Combine |",
            "| Modulator: ADSR |",
            "| Oscillator |",
            "| Force |",
            "| Gradient Map |",
            "| Colour Adjust |",
            "| Tone Curve |",
            "| VDB Import |",
            "| Camera Import |",
            "| MIDI Import |",
        ] {
            let row = ledger
                .lines()
                .find(|line| line.starts_with(node))
                .unwrap_or_else(|| panic!("{node} is in the ledger"));
            assert!(row.contains("| Closed in 0.34.0 |"), "{node}");
        }
    }

    #[test]
    fn every_node_kind_has_the_embergen_tabs() {
        assert!(
            !include_str!("graph_panel.rs").contains(concat!("No controls on this tab", " yet.")),
            "the flat-tab placeholder is gone"
        );
        let expected: Vec<(&str, &[&str])> = vec![
            (
                "Simulation",
                &[
                    "Domain",
                    "Simulation",
                    "Time Control",
                    "Solver",
                    "Combustion",
                    "Dissipation",
                    "Diffusion",
                    "Vorticity",
                    "Force",
                    "Wind",
                    "Shredding",
                    "Mask",
                ],
            ),
            (
                "Emitter",
                &[
                    "Activity",
                    "Transform",
                    "Emission",
                    "Pressure",
                    "Forces",
                    "Visuals",
                ],
            ),
            (
                "Particle Emitter",
                &[
                    "Emission",
                    "Transform",
                    "Freeze",
                    "Life",
                    "Initial forces",
                    "Active forces",
                    "Collisions",
                    "Shape",
                    "Rendering",
                    "Injection",
                ],
            ),
            (
                "Shapes: Burst",
                &["Main", "Transform", "Positions", "Shapes"],
            ),
            ("Export: Particles", &["Export", "Controls"]),
            ("Modulator", &["Modulator", "Output"]),
            ("Modulator: Constant", &["Constant", "Output"]),
            ("Modulator: Cycle", &["Cycle", "Output"]),
            ("Modulator: Combine", &["Combine", "Output"]),
            ("Modulator: ADSR", &["ADSR", "Output"]),
            ("Oscillator", &["Oscillator", "Output"]),
            (
                "Import",
                &[
                    "Asset",
                    "Animations",
                    "Transform",
                    "Playback",
                    "Simulation",
                    "Rendering",
                    "Control",
                    "Mask",
                ],
            ),
            ("Shape", &["General", "Transform"]),
            ("Shape: Transform", &[]),
            ("Shape: Blend", &[]),
            ("Shape: Modifier", &[]),
            ("Shape: Noise", &[]),
            ("Turbulence Force", &["General", "Transform"]),
            ("Collider", &["General", "Transform", "Physics", "Visuals"]),
            ("Cylinder Collider", &["General", "Physics", "Visuals"]),
            ("Mask", &["Visual", "Particles"]),
            ("Colour Ramp", &[]),
            ("Gradient Map", &[]),
            ("Colour Adjust", &[]),
            ("Color", &[]),
            ("Color: Selector", &[]),
            ("Point Light", &[]),
            ("Spot Light", &[]),
            ("Directional Light", &[]),
            ("Ambient", &[]),
            ("Volumetric Light", &[]),
            (
                "Camera",
                &["General", "Transform", "Display", "Preview", "Backplate"],
            ),
            ("Camera: Look At", &[]),
            ("Tone Curve", &[]),
            ("Skybox", &[]),
            ("Ground", &[]),
            (
                "Volume Shade",
                &[
                    "Lighting",
                    "Scattering",
                    "AO (adv)",
                    "Emissive Masking",
                    "Flames",
                    "Smoke",
                    "Fuel",
                    "Rendering",
                ],
            ),
            ("Blur", &["Post Process"]),
            ("Remap", &["Post Modulation"]),
            ("Transform", &["Post Process"]),
            ("Blend", &["Post Process"]),
            ("Volume Processing: Blur", &["Post Process"]),
            ("Volume Processing: Remap", &["Post Modulation"]),
            (
                "Volume Processing: Transform",
                &["Transform", "Slicing Mask"],
            ),
            ("Volume Processing: Blend", &["Blend"]),
            (
                "Mesh Import",
                &[
                    "Asset",
                    "Animations",
                    "Transform",
                    "Playback",
                    "Simulation",
                    "Rendering",
                    "Control",
                    "Mask",
                ],
            ),
            ("VDB Import", &["Asset"]),
            ("Camera Import", &["Asset", "Transform", "Display"]),
            ("MIDI Import", &["MIDI", "Output"]),
            ("Render", &["Render", "Output", "Look"]),
        ];
        let catalogue = NodeKind::catalogue();
        assert_eq!(expected.len(), 50);
        assert_eq!(catalogue.len(), 50);
        for kind in catalogue {
            let tabs = node_tabs(&kind);
            let (_, want) = expected
                .iter()
                .find(|(label, _)| *label == kind.label())
                .unwrap_or_else(|| panic!("no reference row for {}", kind.label()));
            assert_eq!(tabs, *want, "{} tabs", kind.label());
            for tab in tabs {
                assert!(!tab.is_empty(), "{} has an empty tab label", kind.label());
            }
        }
        assert_eq!(
            node_tabs(&NodeKind::SpotLight(Default::default())),
            &[] as &[&str]
        );
        assert_eq!(
            node_tabs(&NodeKind::Camera(Default::default())),
            &["General", "Transform", "Display", "Preview", "Backplate"]
        );
        assert_eq!(
            node_tabs(&NodeKind::Render(Default::default())),
            &["Render", "Output", "Look"]
        );
    }
}
