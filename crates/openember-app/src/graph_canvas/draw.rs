//! Paints the canvas: dot grid, links, cards, ports and the drag overlays.

use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use openember_graph::{Graph, NodeId};
use openember_ui::theme;

use crate::graph_canvas::layout::{self, Card, PORT_R, View};
use crate::graph_canvas::{links, shade};

/// What the pointer is doing, for the drawing of the drag overlays.
#[derive(Clone, Copy, Debug)]
pub enum Overlay {
    /// A link drag from one port to the cursor.
    Link {
        /// Where the drag started, in screen space.
        from: Pos2,
        /// Where the cursor is, in screen space.
        to: Pos2,
        /// Type the drag carries.
        kind: openember_graph::PinKind,
        /// True when the port under the cursor accepts the link.
        valid: bool,
    },
    /// A selection box.
    Box(Rect),
}

/// Card fill: Basis neutral-1000.
fn card_fill() -> Color32 {
    openember_ui::theme::surface_2()
}
/// Card title bar: Basis neutral-900, one step above the body.
fn card_header() -> Color32 {
    openember_ui::theme::surface_3()
}
/// Card border: Basis neutral-900.
fn card_border() -> Color32 {
    openember_ui::theme::line()
}

/// The selection and drag marks one frame draws.
pub struct Marks<'a> {
    /// Selected nodes.
    pub selection: &'a [NodeId],
    /// Selected link.
    pub selected_link: Option<openember_graph::Link>,
    /// Link under the pointer.
    pub hovered_link: Option<openember_graph::Link>,
    /// The drag overlay, if there is one.
    pub overlay: Option<Overlay>,
}

/// Draws one frame of the canvas.
pub fn canvas(ui: &Ui, rect: Rect, view: View, graph: &Graph, marks: Marks<'_>) {
    let Marks {
        selection,
        selected_link,
        hovered_link,
        overlay,
    } = marks;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::bg());
    shade::grid(&painter, rect, view);
    for link in graph.links() {
        let Some((from, to)) = links::ends(graph, *link, view, rect) else {
            continue;
        };
        let active = Some(*link) == selected_link
            || Some(*link) == hovered_link
            || selection
                .iter()
                .any(|id| *id == link.from.node || *id == link.to.node);
        let blockers = links::blockers(graph, *link, view, rect);
        shade::route(&painter, from, to, &blockers, links::stroke(active, false));
    }
    if let Some(Overlay::Link {
        from,
        to,
        kind,
        valid,
    }) = overlay
    {
        let color = if valid {
            layout::port_color(kind)
        } else {
            theme::negative()
        };
        shade::curve(&painter, from, to, Stroke::new(3.0, color));
    }
    for note in graph.notes() {
        let at = view.screen(rect, Pos2::from(note.at));
        let box_rect = Rect::from_min_size(at, vec2(140.0, 46.0)).intersect(rect);
        if box_rect.width() > 8.0 && box_rect.height() > 8.0 {
            painter.rect_filled(box_rect, 4.0, theme::surface_3());
            painter.rect_stroke(
                box_rect,
                4.0,
                Stroke::new(1.0, theme::accent().gamma_multiply(0.6)),
                StrokeKind::Inside,
            );
            painter.text(
                box_rect.min + vec2(8.0, 6.0),
                Align2::LEFT_TOP,
                &note.text,
                FontId::proportional(theme::FONT_SMALL),
                theme::text(),
            );
        }
    }
    for node in graph.nodes() {
        card(&painter, view, rect, node, selection.contains(&node.id));
    }
    match overlay {
        Some(Overlay::Link {
            to, kind, valid, ..
        }) => {
            let ring = if valid {
                layout::port_color(kind)
            } else {
                theme::negative()
            };
            painter.circle_stroke(to, 6.0, Stroke::new(2.0, ring));
        }
        Some(Overlay::Box(box_rect)) => {
            painter.rect_filled(box_rect, 0.0, theme::accent().gamma_multiply(0.12));
            painter.rect_stroke(
                box_rect,
                0.0,
                Stroke::new(1.0, theme::accent()),
                StrokeKind::Inside,
            );
        }
        None => {}
    }
}

