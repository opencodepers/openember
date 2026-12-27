//! Nodes, links and the rules that keep the graph valid.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{Direction, GraphError, Node, NodeId, NodeKind, Pin, PinRef};

/// A link from an output pin to an input pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// Output pin the link starts at.
    pub from: PinRef,
    /// Input pin the link ends at.
    pub to: PinRef,
}

/// A text note pinned to the graph canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphNote {
    /// Position in graph space.
    pub at: [f32; 2],
    /// Text shown on the note.
    pub text: String,
}

/// A document's nodes and links.
///
/// Nodes are kept in insertion order. Links keep their order too, so a saved
/// file reads the same as the graph did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graph {
    nodes: Vec<Node>,
    links: Vec<Link>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    notes: Vec<GraphNote>,
    next_id: u64,
}

impl Default for Graph {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            links: Vec::new(),
            notes: Vec::new(),
            next_id: 1,
        }
    }
}

impl Graph {
    /// The nodes, in insertion order.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The links, in insertion order.
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Notes pinned to the canvas.
    pub fn notes(&self) -> &[GraphNote] {
        &self.notes
    }

    /// Adds a note at a graph point and returns its index.
    pub fn add_note(&mut self, at: [f32; 2], text: impl Into<String>) -> usize {
        self.notes.push(GraphNote {
            at,
            text: text.into(),
        });
        self.notes.len() - 1
    }

    /// Removes a note by index.
    pub fn remove_note(&mut self, index: usize) -> bool {
        if index < self.notes.len() {
            self.notes.remove(index);
            true
        } else {
            false
        }
    }

