//! Turns the colour nodes wired into the Render node into the renderer's look.

use openember_graph::{Direction, Graph, NodeId, NodeKind, PinKind, RampChannel};
use openember_render::LookSettings;

/// Colour nodes wired up the render's Colour input, nearest first.
pub fn chain(graph: &Graph, render: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut current = render;
    // A wire can only join one output to one input, but a document can still be
    // edited into a loop, so the walk stops after a few steps.
    for _ in 0..8 {
        let Some(next) = graph
            .links()
            .iter()
            .find(|link| {
                link.to.node == current
                    && link.to.pin.kind == PinKind::Colour
                    && link.to.pin.direction == Direction::Input
            })
            .map(|link| link.from.node)
        else {
            break;
        };
        if out.contains(&next) {
            break;
        }
        out.push(next);
        current = next;
    }
    out
}

/// The same as [`apply`], for the one Render node in a graph. True when a
/// colour node changed the look.
pub fn apply_document(graph: &Graph, look: &mut LookSettings) -> bool {
    let Some(render) = graph.nodes().iter().find_map(|node| match &node.kind {
        NodeKind::Render(_) => Some(node.id),
        _ => None,
    }) else {
        return false;
    };
    apply(graph, render, look)
}

/// The ramp wired into `render`, if there is one.
#[cfg(test)]
pub fn ramp_of(graph: &Graph, render: NodeId) -> Option<openember_graph::ColourRampParams> {
    chain(graph, render).into_iter().find_map(|id| {
        let node = graph.node(id)?;
        match &node.kind {
            NodeKind::ColourRamp(params) => Some(params.clone()),
            _ => None,
        }
    })
}

/// Writes the wired ramp, map and adjustment into `look`. True when a colour
/// node changed it.
pub fn apply(graph: &Graph, render: NodeId, look: &mut LookSettings) -> bool {
    let mut changed = false;
    let mut ramp_temperature = false;
    // Far end first, so the ramp is written before the nodes that change it.
    for id in chain(graph, render).into_iter().rev() {
        let Some(node) = graph.node(id) else {
            continue;
        };
        match &node.kind {
            NodeKind::ColourRamp(params) => {
                // Explicit zero (or negative) strength turns the ramp off and
                // leaves the prior look unchanged, including the blackbody
                // fallback.
                if params.strength <= 0.0 {
                    continue;
                }
                look.ramp = pack_ramp(params);
                look.ramp_blackbody = 0;
                let age_field = params.age_field || std::env::var("OPENEMBER_AGE").is_ok();
                ramp_temperature = params.channel == RampChannel::Temperature;
                look.ramp_source = if age_field && params.channel == RampChannel::Age {
                    4
                } else {
                    params.source_code()
                };
                // Only temperature packs kelvin control points (300..920);
                // every other source, including smoke age source 4, uses the
                // 0..1000 axis.
                look.ramp_scale = if ramp_temperature { 1.0 } else { 1000.0 };
                changed = true;
            }
            NodeKind::GradientMap(params) => {
                let gain = params.strength.max(0.0);
                for point in look.ramp.iter_mut() {
                    point[1] *= gain;
                    point[2] *= gain;
                    point[3] *= gain;
                }
                if params.invert {
                    let span = if ramp_temperature { 1220.0 } else { 1000.0 };
                    for point in look.ramp.iter_mut() {
                        point[0] = span - point[0];
                    }
                    look.ramp.reverse();
                }
                changed = true;
            }
            NodeKind::ColourAdjust(params) => {
                for point in look.ramp.iter_mut() {
                    let colour = params.apply([point[1], point[2], point[3]]);
                    point[1..4].copy_from_slice(&colour);
                }
                look.background_top = params.apply(look.background_top);
                look.background_bottom = params.apply(look.background_bottom);
                changed = true;
            }
            NodeKind::Colour(params) => {
                if params.enabled {
                    look.shade_colour = params.color;
                    look.shade_colour_on = 1;
                } else {
                    look.shade_colour_on = 0;
                }
                changed = true;
            }
            NodeKind::ColourSelector(params) => {
                if params.enabled {
                    let stops = gradient_of(graph, id);
                    look.shade_colour = params.sample_with(stops.as_deref());
                    look.shade_colour_on = 1;
                } else {
                    look.shade_colour_on = 0;
                }
                changed = true;
            }
            _ => {}
        }
    }
    changed
}

