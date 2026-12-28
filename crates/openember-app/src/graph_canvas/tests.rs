//! Canvas tests: hit-tests, keys and the undo history.

use super::*;
use crate::graph_canvas::layout::{
    CARD_W, PORT_SLOP, View, ZOOM_MAX, ZOOM_MIN, card, node_at, port_at, snap,
};
use egui::{Rect, pos2, vec2};
use openember_graph::{Graph, NodeKind, Pin, PinKind, PinRef, presets};

fn node_of(document: &Document, kind: &str) -> NodeId {
    document
        .graph
        .nodes()
        .iter()
        .find(|node| format!("{:?}", node.kind).starts_with(kind))
        .map(|node| node.id)
        .expect("node")
}

#[test]
fn undo_puts_a_deleted_node_and_its_links_back() {
    let mut document = presets::plume_document();
    let mut canvas = Canvas::default();
    let emitter = node_of(&document, "Emitter");
    let links = document.graph.links().len();
    canvas.selection = vec![emitter];
    keys::delete_selection(&mut canvas, &mut document);
    assert!(document.graph.node(emitter).is_none());
    assert!(document.graph.links().len() < links);
    assert!(canvas.undo(&mut document));
    assert!(document.graph.node(emitter).is_some(), "the node is back");
    assert_eq!(document.graph.links().len(), links, "its links are back");
    assert!(canvas.redo(&mut document));
    assert!(document.graph.node(emitter).is_none(), "redo deletes again");
}

#[test]
fn the_undo_limit_follows_the_preference() {
    let mut document = presets::plume_document();
    let mut canvas = Canvas {
        undo_limit: 3,
        ..Canvas::default()
    };
    for _ in 0..5 {
        canvas.snapshot(&document);
    }
    assert!(canvas.undo(&mut document));
    assert!(canvas.undo(&mut document));
    assert!(canvas.undo(&mut document));
    assert!(!canvas.undo(&mut document), "only three edits are kept");
}

#[test]
fn a_saved_history_comes_back_and_undo_still_steps_back() {
    let mut document = presets::plume_document();
    let mut canvas = Canvas::default();
    let before = document.graph.nodes().len();
    menu::add_node_at(
        &mut canvas,
        &mut document,
        NodeKind::Force(Default::default()),
        egui::pos2(40.0, 60.0),
    );
    let (undo, redo) = canvas.history();
    assert_eq!(undo.len(), 1);
    assert!(redo.is_empty());

    // A fresh canvas, as after reopening the project.
    let mut reopened = Canvas::default();
    reopened.set_history(undo, redo);
    assert!(reopened.undo(&mut document));
    assert_eq!(document.graph.nodes().len(), before);
    let (undo, redo) = reopened.history();
    assert!(undo.is_empty());
    assert_eq!(redo.len(), 1);
    assert!(reopened.redo(&mut document));
    assert_eq!(document.graph.nodes().len(), before + 1);
}

#[test]
fn opening_a_document_clears_the_old_history() {
    let document = presets::plume_document();
    let mut canvas = Canvas {
        undo_limit: 2,
        ..Canvas::default()
    };
    for _ in 0..5 {
        canvas.snapshot(&document);
    }
    assert_eq!(canvas.history().0.len(), 2);
    canvas.clear_history();
    let (undo, redo) = canvas.history();
    assert!(undo.is_empty() && redo.is_empty());
    // A history over the limit keeps its newest steps.
    let saved: Vec<Graph> = (0..4).map(|_| document.graph.clone()).collect();
    canvas.set_history(saved, Vec::new());
    assert_eq!(canvas.history().0.len(), 2);
}

#[test]
fn the_pointer_finds_the_port_that_takes_the_drag() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("simulation");
    let shape = graph
        .add_node(NodeKind::Shape(Default::default()))
        .expect("shape");
    let emitter = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("emitter");
    graph.set_position(sim, [0.0, 0.0]);
    graph.set_position(shape, [0.0, 200.0]);
    graph.set_position(emitter, [400.0, 0.0]);
    let from = PinRef::new(shape, Pin::output(PinKind::Shape));

    // The emitter's shape input is a good target.
    let emitter_in = layout::card(graph.node(emitter).unwrap()).inputs[0].1;
    assert_eq!(
        hit::link_target_at(&graph, emitter_in, 5.0, from),
        Some(PinRef::new(emitter, Pin::input(PinKind::Shape)))
    );
    // The simulation's force input is not.
    let force_in = layout::card(graph.node(sim).unwrap()).inputs[1].1;
    assert!(hit::link_target_at(&graph, force_in, 5.0, from).is_none());
    // Empty canvas is not a target.
    assert!(hit::link_target_at(&graph, egui::pos2(-900.0, 40.0), 5.0, from).is_none());
}