    /// One node by id.
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// One node by id, for editing a parameter.
    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|node| node.id == id)
    }

    /// The Simulation node, when the graph has one.
    pub fn simulation(&self) -> Option<&Node> {
        self.nodes.iter().find(|node| node.kind.is_simulation())
    }

    /// Adds a node. A graph may hold a second Simulation node, which solves
    /// its own smoke in its own box; a Blend node brings the two volumes
    /// together again.
    pub fn add_node(&mut self, kind: NodeKind) -> Result<NodeId, GraphError> {
        let id = NodeId(self.next_id.max(1));
        self.next_id = id.0 + 1;
        let mut kind = kind;
        // A new Simulation node always starts with its Main domain, even when
        // a preset supplies the node as a literal without a domain list.
        if let NodeKind::Simulation(params) = &mut kind {
            params.ensure_domains();
        }
        self.nodes.push(Node::new(id, kind));
        Ok(id)
    }

    /// Removes a node and every link that touches it. True when it was there.
    pub fn remove_node(&mut self, id: NodeId) -> bool {
        let before = self.nodes.len();
        self.nodes.retain(|node| node.id != id);
        self.links
            .retain(|link| link.from.node != id && link.to.node != id);
        self.nodes.len() != before
    }

    /// Places one node on the canvas. True when the node was there.
    pub fn set_position(&mut self, id: NodeId, position: [f32; 2]) -> bool {
        match self.node_mut(id) {
            Some(node) => {
                node.position = Some(position);
                true
            }
            None => false,
        }
    }

    /// Renames one node. True when the node was there.
    pub fn set_name(&mut self, id: NodeId, name: &str) -> bool {
        match self.node_mut(id) {
            Some(node) => {
                node.name = name.to_string();
                true
            }
            None => false,
        }
    }

    /// Removes one link. True when it was there.
    pub fn remove_link(&mut self, link: Link) -> bool {
        let before = self.links.len();
        self.links.retain(|other| *other != link);
        self.links.len() != before
    }

    /// Links that end at `pin`.
    pub fn links_into(&self, pin: PinRef) -> Vec<Link> {
        self.links
            .iter()
            .copied()
            .filter(|link| link.to == pin)
            .collect()
    }

    /// Links that start at `pin`.
    pub fn links_out_of(&self, pin: PinRef) -> Vec<Link> {
        self.links
            .iter()
            .copied()
            .filter(|link| link.from == pin)
            .collect()
    }

    /// Adds a link after every rule passes.
    pub fn add_link(&mut self, from: PinRef, to: PinRef) -> Result<(), GraphError> {
        self.check_pins(from, to)?;
        if self.links.iter().any(|link| link.from == from) {
            return Err(GraphError::OutputInUse(from));
        }
        if self.reaches(to.node, from.node) {
            return Err(GraphError::Cycle {
                from: from.node,
                to: to.node,
            });
        }
        self.links.push(Link { from, to });
        Ok(())
    }

    /// Checks every rule over the whole graph. Used after a load.
    pub fn validate(&self) -> Result<(), GraphError> {
        for link in &self.links {
            self.check_pins(link.from, link.to)?;
            let reuse = self
                .links
                .iter()
                .filter(|other| other.from == link.from)
                .count();
            if reuse > 1 {
                return Err(GraphError::OutputInUse(link.from));
            }
            if self.reaches(link.to.node, link.from.node) {
                return Err(GraphError::Cycle {
                    from: link.from.node,
                    to: link.to.node,
                });
            }
        }
        Ok(())
    }

    /// Keeps the id counter ahead of every loaded node and names any node that
    /// a short file left unnamed.
    pub(crate) fn reindex(&mut self) {
        let highest = self.nodes.iter().map(|node| node.id.0).max().unwrap_or(0);
        self.next_id = self.next_id.max(highest + 1).max(1);
        for node in &mut self.nodes {
            if node.name.trim().is_empty() {
                node.name = node.kind.label().to_string();
            }
        }
        // Older files carry no positions, so they get the automatic layout.
        crate::layout::auto_layout(self);
    }

    fn check_pins(&self, from: PinRef, to: PinRef) -> Result<(), GraphError> {
        if from.pin.direction != Direction::Output {
            return Err(GraphError::NotOutput(from));
        }
        if to.pin.direction != Direction::Input {
            return Err(GraphError::NotInput(to));
        }
        let source = self
            .node(from.node)
            .ok_or(GraphError::UnknownNode(from.node))?;
        let target = self.node(to.node).ok_or(GraphError::UnknownNode(to.node))?;
        if !source.kind.outputs().contains(&from.pin.kind) {
            return Err(GraphError::MissingPin {
                node: from.node,
                pin: from.pin,
            });
        }
        if !target.kind.inputs().contains(&to.pin.kind) {
            return Err(GraphError::MissingPin {
                node: to.node,
                pin: to.pin,
            });
        }
        if from.pin.kind != to.pin.kind {
            return Err(GraphError::TypeMismatch {
                from: from.pin,
                to: to.pin,
            });
        }
        if from.node == to.node {
            return Err(GraphError::SelfLink(from.node));
        }
        Ok(())
    }

    /// True when `goal` is downstream of `start`.
    fn reaches(&self, start: NodeId, goal: NodeId) -> bool {
        let mut seen = HashSet::new();
        let mut stack = vec![start];
        while let Some(node) = stack.pop() {
            if node == goal {
                return true;
            }
            if !seen.insert(node) {
                continue;
            }
            stack.extend(
                self.links
                    .iter()
                    .filter(|link| link.from.node == node)
                    .map(|link| link.to.node),
            );
        }
        false
    }

    /// True when adding `from -> to` would close a loop.
    pub fn would_cycle(&self, from: NodeId, to: NodeId) -> bool {
        self.reaches(to, from)
    }

    /// Sets the output pass of the first Render node. False when there is none.
    pub fn set_render_pass(&mut self, pass: &str) -> bool {
        for node in &mut self.nodes {
            if let crate::NodeKind::Render(params) = &mut node.kind {
                params.pass = pass.to_string();
                return true;
            }
        }
        false
    }

    /// Sets the cells on the longest axis of the Simulation node. True when
    /// there is a Simulation node to change.
    pub fn set_resolution(&mut self, cells: u32) -> bool {
        for node in &mut self.nodes {
            if let crate::NodeKind::Simulation(params) = &mut node.kind {
                params.set_resolution(cells);
                return true;
            }
        }
        false
    }

    /// Sets the substeps of the Simulation node, clamped to 1 to 4.
    pub fn set_substeps(&mut self, substeps: u32) -> bool {
        for node in &mut self.nodes {
            if let crate::NodeKind::Simulation(params) = &mut node.kind {
                params.set_substeps(substeps);
                return true;
            }
        }
        false
    }

    /// Sets the frame rate of the Simulation node. True when there is a
    /// Simulation node to change.
    pub fn set_frame_rate(&mut self, frame_rate: f32) -> bool {
        if !frame_rate.is_finite() || frame_rate <= 0.0 {
            return false;
        }
        for node in &mut self.nodes {
            if let crate::NodeKind::Simulation(params) = &mut node.kind {
                params.frame_rate = frame_rate;
                return true;
            }
        }
        false
    }

    /// The cells and substeps the Simulation node holds, if there is one.
    /// Upgrades every Simulation node without a domain list to one `Main`
    /// domain copied from its grid resolution, substeps and projection preset.
    /// True when any node changed, so an old file is migrated silently.
    pub fn ensure_domains(&mut self) -> bool {
        let mut changed = false;
        for node in &mut self.nodes {
            if let crate::NodeKind::Simulation(params) = &mut node.kind {
                changed |= params.ensure_domains();
            }
        }
        changed
    }

    /// The domains of the first Simulation node, with an old node's single
    /// `Main` domain synthesised when its list is empty.
    pub fn domains(&self) -> Vec<crate::SimDomain> {
        self.nodes
            .iter()
            .find_map(|node| match &node.kind {
                crate::NodeKind::Simulation(params) => Some(params.effective_domains()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Replaces the domain list of the first Simulation node.
    pub fn set_domains(&mut self, domains: Vec<crate::SimDomain>) -> bool {
        let domains: Vec<crate::SimDomain> = domains
            .into_iter()
            .map(crate::SimDomain::normalized)
            .collect();
        let mut changed = false;
        for node in &mut self.nodes {
            if let crate::NodeKind::Simulation(params) = &mut node.kind {
                params.domains = domains.clone();
                changed = true;
                break;
            }
        }
        changed
    }

    pub fn simulation_settings(&self) -> Option<(u32, u32)> {
        self.nodes.iter().find_map(|node| match &node.kind {
            crate::NodeKind::Simulation(params) => Some((params.grid_resolution, params.substeps)),
            _ => None,
        })
    }

    /// True when the first Render node writes every pass as its own EXR layer.
    pub fn export_all_passes(&self) -> bool {
        self.nodes.iter().any(|node| match &node.kind {
            crate::NodeKind::Render(params) => params.export_all_passes,
            _ => false,
        })
    }

    /// Sets that choice. False when there is no Render node.
    pub fn set_export_all_passes(&mut self, all: bool) -> bool {
        for node in &mut self.nodes {
            if let crate::NodeKind::Render(params) = &mut node.kind {
                params.export_all_passes = all;
                return true;
            }
        }
        false
    }

    /// The layer names the first Render node asks for.
    pub fn export_layers(&self) -> Vec<&'static str> {
        self.nodes
            .iter()
            .find_map(|node| match &node.kind {
                crate::NodeKind::Render(params) => Some(params.export_layers()),
                _ => None,
            })
            .unwrap_or_else(|| vec!["beauty"])
    }

    /// Sets the density threshold the isosurface pass uses.
    pub fn set_render_iso_threshold(&mut self, value: f32) -> bool {
        for node in &mut self.nodes {
            if let crate::NodeKind::Render(params) = &mut node.kind {
                params.iso_threshold = value.clamp(0.0, 1.0);
                return true;
            }
        }
        false
    }

    /// The pin used to feed an emitter into the Simulation node.
    pub fn sim_emitter_input(sim: NodeId) -> PinRef {
        PinRef::new(sim, Pin::input(crate::PinKind::Emitter))
    }
}