/// One node card with its ports and summary.
pub fn card(
    painter: &Painter,
    view: View,
    rect: Rect,
    node: &openember_graph::Node,
    selected: bool,
) {
    let card = layout::card(node);
    let screen = map(view, rect, &card);
    let painter = &painter.with_clip_rect(screen.rect);
    let border = if selected {
        Stroke::new(2.0, theme::accent())
    } else {
        Stroke::new(1.0, card_border())
    };
    let (dy, _, alpha) = theme::SHADOW_1;
    let shadow = Rect::from_min_max(
        screen.rect.min + vec2(0.0, dy),
        screen.rect.max + vec2(0.0, dy),
    );
    painter.rect_filled(
        shadow,
        corner(),
        theme::shadow_color().gamma_multiply(alpha as f32 / 255.0),
    );
    painter.rect_filled(screen.rect, corner(), card_fill());
    painter.rect_stroke(screen.rect, corner(), border, StrokeKind::Inside);
    painter.rect_filled(screen.header, corner(), card_header());
    painter.hline(
        screen.header.x_range(),
        screen.header.max.y,
        Stroke::new(1.0, card_border()),
    );
    // 0.55.4: the card is laid out by the node-card primitive. Text is
    // measured at the current zoom and every part (title, chip, port rows,
    // summary lines) owns a reserved slot; port labels that do not fit are
    // shortened with an ellipsis, and below the LOD zoom the card drops its
    // port labels and summary so dense graphs never overprint.
    let k = view.zoom.max(0.01);
    let font_title = FontId::proportional(theme::FONT_LABEL * k);
    let font_small = FontId::proportional(theme::FONT_SMALL * k);
    let measure_font = FontId::proportional(theme::FONT_SMALL * k);
    let measure = |text: &str, px: f32| -> f32 {
        painter
            .layout_no_wrap(text.to_owned(), FontId::proportional(px * k), theme::text())
            .size()
            .x
            / k
    };
    let wrap = |text: &str, room: f32| -> Vec<String> {
        openember_ui::primitives::elide_lines(
            painter,
            text,
            measure_font.clone(),
            room * k,
            openember_ui::primitives::node_card_body_lines(),
        )
    };
    let inputs: Vec<&str> = node.kind.inputs().iter().map(|kind| kind.label()).collect();
    let outputs: Vec<&str> = node
        .kind
        .outputs()
        .iter()
        .map(|kind| kind.label())
        .collect();
    let chip = kind_chip(node);
    let layout = openember_ui::primitives::node_card_layout(
        &card_title(node),
        chip.map(|(kind, _)| kind),
        &inputs,
        &outputs,
        &node.kind.summary(),
        view.zoom,
        &wrap,
        &measure,
    );
    let origin = screen.rect.min;
    let pad_x = openember_ui::design_tokens::tier3::node_card::PAD_X;
    if let (Some((kind, tint)), Some(shown)) = (chip, layout.chip.clone()) {
        let galley = painter.layout_no_wrap(shown, font_small.clone(), tint);
        let pad = vec2(
            openember_ui::design_tokens::tier3::badge::PAD_X * 0.5,
            2.0 * k,
        );
        let size = galley.size() + pad * 2.0;
        let top = origin.y + (screen.header.height() - size.y) * 0.5;
        let chip_rect =
            Rect::from_min_size(pos2(screen.header.max.x - size.x - pad_x * k, top), size);
        let round = egui::CornerRadius::same(theme::RADIUS_CHIP);
        painter.rect_filled(chip_rect, round, card_fill());
        painter.rect_stroke(
            chip_rect,
            round,
            Stroke::new(1.0, tint.gamma_multiply(0.7)),
            StrokeKind::Inside,
        );
        painter.galley(chip_rect.min + pad, galley, tint);
        let _ = kind;
    }
    painter.text(
        origin + vec2(pad_x * k, screen.header.height() * 0.5),
        Align2::LEFT_CENTER,
        layout.title.clone(),
        font_title,
        theme::text(),
    );
    if !layout.labels_hidden {
        let rows = inputs.len().max(outputs.len()) as f32;
        let body_top = openember_ui::design_tokens::tier3::node_card::HEADER_H
            + rows * openember_ui::design_tokens::tier3::node_card::ROW_H
            + openember_ui::design_tokens::tier3::node_card::GAP
            + openember_ui::design_tokens::tier3::node_card::PAD_Y * 0.5;
        let line_h = theme::FONT_SMALL * openember_ui::design_tokens::tier1::LINE_TIGHT.0;
        for (index, line) in layout.summary.iter().enumerate() {
            painter.text(
                origin + vec2(pad_x * k, (body_top + index as f32 * line_h) * k),
                Align2::LEFT_TOP,
                line.clone(),
                font_small.clone(),
                theme::muted(),
            );
        }
        for port in &layout.ports {
            let at = origin + vec2(port.x * k, port.y * k);
            let align = if port.input {
                Align2::LEFT_CENTER
            } else {
                Align2::RIGHT_CENTER
            };
            painter.text(
                at,
                align,
                port.label.clone(),
                font_small.clone(),
                theme::text(),
            );
        }
    }
    let _ = &card;
}

