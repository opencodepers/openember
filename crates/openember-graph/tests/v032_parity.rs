//! v0.32.0 parity: the four EmberGen-style split Volume Processing nodes and
//! the mesh mask velocity gate. The older merged nodes stay as they were.

use openember_graph::params::{
    ChannelMask, ChannelStyle, CurveInterp, ImportParams, MeshFlowParams, MeshImportParams,
    MeshShape, ModOperator, ModSource, ModTarget, PostProcessMode, SimulationParams, SliceAxis,
    VolumeBlend, VolumeBlendParams, VolumeBlurParams, VolumeRemapParams, VolumeTransformParams,
    curve_sample,
};
use openember_graph::{Document, Graph, NodeKind, PinKind};

#[test]
fn the_four_split_nodes_join_the_catalogue_beside_the_old_ones() {
    let catalogue = NodeKind::catalogue();
    for label in [
        "Volume Processing: Blur",
        "Volume Processing: Remap",
        "Volume Processing: Transform",
        "Volume Processing: Blend",
    ] {
        let node = catalogue
            .iter()
            .find(|kind| kind.label() == label)
            .unwrap_or_else(|| panic!("{label} is in the catalogue"));
        assert_eq!(
            node.outputs(),
            &[PinKind::Volume],
            "{label} writes a volume"
        );
        let inputs = node.inputs();
        assert!(
            inputs.contains(&PinKind::Volume) || inputs.contains(&PinKind::Simulation),
            "{label} takes a solved volume"
        );
    }
    for label in ["Blur", "Remap", "Transform", "Blend"] {
        assert!(
            catalogue.iter().any(|kind| kind.label() == label),
            "the old {label} node stays in the catalogue"
        );
    }
}

#[test]
fn the_old_merged_nodes_keep_their_defaults_and_maths() {
    let blur = openember_graph::BlurParams::default();
    assert_eq!((blur.radius, blur.passes), (2.0, 2));
    assert!(blur.is_on());
    let remap = openember_graph::RemapParams::default();
    assert_eq!((remap.low, remap.high, remap.curve), (0.02, 1.0, 1.0));
    assert!(remap.clamp);
    let transform = openember_graph::TransformParams::default();
    assert!(!transform.is_on());
    let blend = openember_graph::BlendParams::default();
    assert!(blend.on);
    assert_eq!(blend.mode, VolumeBlend::Mix);
    assert_eq!(blend.factor, 0.5);
}

#[test]
fn the_split_nodes_are_neutral_by_default() {
    let blur = VolumeBlurParams::default();
    assert_eq!(blur.post_process, PostProcessMode::None);
    assert!(!blur.is_on(), "a fresh split Blur changes nothing");
    let remap = VolumeRemapParams::default();
    assert!(!remap.active);
    assert!(!remap.is_on(), "a fresh split Remap changes nothing");
    let transform = VolumeTransformParams::default();
    assert!(
        !transform.is_on(),
        "a fresh split Transform changes nothing"
    );
    let blend = VolumeBlendParams::default();
    assert!(blend.on);
    assert!(blend.blend_smoke && blend.blend_temperature && blend.blend_age);
    for mode in PostProcessMode::ALL {
        assert!(!mode.label().is_empty());
        assert!(mode.code() < 4);
    }
    for style in ChannelStyle::ALL {
        assert!(!style.label().is_empty());
        assert!(style.code() < 3);
    }
    for source in ModSource::ALL {
        assert!(!source.label().is_empty());
        assert!(source.code() < 13);
    }
    for target in ModTarget::ALL {
        assert!(!target.label().is_empty());
        assert!(target.code() >= 1 && target.code() <= 5);
    }
    for operator in ModOperator::ALL {
        assert!(!operator.label().is_empty());
        assert!(operator.code() < 5);
    }
    for axis in SliceAxis::ALL {
        assert!(!axis.label().is_empty());
        assert!(axis.code() < 3);
    }
}

