//! The three palettes: commands, parameters and projects.
//!
//! Each palette is one search box over one list. The arrow keys move the pick,
//! Return runs it and Escape closes the palette. The search model is pure, so
//! the filters are tested without a window.

use egui::{Key, RichText, Ui};
use openember_graph::{Document, NodeId, NodeKind};
use openember_library::{Library, Settings};

use crate::shortcuts::{Command, KeyMap};

/// Which list a palette shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Every command of the key map.
    Command,
    /// Every parameter of every node.
    Parameter,
    /// The presets of the library, recents first.
    Project,
}

impl Kind {
    /// The title above the search box.
    pub fn title(self) -> &'static str {
        match self {
            Self::Command => "Command palette",
            Self::Parameter => "Parameter palette",
            Self::Project => "Project palette",
        }
    }

    /// The hint inside the search box.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Command => "search commands by name or by what they do",
            Self::Parameter => "search a parameter on any node",
            Self::Project => "search a preset or a recent project",
        }
    }
}

/// What the palettes keep between frames.
#[derive(Default)]
pub struct Palette {
    /// The palette that is open, if any.
    pub open: Option<Kind>,
    /// The search text.
    pub query: String,
    /// The row the arrows last moved to.
    pub picked: usize,
    /// True for one frame, to put the cursor in the search box.
    pub focus: bool,
    /// A line under the list, for a preset that did not open.
    pub message: Option<String>,
}

impl Palette {
    /// Opens one palette on an empty search.
    pub fn open(&mut self, kind: Kind) {
        self.open = Some(kind);
        self.query.clear();
        self.picked = 0;
        self.focus = true;
        self.message = None;
    }

    /// Closes the palette.
    pub fn close(&mut self) {
        self.open = None;
        self.query.clear();
        self.picked = 0;
    }
}

/// What a pick asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Run this command.
    Run(Command),
    /// Select this node and show this row in the node details.
    Jump {
        /// The node that owns the parameter.
        node: NodeId,
        /// The row label the details panel filters to.
        label: String,
    },
    /// Open this preset of the library.
    Preset(String),
}

/// One row of a palette.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// The name of the row.
    pub label: String,
    /// The small line under the name: the node, or what the command does.
    pub detail: String,
    /// The key of the command, or empty.
    pub key: String,
    /// The group the row sits under, or empty.
    pub group: String,
    /// What a pick does.
    pub action: Action,
}

/// The words of a search, in lower case.
pub fn words(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == '_')
        .filter(|word| !word.is_empty())
        .map(|word| word.to_string())
        .collect()
}

/// True when every word of the search appears in the text.
pub fn matches(text: &str, words: &[String]) -> bool {
    let text = text.to_lowercase();
    words.iter().all(|word| text.contains(word.as_str()))
}

/// The commands that match a search, in key map order.
pub fn command_hits(keys: &KeyMap, query: &str) -> Vec<Hit> {
    let words = words(query);
    Command::ALL
        .iter()
        .filter(|command| {
            if words.is_empty() {
                return true;
            }
            let text = format!(
                "{} {} {} {}",
                command.label(),
                command.purpose(),
                command.section().label(),
                command.id().replace('_', " ")
            );
            matches(&text, &words)
        })
        .map(|command| Hit {
            label: command.label().to_string(),
            detail: command.purpose().to_string(),
            key: keys
                .binding(*command)
                .map(|binding| binding.label())
                .unwrap_or_default(),
            group: command.section().label().to_string(),
            action: Action::Run(*command),
        })
        .collect()
}

