//! The three palettes: commands, parameters and projects.
//!
//! Each palette is one search box over one list. The arrow keys move the pick,
//! Return runs it and Escape closes the palette. The search model is pure, so
//! the filters are tested without a window.

use std::path::PathBuf;

use egui::{Key, RichText, Ui};
use openember_graph::{Document, NodeId, NodeKind};
use openember_library::{Library, Recents, Settings};

use crate::shortcuts::{Command, KeyMap};

/// Which list a palette shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Every command of the key map.
    Command,
    /// Every parameter of the selected node.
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
            Self::Parameter => "search a parameter of the selected node",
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
    /// Open this recent project or scene file.
    Project(PathBuf),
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
    /// The Octicon shown at the start of the row.
    pub icon: String,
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
#[cfg(test)]
pub fn matches(text: &str, words: &[String]) -> bool {
    let text = text.to_lowercase();
    words.iter().all(|word| text.contains(word.as_str()))
}

/// A fuzzy score for one query against one text. Every word must be a
/// substring; a single word may also match as a subsequence. A contiguous
/// substring scores higher than a scattered one, and an earlier or longer
/// match scores higher still. None means no match.
pub fn fuzzy_score(query: &str, text: &str) -> Option<f64> {
    let words = words(query);
    if words.is_empty() {
        return Some(0.0);
    }
    let text = text.to_lowercase();
    let chars: Vec<char> = text.chars().collect();
    let mut total = 0.0;
    for word in &words {
        if let Some(at) = text.find(word.as_str()) {
            total += 120.0 - (at as f64).min(60.0) * 0.5 + word.chars().count() as f64 * 2.0;
            continue;
        }
        // A multi-word search keeps the strict word rule; a single word may
        // match as a subsequence, so `prf` finds Performance profiler.
        if words.len() > 1 {
            return None;
        }
        // Subsequence match: every character of the word in order.
        let mut cursor = 0usize;
        let mut score = 0.0;
        let mut last: Option<usize> = None;
        for ch in word.chars() {
            let mut found = None;
            while cursor < chars.len() {
                if chars[cursor] == ch {
                    found = Some(cursor);
                    cursor += 1;
                    break;
                }
                cursor += 1;
            }
            let at = found?;
            if let Some(previous) = last {
                if at == previous + 1 {
                    score += 12.0;
                } else {
                    score += 3.0;
                }
            } else {
                score += 8.0 - (at as f64).min(30.0) * 0.1;
            }
            last = Some(at);
        }
        total += 40.0 + score;
    }
    Some(total)
}

/// The commands that match a search, ranked by fuzzy score. Recent commands
/// come first, then the best match, then key map order.
pub fn command_hits_ranked(keys: &KeyMap, query: &str, recent: &[String]) -> Vec<Hit> {
    let mut scored: Vec<(usize, f64, usize, Hit)> = Vec::new();
    for (index, command) in Command::ALL.iter().enumerate() {
        let text = format!(
            "{} {} {} {}",
            command.label(),
            command.purpose(),
            command.section().label(),
            command.id().replace('_', " ")
        );
        let Some(text_score) = fuzzy_score(query, &text) else {
            continue;
        };
        let label_score = fuzzy_score(query, command.label()).unwrap_or(-100.0);
        let recent_rank = recent
            .iter()
            .position(|id| id == command.id())
            .unwrap_or(usize::MAX);
        scored.push((
            recent_rank,
            text_score.max(label_score) + label_score.max(0.0) * 0.25,
            index,
            Hit {
                label: command.label().to_string(),
                detail: command.purpose().to_string(),
                key: keys
                    .binding(*command)
                    .map(|binding| binding.label())
                    .unwrap_or_default(),
                group: command.section().label().to_string(),
                icon: command.icon().to_string(),
                action: Action::Run(*command),
            },
        ));
    }
    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.2.cmp(&b.2))
    });
    scored.into_iter().map(|(_, _, _, hit)| hit).collect()
}

