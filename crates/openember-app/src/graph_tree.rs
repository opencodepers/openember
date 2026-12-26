//! The node tree of the graph panel: one section per job a node does, the nodes
//! under it, and the nodes that feed a node's inputs under that node.
//!
//! The tree reads the same [`Graph`] the canvas draws, so the two cannot drift:
//! a node that is not in the graph is not in the tree, and a search picks the
//! same node the canvas shows.

use openember_graph::{Graph, NodeId, NodeKind};

/// The sections of the tree, in the order of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Emitters, shapes and imports that bring density in.
    Emit,
    /// Forces that move the smoke.
    Forces,
    /// Solids and masks that cut or block.
    Colliders,
    /// The solver and the volume processing chain.
    Sim,
    /// Lights, camera, colour and the rest of the look.
    Render,
    /// What leaves the app.
    Output,
}

impl Section {
    /// Every section, in the order of the list.
    pub const ALL: [Self; 6] = [
        Self::Emit,
        Self::Forces,
        Self::Colliders,
        Self::Sim,
        Self::Render,
        Self::Output,
    ];

    /// The name on the section header.
    pub fn label(self) -> &'static str {
        match self {
            Self::Emit => "Emit",
            Self::Forces => "Forces",
            Self::Colliders => "Colliders",
            Self::Sim => "Sim",
            Self::Render => "Render",
            Self::Output => "Output",
        }
    }
}

/// The section a node kind belongs to.
pub fn section(kind: &NodeKind) -> Section {
    match kind {
        NodeKind::Emitter(_)
        | NodeKind::ParticleEmitter(_)
        | NodeKind::Shape(_)
        | NodeKind::ShapeTransform(_)
        | NodeKind::ShapeBlend(_)
        | NodeKind::ShapeModifier(_)
        | NodeKind::ShapeNoise(_)
        | NodeKind::Import(_)
        | NodeKind::MeshImport(_)
        | NodeKind::VdbImport(_)
        | NodeKind::MidiImport(_)
        | NodeKind::CameraImport(_) => Section::Emit,
        NodeKind::Force(_) => Section::Forces,
        NodeKind::Collider(_) | NodeKind::CylinderCollider(_) | NodeKind::VolumeMask(_) => {
            Section::Colliders
        }
        NodeKind::Simulation(_)
        | NodeKind::Modulator(_)
        | NodeKind::Oscillator(_)
        | NodeKind::Blur(_)
        | NodeKind::Remap(_)
        | NodeKind::Transform(_)
        | NodeKind::Blend(_)
        | NodeKind::VolumeBlur(_)
        | NodeKind::VolumeRemap(_)
        | NodeKind::VolumeTransform(_)
        | NodeKind::VolumeBlend(_) => Section::Sim,
        NodeKind::Render(_) => Section::Output,
        _ => Section::Render,
    }
}

/// True when a node name holds the query, ignoring case. An empty query holds
/// every name.
pub fn matches(name: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    name.to_lowercase().contains(&query)
}

/// One line of the tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The node the line shows.
    pub id: NodeId,
    /// The name on the line.
    pub name: String,
    /// The section the line sits in.
    pub section: Section,
    /// 0 for a node, 1 for a node that feeds the one above it.
    pub depth: u8,
    /// The parent node when this line is a feeder under it.
    pub parent: Option<NodeId>,
    /// The number of scalar parameters the node owns.
    pub params: usize,
}

/// True when a node kind has parameters the Node Details panel can edit.
pub fn parameter_count(kind: &NodeKind) -> usize {
    openember_graph::numeric_paths(kind).len()
}

/// The lines of the tree: every section that holds a node, each node, and the
/// nodes that feed its inputs under it. A query filters the nodes by name; a
/// node that feeds a match is kept so a match never loses its input.
pub fn entries(graph: &Graph, query: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    let matched: Vec<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| matches(&node.name, query))
        .map(|node| node.id)
        .collect();
    for section in Section::ALL {
        let mut lines = Vec::new();
        for node in graph.nodes() {
            if section_of(graph, node.id) != Some(section) {
                continue;
            }
            let keep = matched.contains(&node.id)
                || feeders(graph, node.id)
                    .iter()
                    .any(|id| matched.contains(id));
            if !keep {
                continue;
            }
            lines.push(Entry {
                id: node.id,
                name: node.name.clone(),
                section,
                depth: 0,
                parent: None,
                params: parameter_count(&node.kind),
            });
            for feeder in feeders(graph, node.id) {
                if let Some(feeder_node) = graph.node(feeder) {
                    lines.push(Entry {
                        id: feeder,
                        name: feeder_node.name.clone(),
                        section,
                        depth: 1,
                        parent: Some(node.id),
                        params: parameter_count(&feeder_node.kind),
                    });
                }
            }
        }
        if !lines.is_empty() {
            out.extend(lines);
        }
    }
    out
}

