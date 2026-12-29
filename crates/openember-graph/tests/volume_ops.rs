//! The volume processing nodes: the catalogue, the maths and the preset.

use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{BlurParams, Document, NodeKind, PinKind, RemapParams, TransformParams};

#[test]
fn the_three_nodes_are_in_the_catalogue_with_a_volume_pin() {
    for label in ["Blur", "Remap", "Transform"] {
        let node = NodeKind::catalogue()
            .into_iter()
            .find(|kind| kind.label() == label)
            .unwrap_or_else(|| panic!("{label} is in the catalogue"));
        assert_eq!(
            node.outputs(),
            &[PinKind::Volume],
            "{label} writes a volume"
        );
        let inputs = node.inputs();
        assert!(
            inputs.contains(&PinKind::Simulation) || inputs.contains(&PinKind::Volume),
            "{label} takes a solved volume"
        );
    }
}

#[test]
fn the_defaults_change_nothing_until_they_are_set() {
    let blur = BlurParams::default();
    assert!(blur.radius > 0.0);
    assert!((1..=3).contains(&blur.passes));
    assert!(blur.is_on());
    assert!(blur.summary().contains("passes"));

    let remap = RemapParams::default();
    assert!(remap.clamp);
    assert!(remap.summary().contains("clamped"));

    let transform = TransformParams::default();
    assert!(
        !transform.is_on(),
        "a fresh transform leaves the volume alone"
    );
    assert_eq!(transform.safe_scale(), [1.0, 1.0, 1.0]);
    assert!(transform.summary().contains("scale"));
}

#[test]
fn the_remap_cuts_the_thin_end() {
    let remap = RemapParams {
        low: 0.1,
        high: 0.5,
        curve: 1.0,
        clamp: true,
    };
    assert_eq!(remap.sample(0.02), 0.0, "thin haze goes away");
    assert_eq!(remap.sample(0.1), 0.0, "the low level is the floor");
    assert!((remap.sample(0.3) - 0.5).abs() < 1.0e-5, "half way up");
    assert_eq!(remap.sample(0.5), 1.0, "the high level stays");
    assert_eq!(remap.sample(0.9), 1.0, "a clamp stops the top");
    let open = RemapParams {
        clamp: false,
        ..remap
    };
    assert!(
        open.sample(0.9) > 1.0,
        "an open remap lets the dense end grow"
    );
}

#[test]
fn the_curve_and_the_passes_are_held_to_a_usable_range() {
    let sharp = RemapParams {
        curve: 2.0,
        ..RemapParams::default()
    };
    let straight = RemapParams::default();
    assert!(
        sharp.sample(0.6) < straight.sample(0.6),
        "a curve cuts more"
    );
    let blur = BlurParams {
        passes: 9,
        ..BlurParams::default()
    };
    assert_eq!(blur.passes_or_default(), 3);
}

#[test]
fn a_scale_of_zero_is_held_off_zero() {
    let transform = TransformParams {
        scale: [0.0, -0.0, 2.0],
        ..TransformParams::default()
    };
    let scale = transform.safe_scale();
    assert!(scale[0].abs() > 0.0);
    assert!(scale[1].abs() > 0.0);
    assert_eq!(scale[2], 2.0);
}

#[test]
fn the_preset_runs_the_blur_then_the_remap() {
    let document = graph_preset("thin_haze").expect("the preset");
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .expect("a render node")
        .id;
    // Walk back from the render to the solver.
    let mut order = Vec::new();
    let mut current = Some(
        document
            .graph
            .links()
            .iter()
            .find(|link| link.to.node == render && link.to.pin.kind == PinKind::Volume)
            .map(|link| link.from.node)
            .expect("the render takes a processed volume"),
    );
    while let Some(id) = current {
        let Some(node) = document.graph.node(id) else {
            break;
        };
        order.push(node.kind.label());
        current = document
            .graph
            .links()
            .iter()
            .find(|link| {
                link.to.node == id
                    && matches!(link.to.pin.kind, PinKind::Volume | PinKind::Simulation)
            })
            .map(|link| link.from.node);
    }
    assert_eq!(order, ["Remap", "Blur", "Simulation"], "back to front");
    assert_eq!(GRAPH_PRESET_NAMES.len(), 68);
}

#[test]
fn the_processing_nodes_save_and_load() {
    let document = graph_preset("thin_haze").expect("the preset");
    let text = serde_json::to_string(&document).expect("save");
    let back: Document = serde_json::from_str(&text).expect("load");
    let blur = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Blur(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the blur is saved");
    assert!(blur.radius >= 1.0);
    let remap = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Remap(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the remap is saved");
    assert!(remap.low > 0.0);
    assert!(remap.clamp);
}

#[test]
fn an_old_scene_has_no_processing_nodes() {
    let document = graph_preset("pulse_rate").expect("an older preset");
    assert!(!document.graph.nodes().iter().any(|node| matches!(
        node.kind,
        NodeKind::Blur(_) | NodeKind::Remap(_) | NodeKind::Transform(_)
    )));
}
