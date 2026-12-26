//! The top row of the Node Graph panel, its node tree and its minimap.
//!
//! The row holds a search box and five small buttons: the tree toggle, the seed
//! button, fit to view, focus on the selection and reset zoom. The tree lists
//! every node by section and keeps the selection in step with the canvas in both
//! directions. The minimap draws the whole graph in the corner and moves the
//! view when it is clicked or dragged.

use egui::{Rect, RichText, Stroke, Ui, pos2};
use openember_graph::{Document, NodeId};
use openember_ui::theme;

use crate::graph_canvas::Canvas;
use crate::graph_canvas::layout::card;
use crate::graph_tree::{self, Entry, Section};
use crate::minimap;

/// The tree panel state that survives between frames: which sections are
/// folded, the scroll offset and the tree's own filter text.
pub struct TreeState {
    /// Folded section flags, in [`Section::ALL`] order.
    pub folded: [bool; 6],
    /// The last vertical scroll offset of the tree.
    pub scroll: f32,
    /// The filter text inside the tree.
    pub filter: String,
}

impl Default for TreeState {
    fn default() -> Self {
        Self {
            folded: [false; 6],
            scroll: 0.0,
            filter: String::new(),
        }
    }
}

/// What the row needs to act on the canvas.
pub struct Bar<'a> {
    /// The canvas: view, selection and the status line.
    pub canvas: &'a mut Canvas,
    /// The document the tree and the search read.
    pub document: &'a mut Document,
    /// The canvas rect, for fit, focus and the map.
    pub area: Rect,
    /// True while the tree shows.
    pub tree_open: &'a mut bool,
    /// Text of the search box.
    pub search: &'a mut String,
    /// The line under the row: what the last button did.
    pub message: &'a mut String,
    /// True to put the cursor in the search box this frame.
    pub focus_search: bool,
    /// True while the minimap shows.
    pub minimap_open: &'a mut bool,
    /// Set true when the minimap toggle changed, so the caller saves it.
    pub preferences_changed: &'a mut bool,
}

/// Draws the row and runs the button that was pressed.
pub fn bar(ui: &mut Ui, bar: Bar<'_>) {
    let Bar {
        canvas,
        document,
        area,
        tree_open,
        search,
        message,
        focus_search,
        minimap_open,
        preferences_changed,
    } = bar;
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let _ = openember_ui::icons::icon(ui, "search", 11.0, theme::faint());
        let field = ui.add(
            egui::TextEdit::singleline(search)
                .hint_text("search nodes")
                .desired_width(112.0)
                .font(egui::TextStyle::Small),
        );
        if focus_search {
            field.request_focus();
        }
        // Return picks the first match, and so does typing a name that matches.
        let picked = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if (field.changed() || picked)
            && let Some(id) = graph_tree::search(&document.graph, search)
        {
            canvas.selection = vec![id];
            canvas.selected_link = None;
            if let Some(node) = document.graph.node(id) {
                let rect = card(node).rect;
                minimap::jump(&mut canvas.view, area, rect.center());
            }
            canvas.status = format!("picked {}", search.trim());
            *message = canvas.status.clone();
        }
        if icon(ui, "list-unordered", *tree_open, "node tree").clicked() {
            *tree_open = !*tree_open;
            *preferences_changed = true;
        }
        if icon(ui, "hash", false, "randomise seeds").clicked() {
            let values = random_values();
            let changed = graph_tree::randomise_seeds(&mut document.graph, &values);
            canvas.snapshot(document);
            canvas.edited = true;
            canvas.status = format!("{changed} seed(s) changed");
            *message = canvas.status.clone();
        }
        if icon(ui, "screen-full", false, "fit to view").clicked() {
            canvas.fit(area, &document.graph);
            canvas.status = "fit".into();
            *message = canvas.status.clone();
        }
        if icon(ui, "eye", false, "focus the selected node").clicked() {
            focus(canvas, document, area);
            *message = canvas.status.clone();
        }
        if icon(ui, "zoom-in", false, "reset zoom to 100%").clicked() {
            reset_zoom(canvas, area);
            *message = canvas.status.clone();
        }
        if icon(ui, "apps", *minimap_open, "toggle the minimap").clicked() {
            *minimap_open = !*minimap_open;
            *preferences_changed = true;
        }
        if !message.is_empty() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(message.as_str())
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
    });
}

/// One small Octicon button in the row style.
fn icon(ui: &mut Ui, glyph: &str, active: bool, tip: &str) -> egui::Response {
    let colour = if active {
        theme::accent()
    } else {
        theme::muted()
    };
    openember_ui::icons::icon_button(ui, glyph, 12.0, colour, tip)
}