/// The parameter rows of one node kind: the path and the label of each.
pub fn node_rows(kind: &NodeKind) -> Vec<(&'static str, &'static str)> {
    match kind {
        NodeKind::Simulation(_) => crate::keyed_params::SIM.to_vec(),
        NodeKind::Render(_) => crate::keyed_params::RENDER.to_vec(),
        NodeKind::Emitter(_) => crate::keyed_params::EMITTER.to_vec(),
        NodeKind::Force(_) => crate::keyed_params::FORCE.to_vec(),
        NodeKind::Collider(_) | NodeKind::CylinderCollider(_) => {
            crate::keyed_params::COLLIDER.to_vec()
        }
        NodeKind::Shape(_) => openember_graph::shape_keys::SHAPE.to_vec(),
        NodeKind::ParticleEmitter(_) => vec![
            ("particle.rate", "Rate (puffs/s)"),
            ("particle.life", "Life (s)"),
            ("particle.size", "Size (m)"),
            ("particle.velocity", "Rate (m/s)"),
            ("particle.drag", "Drag"),
            ("particle.gravity", "Gravity (m/s²)"),
            ("particle.spread", "Spread (m)"),
            ("particle.count", "Count"),
        ],
        NodeKind::Oscillator(_) => vec![
            ("oscillator.rate", "Oscillator rate"),
            ("oscillator.amplitude", "Oscillator amplitude"),
            ("oscillator.phase", "Oscillator phase"),
            ("oscillator.offset", "Oscillator offset"),
        ],
        NodeKind::Modulator(_) => vec![
            ("modulator.rate", "Rate (Hz)"),
            ("modulator.value", "Value"),
            ("modulator.amount", "Modulator amount"),
        ],
        NodeKind::Import(_) => vec![
            ("import.scale", "Import scale"),
            ("import.samples", "Import samples"),
            ("import.volume.scale", "Volume scale"),
            ("import.volume.threshold", "Volume threshold"),
        ],
        NodeKind::Blur(_) => vec![("blur.radius", "Blur radius")],
        NodeKind::VolumeBlur(_) => vec![("motion_blur_intensity", "Motion blur intensity")],
        NodeKind::VolumeRemap(_) => vec![("constant_amplitude", "Constant amplitude")],
        NodeKind::VolumeTransform(_) => vec![("slice_offset", "Slice offset")],
        NodeKind::VolumeBlend(_) => vec![("factor", "Blend factor")],
        NodeKind::PointLight(_) | NodeKind::DirectionalLight(_) => {
            vec![("light.intensity", "Light intensity")]
        }
        _ => Vec::new(),
    }
}

/// Every parameter of every node, grouped by node, in graph order.
pub fn param_hits(document: &Document, query: &str) -> Vec<Hit> {
    let words = words(query);
    let mut hits = Vec::new();
    for node in document.graph.nodes() {
        let name = if node.name.is_empty() {
            node.kind.label().to_string()
        } else {
            node.name.clone()
        };
        for (path, label) in node_rows(&node.kind) {
            if !words.is_empty() && !matches(&format!("{label} {name} {path}"), &words) {
                continue;
            }
            hits.push(Hit {
                label: label.to_string(),
                detail: name.clone(),
                key: String::new(),
                group: name.clone(),
                action: Action::Jump {
                    node: node.id,
                    label: label.to_string(),
                },
            });
        }
    }
    hits
}

