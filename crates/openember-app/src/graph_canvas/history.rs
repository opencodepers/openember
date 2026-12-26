//! Undo history, selection pruning and the fit key.
//!
//! Each undo step is a whole document, so a parameter drag, a wire and a
//! preset load all undo the same way. A gesture (one slider drag, one typed
//! value) keeps the document as it was before the gesture and records one step
//! when the pointer and keys are released.

use egui::{Pos2, Rect};
use openember_graph::{Document, Graph, NodeId};

use crate::graph_canvas::Canvas;
use crate::graph_canvas::layout;

impl Canvas {
    /// Remembers the document before an edit.
    pub fn snapshot(&mut self, document: &Document) {
        self.undo.push(document.clone());
        let limit = self.undo_limit.max(1);
        while self.undo.len() > limit {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.rev = self.rev.wrapping_add(1);
    }

    /// Remembers a step that was collected from a gesture.
    pub fn push_document(&mut self, before: Document, after: &Document) -> bool {
        if before == *after {
            return false;
        }
        self.undo.push(before);
        let limit = self.undo_limit.max(1);
        while self.undo.len() > limit {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.edited = true;
        self.rev = self.rev.wrapping_add(1);
        true
    }

    /// Starts a gesture, keeping the document as it was before the edit. A
    /// second call while a gesture is open keeps the first document.
    pub fn begin_gesture(&mut self, document: &Document) {
        if self.gesture.is_none() {
            self.gesture = Some((document.clone(), self.rev));
        }
    }

    /// Ends a gesture when `active` is false. If the document changed and no
    /// explicit snapshot ran during the gesture, one undo step is recorded.
    pub fn finish_gesture(&mut self, active: bool, document: &Document) -> bool {
        if active {
            return false;
        }
        let Some((before, stamp)) = self.gesture.take() else {
            return false;
        };
        if stamp != self.rev {
            // An explicit graph edit or an undo already recorded this step.
            return false;
        }
        self.push_document(before, document)
    }

    /// True while a gesture is open. The tests read it.
    #[cfg(test)]
    pub fn gesturing(&self) -> bool {
        self.gesture.is_some()
    }

    /// Steps back one edit. True when something changed.
    pub fn undo(&mut self, document: &mut Document) -> bool {
        let Some(before) = self.undo.pop() else {
            return false;
        };
        self.redo.push(document.clone());
        *document = before;
        self.gesture = None;
        self.rev = self.rev.wrapping_add(1);
        self.prune_selection();
        self.edited = true;
        true
    }

    /// Steps forward one edit. True when something changed.
    pub fn redo(&mut self, document: &mut Document) -> bool {
        let Some(after) = self.redo.pop() else {
            return false;
        };
        self.undo.push(document.clone());
        *document = after;
        self.gesture = None;
        self.rev = self.rev.wrapping_add(1);
        self.prune_selection();
        self.edited = true;
        true
    }

    /// Starts a new history from a saved project. The tests call this with
    /// bare graphs; `set_history_for` is what opening a project uses. Each stack keeps only its
    /// newest steps, up to the undo depth. This replaces whatever history the
    /// canvas held before, so opening a project never mixes two histories.
    #[cfg(test)]
    pub fn set_history(&mut self, undo: Vec<Graph>, mut redo: Vec<Graph>) {
        let base = Document::default();
        let wrap = |graph: Graph| Document {
            graph,
            ..base.clone()
        };
        let undo: Vec<Document> = undo.into_iter().map(wrap).collect();
        let redo: Vec<Document> = redo.drain(..).map(wrap).collect();
        self.set_document_history(undo, redo);
    }

    /// Restores a saved history around the document that was just opened, so
    /// every graph step keeps that document's timeline, camera and name.
    pub fn set_history_for(&mut self, base: &Document, undo: Vec<Graph>, redo: Vec<Graph>) {
        let wrap = |graph: Graph| Document {
            graph,
            ..base.clone()
        };
        let undo: Vec<Document> = undo.into_iter().map(wrap).collect();
        let redo: Vec<Document> = redo.into_iter().map(wrap).collect();
        self.set_document_history(undo, redo);
    }

    fn set_document_history(&mut self, mut undo: Vec<Document>, mut redo: Vec<Document>) {
        let limit = self.undo_limit.max(1);
        if undo.len() > limit {
            undo.drain(..undo.len() - limit);
        }
        if redo.len() > limit {
            redo.drain(..redo.len() - limit);
        }
        self.undo = undo;
        self.redo = redo;
        self.gesture = None;
        self.rev = self.rev.wrapping_add(1);
    }

    /// The undo and redo stacks, oldest entry first, for the project file.
    pub fn history(&self) -> (Vec<Graph>, Vec<Graph>) {
        (
            self.undo.iter().map(|doc| doc.graph.clone()).collect(),
            self.redo.iter().map(|doc| doc.graph.clone()).collect(),
        )
    }

    /// Forgets every undo and redo step, so a new document starts clean.
    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.gesture = None;
        self.rev = self.rev.wrapping_add(1);
    }

    /// Drops ids that the graph no longer has.
    pub fn prune_selection(&mut self) {
        let ids: Vec<NodeId> = self.selection.clone();
        self.selection = ids;
    }

    /// Frames every node in `rect`.
    pub fn fit(&mut self, rect: Rect, graph: &Graph) {
        let cards: Vec<(Pos2, egui::Vec2)> = graph
            .nodes()
            .iter()
            .map(|node| {
                let card = layout::card(node);
                (card.rect.min, card.rect.size())
            })
            .collect();
        self.view.fit(rect, &cards);
    }
}