/// Moves the view so the selected cards fill it.
pub fn focus(canvas: &mut Canvas, document: &Document, area: Rect) {
    let cards: Vec<(egui::Pos2, egui::Vec2)> = canvas
        .selection
        .iter()
        .filter_map(|id| document.graph.node(*id))
        .map(|node| {
            let rect = card(node).rect;
            (rect.min, rect.size())
        })
        .collect();
    if cards.is_empty() {
        canvas.status = "nothing selected".into();
        return;
    }
    canvas.view.fit(area, &cards);
    canvas.status = format!("focused {} node(s)", cards.len());
}

/// Puts the zoom back to 100%, keeping the middle of the view on the same point.
pub fn reset_zoom(canvas: &mut Canvas, area: Rect) {
    let middle = canvas.view.graph(area, area.center());
    canvas.view.zoom = 1.0;
    minimap::jump(&mut canvas.view, area, middle);
    canvas.status = "zoom 100%".into();
}

/// Sixteen seeds for the seed button, from the clock.
pub(crate) fn random_values() -> Vec<u64> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let mut state = now | 1;
    (0..64)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        })
        .collect()
}

/// Draws the tree list. True when the selection changed. The list is built
/// from the graph every frame, so nodes that appear, move or vanish show at
/// once, while the scroll offset and the folded sections stay put.
pub fn tree(
    ui: &mut Ui,
    canvas: &mut Canvas,
    document: &Document,
    area: Rect,
    state: &mut TreeState,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        let _ = openember_ui::icons::icon(ui, "filter", 10.0, theme::faint());
        ui.add(
            egui::TextEdit::singleline(&mut state.filter)
                .hint_text("filter tree")
                .desired_width(118.0)
                .font(egui::TextStyle::Small),
        );
    });
    let all = graph_tree::entries(&document.graph, &state.filter);
    let counts = graph_tree::section_counts(&document.graph);
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("openember_graph_tree")
        .auto_shrink([false, false]);
    if state.scroll > 0.0 {
        scroll = scroll.vertical_scroll_offset(state.scroll);
    }
    let output = scroll.show(ui, |ui| {
        let mut drawn = 0usize;
        for (index, section) in Section::ALL.iter().enumerate() {
            let rows: Vec<&Entry> = all.iter().filter(|line| line.section == *section).collect();
            if rows.is_empty() && (state.filter.trim().is_empty() || counts[index].1 == 0) {
                continue;
            }
            if state.filter.trim().is_empty() && counts[index].1 == 0 {
                continue;
            }
            if drawn > 0 {
                ui.add_space(2.0);
            }
            drawn += 1;
            let folded = state.folded[index];
            let header = ui.horizontal(|ui| {
                ui.add_space(2.0);
                let arrow = if folded {
                    "chevron-right"
                } else {
                    "chevron-down"
                };
                let _ = openember_ui::icons::icon(ui, arrow, 10.0, theme::faint());
                ui.label(
                    RichText::new(format!(
                        "{} ({})",
                        section.label().to_uppercase(),
                        counts[index].1
                    ))
                    .size(theme::FONT_SMALL - 1.0)
                    .strong()
                    .color(theme::faint()),
                );
            });
            if header.response.interact(egui::Sense::click()).clicked() {
                state.folded[index] = !state.folded[index];
            }
            if !folded {
                for line in rows {
                    tree_row(ui, line, canvas, document, area, &mut changed);
                }
            }
        }
        if drawn == 0 {
            ui.label(
                RichText::new("no nodes")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
    });
    state.scroll = output.state.clamped_offset().y.max(0.0);
    changed
}

/// One row of the tree: an Octicon selection dot, the node name and, for a
/// feeder, an indented italic line under its parent.
fn tree_row(
    ui: &mut Ui,
    line: &Entry,
    canvas: &mut Canvas,
    document: &Document,
    area: Rect,
    changed: &mut bool,
) {
    let selected = canvas.selection.contains(&line.id);
    let shift = ui.input(|input| input.modifiers.shift);
    let indent = if line.depth == 0 { 2.0 } else { 14.0 };
    let mut text = RichText::new(line.name.as_str())
        .size(theme::FONT_SMALL)
        .color(if selected {
            theme::text()
        } else {
            theme::muted()
        });
    if line.depth > 0 {
        text = text.italics();
    }
    let response = ui.horizontal(|ui| {
        ui.add_space(indent);
        let dot = if selected { "dot-fill" } else { "dot" };
        let colour = if selected {
            theme::accent()
        } else {
            theme::faint()
        };
        let _ = openember_ui::icons::icon(ui, dot, 9.0, colour);
        ui.selectable_label(selected, text)
    });
    if response.inner.clicked() {
        pick(canvas, document, line.id, shift);
        *changed = true;
        if let Some(node) = document.graph.node(line.id) {
            minimap::jump(&mut canvas.view, area, card(node).rect.center());
        }
    }
}

/// A click in the tree: one node, or one more with Shift.
fn pick(canvas: &mut Canvas, document: &Document, id: NodeId, shift: bool) {
    if shift {
        if let Some(at) = canvas.selection.iter().position(|other| *other == id) {
            canvas.selection.remove(at);
        } else {
            canvas.selection.push(id);
        }
    } else {
        canvas.selection = vec![id];
    }
    canvas.selected_link = None;
    canvas.status = document
        .graph
        .node(id)
        .map(|node| format!("picked {}", node.name))
        .unwrap_or_default();
}

/// Draws the minimap in the corner and moves the view when it is clicked.
pub fn minimap(ui: &mut Ui, canvas: &mut Canvas, document: &Document, area: Rect) -> bool {
    let map = minimap::area(area, 8.0);
    if map.width() < 40.0 || map.height() < 30.0 {
        return false;
    }
    let fit = minimap::fit(minimap::bounds(&document.graph), map);
    let painter = ui.painter_at(map);
    painter.rect_filled(map, 3.0, theme::surface());
    painter.rect_stroke(
        map,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    for node in document.graph.nodes() {
        let rect = card(node).rect;
        let low = minimap::project(fit, rect.min);
        let high = minimap::project(fit, rect.max);
        let boxed = Rect::from_two_pos(low, high);
        let selected = canvas.selection.contains(&node.id);
        painter.rect_filled(
            boxed,
            1.0,
            if selected {
                theme::accent()
            } else {
                theme::muted()
            },
        );
    }
    let shown = minimap::view_box(&canvas.view, area, fit);
    painter.rect_stroke(
        shown.intersect(map),
        1.0,
        Stroke::new(1.0, theme::text()),
        egui::StrokeKind::Inside,
    );
    let response = ui.interact(
        map,
        ui.scope_id().with("openember_minimap"),
        egui::Sense::click_and_drag(),
    );
    if (response.clicked() || response.dragged())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let clipped = pos2(
            pointer.x.clamp(map.min.x, map.max.x),
            pointer.y.clamp(map.min.y, map.max.y),
        );
        minimap::click(&mut canvas.view, area, fit, clipped);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_canvas::Canvas;
    use egui::{Rect, pos2, vec2};

    fn canvas_rect() -> Rect {
        Rect::from_min_size(pos2(400.0, 100.0), vec2(800.0, 600.0))
    }

    #[test]
    fn fit_and_focus_give_a_view_that_holds_the_node() {
        let document = openember_graph::presets::vortex_plume_document();
        let rect = canvas_rect();
        let mut canvas = Canvas::default();

        // Fit: the whole graph lands inside the canvas.
        canvas.fit(rect, &document.graph);
        for node in document.graph.nodes() {
            let card = card(node).rect;
            let at = canvas.view.screen(rect, card.center());
            assert!(rect.contains(at), "{} is outside after fit", node.name);
        }

        // Focus: one selected node fills the view and sits near the middle.
        let node = document.graph.nodes()[0].clone();
        canvas.selection = vec![node.id];
        focus(&mut canvas, &document, rect);
        let card = card(&node).rect;
        let at = canvas.view.screen(rect, card.center());
        assert!(rect.contains(at), "the focused node is outside the view");
        assert!(
            at.distance(rect.center()) < rect.width() * 0.6,
            "the focused node is not centred"
        );
        assert!(!canvas.status.is_empty());
    }

    #[test]
    fn focus_says_so_when_nothing_is_selected() {
        let document = openember_graph::presets::vortex_plume_document();
        let mut canvas = Canvas::default();
        focus(&mut canvas, &document, canvas_rect());
        assert_eq!(canvas.status, "nothing selected");
    }

    #[test]
    fn reset_zoom_goes_back_to_one_hundred_percent() {
        let rect = canvas_rect();
        let mut canvas = Canvas::default();
        canvas.view.zoom = 2.4;
        let before = canvas.view.graph(rect, rect.center());
        reset_zoom(&mut canvas, rect);
        assert_eq!(canvas.view.zoom, 1.0);
        let after = canvas.view.graph(rect, rect.center());
        assert!(
            (before - after).length() < 0.5,
            "the middle of the view moved from {before} to {after}"
        );
    }
}