/// The lines the tree shows with some sections folded shut. A folded section
/// keeps its nodes in the model but hides their rows in the list.
#[cfg(test)]
pub fn visible_entries(entries: &[Entry], folded: &[bool; 6]) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| {
            !folded[Section::ALL
                .iter()
                .position(|s| *s == entry.section)
                .unwrap_or(0)]
        })
        .cloned()
        .collect()
}

/// How many top-level nodes each section holds, in section order.
pub fn section_counts(graph: &Graph) -> [(Section, usize); 6] {
    let mut counts = [(Section::Emit, 0usize); 6];
    for (index, each) in Section::ALL.iter().enumerate() {
        counts[index] = (
            *each,
            graph
                .nodes()
                .iter()
                .filter(|node| section(&node.kind) == *each)
                .count(),
        );
    }
    counts
}

/// The top-level node lines of a graph, with the parent of each feeder line
/// and the parameter count of every line.
#[cfg(test)]
pub struct TreeNode {
    /// Node id.
    pub id: NodeId,
    /// Node display name.
    pub name: String,
    /// Node kind label.
    pub kind: String,
    /// Section label.
    pub section: Section,
    /// Parent when this node is a feeder of another node.
    pub parent: Option<NodeId>,
    /// Scalar parameter count.
    pub params: usize,
}

/// One entry per top-level node, in tree order. Feeder relations are kept in
/// `parents` as a map from node id to its target ids, so each node appears
/// once in the CLI list while the UI tree still shows feeders under their
/// parent.
#[cfg(test)]
pub fn tree_nodes(graph: &Graph) -> (Vec<TreeNode>, Vec<(NodeId, Vec<NodeId>)>) {
    let mut nodes = Vec::new();
    for section in Section::ALL {
        for node in graph.nodes() {
            if section_of(graph, node.id) != Some(section) {
                continue;
            }
            nodes.push(TreeNode {
                id: node.id,
                name: node.name.clone(),
                kind: node.kind.label().to_string(),
                section,
                parent: None,
                params: parameter_count(&node.kind),
            });
        }
    }
    let parents = graph
        .nodes()
        .iter()
        .map(|node| {
            let mut targets: Vec<NodeId> = Vec::new();
            for link in graph.links() {
                if link.from.node == node.id && !targets.contains(&link.to.node) {
                    targets.push(link.to.node);
                }
            }
            (node.id, targets)
        })
        .filter(|(_, targets)| !targets.is_empty())
        .collect();
    (nodes, parents)
}

/// The section of one node.
pub fn section_of(graph: &Graph, id: NodeId) -> Option<Section> {
    graph.node(id).map(|node| section(&node.kind))
}

/// The nodes that feed one or more inputs of a node, in link order.
pub fn feeders(graph: &Graph, id: NodeId) -> Vec<NodeId> {
    let mut out: Vec<NodeId> = Vec::new();
    for link in graph.links() {
        if link.to.node == id && !out.contains(&link.from.node) {
            out.push(link.from.node);
        }
    }
    out
}

/// The node a search picks: the first name that holds the query, in graph
/// order. An empty query picks nothing.
pub fn search(graph: &Graph, query: &str) -> Option<NodeId> {
    if query.trim().is_empty() {
        return None;
    }
    graph
        .nodes()
        .iter()
        .find(|node| matches(&node.name, query))
        .map(|node| node.id)
}

