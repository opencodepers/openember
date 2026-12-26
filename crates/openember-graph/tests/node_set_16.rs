//! The 0.16.0 node rows: Burst, Export Particles, spot penumbra and bulb,
//! camera look-at rows, the selector gradient pin and the cycle mode.

use openember_core::Grid;
use openember_graph::params::modulator::{ModulatorKind, ModulatorParams};
use openember_graph::{
    BurstParams, CameraLookAtParams, ColourRampParams, ColourSelectorParams, Document,
    ExportParticlesParams, Graph, NodeKind, RampStop, SpotLightParams, compile, emitter_fields,
    modulator_value,
};
use openember_graph::{Pin, PinKind, PinRef};

fn graph() -> Graph {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("a simulation");
    graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render");
    graph
}

#[test]
fn new_nodes_and_rows_round_trip_through_an_ember_document() {
    let mut graph = graph();
    let burst = graph
        .add_node(NodeKind::Burst(BurstParams {
            count: 42,
            burst_time: 0.25,
            radius: 0.33,
            velocity: 3.5,
            lifespan: 2.5,
            ..BurstParams::default()
        }))
        .expect("a burst");
    graph
        .add_node(NodeKind::ExportParticles(ExportParticlesParams {
            filename: "out/particles".to_string(),
            frame_range: [2, 8],
            frame_step: 2,
            one_file_per_frame: false,
            spawn_per_frame: true,
            ..ExportParticlesParams::default()
        }))
        .expect("an export node");
    let spot = graph
        .add_node(NodeKind::SpotLight(SpotLightParams {
            penumbra_angle: 12.5,
            bulb_size: 0.15,
            ..SpotLightParams::default()
        }))
        .expect("a spot");
    let look_at = graph
        .add_node(NodeKind::CameraLookAt(CameraLookAtParams {
            fov: 55.0,
            coordinate_space: 1,
            camera_position: [0.4, 0.5, 0.6],
            camera_radius: 4.5,
            yaw: 25.0,
            pitch: -12.0,
            ..CameraLookAtParams::default()
        }))
        .expect("a look at");
    let selector = graph
        .add_node(NodeKind::ColourSelector(ColourSelectorParams {
            position: 0.4,
            enabled: true,
        }))
        .expect("a selector");
    let ramp = graph
        .add_node(NodeKind::ColourRamp(ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [0.0, 1.0, 0.0]),
                RampStop::new(1.0, [0.0, 0.0, 1.0]),
            ],
            ..ColourRampParams::default()
        }))
        .expect("a ramp");
    graph
        .add_link(
            PinRef::new(ramp, Pin::output(PinKind::Gradient)),
            PinRef::new(selector, Pin::input(PinKind::Gradient)),
        )
        .expect("a gradient link");
    let cycle = graph
        .add_node(NodeKind::ModCycle(ModulatorParams {
            kind: ModulatorKind::Cycle,
            cycle_modes: [2, 1, 0],
            frequency: 0.75,
            ..ModulatorParams::default()
        }))
        .expect("a cycle");
    let _ = (burst, spot, look_at, cycle);

    let document = Document::new("node_set_16", graph);
    let json = document.to_json().expect("saves");
    assert!(json.trim_start().starts_with('{'));
    let loaded = Document::parse_json(&json).expect("loads");
    assert_eq!(loaded, document);
    let burst = loaded
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Burst(params) => Some(params.clone()),
            _ => None,
        })
        .expect("burst");
    assert_eq!(burst.count, 42);
    assert_eq!(burst.velocity, 3.5);
}