#[test]
fn the_full_post_process_rows_survive_a_save() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::VolumeBlur(VolumeBlurParams {
            on: true,
            post_process: PostProcessMode::Dilate,
            motion_blur_intensity: 1.25,
            smoke_style: ChannelStyle::Gaussian,
            temperature_style: ChannelStyle::Box,
            fuel_style: ChannelStyle::None,
            flames_style: ChannelStyle::Gaussian,
            sharpen: [0.1, 0.2, 0.3, 0.4, 0.5],
            dilate: [0.6, 0.7, 0.8, 0.9, 1.0],
            dilate_softness: 0.35,
        }))
        .expect("blur node");
    let text = Document::new("blur", graph).to_json().expect("json");
    let back = Document::parse_json(&text).expect("read back");
    let NodeKind::VolumeBlur(params) = &back.graph.node(id).expect("node").kind else {
        panic!("split Blur comes back");
    };
    assert_eq!(params.post_process, PostProcessMode::Dilate);
    assert_eq!(params.motion_blur_intensity, 1.25);
    assert_eq!(params.smoke_style, ChannelStyle::Gaussian);
    assert_eq!(params.temperature_style, ChannelStyle::Box);
    assert_eq!(params.fuel_style, ChannelStyle::None);
    assert_eq!(params.flames_style, ChannelStyle::Gaussian);
    assert_eq!(params.sharpen, [0.1, 0.2, 0.3, 0.4, 0.5]);
    assert_eq!(params.dilate, [0.6, 0.7, 0.8, 0.9, 1.0]);
    assert_eq!(params.dilate_softness, 0.35);
    assert!(params.is_on());
    assert!(params.summary().contains("dilate"));
}

#[test]
fn the_full_post_modulation_rows_survive_a_save() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::VolumeRemap(VolumeRemapParams {
            active: true,
            source: ModSource::Noise,
            noise_seed: 42,
            noise_scale: 2.5,
            noise_position: [0.1, -0.2, 0.3],
            noise_speed: 0.75,
            noise_octaves: 5,
            noise_lacunarity: 2.2,
            noise_gain: 0.6,
            constant_amplitude: 0.8,
            target: ModTarget::All,
            operator: ModOperator::AddSub,
            source_range: [-0.5, 1.5],
            target_range: [0.0, 2.0],
            interpolation: CurveInterp::Smooth,
            remapping_curve: [0.0, 0.2, 0.7, 1.0],
            masking_source: ModSource::Height,
            masking_range: [0.1, 0.9],
            ..VolumeRemapParams::default()
        }))
        .expect("remap node");
    let text = Document::new("remap", graph).to_json().expect("json");
    let back = Document::parse_json(&text).expect("read back");
    let NodeKind::VolumeRemap(params) = &back.graph.node(id).expect("node").kind else {
        panic!("split Remap comes back");
    };
    assert!(params.is_on());
    assert_eq!(params.source, ModSource::Noise);
    assert_eq!(params.noise_seed, 42);
    assert_eq!(params.noise_scale, 2.5);
    assert_eq!(params.noise_position, [0.1, -0.2, 0.3]);
    assert_eq!(params.noise_speed, 0.75);
    assert_eq!(params.noise_octaves, 5);
    assert_eq!(params.noise_lacunarity, 2.2);
    assert_eq!(params.noise_gain, 0.6);
    assert_eq!(params.constant_amplitude, 0.8);
    assert_eq!(params.target, ModTarget::All);
    assert_eq!(params.operator, ModOperator::AddSub);
    assert_eq!(params.source_range, [-0.5, 1.5]);
    assert_eq!(params.target_range, [0.0, 2.0]);
    assert_eq!(params.interpolation, CurveInterp::Smooth);
    assert_eq!(params.remapping_curve, [0.0, 0.2, 0.7, 1.0]);
    assert_eq!(params.masking_source, ModSource::Height);
    assert_eq!(params.masking_range, [0.1, 0.9]);
    assert!(params.summary().contains("Add Sub"));
    // The CPU remap matches the curve and the operator.
    let value = params.remap(1.0, 0.5, 0.5);
    assert!(value > 0.5, "Add Sub raises the target: {value}");
    assert_eq!(
        curve_sample([0.0, 1.0, 1.0, 1.0], CurveInterp::Constant, 0.2),
        0.0
    );
}

#[test]
fn the_full_transform_and_slicing_rows_survive_a_save() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::VolumeTransform(VolumeTransformParams {
            position: [0.2, -0.3, 0.4],
            rotation: [10.0, 20.0, 30.0],
            scale: [0.5, 2.0, 0.75],
            slice_on: true,
            slice_offset: 0.25,
            slice_width: 0.2,
            slice_ramp: 1.5,
            slice_axis: SliceAxis::Z,
            ..VolumeTransformParams::default()
        }))
        .expect("transform node");
    let text = Document::new("transform", graph).to_json().expect("json");
    let back = Document::parse_json(&text).expect("read back");
    let NodeKind::VolumeTransform(params) = &back.graph.node(id).expect("node").kind else {
        panic!("split Transform comes back");
    };
    assert!(params.is_on());
    assert_eq!(params.position, [0.2, -0.3, 0.4]);
    assert_eq!(params.rotation, [10.0, 20.0, 30.0]);
    assert_eq!(params.scale, [0.5, 2.0, 0.75]);
    assert!(params.slice_on);
    assert_eq!(params.slice_offset, 0.25);
    assert_eq!(params.slice_width, 0.2);
    assert_eq!(params.slice_ramp, 1.5);
    assert_eq!(params.slice_axis, SliceAxis::Z);
    assert!(params.summary().contains("slice"));
    assert_eq!(params.slice_sample(0.1), 0.0, "below the slice offset");
    assert_eq!(params.slice_sample(0.9), 1.0, "past the transition");
    let _ = (
        params.safe_scale(),
        SliceAxis::X.code(),
        SliceAxis::Y.code(),
    );
}