/// Gives a new seed to every node that has one, taking the values in order.
/// Returns how many nodes changed.
pub fn randomise_seeds(graph: &mut Graph, values: &[u64]) -> usize {
    use openember_graph::NodeKind;
    let ids: Vec<NodeId> = graph.nodes().iter().map(|node| node.id).collect();
    let mut changed = 0;
    for (index, id) in ids.iter().enumerate() {
        let Some(node) = graph.node_mut(*id) else {
            continue;
        };
        let value = values.get(index).copied().unwrap_or(index as u64 + 1);
        match &mut node.kind {
            NodeKind::Force(force) => {
                force.seed = (value % u32::MAX as u64) as u32;
                changed += 1;
            }
            NodeKind::ParticleEmitter(particles) => {
                particles.seed = value;
                changed += 1;
            }
            NodeKind::ShapeNoise(noise) => {
                noise.seed = value;
                changed += 1;
            }
            NodeKind::Simulation(sim) => {
                sim.turbulence_seed = (value % u32::MAX as u64) as u32;
                changed += 1;
            }
            _ => {}
        }
    }
    changed
}

/// True when a section holds at least one node, so the header is worth drawing.
#[cfg(test)]
pub fn section_count(graph: &Graph, section: Section) -> usize {
    graph
        .nodes()
        .iter()
        .filter(|node| self::section(&node.kind) == section)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Document;

    fn document() -> Document {
        openember_graph::presets::vortex_plume_document()
    }

    #[test]
    fn the_tree_holds_every_node_and_picks_the_same_one() {
        let document = document();
        let graph = &document.graph;
        let lines = entries(graph, "");
        assert_eq!(
            lines.iter().filter(|line| line.depth == 0).count(),
            graph.nodes().len(),
            "every node has one top line"
        );
        for node in graph.nodes() {
            assert!(
                lines.iter().any(|line| line.id == node.id),
                "{} is missing",
                node.name
            );
        }
        // A click on a line picks the node the line holds.
        let first = &lines[0];
        assert!(graph.node(first.id).is_some());
        assert_eq!(first.name, graph.node(first.id).expect("node").name);
    }

    #[test]
    fn a_search_by_part_of_a_name_finds_the_node() {
        let document = document();
        let graph = &document.graph;
        let node = graph.nodes().first().expect("a node");
        let part = &node.name[..node.name.len().min(3)];
        assert_eq!(search(graph, part), Some(node.id));
        assert_eq!(search(graph, &node.name.to_uppercase()), Some(node.id));
        assert_eq!(search(graph, "nothing here at all"), None);
        assert_eq!(search(graph, "   "), None);
        // The filter keeps only the names that hold the query.
        let lines = entries(graph, part);
        assert!(!lines.is_empty());
        assert!(lines.iter().any(|line| line.id == node.id));
    }

    #[test]
    fn every_node_lands_in_one_section() {
        let document = document();
        let graph = &document.graph;
        for node in graph.nodes() {
            let section = section(&node.kind);
            assert!(section_count(graph, section) >= 1);
            assert_eq!(section_of(graph, node.id), Some(section));
        }
        // The six names are the EmberGen ones.
        let names: Vec<&str> = Section::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(
            names,
            ["Emit", "Forces", "Colliders", "Sim", "Render", "Output"]
        );
    }

    #[test]
    fn the_seed_button_changes_only_nodes_with_seeds() {
        let mut document = document();
        let before: Vec<String> = document
            .graph
            .nodes()
            .iter()
            .map(|node| serde_json::to_string(&node.kind).expect("the kind is json"))
            .collect();
        let has_seed: Vec<bool> = document
            .graph
            .nodes()
            .iter()
            .map(|node| {
                matches!(
                    node.kind,
                    openember_graph::NodeKind::Force(_)
                        | openember_graph::NodeKind::ParticleEmitter(_)
                        | openember_graph::NodeKind::ShapeNoise(_)
                        | openember_graph::NodeKind::Simulation(_)
                )
            })
            .collect();
        let values: Vec<u64> = (0..64).map(|index| 1000 + index as u64).collect();
        let changed = randomise_seeds(&mut document.graph, &values);
        let with_seeds = has_seed.iter().filter(|seed| **seed).count();
        assert_eq!(changed, with_seeds, "one change per node with a seed");
        assert!(changed > 0, "the preset has a node with a seed");
        for (index, node) in document.graph.nodes().iter().enumerate() {
            let after = serde_json::to_string(&node.kind).expect("the kind is json");
            if has_seed[index] {
                assert_ne!(before[index], after, "{} kept its seed", node.name);
            } else {
                assert_eq!(before[index], after, "{} changed", node.name);
            }
        }
    }

    #[test]
    fn the_feeders_of_a_node_sit_under_it() {
        let document = document();
        let graph = &document.graph;
        let lines = entries(graph, "");
        for node in graph.nodes() {
            for feeder in feeders(graph, node.id) {
                let at = lines
                    .iter()
                    .position(|line| line.id == node.id && line.depth == 0);
                let under = lines
                    .iter()
                    .position(|line| line.id == feeder && line.depth == 1);
                if let (Some(at), Some(under)) = (at, under) {
                    assert!(under > at, "a feeder sits after its node");
                }
            }
        }
        // The preset wires at least one input, so a feeder line exists.
        assert!(lines.iter().any(|line| line.depth == 1) || graph.links().is_empty());
    }

    #[test]
    fn the_tree_keeps_section_order_and_filters_by_name() {
        let document = document();
        let graph = &document.graph;
        let lines = entries(graph, "");
        let section_rank = |section: Section| Section::ALL.iter().position(|s| *s == section);
        let mut last = 0usize;
        for line in &lines {
            let rank = section_rank(line.section).expect("a section");
            assert!(rank >= last, "sections are out of order at {}", line.name);
            last = rank;
        }
        // Every top-level line keeps graph order inside its section.
        let sim: Vec<NodeId> = lines
            .iter()
            .filter(|line| line.depth == 0 && line.section == Section::Sim)
            .map(|line| line.id)
            .collect();
        let expected: Vec<NodeId> = graph
            .nodes()
            .iter()
            .filter(|node| section(&node.kind) == Section::Sim)
            .map(|node| node.id)
            .collect();
        assert_eq!(sim, expected);

        // A filter keeps the matching node and every feeder under it.
        let node = graph.nodes().first().expect("a node");
        let filtered = entries(graph, &node.name);
        assert!(filtered.iter().any(|line| line.id == node.id));
        let needle = node.name.to_lowercase();
        let matched: Vec<NodeId> = graph
            .nodes()
            .iter()
            .filter(|other| other.name.to_lowercase().contains(&needle))
            .map(|other| other.id)
            .collect();
        for line in &filtered {
            let is_match = line.name.to_lowercase().contains(&needle);
            let feeder_of_match = matched
                .iter()
                .any(|id| feeders(graph, *id).contains(&line.id));
            let has_matching_feeder = feeders(graph, line.id)
                .iter()
                .any(|id| matched.contains(id));
            assert!(
                is_match || feeder_of_match || has_matching_feeder,
                "{} is not part of the filtered tree",
                line.name
            );
        }
        // Parameter counts and parents are on every line.
        for line in &lines {
            assert!(line.params > 0 || line.depth == 0);
            if line.depth == 1 {
                assert!(line.parent.is_some());
            } else {
                assert!(line.parent.is_none());
            }
        }
    }

    #[test]
    fn folded_sections_hide_only_their_rows() {
        let document = document();
        let lines = entries(&document.graph, "");
        let mut folded = [false; 6];
        assert_eq!(visible_entries(&lines, &folded).len(), lines.len());
        let emit = Section::ALL
            .iter()
            .position(|s| *s == Section::Emit)
            .unwrap();
        folded[emit] = true;
        let shown = visible_entries(&lines, &folded);
        assert!(shown.iter().all(|line| line.section != Section::Emit));
        assert!(shown.len() < lines.len());
    }

    #[test]
    fn a_tree_of_two_hundred_nodes_stays_in_one_list() {
        let mut graph = Graph::default();
        let mut ids = Vec::new();
        for index in 0..210 {
            let id = graph
                .add_node(NodeKind::Emitter(openember_graph::params::EmitterParams {
                    fuel: index as f32 * 0.01,
                    ..Default::default()
                }))
                .expect("a node");
            graph.set_name(id, &format!("Emitter {index:03}"));
            ids.push(id);
        }
        let lines = entries(&graph, "");
        assert_eq!(
            lines.iter().filter(|line| line.depth == 0).count(),
            210,
            "every node has one top line"
        );
        let filtered = entries(&graph, "Emitter 207");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, ids[207]);

        // The CLI tree model lists the same nodes once with their parents.
        let (nodes, _links) = tree_nodes(&graph);
        assert_eq!(nodes.len(), 210);
        assert_eq!(nodes[207].name, "Emitter 207");
        assert_eq!(nodes[207].id, ids[207]);
        assert_eq!(nodes[207].section, Section::Emit);
        assert!(nodes[207].kind.contains("Emitter"));
        assert!(nodes[207].parent.is_none());
        assert!(nodes.iter().all(|node| node.params > 0));
    }
}
