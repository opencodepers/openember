//! The node/parameter picker shared by oscillator and modulator panels.

use egui::{RichText, Ui};
use openember_graph::params::ParamTarget;
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// One node that has numeric parameters to drive or read.
#[derive(Clone, Debug)]
pub struct Choice {
    /// Node id.
    pub node: NodeId,
    /// Node name shown in the combo.
    pub name: String,
    /// Numeric parameter paths of the node.
    pub paths: Vec<String>,
}

/// The nodes a modulator or oscillator can point at, in node id order.
pub fn choices(graph: &Graph, me: NodeId) -> Vec<Choice> {
    let mut out: Vec<Choice> = graph
        .nodes()
        .iter()
        .filter(|node| node.id != me)
        .filter(|node| {
            !matches!(
                node.kind,
                NodeKind::Oscillator(_)
                    | NodeKind::Modulator(_)
                    | NodeKind::ModConstant(_)
                    | NodeKind::ModCycle(_)
                    | NodeKind::ModCombine(_)
                    | NodeKind::ModAdsr(_)
            )
        })
        .filter_map(|node| {
            let paths = openember_graph::numeric_paths(&node.kind);
            (!paths.is_empty()).then(|| Choice {
                node: node.id,
                name: node.name.clone(),
                paths,
            })
        })
        .collect();
    out.sort_by_key(|choice| choice.node);
    out
}

/// Two combos: the target node and the numeric parameter on it. Returns true
/// when the choice changed.
pub fn rows(
    ui: &mut Ui,
    me: NodeId,
    label: &str,
    choices: &[Choice],
    target: &mut Option<ParamTarget>,
) -> bool {
    let mut changed = false;
    ui.label(
        RichText::new(label)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    if choices.is_empty() {
        ui.label(
            RichText::new("no other node with a numeric parameter yet")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
        return false;
    }
    let chosen_node = target
        .as_ref()
        .and_then(|target| {
            choices
                .iter()
                .find(|choice| choice.node == target.node)
                .map(|choice| choice.name.clone())
        })
        .unwrap_or_else(|| "none".to_string());
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Node")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("param_target_node", me.to_string(), label))
            .selected_text(chosen_node)
            .width(150.0)
            .show_ui(ui, |ui| {
                if ui.selectable_label(target.is_none(), "none").clicked() {
                    *target = None;
                    changed = true;
                }
                for choice in choices {
                    let picked = target
                        .as_ref()
                        .is_some_and(|target| target.node == choice.node);
                    if ui.selectable_label(picked, choice.name.as_str()).clicked() {
                        let first = choice.paths[0].clone();
                        *target = Some(ParamTarget::new(choice.node, first));
                        changed = true;
                    }
                }
            });
    });
    if let Some(picked) = target.as_mut() {
        let Some(choice) = choices.iter().find(|choice| choice.node == picked.node) else {
            *target = None;
            return true;
        };
        if !choice.paths.contains(&picked.param) {
            picked.param = choice.paths[0].clone();
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Parameter")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            egui::ComboBox::from_id_salt(("param_target_path", me.to_string(), label))
                .selected_text(picked.param.as_str())
                .width(170.0)
                .show_ui(ui, |ui| {
                    for path in &choice.paths {
                        if ui
                            .selectable_label(picked.param == *path, path.as_str())
                            .clicked()
                        {
                            picked.param = path.clone();
                            changed = true;
                        }
                    }
                });
        });
    }
    ui.separator();
    changed
}