/// The commands that match a search, with no recent list.
#[cfg(test)]
pub fn command_hits(keys: &KeyMap, query: &str) -> Vec<Hit> {
    command_hits_ranked(keys, query, &[])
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

/// The parameters of the selected node, ranked by fuzzy score.
pub fn param_hits(document: &Document, selected: Option<NodeId>, query: &str) -> Vec<Hit> {
    let Some(node) = selected.and_then(|id| document.graph.node(id)) else {
        return Vec::new();
    };
    let name = if node.name.is_empty() {
        node.kind.label().to_string()
    } else {
        node.name.clone()
    };
    let mut scored: Vec<(f64, usize, Hit)> = Vec::new();
    for (index, (path, label)) in node_rows(&node.kind).into_iter().enumerate() {
        let text = format!("{label} {name} {path}");
        let Some(score) = fuzzy_score(query, &text) else {
            continue;
        };
        let label_score = fuzzy_score(query, label).unwrap_or(0.0);
        scored.push((
            score + label_score * 0.5,
            index,
            Hit {
                label: label.to_string(),
                detail: name.clone(),
                key: String::new(),
                group: name.clone(),
                icon: "sliders".to_string(),
                action: Action::Jump {
                    node: node.id,
                    label: label.to_string(),
                },
            },
        ));
    }
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.into_iter().map(|(_, _, hit)| hit).collect()
}

/// The recent project and scene files, newest first, then the recent presets
/// and the rest of the library. A search reads titles, paths, tags and ids.
pub fn project_hits(
    library: &Library,
    settings: &Settings,
    recents: &Recents,
    query: &str,
) -> Vec<Hit> {
    let mut hits: Vec<Hit> = Vec::new();
    let mut recent_paths: Vec<PathBuf> = Vec::new();
    let mut add_project = |path: PathBuf, title: String, detail: String, hits: &mut Vec<Hit>| {
        if recent_paths.contains(&path) {
            return;
        }
        let text = format!("{title} {} {}", path.display(), detail);
        let Some(score) = fuzzy_score(query, &text) else {
            return;
        };
        let _ = score;
        recent_paths.push(path.clone());
        hits.push(Hit {
            label: title,
            detail,
            key: String::new(),
            group: "recent projects".to_string(),
            icon: "file".to_string(),
            action: Action::Project(path),
        });
    };
    for item in recents.items.iter().filter(|item| item.kind != "preset") {
        add_project(
            item.path.clone(),
            item.title.clone(),
            item.path.display().to_string(),
            &mut hits,
        );
    }
    for entry in settings.recent.iter().filter(|entry| {
        !matches!(
            entry.path.extension().and_then(|ext| ext.to_str()),
            Some("oeg")
        )
    }) {
        add_project(
            entry.path.clone(),
            entry.title.clone(),
            entry.path.display().to_string(),
            &mut hits,
        );
    }
    let mut presets: Vec<(usize, f64, usize, &openember_library::PresetInfo)> = library
        .presets
        .iter()
        .enumerate()
        .filter_map(|(index, preset)| {
            let text = format!(
                "{} {} {} {}",
                preset.title,
                preset.tags.join(" "),
                preset.description,
                preset.id
            );
            let score = fuzzy_score(query, &text)?;
            let title_score = fuzzy_score(query, &preset.title).unwrap_or(0.0);
            Some((index, score + title_score, index, preset))
        })
        .collect();
    presets.sort_by(|a, b| {
        let uses_a = settings.uses.get(&a.3.id).copied().unwrap_or(0);
        let uses_b = settings.uses.get(&b.3.id).copied().unwrap_or(0);
        let recent_a = settings.recent.iter().any(|entry| {
            entry.title.eq_ignore_ascii_case(&a.3.title)
                || entry
                    .path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem == a.3.id)
        });
        let recent_b = settings.recent.iter().any(|entry| {
            entry.title.eq_ignore_ascii_case(&b.3.title)
                || entry
                    .path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem == b.3.id)
        });
        recent_b
            .cmp(&recent_a)
            .then_with(|| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| uses_b.cmp(&uses_a))
            .then_with(|| a.3.title.to_lowercase().cmp(&b.3.title.to_lowercase()))
            .then_with(|| a.0.cmp(&b.0))
    });
    for (recent, score, _, preset) in presets {
        let _ = score;
        let is_recent = recent > 0 || settings.uses.get(&preset.id).copied().unwrap_or(0) > 0;
        hits.push(Hit {
            label: preset.title.clone(),
            detail: preset.description.clone(),
            key: String::new(),
            group: if is_recent {
                "recent presets".to_string()
            } else if preset.builtin {
                "built in".to_string()
            } else {
                "your presets".to_string()
            },
            icon: "bookmark".to_string(),
            action: Action::Preset(preset.id.clone()),
        });
    }
    hits
}

/// The rows one palette shows for a search.
#[allow(clippy::too_many_arguments)]
pub fn hits(
    kind: Kind,
    keys: &KeyMap,
    document: &Document,
    selected: Option<NodeId>,
    library: &Library,
    settings: &Settings,
    recents: &Recents,
    query: &str,
) -> Vec<Hit> {
    match kind {
        Kind::Command => command_hits_ranked(keys, query, &settings.recent_commands),
        Kind::Parameter => param_hits(document, selected, query),
        Kind::Project => project_hits(library, settings, recents, query),
    }
}