/// The presets of the library, the ones used most first, then the rest by
/// title. A search reads the title, the tags, the description and the id.
pub fn project_hits(library: &Library, settings: &Settings, query: &str) -> Vec<Hit> {
    let words = words(query);
    let mut list: Vec<&openember_library::PresetInfo> = library
        .presets
        .iter()
        .filter(|preset| {
            if words.is_empty() {
                return true;
            }
            let text = format!(
                "{} {} {} {}",
                preset.title,
                preset.tags.join(" "),
                preset.description,
                preset.id
            );
            matches(&text, &words)
        })
        .collect();
    list.sort_by(|a, b| {
        let uses_a = settings.uses.get(&a.id).copied().unwrap_or(0);
        let uses_b = settings.uses.get(&b.id).copied().unwrap_or(0);
        uses_b
            .cmp(&uses_a)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    list.into_iter()
        .map(|preset| Hit {
            label: preset.title.clone(),
            detail: preset.description.clone(),
            key: String::new(),
            group: if settings.uses.contains_key(&preset.id) {
                "recent".to_string()
            } else if preset.builtin {
                "built in".to_string()
            } else {
                "your presets".to_string()
            },
            action: Action::Preset(preset.id.clone()),
        })
        .collect()
}

/// The rows one palette shows for a search.
pub fn hits(
    kind: Kind,
    keys: &KeyMap,
    document: &Document,
    library: &Library,
    settings: &Settings,
    query: &str,
) -> Vec<Hit> {
    match kind {
        Kind::Command => command_hits(keys, query),
        Kind::Parameter => param_hits(document, query),
        Kind::Project => project_hits(library, settings, query),
    }
}

/// Draws the open palette and returns the pick of this frame.
pub fn window(
    ctx: &egui::Context,
    state: &mut Palette,
    keys: &KeyMap,
    document: &Document,
    library: &Library,
    settings: &Settings,
) -> Option<Action> {
    let kind = state.open?;
    let mut action = None;
    let mut close = false;
    egui::Area::new(egui::Id::unique("openember_palette"))
        .order(egui::Order::Foreground)
        .fixed_pos(palette_origin(ctx))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(520.0);
                ui.label(
                    RichText::new(kind.title())
                        .size(openember_ui::theme::FONT_LABEL)
                        .color(openember_ui::theme::muted()),
                );
                let field = ui.add(
                    egui::TextEdit::singleline(&mut state.query)
                        .hint_text(kind.hint())
                        .desired_width(f32::INFINITY),
                );
                if state.focus {
                    field.request_focus();
                    state.focus = false;
                }
                let list = hits(kind, keys, document, library, settings, &state.query);
                if state.picked >= list.len() {
                    state.picked = list.len().saturating_sub(1);
                }
                if field.has_focus() {
                    if ctx.input(|input| input.key_pressed(Key::ArrowDown)) {
                        state.picked = (state.picked + 1).min(list.len().saturating_sub(1));
                    }
                    if ctx.input(|input| input.key_pressed(Key::ArrowUp)) {
                        state.picked = state.picked.saturating_sub(1);
                    }
                    if ctx.input(|input| input.key_pressed(Key::Escape)) {
                        close = true;
                    }
                    if ctx.input(|input| input.key_pressed(Key::Enter))
                        && let Some(hit) = list.get(state.picked)
                    {
                        action = Some(hit.action.clone());
                    }
                }
                ui.separator();
                if list.is_empty() {
                    ui.label(
                        RichText::new("nothing matches")
                            .size(openember_ui::theme::FONT_SMALL)
                            .color(openember_ui::theme::faint()),
                    );
                }
                let mut group = String::new();
                for (index, hit) in list.iter().enumerate().take(10) {
                    if kind != Kind::Command && hit.group != group {
                        group = hit.group.clone();
                        ui.label(
                            RichText::new(group.as_str())
                                .size(openember_ui::theme::FONT_SMALL)
                                .color(openember_ui::theme::faint()),
                        );
                    }
                    if row(ui, hit, index == state.picked) {
                        action = Some(hit.action.clone());
                    }
                }
                if let Some(message) = &state.message {
                    ui.label(
                        RichText::new(message.as_str())
                            .size(openember_ui::theme::FONT_SMALL)
                            .color(openember_ui::theme::notice()),
                    );
                }
            });
        });
    if let Some(action) = action {
        state.close();
        return Some(action);
    }
    if close {
        state.close();
    }
    None
}

/// Where the palette sits: the middle of the window, a little above centre.
fn palette_origin(ctx: &egui::Context) -> egui::Pos2 {
    let screen = ctx.input(|input| input.content_rect());
    egui::pos2(
        screen.center().x - 260.0,
        screen.top() + screen.height() * 0.18,
    )
}

