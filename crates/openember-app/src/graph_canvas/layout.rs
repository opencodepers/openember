//! Card geometry, the view transform and port hit-testing.

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use openember_graph::{Node, NodeId, NodeKind, Pin, PinKind, PinRef};

/// Card width in graph units (Tier 3 `node-card.width`).
pub const CARD_W: f32 = openember_ui::design_tokens::tier3::node_card::WIDTH;
/// Height of the title bar.
pub const HEADER_H: f32 = openember_ui::design_tokens::tier3::node_card::HEADER_H;
/// Height of one port row.
pub const PORT_H: f32 = openember_ui::design_tokens::tier3::node_card::ROW_H;
/// Height of the summary body: two text lines plus the body padding.
pub const BODY_H: f32 = 37.0;
/// Gap between the port rows and the summary body.
const ROWS_GAP: f32 = openember_ui::design_tokens::tier3::node_card::GAP;
/// Bottom padding of the card.
const PAD_Y: f32 = openember_ui::design_tokens::tier3::node_card::PAD_Y;
/// Radius of a port dot.
pub const PORT_R: f32 = openember_ui::theme::PORT_R;
/// Extra room around a port that still counts as a hit.
pub const PORT_SLOP: f32 = 5.0;
/// Grid step of the snap and the dot grid.
pub const GRID: f32 = 20.0;
/// Zoom limits.
pub const ZOOM_MIN: f32 = 0.2;
pub const ZOOM_MAX: f32 = 2.5;

/// Where the canvas is looking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen offset of graph origin, in pixels.
    pub offset: Vec2,
    /// Pixels per graph unit.
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            offset: vec2(40.0, 40.0),
            zoom: 1.0,
        }
    }
}

impl View {
    /// Graph point to screen point.
    pub fn screen(&self, rect: Rect, point: Pos2) -> Pos2 {
        rect.min + self.offset + point.to_vec2() * self.zoom
    }

    /// Screen point to graph point.
    pub fn graph(&self, rect: Rect, point: Pos2) -> Pos2 {
        ((point - rect.min - self.offset) / self.zoom).to_pos2()
    }

    /// Frames a set of cards inside `rect`.
    pub fn fit(&mut self, rect: Rect, nodes: &[(Pos2, Vec2)]) {
        if nodes.is_empty() {
            *self = Self::default();
            return;
        }
        let mut min = nodes[0].0;
        let mut max = nodes[0].0 + nodes[0].1;
        for (origin, size) in nodes {
            min = min.min(*origin);
            max = max.max(*origin + *size);
        }
        let margin = 18.0;
        let span = (max - min).max(vec2(1.0, 1.0));
        let zoom = ((rect.width() - margin * 2.0) / span.x)
            .min((rect.height() - margin * 2.0) / span.y)
            .clamp(ZOOM_MIN, ZOOM_MAX);
        self.zoom = zoom;
        let centre = (min + max.to_vec2()) * 0.5;
        self.offset = rect.size() * 0.5 - centre.to_vec2() * zoom;
    }
}

/// One card in graph space.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// Whole card.
    pub rect: Rect,
    /// Title bar.
    pub header: Rect,
    /// Summary body.
    pub body: Rect,
    /// Input ports with their centres.
    pub inputs: Vec<(PinKind, Pos2)>,
    /// Output ports with their centres.
    pub outputs: Vec<(PinKind, Pos2)>,
}

/// Card size for a node.
pub fn card_size(node: &Node) -> Vec2 {
    let rows = node
        .kind
        .inputs()
        .len()
        .max(node.kind.outputs().len())
        .max(1);
    vec2(
        CARD_W,
        HEADER_H + rows as f32 * PORT_H + ROWS_GAP + BODY_H + PAD_Y,
    )
}

/// Card geometry for a node.
pub fn card(node: &Node) -> Card {
    let origin = pos2(
        node.position.unwrap_or([0.0, 0.0])[0],
        node.position.unwrap_or([0.0, 0.0])[1],
    );
    let size = card_size(node);
    let rect = Rect::from_min_size(origin, size);
    let header = Rect::from_min_size(origin, vec2(CARD_W, HEADER_H));
    let pad_x = openember_ui::design_tokens::tier3::node_card::PAD_X;
    let body = Rect::from_min_max(
        pos2(origin.x + pad_x, rect.max.y - BODY_H - PAD_Y),
        pos2(rect.max.x - pad_x, rect.max.y - PAD_Y),
    );
    let top = origin.y + HEADER_H + PORT_H * 0.5;
    let inputs = node
        .kind
        .inputs()
        .iter()
        .enumerate()
        .map(|(index, kind)| (*kind, pos2(origin.x, top + index as f32 * PORT_H)))
        .collect();
    let outputs = node
        .kind
        .outputs()
        .iter()
        .enumerate()
        .map(|(index, kind)| (*kind, pos2(rect.max.x, top + index as f32 * PORT_H)))
        .collect();
    Card {
        rect,
        header,
        body,
        inputs,
        outputs,
    }
}

/// The node under a graph point, topmost last.
pub fn node_at(nodes: &[Node], point: Pos2) -> Option<NodeId> {
    nodes
        .iter()
        .rev()
        .find(|node| card(node).rect.contains(point))
        .map(|node| node.id)
}

/// The port under a graph point within `slop` pixels of its centre.
pub fn port_at(nodes: &[Node], point: Pos2, slop: f32) -> Option<(PinRef, bool)> {
    for node in nodes.iter().rev() {
        let card = card(node);
        for (kind, centre) in &card.outputs {
            if centre.distance(point) <= PORT_R + slop {
                return Some((PinRef::new(node.id, Pin::output(*kind)), true));
            }
        }
        for (kind, centre) in &card.inputs {
            if centre.distance(point) <= PORT_R + slop {
                return Some((PinRef::new(node.id, Pin::input(*kind)), false));
            }
        }
    }
    None
}

/// True when the kind is one `node` accepts on an input.
pub fn accepts_input(node: &NodeKind, kind: PinKind) -> bool {
    node.inputs().contains(&kind)
}

/// Colour of a port by the channel it carries.
pub fn port_color(kind: PinKind) -> egui::Color32 {
    use openember_ui::theme;
    match kind {
        // The volume channel carries the accent; every other port is neutral.
        PinKind::Simulation => theme::accent(),
        _ => theme::muted(),
    }
}

/// Snaps a graph point to the grid.
pub fn snap(point: Pos2) -> Pos2 {
    pos2(
        (point.x / GRID).round() * GRID,
        (point.y / GRID).round() * GRID,
    )
}