/// Draws the open palette and returns the pick of this frame.
#[allow(clippy::too_many_arguments)]
pub fn window(
    ctx: &egui::Context,
    state: &mut Palette,
    keys: &KeyMap,
    document: &Document,
    selected: Option<NodeId>,
    library: &Library,
    settings: &Settings,
    recents: &Recents,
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
                let list = hits(
                    kind,
                    keys,
                    document,
                    selected,
                    library,
                    settings,
                    recents,
                    &state.query,
                );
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
                egui::ScrollArea::vertical()
                    .id_salt("openember_palette_rows")
                    .max_height(380.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (index, hit) in list.iter().enumerate() {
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
                    });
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
    if openember_ui::icons::has(&hit.icon) {
        let icon_rect = egui::Rect::from_center_size(
            rect.left_center() + egui::vec2(12.0, 0.0),
            egui::vec2(11.0, 11.0),
        );
        openember_ui::icons::paint_icon(
            ui.ctx(),
            painter,
            &hit.icon,
            icon_rect,
            if picked {
                theme::accent()
            } else {
                theme::faint()
            },
        );
    }
    let font = egui::FontId::proportional(theme::FONT_SMALL);
    painter.text(
        rect.left_center() + egui::vec2(24.0, 0.0),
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
        let offset = 24.0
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
        for hit in &all {
            assert!(
                openember_ui::icons::has(&hit.icon),
                "{} has no octicon: {}",
                hit.label,
                hit.icon
            );
            assert!(!hit.key.is_empty(), "{} hides its key", hit.label);
        }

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

        // Fuzzy ranking: an exact label match beats a scattered match, and
        // recent commands come first.
        let ranked = command_hits_ranked(&keys(), "op", &[]);
        assert!(!ranked.is_empty());
        let recent = command_hits_ranked(&keys(), "", &["profiler".to_string()]);
        assert_eq!(recent[0].label, "Performance profiler");
        assert!(
            fuzzy_score("prf", "Performance profiler").is_some(),
            "a subsequence matches"
        );
        assert!(fuzzy_score("zzz", "Performance profiler").is_none());
        let exact = fuzzy_score("save", "Save project").unwrap_or(0.0);
        let scattered = fuzzy_score("svp", "Save project").unwrap_or(0.0);
        assert!(exact > scattered, "{exact} should beat {scattered}");
    }

    #[test]
    fn the_parameter_search_lists_only_the_selected_node() {
        let document = presets::vortex_plume_document();
        let none = param_hits(&document, None, "");
        assert!(none.is_empty());
        let emitter = document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Emitter(_)))
            .expect("an emitter");
        let sim = document
            .graph
            .nodes()
            .iter()
            .find(|node| !matches!(node.kind, NodeKind::Emitter(_)))
            .expect("another node");
        let all = param_hits(&document, Some(emitter.id), "");
        assert!(!all.is_empty());
        for hit in &all {
            match &hit.action {
                Action::Jump { node, label } => {
                    assert_eq!(*node, emitter.id);
                    assert_eq!(hit.label, *label);
                    assert!(document.graph.node(*node).is_some());
                }
                _ => panic!("a parameter row jumps to a node"),
            }
        }

        let fuel = param_hits(&document, Some(emitter.id), "fuel");
        assert!(fuel.iter().any(|hit| hit.label == "Fuel"));
        assert!(
            fuel.iter()
                .all(|hit| hit.label.to_lowercase().contains("fuel"))
        );

        // Another node has its own rows, and the selected node's rows only.
        let other = param_hits(&document, Some(sim.id), "");
        assert!(other.iter().all(|hit| hit.detail != emitter.name));
        assert!(param_hits(&document, Some(emitter.id), "exposure").is_empty());
    }

    #[test]
    fn the_project_search_finds_presets_and_recent_projects() {
        let mut settings = Settings::default();
        settings.touch_recent(
            std::path::Path::new("projects/ember-study.ember"),
            "Ember study",
        );
        let library = Library::load(
            &std::env::temp_dir().join("openember-palette-test"),
            &settings,
        );
        let mut recents = Recents::default();
        recents.touch(
            std::path::Path::new("projects/ember-study.ember"),
            "Ember study",
            "project",
        );
        let all = project_hits(&library, &settings, &recents, "");
        assert_eq!(all.len(), library.presets.len() + 1);
        assert!(
            matches!(&all[0].action, Action::Project(path) if path.ends_with("ember-study.ember"))
        );

        let found = project_hits(&library, &settings, &recents, "ember study");
        assert_eq!(found.len(), 1);
        assert!(found[0].label == "Ember study");

        let first = &library.presets[0];
        let found = project_hits(&library, &settings, &recents, &first.title);
        assert!(found.iter().any(|hit| hit.label == first.title));
        assert!(
            found
                .iter()
                .any(|hit| matches!(hit.action, Action::Preset(_)))
        );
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