/// The Color Ramp wired into a selector's Gradient input, if any.
fn gradient_of(graph: &Graph, selector: NodeId) -> Option<Vec<openember_graph::RampStop>> {
    let link = graph.links().iter().find(|link| {
        link.to.node == selector
            && link.to.pin.kind == PinKind::Gradient
            && link.to.pin.direction == Direction::Input
    })?;
    let node = graph.node(link.from.node)?;
    match &node.kind {
        NodeKind::ColourRamp(params) => Some(params.stops.clone()),
        _ => None,
    }
}

/// Four control points in the renderer's ramp block, `[position, r, g, b]`.
///
/// A temperature ramp keeps its kelvin positions, because the shader reads that
/// channel as kelvin. Every other channel is a 0 to 1 value, scaled to 1000.
fn pack_ramp(params: &openember_graph::ColourRampParams) -> [[f32; 4]; 4] {
    let mut out = params.packed();
    for point in out.iter_mut() {
        // A temperature ramp is read in kelvin; every other channel is a 0 to 1
        // value that the shader scales by 1000.
        point[0] = if params.channel == RampChannel::Temperature {
            300.0 + point[0] * 620.0
        } else {
            point[0] * 1000.0
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{
        ColourAdjustParams, ColourRampParams, ColourSelectorParams, GradientMapParams, Graph, Pin,
        PinRef, RampStop,
    };

    fn scene() -> (Graph, NodeId, NodeId) {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a simulation");
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .expect("a render");
        let _ = sim;
        (graph, render, render)
    }

    fn ramp() -> NodeKind {
        NodeKind::ColourRamp(ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [0.0, 0.0, 1.0]),
                RampStop::new(1.0, [1.0, 0.5, 0.0]),
            ],
            ..ColourRampParams::default()
        })
    }

    #[test]
    fn a_color_node_sets_the_shading_colour() {
        let (mut graph, render, _) = scene();
        let colour = graph
            .add_node(NodeKind::Colour(openember_graph::ColourParams {
                color: [0.2, 0.6, 0.9],
                ..Default::default()
            }))
            .expect("a color node");
        graph
            .add_link(
                PinRef::new(colour, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 1);
        assert_eq!(look.shade_colour, [0.2, 0.6, 0.9]);
        assert_eq!(look.pack()[311], 1.0);
    }

    #[test]
    fn a_selector_position_changes_the_shading_colour() {
        let (mut graph, render, _) = scene();
        let selector = graph
            .add_node(NodeKind::ColourSelector(
                openember_graph::ColourSelectorParams {
                    position: 0.2,
                    ..Default::default()
                },
            ))
            .expect("a selector");
        graph
            .add_link(
                PinRef::new(selector, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        apply(&graph, render, &mut look);
        let low = look.shade_colour;
        assert_eq!(look.shade_colour_on, 1);
        if let Some(node) = graph.node_mut(selector) {
            node.kind = NodeKind::ColourSelector(openember_graph::ColourSelectorParams {
                position: 0.85,
                enabled: true,
            });
        }
        apply(&graph, render, &mut look);
        assert_ne!(look.shade_colour, low);
        assert!(look.shade_colour[1] > low[1], "later on the ramp is hotter");
    }

    #[test]
    fn a_wired_ramp_replaces_the_look_ramp() {
        let (mut graph, render, _) = scene();
        let ramp_node = graph.add_node(ramp()).expect("a ramp");
        graph
            .add_link(
                PinRef::new(ramp_node, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.ramp_source, 2, "age is the default channel");
        assert!((look.ramp[0][1] - 0.0).abs() < 1.0e-6);
        assert!((look.ramp[3][3] - 0.0).abs() < 1.0e-6);
        assert!(ramp_of(&graph, render).is_some());
    }

    #[test]
    fn a_temperature_ramp_keeps_its_kelvin_positions() {
        let (mut graph, render, _) = scene();
        let mut params = match ramp() {
            NodeKind::ColourRamp(params) => params,
            _ => unreachable!(),
        };
        params.channel = RampChannel::Temperature;
        let ramp_node = graph
            .add_node(NodeKind::ColourRamp(params))
            .expect("a ramp");
        graph
            .add_link(
                PinRef::new(ramp_node, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        apply(&graph, render, &mut look);
        assert_eq!(look.ramp_source, 0);
        assert!((look.ramp[0][0] - 300.0).abs() < 1.0e-3);
        assert!((look.ramp[3][0] - 920.0).abs() < 1.0e-3);
    }

    #[test]
    fn a_map_and_an_adjust_follow_the_ramp() {
        let (mut graph, render, _) = scene();
        let ramp_node = graph.add_node(ramp()).expect("a ramp");
        let adjust = graph
            .add_node(NodeKind::ColourAdjust(ColourAdjustParams {
                saturation: 0.0,
                ..ColourAdjustParams::default()
            }))
            .expect("an adjust");
        let map = graph
            .add_node(NodeKind::GradientMap(GradientMapParams {
                strength: 0.5,
                invert: false,
            }))
            .expect("a map");
        for (from, to) in [(ramp_node, adjust), (adjust, map), (map, render)] {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(PinKind::Colour)),
                    PinRef::new(to, Pin::input(PinKind::Colour)),
                )
                .expect("link");
        }
        assert_eq!(chain(&graph, render), vec![map, adjust, ramp_node]);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        // The end stop was orange, the map halves it, the adjust greys it out.
        assert!(look.ramp[3][1] > 0.0);
        assert!((look.ramp[3][1] - look.ramp[3][2]).abs() < 1.0e-5);
        assert!((look.ramp[3][1] - look.ramp[3][3]).abs() < 1.0e-5);
    }

    #[test]
    fn the_output_enabled_row_switches_colour_nodes_off_and_on() {
        let (mut graph, render, _) = scene();
        let color = graph
            .add_node(NodeKind::Colour(openember_graph::ColourParams {
                color: [0.2, 0.6, 0.9],
                ..Default::default()
            }))
            .expect("a color node");
        graph
            .add_link(
                PinRef::new(color, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 1);
        if let Some(node) = graph.node_mut(color)
            && let NodeKind::Colour(params) = &mut node.kind
        {
            params.enabled = false;
        }
        assert!(apply(&graph, render, &mut look));
        assert_eq!(
            look.shade_colour_on, 0,
            "disabled colour leaves the shading alone"
        );
        if let Some(node) = graph.node_mut(color)
            && let NodeKind::Colour(params) = &mut node.kind
        {
            params.enabled = true;
        }
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 1);

        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .expect("render");
        let selector = graph
            .add_node(NodeKind::ColourSelector(
                openember_graph::ColourSelectorParams {
                    position: 0.4,
                    enabled: false,
                },
            ))
            .expect("a selector");
        graph
            .add_link(
                PinRef::new(selector, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .expect("link");
        let mut look = LookSettings::fire();
        apply(&graph, render, &mut look);
        assert_eq!(
            look.shade_colour_on, 0,
            "disabled selector leaves the shading alone"
        );
    }

    #[test]
    fn v062_colour_fixtures_match_the_web_check() {
        fn triple(a: [f32; 3], b: [f32; 3]) -> bool {
            (0..3).all(|i| (a[i] - b[i]).abs() < 2.0e-4)
        }
        fn ramp_fixture() -> ColourRampParams {
            ColourRampParams {
                stops: vec![
                    RampStop::new(0.0, [0.0, 0.0, 1.0]),
                    RampStop::new(1.0, [0.8, 0.6, 0.4]),
                    RampStop::new(0.5, [1.0, 0.5, 0.0]),
                ],
                channel: RampChannel::Age,
                age_field: false,
                strength: 1.0,
            }
        }
        let ramp = ramp_fixture();
        assert!(triple(ramp.sample(0.25), [0.5, 0.25, 0.5]));
        assert!(triple(ramp.sample(0.75), [0.9, 0.55, 0.2]));
        assert!(triple(ramp.sample(-0.1), [0.0, 0.0, 1.0]));
        assert!(triple(ramp.sample(2.0), [0.8, 0.6, 0.4]));
        let packed = ramp.packed();
        assert!(triple(
            [packed[1][1], packed[1][2], packed[1][3]],
            [0.6666667, 0.33333334, 0.33333334]
        ));
        assert!(triple(
            [packed[2][1], packed[2][2], packed[2][3]],
            [0.93333334, 0.53333336, 0.13333334]
        ));
        assert_eq!(ramp.source_code(), 2);
        assert_eq!(
            ColourRampParams {
                age_field: true,
                ..ramp.clone()
            }
            .source_code(),
            4
        );
        assert_eq!(
            ColourRampParams {
                channel: RampChannel::Temperature,
                ..ramp.clone()
            }
            .source_code(),
            0
        );
        assert!(triple(
            ColourSelectorParams {
                position: 0.5,
                enabled: true
            }
            .sample(),
            [0.9142857, 0.3457143, 0.08]
        ));
        assert!(triple(
            ColourSelectorParams {
                position: 0.85,
                enabled: true
            }
            .sample(),
            [1.0, 0.79, 0.47]
        ));
        assert!(triple(
            ColourSelectorParams {
                position: 0.25,
                enabled: true
            }
            .sample_with(Some(&ramp.stops)),
            [0.5, 0.25, 0.5]
        ));
        let grey = ColourAdjustParams {
            saturation: 0.0,
            ..ColourAdjustParams::default()
        };
        assert!(triple(
            grey.apply([0.2, 0.6, 0.9]),
            [0.53662, 0.53662, 0.53662]
        ));
        let identity = ColourAdjustParams::default();
        assert!(identity.is_identity());
        assert!(triple(identity.apply([0.2, 0.6, 0.9]), [0.2, 0.6, 0.9]));
        let hue90 = ColourAdjustParams {
            hue: 90.0,
            ..ColourAdjustParams::default()
        };
        assert!(triple(hue90.apply([0.2, 0.6, 0.9]), [0.9, 0.3943, 0.8728]));
        let contrast0 = ColourAdjustParams {
            contrast: 0.0,
            ..ColourAdjustParams::default()
        };
        assert!(triple(contrast0.apply([0.2, 0.6, 0.9]), [0.5, 0.5, 0.5]));

        // Chain ramp -> adjust(grey) -> map(0.5) -> render, far end first.
        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let ramp_node = graph.add_node(NodeKind::ColourRamp(ramp.clone())).unwrap();
        let adjust = graph
            .add_node(NodeKind::ColourAdjust(ColourAdjustParams {
                saturation: 0.0,
                ..Default::default()
            }))
            .unwrap();
        let map = graph
            .add_node(NodeKind::GradientMap(GradientMapParams {
                strength: 0.5,
                invert: false,
            }))
            .unwrap();
        for (from, to) in [(ramp_node, adjust), (adjust, map), (map, render)] {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(PinKind::Colour)),
                    PinRef::new(to, Pin::input(PinKind::Colour)),
                )
                .unwrap();
        }
        assert_eq!(chain(&graph, render), vec![map, adjust, ramp_node]);
        let mut look = LookSettings::fire();
        look.ramp = [
            [0.0, 0.0, 0.0, 0.0],
            [1000.0, 0.0, 0.0, 0.0],
            [2000.0, 0.0, 0.0, 0.0],
            [3000.0, 0.0, 0.0, 0.0],
        ];
        look.ramp_blackbody = 1;
        look.ramp_source = 0;
        look.ramp_scale = 1.0;
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.ramp_blackbody, 0);
        assert_eq!(look.ramp_source, 2);
        assert!((look.ramp_scale - 1000.0).abs() < 1.0e-4);
        assert!(triple(
            [look.ramp[0][1], look.ramp[0][2], look.ramp[0][3]],
            [0.0361, 0.0361, 0.0361]
        ));
        assert!(triple(
            [look.ramp[3][1], look.ramp[3][2], look.ramp[3][3]],
            [0.31404, 0.31404, 0.31404]
        ));
        assert!((look.ramp[3][0] - 1000.0).abs() < 1.0e-3);

        // Map invert swaps the end positions.
        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let ramp_node = graph.add_node(NodeKind::ColourRamp(ramp.clone())).unwrap();
        let map = graph
            .add_node(NodeKind::GradientMap(GradientMapParams {
                strength: 1.0,
                invert: true,
            }))
            .unwrap();
        for (from, to) in [(ramp_node, map), (map, render)] {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(PinKind::Colour)),
                    PinRef::new(to, Pin::input(PinKind::Colour)),
                )
                .unwrap();
        }
        let mut look = LookSettings::fire();
        apply(&graph, render, &mut look);
        assert!(triple(
            [look.ramp[0][1], look.ramp[0][2], look.ramp[0][3]],
            [0.8, 0.6, 0.4]
        ));
        assert!((look.ramp[3][0] - 1000.0).abs() < 1.0e-3);
        assert!(triple(
            [look.ramp[3][1], look.ramp[3][2], look.ramp[3][3]],
            [0.0, 0.0, 1.0]
        ));

        // Flat colour on/off and selector wired to the ramp.
        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let color = graph
            .add_node(NodeKind::Colour(openember_graph::ColourParams {
                color: [0.2, 0.6, 0.9],
                enabled: true,
            }))
            .unwrap();
        graph
            .add_link(
                PinRef::new(color, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .unwrap();
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 1);
        assert!(triple(look.shade_colour, [0.2, 0.6, 0.9]));
        if let Some(node) = graph.node_mut(color)
            && let NodeKind::Colour(params) = &mut node.kind
        {
            params.enabled = false;
        }
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 0);

        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let ramp_node = graph.add_node(NodeKind::ColourRamp(ramp.clone())).unwrap();
        let selector = graph
            .add_node(NodeKind::ColourSelector(
                openember_graph::ColourSelectorParams {
                    position: 0.25,
                    enabled: true,
                },
            ))
            .unwrap();
        graph
            .add_link(
                PinRef::new(ramp_node, Pin::output(PinKind::Gradient)),
                PinRef::new(selector, Pin::input(PinKind::Gradient)),
            )
            .unwrap();
        graph
            .add_link(
                PinRef::new(selector, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .unwrap();
        assert_eq!(chain(&graph, render), vec![selector]);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.shade_colour_on, 1);
        assert!(triple(look.shade_colour, [0.5, 0.25, 0.5]));
    }

    #[test]
    fn v064_flame_ramp_fixtures_match_the_web_check() {
        fn triple(a: [f32; 3], b: [f32; 3]) -> bool {
            (0..3).all(|i| (a[i] - b[i]).abs() < 2.0e-4)
        }
        let mut ramp = ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [0.0, 0.0, 1.0]),
                RampStop::new(1.0, [0.8, 0.6, 0.4]),
                RampStop::new(0.5, [1.0, 0.5, 0.0]),
            ],
            channel: RampChannel::Age,
            age_field: false,
            strength: 1.0,
        };
        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let ramp_node = graph.add_node(NodeKind::ColourRamp(ramp.clone())).unwrap();
        graph
            .add_link(
                PinRef::new(ramp_node, Pin::output(PinKind::Colour)),
                PinRef::new(render, Pin::input(PinKind::Colour)),
            )
            .unwrap();
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.ramp_blackbody, 0);
        assert_eq!(look.ramp_source, 2);
        assert!((look.ramp_scale - 1000.0).abs() < 1.0e-4);
        assert!(triple(look.ramp_color(0.0), [0.0, 0.0, 1.0]));
        assert!(triple(look.ramp_color(250.0), [0.5, 0.25, 0.5]));
        assert!(triple(
            look.ramp_color(500.0),
            [0.8, 0.43333334, 0.23333333]
        ));
        assert!(triple(look.ramp_color(750.0), [0.9, 0.55, 0.2]));
        assert!(triple(look.ramp_color(1000.0), [0.8, 0.6, 0.4]));
        // Density/speed use place * scale, age height uses the same 0..1000 axis.
        assert!(triple(
            look.ramp_color(0.5 * look.ramp_scale),
            [0.8, 0.43333334, 0.23333333]
        ));
        assert!(triple(
            look.ramp_color(0.25 * look.ramp_scale),
            [0.5, 0.25, 0.5]
        ));

        // Temperature ramp keeps kelvin control points (300..920 for the fixture)
        // and a sample at temperature t reads 300 + t * 620.
        ramp.channel = RampChannel::Temperature;
        let mut temp_graph = Graph::default();
        let temp_render = temp_graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let temp_node = temp_graph.add_node(NodeKind::ColourRamp(ramp)).unwrap();
        temp_graph
            .add_link(
                PinRef::new(temp_node, Pin::output(PinKind::Colour)),
                PinRef::new(temp_render, Pin::input(PinKind::Colour)),
            )
            .unwrap();
        let mut temp_look = LookSettings::fire();
        assert!(apply(&temp_graph, temp_render, &mut temp_look));
        assert_eq!(temp_look.ramp_source, 0);
        assert!((temp_look.ramp_scale - 1.0).abs() < 1.0e-4);
        assert!((temp_look.ramp[0][0] - 300.0).abs() < 1.0e-3);
        assert!((temp_look.ramp[3][0] - 920.0).abs() < 1.0e-3);
        assert!(triple(temp_look.ramp_color(300.0), [0.0, 0.0, 1.0]));
        assert!(triple(
            temp_look.ramp_color(300.0 + 0.5 * 620.0),
            [0.8, 0.43333334, 0.23333333]
        ));
        assert!(triple(temp_look.ramp_color(920.0), [0.8, 0.6, 0.4]));
    }

    #[test]
    fn v064_review_colour_ramp_edges_match_the_web_check() {
        use openember_graph::GradientMapParams;
        fn triple(a: [f32; 3], b: [f32; 3]) -> bool {
            (0..3).all(|i| (a[i] - b[i]).abs() < 2.0e-4)
        }
        let wire = |graph: &mut Graph, from: NodeId, to: NodeId| {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(PinKind::Colour)),
                    PinRef::new(to, Pin::input(PinKind::Colour)),
                )
                .unwrap();
        };
        let rb = ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [1.0, 0.0, 0.0]),
                RampStop::new(1.0, [0.0, 0.0, 1.0]),
            ],
            channel: RampChannel::Age,
            age_field: true,
            strength: 1.0,
        };

        // age_field true uses source 4 on the 0..1000 height axis.
        let mut graph = Graph::default();
        let render = graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let ramp_node = graph.add_node(NodeKind::ColourRamp(rb.clone())).unwrap();
        wire(&mut graph, ramp_node, render);
        let mut look = LookSettings::fire();
        assert!(apply(&graph, render, &mut look));
        assert_eq!(look.ramp_source, 4);
        assert!((look.ramp_scale - 1000.0).abs() < 1.0e-4);
        assert!(triple(look.ramp_color(250.0), [0.75, 0.0, 0.25]));

        // Explicit zero strength leaves the preset look and blackbody alone.
        let mut zero = rb.clone();
        zero.strength = 0.0;
        let mut zero_graph = Graph::default();
        let zero_render = zero_graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let zero_node = zero_graph.add_node(NodeKind::ColourRamp(zero)).unwrap();
        wire(&mut zero_graph, zero_node, zero_render);
        let mut zero_look = LookSettings::fire();
        assert!(!apply(&zero_graph, zero_render, &mut zero_look));
        assert_eq!(zero_look.ramp_blackbody, 1);
        assert_eq!(zero_look.ramp, openember_render::blackbody_ramp());

        // Inverted temperature ramp reflects about 1220, not 1000.
        let mut temp = rb.clone();
        temp.channel = RampChannel::Temperature;
        temp.age_field = false;
        let mut inv_graph = Graph::default();
        let inv_render = inv_graph
            .add_node(NodeKind::Render(Default::default()))
            .unwrap();
        let inv_ramp = inv_graph.add_node(NodeKind::ColourRamp(temp)).unwrap();
        let inv_map = inv_graph
            .add_node(NodeKind::GradientMap(GradientMapParams {
                invert: true,
                ..GradientMapParams::default()
            }))
            .unwrap();
        wire(&mut inv_graph, inv_ramp, inv_map);
        wire(&mut inv_graph, inv_map, inv_render);
        let mut inv_look = LookSettings::fire();
        assert!(apply(&inv_graph, inv_render, &mut inv_look));
        assert!((inv_look.ramp[0][0] - 300.0).abs() < 1.0e-3);
        assert!((inv_look.ramp[3][0] - 920.0).abs() < 1.0e-3);
        assert!(triple(inv_look.ramp_color(300.0), [0.0, 0.0, 1.0]));
        assert!(triple(inv_look.ramp_color(920.0), [1.0, 0.0, 0.0]));
        assert!(triple(inv_look.ramp_color(610.0), [0.5, 0.0, 0.5]));
    }

    #[test]
    fn v076_colour_renderer_feed_fixtures_match_web_check() {
        fn triple(a: [f32; 3], b: [f32; 3]) -> bool {
            (0..3).all(|i| (a[i] - b[i]).abs() < 2.0e-4)
        }
        fn quad(a: [f32; 4], b: [f32; 4]) -> bool {
            (0..4).all(|i| (a[i] - b[i]).abs() < 2.0e-4)
        }
        fn wire(graph: &mut Graph, from: NodeId, to: NodeId, kind: PinKind) {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(kind)),
                    PinRef::new(to, Pin::input(kind)),
                )
                .unwrap();
        }
        let ramp = ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [0.0, 0.0, 1.0]),
                RampStop::new(1.0, [0.8, 0.6, 0.4]),
                RampStop::new(0.5, [1.0, 0.5, 0.0]),
            ],
            channel: RampChannel::Age,
            age_field: false,
            strength: 1.0,
        };
        // Colour Ramp: age, temperature and density cases.
        for (channel, source, scale, first_pos, last_pos) in [
            (RampChannel::Age, 2, 1000.0, 0.0, 1000.0),
            (RampChannel::Temperature, 0, 1.0, 300.0, 920.0),
            (RampChannel::Density, 1, 1000.0, 0.0, 1000.0),
        ] {
            let mut graph = Graph::default();
            let render = graph
                .add_node(NodeKind::Render(Default::default()))
                .unwrap();
            let node = graph
                .add_node(NodeKind::ColourRamp(ColourRampParams {
                    channel,
                    ..ramp.clone()
                }))
                .unwrap();
            wire(&mut graph, node, render, PinKind::Colour);
            let mut look = LookSettings::fire();
            assert!(apply(&graph, render, &mut look));
            assert_eq!(look.ramp_blackbody, 0);
            assert_eq!(look.ramp_source, source);
            assert!((look.ramp_scale - scale).abs() < 1.0e-4);
            assert!(quad(look.ramp[0], [first_pos, 0.0, 0.0, 1.0]));
            assert!(quad(
                look.ramp[1],
                [
                    first_pos + (last_pos - first_pos) / 3.0,
                    0.666_667,
                    0.333_333,
                    0.333333
                ]
            ));
            assert!(quad(
                look.ramp[2],
                [
                    first_pos + 2.0 * (last_pos - first_pos) / 3.0,
                    0.933_333,
                    0.533_333,
                    0.133333
                ]
            ));
            assert!(quad(look.ramp[3], [last_pos, 0.8, 0.6, 0.4]));
        }
        // Gradient Map: half strength, invert, inverted temperature.
        let map_cases = [
            (
                0.5f32,
                false,
                RampChannel::Age,
                [
                    [0.0, 0.0, 0.0, 0.5],
                    [333.333_33, 0.333_333, 0.166667, 0.166667],
                    [666.666_7, 0.466667, 0.266667, 0.066667],
                    [1000.0, 0.4, 0.3, 0.2],
                ],
            ),
            (
                1.0,
                true,
                RampChannel::Age,
                [
                    [0.0, 0.8, 0.6, 0.4],
                    [333.333_33, 0.933_333, 0.533_333, 0.133333],
                    [666.666_7, 0.666_667, 0.333_333, 0.333333],
                    [1000.0, 0.0, 0.0, 1.0],
                ],
            ),
            (
                1.0,
                true,
                RampChannel::Temperature,
                [
                    [300.0, 0.8, 0.6, 0.4],
                    [506.666_66, 0.933_333, 0.533_333, 0.133333],
                    [713.333_3, 0.666_667, 0.333_333, 0.333333],
                    [920.0, 0.0, 0.0, 1.0],
                ],
            ),
        ];
        for (strength, invert, channel, expected) in map_cases {
            let mut graph = Graph::default();
            let render = graph
                .add_node(NodeKind::Render(Default::default()))
                .unwrap();
            let ramp_node = graph
                .add_node(NodeKind::ColourRamp(ColourRampParams {
                    channel,
                    ..ramp.clone()
                }))
                .unwrap();
            let map = graph
                .add_node(NodeKind::GradientMap(GradientMapParams {
                    strength,
                    invert,
                }))
                .unwrap();
            wire(&mut graph, ramp_node, map, PinKind::Colour);
            wire(&mut graph, map, render, PinKind::Colour);
            let mut look = LookSettings::fire();
            assert!(apply(&graph, render, &mut look));
            for (got, want) in look.ramp.iter().zip(expected.iter()) {
                assert!(quad(*got, *want), "ramp {got:?} != {want:?}");
            }
        }
        // Colour Adjust: saturation 0, hue 90 and contrast 0 on the background.
        let adjust_cases = [
            (
                ColourAdjustParams {
                    saturation: 0.0,
                    ..Default::default()
                },
                [0.12651, 0.12651, 0.12651],
                [0.038957, 0.038957, 0.038957],
            ),
            (
                ColourAdjustParams {
                    hue: 90.0,
                    ..Default::default()
                },
                [0.17, 0.11088, 0.15298],
                [0.055, 0.033275, 0.0479],
            ),
            (
                ColourAdjustParams {
                    contrast: 0.0,
                    ..Default::default()
                },
                [0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
            ),
        ];
        for (params, top, bottom) in adjust_cases {
            let mut graph = Graph::default();
            let render = graph
                .add_node(NodeKind::Render(Default::default()))
                .unwrap();
            let node = graph.add_node(NodeKind::ColourAdjust(params)).unwrap();
            wire(&mut graph, node, render, PinKind::Colour);
            let mut look = LookSettings::fire();
            look.background_top = [0.1, 0.13, 0.17];
            look.background_bottom = [0.03, 0.04, 0.055];
            assert!(apply(&graph, render, &mut look));
            assert!(
                triple(look.background_top, top),
                "top {:?}",
                look.background_top
            );
            assert!(
                triple(look.background_bottom, bottom),
                "bottom {:?}",
                look.background_bottom
            );
        }
        // Color: two enabled colours and one disabled.
        for (color, enabled, want_on, shade) in [
            ([0.2f32, 0.6, 0.9], true, 1, [0.2, 0.6, 0.9]),
            ([0.2, 0.6, 0.9], false, 0, [0.88, 0.92, 0.96]),
            ([0.9, 0.1, 0.2], true, 1, [0.9, 0.1, 0.2]),
        ] {
            let mut graph = Graph::default();
            let render = graph
                .add_node(NodeKind::Render(Default::default()))
                .unwrap();
            let node = graph
                .add_node(NodeKind::Colour(openember_graph::ColourParams {
                    color,
                    enabled,
                }))
                .unwrap();
            wire(&mut graph, node, render, PinKind::Colour);
            let mut look = LookSettings::fire();
            look.shade_colour = [0.88, 0.92, 0.96];
            look.shade_colour_on = 0;
            assert!(apply(&graph, render, &mut look));
            assert_eq!(look.shade_colour_on, want_on);
            assert!(
                triple(look.shade_colour, shade),
                "shade {:?}",
                look.shade_colour
            );
        }
        // Color Selector: fixed .5, fixed .85 and wired ramp .25.
        for (position, wired, shade) in [
            (0.5f32, false, [0.914286, 0.345714, 0.08]),
            (0.85, false, [1.0, 0.79, 0.47]),
            (0.25, true, [0.5, 0.25, 0.5]),
        ] {
            let mut graph = Graph::default();
            let render = graph
                .add_node(NodeKind::Render(Default::default()))
                .unwrap();
            let selector = graph
                .add_node(NodeKind::ColourSelector(
                    openember_graph::ColourSelectorParams {
                        position,
                        enabled: true,
                    },
                ))
                .unwrap();
            if wired {
                let ramp_node = graph.add_node(NodeKind::ColourRamp(ramp.clone())).unwrap();
                wire(&mut graph, ramp_node, selector, PinKind::Gradient);
            }
            wire(&mut graph, selector, render, PinKind::Colour);
            let mut look = LookSettings::fire();
            look.shade_colour_on = 0;
            assert!(apply(&graph, render, &mut look));
            assert_eq!(look.shade_colour_on, 1);
            assert!(
                triple(look.shade_colour, shade),
                "shade {:?}",
                look.shade_colour
            );
        }
    }

    #[test]
    fn a_render_with_no_colour_wire_keeps_the_preset_ramp() {
        let (graph, render, _) = scene();
        let mut look = LookSettings::fire();
        assert!(!apply(&graph, render, &mut look));
        assert_eq!(look.ramp, openember_render::blackbody_ramp());
        assert_eq!(look.ramp_blackbody, 1);
    }
}