/// The kind word shown in the header chip, with its own colour.
///
/// A Force names its kind; a Mask says what it cuts, in the mask colour so it
/// is told apart from the other cards at a glance.
fn kind_chip(node: &openember_graph::Node) -> Option<(&'static str, Color32)> {
    match &node.kind {
        openember_graph::NodeKind::Force(params) => Some((params.kind.label(), theme::notice())),
        openember_graph::NodeKind::VolumeMask(_) => Some(("mask", theme::positive())),
        openember_graph::NodeKind::Emitter(_) => Some(("emitter", theme::notice())),
        openember_graph::NodeKind::ParticleEmitter(_) => Some(("puffs", theme::notice())),
        openember_graph::NodeKind::CylinderCollider(_) => Some(("cylinder", theme::notice())),
        openember_graph::NodeKind::Modulator(params) => {
            Some((params.kind.label(), theme::notice()))
        }
        openember_graph::NodeKind::Skybox(_) => Some(("sky", theme::notice())),
        openember_graph::NodeKind::Ground(_) => Some(("ground", theme::notice())),
        openember_graph::NodeKind::VolumeShade(_) => Some(("shade", theme::notice())),
        openember_graph::NodeKind::Blur(_) => Some(("blur", theme::notice())),
        openember_graph::NodeKind::Import(_) => Some(("import", theme::notice())),
        openember_graph::NodeKind::Oscillator(_) => Some(("wave", theme::notice())),
        openember_graph::NodeKind::MeshImport(_) => Some(("mesh", theme::notice())),
        openember_graph::NodeKind::VdbImport(_) => Some(("vdb", theme::notice())),
        openember_graph::NodeKind::CameraImport(_) => Some(("shot", theme::notice())),
        openember_graph::NodeKind::MidiImport(_) => Some(("midi", theme::notice())),
        openember_graph::NodeKind::Remap(_) => Some(("remap", theme::notice())),
        openember_graph::NodeKind::Transform(_) => Some(("xform", theme::notice())),
        openember_graph::NodeKind::VolumeBlur(_) => Some(("blur", theme::notice())),
        openember_graph::NodeKind::VolumeRemap(_) => Some(("remap", theme::notice())),
        openember_graph::NodeKind::VolumeTransform(_) => Some(("xform", theme::notice())),
        openember_graph::NodeKind::VolumeBlend(_) => Some(("blend", theme::notice())),
        openember_graph::NodeKind::PointLight(_) => Some(("point", theme::notice())),
        openember_graph::NodeKind::DirectionalLight(_) => Some(("key", theme::notice())),
        openember_graph::NodeKind::Ambient(_) => Some(("ambient", theme::notice())),
        openember_graph::NodeKind::Camera(_) => Some(("camera", theme::notice())),
        openember_graph::NodeKind::ToneCurve(_) => Some(("tone", theme::notice())),
        openember_graph::NodeKind::ColourRamp(_) => Some(("ramp", theme::notice())),
        openember_graph::NodeKind::GradientMap(_) => Some(("map", theme::notice())),
        openember_graph::NodeKind::ColourAdjust(_) => Some(("adjust", theme::notice())),
        openember_graph::NodeKind::Shape(params) => Some((params.kind.label(), theme::notice())),
        openember_graph::NodeKind::ShapeTransform(_) => Some(("transform", theme::notice())),
        openember_graph::NodeKind::ShapeBlend(_) => Some(("blend", theme::notice())),
        openember_graph::NodeKind::ShapeModifier(_) => Some(("modifier", theme::notice())),
        openember_graph::NodeKind::ShapeNoise(_) => Some(("noise", theme::notice())),
        _ => None,
    }
}

/// `text` cut down to `room` pixels, with an ellipsis when it does not fit.
fn elided(painter: &Painter, text: &str, font: FontId, room: f32) -> String {
    if room <= 0.0 {
        return String::new();
    }
    let fits = |candidate: &str| {
        painter
            .layout_no_wrap(candidate.to_string(), font.clone(), theme::text())
            .size()
            .x
            <= room
    };
    if fits(text) {
        return text.to_string();
    }
    let mut cut = String::new();
    for ch in text.chars() {
        let mut next = cut.clone();
        next.push(ch);
        next.push('…');
        if !fits(&next) {
            break;
        }
        cut.push(ch);
    }
    format!("{cut}…")
}

fn card_title(node: &openember_graph::Node) -> String {
    format!("{} · {}", node.name, node.kind.label())
}

/// A port dot in its channel colour.
pub fn port(painter: &Painter, at: Pos2, kind: openember_graph::PinKind) {
    painter.circle_filled(at, PORT_R, layout::port_color(kind));
    painter.circle_stroke(at, PORT_R, Stroke::new(1.0, theme::bg()));
}

/// Maps a card from graph space to screen space.
fn map(view: View, rect: Rect, card: &Card) -> Card {
    let one = |p: Pos2| view.screen(rect, p);
    let map_rect = |r: Rect| Rect::from_min_max(one(r.min), one(r.max));
    Card {
        rect: map_rect(card.rect),
        header: map_rect(card.header),
        body: map_rect(card.body),
        inputs: card
            .inputs
            .iter()
            .map(|(kind, at)| (*kind, one(*at)))
            .collect(),
        outputs: card
            .outputs
            .iter()
            .map(|(kind, at)| (*kind, one(*at)))
            .collect(),
    }
}

fn corner() -> egui::CornerRadius {
    egui::CornerRadius::same(theme::RADIUS_PANEL)
}

/// The status line at the bottom of the canvas.
pub fn status(painter: &Painter, rect: Rect, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    let at = pos2(rect.min.x + 12.0, rect.max.y - 12.0);
    painter.text(
        at,
        Align2::LEFT_BOTTOM,
        text,
        FontId::proportional(theme::FONT_SMALL),
        theme::muted(),
    );
}