#[test]
fn a_port_that_would_close_a_loop_takes_no_link() {
    let mut graph = Graph::default();
    let first = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("force");
    let second = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("force");
    graph.set_position(first, [0.0, 0.0]);
    graph.set_position(second, [250.0, 0.0]);
    graph
        .add_link(
            PinRef::new(first, Pin::output(PinKind::Force)),
            PinRef::new(second, Pin::input(PinKind::Force)),
        )
        .expect("first link");
    // second -> first would close the loop.
    let first_in = layout::card(graph.node(first).unwrap()).inputs[0].1;
    let from = PinRef::new(second, Pin::output(PinKind::Force));
    assert!(hit::link_target_at(&graph, first_in, 5.0, from).is_none());
    // The reverse direction is still fine while nothing feeds first.
    let second_in = layout::card(graph.node(second).unwrap()).inputs[0].1;
    let back = PinRef::new(first, Pin::output(PinKind::Force));
    assert_eq!(
        hit::link_target_at(&graph, second_in, 5.0, back),
        Some(PinRef::new(second, Pin::input(PinKind::Force)))
    );
}

#[test]
fn adding_a_node_through_the_canvas_is_one_undo_step() {
    let mut document = presets::plume_document();
    let mut canvas = Canvas::default();
    let before = document.graph.nodes().len();
    menu::add_node_at(
        &mut canvas,
        &mut document,
        NodeKind::Force(Default::default()),
        egui::pos2(40.0, 60.0),
    );
    assert_eq!(document.graph.nodes().len(), before + 1);
    let added = canvas.selected().expect("the new node is selected");
    assert_eq!(
        document.graph.node(added).unwrap().position,
        Some([40.0, 60.0])
    );
    assert!(canvas.undo(&mut document));
    assert_eq!(document.graph.nodes().len(), before);
}

fn graph() -> openember_graph::Graph {
    let mut graph = openember_graph::Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("simulation");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("render");
    graph.set_position(sim, [0.0, 0.0]);
    // One card is 240 units wide (Tier 3 node-card.width); leave a gap wider
    // than the port hit slop so the two cards' ports do not touch.
    graph.set_position(render, [270.0, 0.0]);
    graph
}

#[test]
fn the_ports_are_hit_at_their_centres() {
    let graph = graph();
    let nodes = graph.nodes();
    let sim = &nodes[0];
    let output = card(sim).outputs[0].1;
    assert_eq!(
        port_at(nodes, output, PORT_SLOP),
        Some((PinRef::new(sim.id, Pin::output(PinKind::Simulation)), true))
    );
    // A port is not hit a card width away.
    assert_eq!(
        port_at(nodes, output + vec2(CARD_W * 0.5, 0.0), PORT_SLOP),
        None
    );
    // The render node's input is its own port with the same kind.
    let render = &nodes[1];
    let input = card(render).inputs[0].1;
    assert_eq!(
        port_at(nodes, input, PORT_SLOP),
        Some((
            PinRef::new(render.id, Pin::input(PinKind::Simulation)),
            false
        ))
    );
}

#[test]
fn the_body_of_a_card_is_the_node_not_a_port() {
    let graph = graph();
    let nodes = graph.nodes();
    let centre = card(&nodes[0]).rect.center();
    assert_eq!(node_at(nodes, centre), Some(nodes[0].id));
    assert!(port_at(nodes, centre, PORT_SLOP).is_none());
    assert_eq!(node_at(nodes, pos2(-500.0, -500.0)), None);
}

#[test]
fn the_view_maps_both_ways_and_fits_the_cards() {
    let mut view = View::default();
    let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(800.0, 600.0));
    let point = pos2(120.0, 40.0);
    let screen = view.screen(rect, point);
    let back = view.graph(rect, screen);
    assert!((back - point).length() < 1e-4);

    view.zoom = 2.5;
    view.fit(rect, &[(pos2(0.0, 0.0), vec2(400.0, 400.0))]);
    assert!((ZOOM_MIN..=ZOOM_MAX).contains(&view.zoom));
    assert!(view.zoom > 0.4, "a small graph can zoom in");
}

#[test]
fn a_drag_snaps_to_the_grid() {
    assert_eq!(snap(pos2(9.0, 31.0)), pos2(0.0, 40.0));
    assert_eq!(snap(pos2(11.0, 29.0)), pos2(20.0, 20.0));
}