#[test]
fn old_files_without_the_0_16_rows_load_with_todays_defaults() {
    let spot: NodeKind = serde_json::from_str(r#"{"type":"spot_light"}"#).expect("old spot");
    let NodeKind::SpotLight(params) = spot else {
        panic!()
    };
    assert_eq!(params.penumbra_angle, 0.0);
    assert_eq!(params.bulb_size, 0.0);
    assert_eq!(params, SpotLightParams::default());

    let look: NodeKind = serde_json::from_str(r#"{"type":"camera_look_at"}"#).expect("old look at");
    let NodeKind::CameraLookAt(params) = look else {
        panic!()
    };
    assert_eq!(params, CameraLookAtParams::default());

    let selector: NodeKind =
        serde_json::from_str(r#"{"type":"colour_selector"}"#).expect("old selector");
    let NodeKind::ColourSelector(params) = selector else {
        panic!()
    };
    assert_eq!(params, ColourSelectorParams::default());

    let cycle: NodeKind = serde_json::from_str(r#"{"type":"mod_cycle"}"#).expect("old cycle");
    let NodeKind::ModCycle(params) = cycle else {
        panic!()
    };
    assert_eq!(params.cycle_modes, [1, 0, 0]);
    assert_eq!(params.frequency, 0.0);
    assert_eq!(params.period, 60.0);
}

#[test]
fn a_burst_adds_particles_into_the_volume_fields() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let burst = graph
        .add_node(NodeKind::Burst(BurstParams {
            count: 64,
            burst_time: 0.0,
            duration: 0.0,
            lifespan: 5.0,
            position: [0.0, 0.0, 0.0],
            velocity: 0.0,
            radius: 0.1,
            fuel: 2.0,
            heat: 3.0,
            ..BurstParams::default()
        }))
        .expect("burst");
    graph
        .add_link(
            PinRef::new(burst, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .expect("a link");
    let compiled = compile(&graph).expect("compiles");
    let grid = Grid {
        size: [16; 3],
        cell_size: 2.16 / 16.0,
    };
    let at_birth = emitter_fields(grid, &compiled.emitters, 0.05);
    let total: f32 = at_birth.density.iter().sum();
    assert!(total > 0.0, "burst adds density at its birth time");
    let heat: f32 = at_birth.temperature.iter().sum();
    assert!(heat > 0.0, "burst adds heat at its birth time");
    let before = emitter_fields(grid, &compiled.emitters, -1.0);
    assert_eq!(before.density.iter().sum::<f32>(), 0.0);
    let off = graph.node_mut(burst).map(|node| {
        if let NodeKind::Burst(params) = &mut node.kind {
            params.active = false;
        }
    });
    let _ = off;
    let compiled_off = compile(&graph).expect("compiles");
    let off_fields = emitter_fields(grid, &compiled_off.emitters, 0.05);
    assert_eq!(off_fields.density.iter().sum::<f32>(), 0.0);
}

#[test]
fn the_selector_gradient_pin_uses_the_wired_ramp() {
    let fixed = ColourSelectorParams {
        position: 0.5,
        enabled: true,
    };
    let green = vec![RampStop::new(0.0, [0.0, 1.0, 0.0])];
    let blue = vec![
        RampStop::new(0.0, [0.0, 0.0, 1.0]),
        RampStop::new(1.0, [0.0, 0.0, 1.0]),
    ];
    assert_eq!(fixed.sample_with(Some(&green)), [0.0, 1.0, 0.0]);
    assert_eq!(fixed.sample_with(Some(&blue)), [0.0, 0.0, 1.0]);
    assert_ne!(fixed.sample(), [0.0, 0.0, 1.0]);
}

#[test]
fn the_cycle_mode_and_frequency_move_the_value() {
    let normal = ModulatorParams {
        kind: ModulatorKind::Cycle,
        value: 1.0,
        period: 60.0,
        frequency: 1.0,
        cycle_modes: [1, 0, 0],
        ..ModulatorParams::default()
    };
    let inverted = ModulatorParams {
        cycle_modes: [2, 0, 0],
        ..normal.clone()
    };
    let off = ModulatorParams {
        cycle_modes: [0, 0, 0],
        ..normal.clone()
    };
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .unwrap();
    let node = graph.add_node(NodeKind::ModCycle(normal)).unwrap();
    let v0 = modulator_value(&graph, node, 15.0, 60.0);
    let v1 = modulator_value(&graph, node, 30.0, 60.0);
    assert!((v0 - v1).abs() > 0.1, "frequency moves the value");
    if let Some(node_ref) = graph.node_mut(node) {
        node_ref.kind = NodeKind::ModCycle(inverted);
    }
    let inv0 = modulator_value(&graph, node, 15.0, 60.0);
    assert!((inv0 + v0).abs() < 1.0e-5, "inverted mirrors normal");
    if let Some(node_ref) = graph.node_mut(node) {
        node_ref.kind = NodeKind::ModCycle(off);
    }
    assert_eq!(modulator_value(&graph, node, 15.0, 60.0), 0.0);
    let _ = sim;
}
