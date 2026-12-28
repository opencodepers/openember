//! The processing nodes between the solver and the render.
//!
//! The chain runs from the Simulation node through the processing nodes and
//! ends at the Render node's Volume input, so the order on the canvas is the
//! order the volume goes through them.

use openember_graph::{
    BlurParams, Direction, Graph, NodeKind, PinKind, RemapParams, TransformParams,
    VolumeBlurParams, VolumeRemapParams, VolumeTransformParams,
};

#[cfg(test)]
use openember_graph::{Pin, PinRef};
use openember_render::LookSettings;

/// One step of the processing chain, in the order it runs.
#[derive(Clone, Debug, PartialEq)]
pub enum VolumeOp {
    /// A soft blur over the density and the temperature.
    Blur(BlurParams),
    /// A stretch of the density between two levels.
    Remap(RemapParams),
    /// A move, a turn and a scale of the whole volume.
    Transform(TransformParams),
    /// EmberGen-style split Volume Processing: full Post Process set.
    VolumeBlur(VolumeBlurParams),
    /// EmberGen-style split Volume Processing: full Post Modulation set.
    VolumeRemap(VolumeRemapParams),
    /// EmberGen-style split Volume Processing: Slicing Mask and Transform.
    VolumeTransform(VolumeTransformParams),
}

/// The processing chain wired into the render, in running order.
pub fn ops(graph: &Graph) -> Vec<VolumeOp> {
    let Some(render) = graph.nodes().iter().find_map(|node| match &node.kind {
        NodeKind::Render(_) => Some(node.id),
        _ => None,
    }) else {
        return Vec::new();
    };
    // Start at what feeds the render, then walk back to the solver.
    let mut tail = None;
    for link in graph.links() {
        if link.to.node == render
            && link.to.pin.direction == Direction::Input
            && matches!(link.to.pin.kind, PinKind::Simulation | PinKind::Volume)
        {
            tail = Some(link.from.node);
        }
    }
    let mut chain = Vec::new();
    let mut current = tail;
    while let Some(id) = current {
        let Some(node) = graph.node(id) else {
            break;
        };
        match &node.kind {
            NodeKind::Blur(params) => chain.push(VolumeOp::Blur(params.clone())),
            NodeKind::Remap(params) => chain.push(VolumeOp::Remap(params.clone())),
            NodeKind::Transform(params) => chain.push(VolumeOp::Transform(params.clone())),
            NodeKind::VolumeBlur(params) => chain.push(VolumeOp::VolumeBlur(params.clone())),
            NodeKind::VolumeRemap(params) => chain.push(VolumeOp::VolumeRemap(params.clone())),
            NodeKind::VolumeTransform(params) => {
                chain.push(VolumeOp::VolumeTransform(params.clone()))
            }
            // A blend folds its second volume in the renderer, so the chain
            // passes through it to reach the processing nodes upstream.
            NodeKind::Blend(_) | NodeKind::VolumeBlend(_) => {}
            _ => break,
        }
        current = graph
            .links()
            .iter()
            .find(|link| {
                link.to.node == id
                    && link.to.pin.direction == Direction::Input
                    && matches!(link.to.pin.kind, PinKind::Simulation | PinKind::Volume)
            })
            .map(|link| link.from.node);
    }
    // The walk went from the render back to the solver, so the run order is the
    // other way round.
    chain.reverse();
    chain
}