#[test]
fn one_slider_drag_is_one_undo_step() {
    let mut document = presets::plume_document();
    let mut canvas = Canvas::default();
    let emitter = node_of(&document, "Emitter");
    let start = match &document.graph.node(emitter).unwrap().kind {
        NodeKind::Emitter(params) => params.fuel,
        _ => panic!("emitter"),
    };
    // A drag starts at the slider, changes the value on several frames, and
    // releases at the end.
    canvas.begin_gesture(&document);
    assert!(canvas.gesturing());
    for step in 1..=5 {
        if let Some(node) = document.graph.node_mut(emitter)
            && let NodeKind::Emitter(params) = &mut node.kind
        {
            params.fuel = start + step as f32 * 0.5;
        }
        assert!(
            !canvas.finish_gesture(true, &document),
            "the drag is still held"
        );
    }
    let end = match &document.graph.node(emitter).unwrap().kind {
        NodeKind::Emitter(params) => params.fuel,
        _ => panic!("emitter"),
    };
    assert!((end - (start + 2.5)).abs() < 1.0e-6);
    assert!(
        canvas.finish_gesture(false, &document),
        "release records the drag"
    );
    assert!(!canvas.gesturing());
    assert_eq!(canvas.history().0.len(), 1, "one drag is one step");
    // A second drag adds a second step, not a fourth or fifth.
    canvas.begin_gesture(&document);
    if let Some(node) = document.graph.node_mut(emitter)
        && let NodeKind::Emitter(params) = &mut node.kind
    {
        params.fuel = end + 1.0;
    }
    assert!(canvas.finish_gesture(false, &document));
    assert_eq!(canvas.history().0.len(), 2);
    // Undo puts the value back to the end of the first drag, then to the start.
    assert!(canvas.undo(&mut document));
    let first = match &document.graph.node(emitter).unwrap().kind {
        NodeKind::Emitter(params) => params.fuel,
        _ => panic!("emitter"),
    };
    assert!((first - end).abs() < 1.0e-6);
    assert!(canvas.undo(&mut document));
    let back = match &document.graph.node(emitter).unwrap().kind {
        NodeKind::Emitter(params) => params.fuel,
        _ => panic!("emitter"),
    };
    assert!((back - start).abs() < 1.0e-6);
    assert!(canvas.redo(&mut document));
    let again = match &document.graph.node(emitter).unwrap().kind {
        NodeKind::Emitter(params) => params.fuel,
        _ => panic!("emitter"),
    };
    assert!((again - end).abs() < 1.0e-6);
}

#[test]
fn a_node_connect_is_one_undo_step_and_undo_removes_the_wire() {
    let mut document = Document::new("wire test", Graph::default());
    let shape = document
        .graph
        .add_node(NodeKind::Shape(Default::default()))
        .expect("shape");
    let emitter = document
        .graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("emitter");
    document.graph.set_position(shape, [0.0, 0.0]);
    document.graph.set_position(emitter, [300.0, 0.0]);
    let from = PinRef::new(shape, Pin::output(PinKind::Shape));
    let to = PinRef::new(emitter, Pin::input(PinKind::Shape));
    let mut canvas = Canvas::default();
    // The release of a link drag snapshots once, inside the gesture.
    canvas.begin_gesture(&document);
    canvas.snapshot(&document);
    document.graph.add_link(from, to).expect("wire");
    assert_eq!(document.graph.links().len(), 1);
    assert!(
        !canvas.finish_gesture(false, &document),
        "the explicit snapshot owns the step"
    );
    assert_eq!(canvas.history().0.len(), 1);
    assert!(canvas.undo(&mut document));
    assert!(document.graph.links().is_empty(), "undo removes the wire");
    assert!(canvas.redo(&mut document));
    assert_eq!(document.graph.links().len(), 1, "redo puts the wire back");
}

#[test]
fn a_preset_load_is_one_undo_step() {
    let mut document = presets::plume_document();
    let name = document.name.clone();
    let mut canvas = Canvas::default();
    let loaded = openember_graph::presets::graph_preset("candle").expect("candle preset");
    let loaded_name = loaded.name.clone();
    let before = document.clone();
    document = loaded;
    assert!(canvas.push_document(before, &document));
    assert_eq!(canvas.history().0.len(), 1);
    assert!(canvas.undo(&mut document));
    assert_eq!(document.name, name);
    assert!(canvas.redo(&mut document));
    assert_eq!(document.name, loaded_name);
}
