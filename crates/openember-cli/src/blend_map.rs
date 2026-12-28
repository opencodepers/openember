//! What the Blend node asks the renderer to do.
//!
//! A Blend node is only ready when both of its inputs are wired: the volume
//! chain on the Volume pin and the second solver on the Simulation pin. Until
//! then the renderer keeps the plain smoke.

use openember_graph::{Graph, NodeKind, Pin, PinKind};
use openember_render::{BlendMode, BlendSettings};

/// The factor `OPENEMBER_BLEND` asks for, for a headless capture.
pub fn factor_from_env() -> Option<f32> {
    std::env::var("OPENEMBER_BLEND")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .map(|value| value.clamp(0.0, 1.0))
}

/// The blend settings for the wired Blend node, if there is one.
pub fn settings(graph: &Graph) -> Option<BlendSettings> {
    let node = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Blend(_) | NodeKind::VolumeBlend(_)))?;
    let (on, mode, factor, smoke, temperature, age) = match &node.kind {
        NodeKind::Blend(params) => (
            params.on,
            params.mode,
            params.factor_or_default(),
            true,
            true,
            true,
        ),
        NodeKind::VolumeBlend(params) => (
            params.is_on(),
            params.mode,
            params.factor_or_default(),
            params.blend_smoke,
            params.blend_temperature,
            params.blend_age,
        ),
        _ => return None,
    };
    let wired = |kind: PinKind| {
        !graph
            .links_into(openember_graph::PinRef {
                node: node.id,
                pin: Pin::input(kind),
            })
            .is_empty()
    };
    let ready = wired(PinKind::Volume) && wired(PinKind::Simulation);
    Some(BlendSettings {
        on: on && ready,
        mode: match mode {
            openember_graph::VolumeBlend::Mix => BlendMode::Mix,
            openember_graph::VolumeBlend::Add => BlendMode::Add,
            openember_graph::VolumeBlend::Max => BlendMode::Max,
            openember_graph::VolumeBlend::Multiply => BlendMode::Multiply,
        },
        factor: crate::blend_map::factor_from_env().unwrap_or(factor),
        smoke,
        temperature,
        age,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{BlendParams, Direction, PinRef};

    #[test]
    fn the_twin_plumes_preset_asks_for_a_blend() {
        let document =
            openember_graph::presets::graph_preset("twin_plumes").expect("the preset loads");
        let settings = settings(&document.graph).expect("a blend node");
        assert!(settings.on, "both inputs are wired");
    }

    #[test]
    fn no_blend_node_asks_for_nothing() {
        let graph = Graph::default();
        assert!(settings(&graph).is_none());
    }

    #[test]
    fn an_unwired_blend_stays_off() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Blend(BlendParams::default()))
            .expect("a blend");
        let settings = settings(&graph).expect("a blend node");
        assert!(!settings.on, "a blend with nothing wired does not run");
    }

    #[test]
    fn a_wired_blend_carries_its_mode_and_factor() {
        let mut graph = Graph::default();
        let solver = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a solver");
        let second = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a second solver");
        let blend = graph
            .add_node(NodeKind::Blend(BlendParams {
                on: true,
                mode: openember_graph::VolumeBlend::Multiply,
                factor: 0.75,
            }))
            .expect("a blend");
        let _ = Direction::Input;
        graph
            .add_link(
                PinRef {
                    node: solver,
                    pin: Pin::output(PinKind::Simulation),
                },
                PinRef {
                    node: blend,
                    pin: Pin::input(PinKind::Volume),
                },
            )
            .ok();
        graph
            .add_link(
                PinRef {
                    node: second,
                    pin: Pin::output(PinKind::Simulation),
                },
                PinRef {
                    node: blend,
                    pin: Pin::input(PinKind::Simulation),
                },
            )
            .expect("the second solver");
        let settings = settings(&graph).expect("a blend node");
        assert_eq!(settings.mode, BlendMode::Multiply);
        assert!((settings.factor - 0.75).abs() < 1.0e-6);
        assert!(settings.smoke && settings.temperature && settings.age);
    }

    #[test]
    fn the_split_blend_node_carries_its_channel_switches() {
        use openember_graph::VolumeBlendParams;
        let mut graph = Graph::default();
        let solver = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a solver");
        let second = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a second solver");
        let blur = graph
            .add_node(NodeKind::VolumeBlur(Default::default()))
            .expect("a volume chain");
        let blend = graph
            .add_node(NodeKind::VolumeBlend(VolumeBlendParams {
                on: true,
                mode: openember_graph::VolumeBlend::Add,
                factor: 0.4,
                blend_smoke: true,
                blend_temperature: false,
                blend_age: false,
            }))
            .expect("a split blend");
        graph
            .add_link(
                PinRef {
                    node: solver,
                    pin: Pin::output(PinKind::Simulation),
                },
                PinRef {
                    node: blur,
                    pin: Pin::input(PinKind::Simulation),
                },
            )
            .expect("solver feeds the volume chain");
        graph
            .add_link(
                PinRef {
                    node: blur,
                    pin: Pin::output(PinKind::Volume),
                },
                PinRef {
                    node: blend,
                    pin: Pin::input(PinKind::Volume),
                },
            )
            .expect("the chain feeds the volume pin");
        graph
            .add_link(
                PinRef {
                    node: second,
                    pin: Pin::output(PinKind::Simulation),
                },
                PinRef {
                    node: blend,
                    pin: Pin::input(PinKind::Simulation),
                },
            )
            .expect("the second solver");
        let settings = settings(&graph).expect("a split blend node");
        assert!(settings.on);
        assert_eq!(settings.mode, BlendMode::Add);
        assert!((settings.factor - 0.4).abs() < 1.0e-6);
        assert!(settings.smoke);
        assert!(!settings.temperature);
        assert!(!settings.age);
    }
}