/// Writes the chain into `look`. True when a processing node changed the look.
pub fn apply(graph: &Graph, look: &mut LookSettings) -> bool {
    let chain = ops(graph);
    if chain.is_empty() {
        return false;
    }
    for op in chain {
        match op {
            VolumeOp::Blur(params) => {
                look.blur_on = u32::from(params.is_on());
                look.blur_radius = params.radius.max(0.0);
                look.blur_passes = params.passes_or_default();
            }
            VolumeOp::Remap(params) => {
                look.remap_on = 1;
                look.remap_low = params.low;
                look.remap_high = params.high;
                look.remap_curve = params.curve.max(0.05);
                look.remap_clamp = u32::from(params.clamp);
            }
            VolumeOp::Transform(params) => {
                look.xform_on = u32::from(params.is_on());
                look.xform_position = params.position;
                look.xform_rotation = params.rotation.map(f32::to_radians);
                look.xform_scale = params.safe_scale();
            }
            VolumeOp::VolumeBlur(params) => {
                let vp = &mut look.volume_processing;
                vp.blur_mode = if params.is_on() {
                    params.post_process.code()
                } else {
                    0
                };
                vp.motion_blur = params.motion_blur_intensity.max(0.0);
                vp.styles = [
                    params.smoke_style.code(),
                    params.temperature_style.code(),
                    params.fuel_style.code(),
                    params.flames_style.code(),
                ];
                vp.sharpen = params.sharpen;
                vp.dilate = params.dilate;
                vp.dilate_softness = params.dilate_softness.max(0.0);
            }
            VolumeOp::VolumeRemap(params) => {
                let vp = &mut look.volume_processing;
                vp.mod_active = u32::from(params.is_on());
                vp.mod_source = params.source.code();
                vp.mod_target = params.target.code();
                vp.mod_operator = params.operator.code();
                vp.mod_interp = params.interpolation.code();
                vp.mod_source_range = params.source_range;
                vp.mod_target_range = params.target_range;
                vp.mod_curve = params.remapping_curve;
                vp.mod_masking = params.masking_source.code();
                vp.mod_masking_range = params.masking_range;
                vp.noise_seed = params.noise_seed;
                vp.noise_scale = params.noise_scale;
                vp.noise_position = params.noise_position;
                vp.noise_speed = params.noise_speed;
                vp.noise_octaves = params.noise_octaves;
                vp.noise_lacunarity = params.noise_lacunarity;
                vp.noise_gain = params.noise_gain;
                vp.constant = params.constant_amplitude;
            }
            VolumeOp::VolumeTransform(params) => {
                look.xform_on = u32::from(params.on && params.moves());
                look.xform_position = params.position;
                look.xform_rotation = params.rotation.map(f32::to_radians);
                look.xform_scale = params.safe_scale();
                let vp = &mut look.volume_processing;
                vp.slice_on = u32::from(params.on && params.slice_on);
                vp.slice_offset = params.slice_offset;
                vp.slice_width = params.slice_width;
                vp.slice_ramp = params.slice_ramp;
                vp.slice_axis = params.slice_axis.code();
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{RenderParams, SimulationParams};

    fn chain_graph() -> (Graph, openember_graph::NodeId, openember_graph::NodeId) {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("a simulation");
        let render = graph
            .add_node(NodeKind::Render(RenderParams::default()))
            .expect("a render");
        (graph, simulation, render)
    }

    #[test]
    fn an_empty_chain_leaves_the_look_alone() {
        let (graph, _simulation, _render) = chain_graph();
        let mut look = LookSettings::fire();
        let before = look.pack();
        assert!(!apply(&graph, &mut look));
        assert_eq!(look.pack(), before);
    }

    #[test]
    fn the_chain_runs_in_the_order_it_is_wired() {
        let (mut graph, simulation, render) = chain_graph();
        let blur = graph
            .add_node(NodeKind::Blur(BlurParams {
                radius: 1.5,
                passes: 3,
            }))
            .expect("a blur");
        let remap = graph
            .add_node(NodeKind::Remap(RemapParams {
                low: 0.1,
                high: 2.0,
                curve: 1.5,
                clamp: false,
            }))
            .expect("a remap");
        let transform = graph
            .add_node(NodeKind::Transform(TransformParams {
                position: [0.1, -0.2, 0.3],
                rotation: [0.0, 90.0, 0.0],
                scale: [0.5, 2.0, 0.5],
            }))
            .expect("a transform");
        // Simulation -> Blur -> Remap -> Transform -> Render.
        let mut wire = |from, kind: PinKind, to| {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(kind)),
                    PinRef::new(to, Pin::input(kind)),
                )
                .expect("a valid link");
        };
        wire(simulation, PinKind::Simulation, blur);
        wire(blur, PinKind::Volume, remap);
        wire(remap, PinKind::Volume, transform);
        wire(transform, PinKind::Volume, render);
        let chain = ops(&graph);
        assert_eq!(chain.len(), 3, "{chain:?}");
        assert!(matches!(chain[0], VolumeOp::Blur(_)));
        assert!(matches!(chain[1], VolumeOp::Remap(_)));
        assert!(matches!(chain[2], VolumeOp::Transform(_)));
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        assert_eq!(look.blur_on, 1);
        assert_eq!(look.blur_passes, 3);
        assert_eq!(look.remap_on, 1);
        assert_eq!(look.remap_clamp, 0, "the clamp switch is off");
        assert_eq!(look.xform_on, 1);
        assert!((look.xform_rotation[1] - std::f32::consts::FRAC_PI_2).abs() < 1.0e-5);
        assert!((look.xform_scale[1] - 2.0).abs() < 1.0e-6);
    }

    #[test]
    fn split_processing_nodes_drive_the_volume_look() {
        use openember_graph::{
            ChannelStyle, CurveInterp, ModOperator, ModSource, ModTarget, PostProcessMode,
            SliceAxis, VolumeBlurParams, VolumeRemapParams, VolumeTransformParams,
        };
        let (mut graph, simulation, render) = chain_graph();
        let blur = graph
            .add_node(NodeKind::VolumeBlur(VolumeBlurParams {
                post_process: PostProcessMode::Sharpen,
                motion_blur_intensity: 0.8,
                smoke_style: ChannelStyle::Gaussian,
                temperature_style: ChannelStyle::Box,
                fuel_style: ChannelStyle::None,
                flames_style: ChannelStyle::Gaussian,
                sharpen: [0.5, 0.25, 0.1, 0.2, 0.3],
                dilate: [0.1, 0.2, 0.3, 0.4, 0.5],
                dilate_softness: 0.2,
                ..VolumeBlurParams::default()
            }))
            .expect("a split blur");
        let remap = graph
            .add_node(NodeKind::VolumeRemap(VolumeRemapParams {
                active: true,
                source: ModSource::Noise,
                noise_seed: 7,
                noise_scale: 2.0,
                noise_position: [0.1, 0.2, 0.3],
                noise_speed: 0.4,
                noise_octaves: 4,
                noise_lacunarity: 2.5,
                noise_gain: 0.6,
                constant_amplitude: 0.9,
                target: ModTarget::All,
                operator: ModOperator::AddSub,
                source_range: [0.0, 2.0],
                target_range: [0.1, 1.5],
                interpolation: CurveInterp::Smooth,
                remapping_curve: [0.0, 0.2, 0.8, 1.0],
                masking_source: ModSource::Height,
                masking_range: [0.1, 0.9],
                ..VolumeRemapParams::default()
            }))
            .expect("a split remap");
        let transform = graph
            .add_node(NodeKind::VolumeTransform(VolumeTransformParams {
                position: [0.1, 0.0, 0.0],
                rotation: [0.0, 45.0, 0.0],
                scale: [0.5, 1.0, 2.0],
                slice_on: true,
                slice_offset: 0.2,
                slice_width: 0.3,
                slice_ramp: 1.5,
                slice_axis: SliceAxis::Z,
                ..VolumeTransformParams::default()
            }))
            .expect("a split transform");
        let mut wire = |from, kind: PinKind, to| {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(kind)),
                    PinRef::new(to, Pin::input(kind)),
                )
                .expect("a valid link");
        };
        wire(simulation, PinKind::Simulation, blur);
        wire(blur, PinKind::Volume, remap);
        wire(remap, PinKind::Volume, transform);
        wire(transform, PinKind::Volume, render);
        let chain = ops(&graph);
        assert_eq!(chain.len(), 3, "{chain:?}");
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        let vp = look.volume_processing;
        assert_eq!(vp.blur_mode, PostProcessMode::Sharpen.code());
        assert_eq!(vp.motion_blur, 0.8);
        assert_eq!(vp.styles, [2, 1, 0, 2]);
        assert_eq!(vp.sharpen, [0.5, 0.25, 0.1, 0.2, 0.3]);
        assert_eq!(vp.dilate, [0.1, 0.2, 0.3, 0.4, 0.5]);
        assert_eq!(vp.dilate_softness, 0.2);
        assert_eq!(vp.mod_active, 1);
        assert_eq!(vp.mod_source, ModSource::Noise.code());
        assert_eq!(vp.mod_target, ModTarget::All.code());
        assert_eq!(vp.mod_operator, ModOperator::AddSub.code());
        assert_eq!(vp.mod_interp, CurveInterp::Smooth.code());
        assert_eq!(vp.mod_curve, [0.0, 0.2, 0.8, 1.0]);
        assert_eq!(vp.mod_masking, ModSource::Height.code());
        assert_eq!(vp.noise_seed, 7);
        assert_eq!(vp.noise_octaves, 4);
        assert_eq!(vp.constant, 0.9);
        assert_eq!(look.xform_on, 1);
        assert_eq!(look.xform_scale, [0.5, 1.0, 2.0]);
        assert_eq!(vp.slice_on, 1);
        assert_eq!(vp.slice_offset, 0.2);
        assert_eq!(vp.slice_axis, SliceAxis::Z.code());
        assert!(vp.is_active());
        // The old merged fields stay neutral.
        assert_eq!(look.blur_on, 0);
        assert_eq!(look.remap_on, 0);
    }

    #[test]
    fn the_split_blend_node_does_not_break_the_chain() {
        let (mut graph, simulation, render) = chain_graph();
        let blur = graph
            .add_node(NodeKind::VolumeBlur(openember_graph::VolumeBlurParams {
                post_process: openember_graph::PostProcessMode::MotionBlur,
                ..Default::default()
            }))
            .expect("a split blur");
        let blend = graph
            .add_node(NodeKind::VolumeBlend(openember_graph::VolumeBlendParams {
                mode: openember_graph::VolumeBlend::Multiply,
                factor: 0.7,
                blend_smoke: true,
                blend_temperature: false,
                blend_age: false,
                ..Default::default()
            }))
            .expect("a split blend");
        let second = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("a second solver");
        let mut wire = |from, kind: PinKind, to| {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(kind)),
                    PinRef::new(to, Pin::input(kind)),
                )
                .expect("a valid link");
        };
        wire(simulation, PinKind::Simulation, blur);
        wire(blur, PinKind::Volume, blend);
        wire(second, PinKind::Simulation, blend);
        wire(blend, PinKind::Volume, render);
        let chain = ops(&graph);
        assert_eq!(chain.len(), 1, "the chain passes through the split blend");
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        assert_eq!(look.volume_processing.blur_mode, 1);
        let settings = crate::blend_map::settings(&graph).expect("a blend");
        assert!(settings.on);
        assert_eq!(settings.factor, 0.7);
        assert!(settings.smoke);
        assert!(!settings.temperature);
        assert!(!settings.age);
    }
}