#[test]
fn the_full_blend_rows_survive_a_save() {
    let mut graph = Graph::default();
    let id = graph
        .add_node(NodeKind::VolumeBlend(VolumeBlendParams {
            on: true,
            mode: VolumeBlend::Multiply,
            factor: 0.8,
            blend_smoke: true,
            blend_temperature: false,
            blend_age: false,
        }))
        .expect("blend node");
    let text = Document::new("blend", graph).to_json().expect("json");
    let back = Document::parse_json(&text).expect("read back");
    let NodeKind::VolumeBlend(params) = &back.graph.node(id).expect("node").kind else {
        panic!("split Blend comes back");
    };
    assert!(params.is_on());
    assert_eq!(params.mode, VolumeBlend::Multiply);
    assert_eq!(params.factor, 0.8);
    assert!(params.blend_smoke);
    assert!(!params.blend_temperature);
    assert!(!params.blend_age);
    assert!(params.summary().contains("Multiply"));
}

#[test]
fn the_mesh_mask_velocity_gate_reaches_the_compiled_mesh() {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let import = graph
        .add_node(NodeKind::MeshImport(MeshImportParams {
            mesh: MeshShape::emit("assets/meshes/anim/pulse.obj", 400, [0.0; 3], 1.0),
            flow: MeshFlowParams {
                mask: ChannelMask {
                    density: true,
                    temperature: true,
                    velocity: [true, false, true],
                },
                mask_velocity: true,
                ..MeshFlowParams::default()
            },
            ..MeshImportParams::default()
        }))
        .expect("mesh import");
    let emitter = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("emitter");
    graph
        .add_link(
            openember_graph::PinRef::new(import, openember_graph::Pin::output(PinKind::Shape)),
            openember_graph::PinRef::new(emitter, openember_graph::Pin::input(PinKind::Shape)),
        )
        .expect("mesh feeds the emitter shape");
    graph
        .add_link(
            openember_graph::PinRef::new(emitter, openember_graph::Pin::output(PinKind::Emitter)),
            openember_graph::PinRef::new(simulation, openember_graph::Pin::input(PinKind::Emitter)),
        )
        .expect("emitter feeds the simulation");
    let document = Document::new("mask", graph);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let compiled = document.compile_with_root(&root).expect("compiles");
    let shape = &compiled.emitters[0].shape;
    assert_eq!(shape.mesh.velocity_mask, [1.0, 0.0, 1.0]);

    // Gate off keeps the old path: every axis passes.
    let mut off = MeshImportParams {
        flow: MeshFlowParams {
            mask: ChannelMask {
                density: true,
                temperature: true,
                velocity: [true, false, true],
            },
            mask_velocity: false,
            ..MeshFlowParams::default()
        },
        ..MeshImportParams::default()
    };
    off.mesh = MeshShape::emit("assets/meshes/anim/pulse.obj", 400, [0.0; 3], 1.0);
    assert_eq!(off.masked_mesh().velocity_mask, [1.0, 1.0, 1.0]);

    // Import carries the same gate.
    let import = ImportParams {
        flow: MeshFlowParams {
            mask: ChannelMask {
                density: false,
                temperature: true,
                velocity: [false, true, true],
            },
            mask_velocity: true,
            ..MeshFlowParams::default()
        },
        ..ImportParams::default()
    };
    let mesh = import.masked_mesh();
    assert_eq!(mesh.velocity_mask, [0.0, 1.0, 1.0]);
    assert_eq!(mesh.density, 0.0);
    assert_eq!(
        MeshShape::default().velocity_mask,
        [1.0, 1.0, 1.0],
        "a primitive shape is unchanged"
    );
    // The old saved files load with the gate on and no extra migration.
    let old: MeshFlowParams = serde_json::from_str("{}").expect("old flow");
    assert!(old.mask_velocity);
    assert_eq!(old.mask.velocity, [true, true, true]);
}
