//! The editable node graph canvas. Input, drawing, links and hit tests live in
//! their own files.

pub mod debug;
pub mod draw;
pub mod history;
pub mod hit;
pub mod input;
pub mod keys;
pub mod layout;
pub mod links;
pub mod menu;
pub mod shade;

use egui::{Pos2, Rect, Ui};
use openember_graph::{Document, Link, NodeId, PinKind, PinRef};

/// What the pointer is doing right now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Drag {
    /// Nothing.
    #[default]
    None,
    /// The view is moving.
    Pan {
        /// Where the drag was last seen.
        last: Pos2,
    },
    /// Selected nodes are moving.
    Nodes {
        /// Where the drag was last seen.
        last: Pos2,
    },
    /// A link is being pulled from one port.
    Link {
        /// The port the drag started at.
        from: PinRef,
        /// The type it carries.
        kind: PinKind,
    },
    /// A selection box is open.
    Box {
        /// Where it started, in graph space.
        origin: Pos2,
    },
}

/// The canvas state: view, selection, drag and the undo history.
pub struct Canvas {
    /// Pan and zoom.
    pub view: layout::View,
    /// Selected nodes.
    pub selection: Vec<NodeId>,
    /// Selected link.
    pub selected_link: Option<Link>,
    /// Current drag.
    pub drag: Drag,
    /// Open add-node menu.
    pub menu: Option<menu::AddMenu>,
    /// Why the last action was refused, shown in the status line.
    pub status: String,
    /// Link under the pointer.
    pub hovered_link: Option<Link>,
    /// Pointer in graph space on the last frame.
    pub pointer: Option<Pos2>,
    /// Pointer in screen space on the last frame.
    pub pointer_screen: Option<Pos2>,
    /// A stand-in cursor for headless captures, in graph space.
    pub debug_cursor: Option<Pos2>,
    /// True when the document changed this frame.
    pub edited: bool,
    /// Most edits the undo stack keeps. The Preferences window sets it.
    pub undo_limit: usize,
    /// Bumped whenever the history or the document changes through an undo step.
    pub rev: u64,
    undo: Vec<Document>,
    redo: Vec<Document>,
    gesture: Option<(Document, u64)>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            view: layout::View::default(),
            selection: Vec::new(),
            selected_link: None,
            drag: Drag::None,
            menu: None,
            status: String::new(),
            hovered_link: None,
            pointer: None,
            pointer_screen: None,
            debug_cursor: None,
            edited: false,
            undo_limit: openember_graph::Preferences::UNDO_DEPTH as usize,
            rev: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            gesture: None,
        }
    }
}

impl Canvas {
    /// The node the inspector shows.
    pub fn selected(&self) -> Option<NodeId> {
        self.selection.last().copied()
    }

    /// Draws the canvas and handles every edit for one frame.
    pub fn show(&mut self, ui: &mut Ui, rect: Rect, document: &mut Document) {
        self.edited = false;
        if document
            .graph
            .nodes()
            .iter()
            .any(|node| node.position.is_none())
        {
            // A graph built in code has no positions yet: give it one.
            openember_graph::layout::layout_all(&mut document.graph);
        }
        let ids: Vec<NodeId> = document.graph.nodes().iter().map(|node| node.id).collect();
        self.selection.retain(|id| ids.contains(id));
        self.selected_link = self
            .selected_link
            .filter(|link| document.graph.links().contains(link));
        let response = ui.interact(
            rect,
            egui::Id::unique("openember_graph_canvas"),
            egui::Sense::click_and_drag(),
        );
        match response.hover_pos() {
            Some(point) => {
                self.pointer_screen = Some(point);
                self.pointer = Some(self.view.graph(rect, point));
            }
            None => {
                self.pointer_screen = self.debug_cursor.map(|point| self.view.screen(rect, point));
                self.pointer = self.debug_cursor;
            }
        }
        input::frame(self, ui, rect, document, &response);
        let overlay = self.overlay(rect, document);
        draw::canvas(
            ui,
            rect,
            self.view,
            &document.graph,
            draw::Marks {
                selection: &self.selection,
                selected_link: self.selected_link,
                hovered_link: self.hovered_link,
                overlay,
            },
        );
        draw::status(&ui.painter_at(rect), rect, &self.status);
        self.menu = menu::show(ui, rect, self.menu.take(), document, self);
    }

    fn overlay(&self, rect: Rect, document: &Document) -> Option<draw::Overlay> {
        match self.drag {
            Drag::Link { from, kind } => {
                let node = document.graph.node(from.node)?;
                let card = layout::card(node);
                let start = card
                    .outputs
                    .iter()
                    .find(|(pin, _)| *pin == kind)
                    .map(|(_, at)| *at)?;
                Some(draw::Overlay::Link {
                    from: self.view.screen(rect, start),
                    to: self.pointer_screen?,
                    kind,
                    valid: hit::link_target(self, document, rect).is_some(),
                })
            }
            Drag::Box { origin } => {
                let cursor = self.pointer?;
                Some(draw::Overlay::Box(Rect::from_two_pos(origin, cursor)))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
