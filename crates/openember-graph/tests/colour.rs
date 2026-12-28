//! The colour nodes: the ramp, the map, the adjust, and the preset.

use openember_graph::params::{
    ColourAdjustParams, ColourRampParams, GradientMapParams, RampChannel, RampStop,
};
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{NodeKind, PinKind, turn_hue};

fn two_colour() -> ColourRampParams {
    ColourRampParams {
        stops: vec![
            RampStop::new(0.0, [0.0, 0.0, 1.0]),
            RampStop::new(1.0, [1.0, 0.0, 0.0]),
        ],
        channel: RampChannel::Age,
        age_field: false,
        strength: 1.0,
    }
}

#[test]
fn a_ramp_mixes_between_its_stops_and_holds_the_ends() {
    let ramp = two_colour();
    assert_eq!(ramp.sample(0.0), [0.0, 0.0, 1.0]);
    assert_eq!(ramp.sample(1.0), [1.0, 0.0, 0.0]);
    let middle = ramp.sample(0.5);
    assert!((middle[0] - 0.5).abs() < 1.0e-6);
    assert!((middle[2] - 0.5).abs() < 1.0e-6);
    // Outside the stops the ends hold.
    assert_eq!(ramp.sample(-1.0), [0.0, 0.0, 1.0]);
    assert_eq!(ramp.sample(2.0), [1.0, 0.0, 0.0]);
}

#[test]
fn stops_are_ordered_however_they_are_typed() {
    let mut ramp = two_colour();
    ramp.stops.reverse();
    assert_eq!(ramp.ordered()[0].at, 0.0);
    assert_eq!(ramp.ordered()[1].at, 1.0);
}

#[test]
fn a_stop_can_be_added_and_removed() {
    let mut ramp = two_colour();
    ramp.add_stop();
    assert_eq!(ramp.stops.len(), 3);
    let added = ramp.ordered()[1];
    assert!((added.at - 0.5).abs() < 1.0e-4, "the middle of the gap");
    assert!((added.color[0] - 0.5).abs() < 1.0e-4, "the colour there");

    ramp.remove_stop(1);
    assert_eq!(ramp.stops.len(), 2);
    // Two stops are the floor.
    ramp.remove_stop(0);
    assert_eq!(ramp.stops.len(), 2);
}

#[test]
fn the_packed_ramp_has_four_points_across_the_range() {
    let packed = two_colour().packed();
    assert!((packed[0][0] - 0.0).abs() < 1.0e-6);
    assert!((packed[3][0] - 1.0).abs() < 1.0e-6);
    assert!((packed[0][3] - 1.0).abs() < 1.0e-6, "blue at the start");
    assert!((packed[3][1] - 1.0).abs() < 1.0e-6, "red at the end");
}

#[test]
fn the_channel_names_round_trip() {
    for channel in RampChannel::all() {
        assert_eq!(RampChannel::from_name(channel.name()), channel);
    }
    assert_eq!(RampChannel::from_name("nonsense"), RampChannel::Age);
    assert_eq!(RampChannel::Temperature.code(), 0);
    assert_eq!(RampChannel::Age.code(), 2);
}

#[test]
fn an_identity_adjust_changes_nothing() {
    let adjust = ColourAdjustParams::default();
    assert!(adjust.is_identity());
    let colour = [0.2, 0.5, 0.8];
    assert_eq!(adjust.apply(colour), colour);
}

#[test]
fn a_full_saturation_removal_greys_the_colour() {
    let adjust = ColourAdjustParams {
        saturation: 0.0,
        ..ColourAdjustParams::default()
    };
    let grey = adjust.apply([0.2, 0.5, 0.8]);
    assert!((grey[0] - grey[1]).abs() < 1.0e-5);
    assert!((grey[1] - grey[2]).abs() < 1.0e-5);
}

#[test]
fn a_hue_turn_keeps_the_grey_level_and_moves_the_colour() {
    let adjust = ColourAdjustParams {
        hue: 120.0,
        ..ColourAdjustParams::default()
    };
    let turned = adjust.apply([1.0, 0.0, 0.0]);
    assert!(turned[1] > 0.3, "red turns to green: {turned:?}");
    assert!(turned[0] < 0.1, "and red drops: {turned:?}");
    assert!(turned.iter().all(|channel| *channel >= 0.0));
    // A grey has no hue to turn.
    let grey = turn_hue([0.4, 0.4, 0.4], 90.0);
    for channel in grey {
        assert!((channel - 0.4).abs() < 1.0e-4);
    }
}

#[test]
fn the_three_nodes_are_in_the_catalogue_with_a_colour_pin() {
    let catalogue = NodeKind::catalogue();
    let ramp = catalogue
        .iter()
        .find(|kind| matches!(kind, NodeKind::ColourRamp(_)))
        .expect("a colour ramp");
    assert_eq!(ramp.label(), "Colour Ramp");
    assert_eq!(ramp.outputs(), &[PinKind::Colour, PinKind::Gradient]);
    let map = catalogue
        .iter()
        .find(|kind| matches!(kind, NodeKind::GradientMap(_)))
        .expect("a gradient map");
    assert_eq!(map.inputs(), &[PinKind::Colour]);
    let adjust = catalogue
        .iter()
        .find(|kind| matches!(kind, NodeKind::ColourAdjust(_)))
        .expect("an adjust");
    assert_eq!(adjust.outputs(), &[PinKind::Colour]);
}

#[test]
fn the_colour_nodes_save_and_load() {
    let document = graph_preset("colour_fade").expect("the preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    assert_eq!(back.graph.nodes().len(), document.graph.nodes().len());
    let ramp = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::ColourRamp(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the ramp is saved");
    assert_eq!(ramp.stops.len(), 2);
    assert_eq!(ramp.channel, RampChannel::Age);
}

#[test]
fn the_colour_preset_wires_a_ramp_into_the_render() {
    let document = graph_preset("colour_fade").expect("the preset");
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .expect("a render node")
        .id;
    let link = document
        .graph
        .links()
        .iter()
        .find(|link| link.to.node == render && link.to.pin.kind == PinKind::Colour)
        .expect("the ramp is wired into the render");
    let from = document.graph.node(link.from.node).expect("the ramp node");
    match &from.kind {
        NodeKind::ColourRamp(params) => {
            assert_eq!(params.channel, RampChannel::Age);
            assert_eq!(params.stops.len(), 2);
        }
        other => panic!("unexpected source {:?}", other.label()),
    }
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
}

#[test]
fn an_old_scene_without_colour_nodes_still_loads() {
    let document = graph_preset("pulse_rate").expect("an older preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    assert!(
        !back
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::ColourRamp(_)))
    );
}

#[test]
fn a_gradient_map_keeps_its_own_defaults() {
    let map = GradientMapParams::default();
    assert!(map.strength > 0.0);
    assert!(!map.invert);
    let text = serde_json::to_string(&map).expect("save");
    let back: GradientMapParams = serde_json::from_str(&text).expect("load");
    assert_eq!(map, back);
    // A file from before the field existed keeps the default.
    let short: GradientMapParams = serde_json::from_str("{}").expect("load");
    assert_eq!(short, GradientMapParams::default());
}