/// One row of a palette: the name, what it is, and the key at the right.
fn row(ui: &mut Ui, hit: &Hit, picked: bool) -> bool {
    use openember_ui::theme;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::click());
    if picked {
        ui.painter()
            .rect_filled(rect, 3.0, theme::accent().gamma_multiply(0.22));
        ui.painter().rect_stroke(
            rect,
            3.0,
            egui::Stroke::new(1.0, theme::accent()),
            egui::StrokeKind::Inside,
        );
    }
    let painter = ui.painter();
    let font = egui::FontId::proportional(theme::FONT_SMALL);
    painter.text(
        rect.left_center() + egui::vec2(6.0, 0.0),
        egui::Align2::LEFT_CENTER,
        &hit.label,
        font.clone(),
        if picked {
            theme::text()
        } else {
            theme::muted()
        },
    );
    if !hit.detail.is_empty() {
        let offset = 6.0
            + painter
                .layout_no_wrap(hit.label.clone(), font.clone(), theme::text())
                .size()
                .x
            + 10.0;
        painter.text(
            rect.left_center() + egui::vec2(offset, 0.0),
            egui::Align2::LEFT_CENTER,
            &hit.detail,
            font.clone(),
            theme::faint(),
        );
    }
    if !hit.key.is_empty() {
        painter.text(
            rect.right_center() - egui::vec2(6.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            &hit.key,
            egui::FontId::monospace(theme::FONT_SMALL - 1.0),
            theme::faint(),
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::presets;

    fn keys() -> KeyMap {
        KeyMap::default()
    }

    #[test]
    fn the_command_search_reads_the_name_the_section_and_the_purpose() {
        let all = command_hits(&keys(), "");
        assert_eq!(all.len(), Command::ALL.len());
        assert_eq!(all[0].key, "Space", "the first command shows its key");

        // By name.
        let by_name = command_hits(&keys(), "undo");
        assert!(by_name.iter().any(|hit| hit.label == "Undo"));

        // By what it does: "play" is not in the label of Play / Pause.
        let by_purpose = command_hits(&keys(), "play");
        assert!(
            by_purpose.iter().any(|hit| hit.label == "Play / Pause"),
            "{by_purpose:?}"
        );

        // By section.
        let camera = command_hits(&keys(), "camera front");
        assert!(camera.iter().any(|hit| hit.label == "Front view"));

        // Two words must both match.
        assert!(command_hits(&keys(), "undo camera").is_empty());
    }

    #[test]
    fn the_parameter_search_lists_every_node_and_filters_by_name() {
        let document = presets::vortex_plume_document();
        let all = param_hits(&document, "");
        assert!(!all.is_empty());
        for hit in &all {
            match &hit.action {
                Action::Jump { node, label } => {
                    assert_eq!(hit.label, *label);
                    assert!(document.graph.node(*node).is_some());
                }
                _ => panic!("a parameter row jumps to a node"),
            }
        }

        let fuel = param_hits(&document, "fuel");
        assert!(fuel.iter().any(|hit| hit.label == "Fuel"));
        assert!(
            fuel.iter()
                .all(|hit| hit.label.to_lowercase().contains("fuel"))
        );

        // The node name is part of the search, so one node can be picked.
        let emitter = param_hits(&document, "emitter fuel");
        assert!(!emitter.is_empty());
        assert!(
            emitter
                .iter()
                .all(|hit| hit.detail.to_lowercase().contains("emitter"))
        );
    }

    #[test]
    fn the_project_search_finds_a_preset_by_title_or_tag() {
        let settings = Settings::default();
        let library = Library::load(
            &std::env::temp_dir().join("openember-palette-test"),
            &settings,
        );
        let all = project_hits(&library, &settings, "");
        assert_eq!(all.len(), library.presets.len());

        let first = &library.presets[0];
        let found = project_hits(&library, &settings, &first.title);
        assert!(found.iter().any(|hit| hit.label == first.title));
        assert!(matches!(found[0].action, Action::Preset(_)));
    }

    #[test]
    fn a_search_word_matches_any_part_of_the_text() {
        let words = words("  Smoke,PLUME ");
        assert_eq!(words, vec!["smoke", "plume"]);
        assert!(matches("Smoke plume over a fire", &words));
        assert!(!matches("Smoke only", &words));
        assert!(matches("anything", &[]));
    }

    #[test]
    fn opening_a_palette_clears_the_last_search() {
        let mut state = Palette {
            query: "old".into(),
            ..Palette::default()
        };
        state.open(Kind::Parameter);
        assert_eq!(state.open, Some(Kind::Parameter));
        assert!(state.query.is_empty());
        assert!(state.focus);
        state.close();
        assert!(state.open.is_none());
    }
}
