//! v0.55.4 additions: falloff shapes, collision handles and emission curve
//! presets, mirror/reverse; the v0.53.0 controls stay covered here too.

use openember_core::Grid;
use openember_graph::sample::{emitter_field, emitter_fields};
use openember_graph::{
    Document, EmissionCurve, EmissionPoint, EmissionPreset, EmitterParams, ForceFalloffShape,
    ForceKind, ForceParams, Graph, NodeKind, Pin, PinKind, PinRef, Project, ShapeParams,
    SimulationParams, normalized_age,
};

fn link(
    graph: &mut Graph,
    from: openember_graph::NodeId,
    kind: PinKind,
    to: openember_graph::NodeId,
) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("link");
}

fn emitter_graph(params: EmitterParams) -> Graph {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let emitter = graph.add_node(NodeKind::Emitter(params)).expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    graph
}

fn grid() -> Grid {
    Grid {
        size: [16, 16, 16],
        cell_size: 2.0 / 16.0,
    }
}

#[test]
fn cfl_and_max_substeps_control_the_substep_count() {
    let params = SimulationParams::default();
    assert!(params.adaptive_substeps);
    assert_eq!(params.cfl, 0.5);
    assert_eq!(params.max_substeps, 8);
    let core = params.to_sim_params();
    assert_eq!(core.max_substeps, 8);

    let slow = openember_core::SimParams::default();
    assert_eq!(slow.substeps_for_speed(0.01, 0.02).0, 1);
    assert_eq!(slow.substeps_for_speed(20.0, 0.02).0, 8);
    let tight = openember_core::SimParams {
        cfl: 0.25,
        max_substeps: 4,
        ..slow
    };
    let (steps, peak) = tight.substeps_for_speed(20.0, 0.02);
    assert_eq!(steps, 4, "clamped to max_substeps");
    assert_eq!(peak, 20.0);
    assert!((tight.reached_cfl(peak, steps, 0.02) - 20.0 * (tight.dt / 4.0) / 0.02).abs() < 1e-6);
    let fixed = openember_core::SimParams {
        adaptive_substeps: false,
        substeps: 3,
        ..tight
    };
    assert_eq!(fixed.substeps_for_speed(20.0, 0.02).0, 3);
}

#[test]
fn an_old_simulation_file_keeps_its_old_substep_ceiling() {
    let old = r#"{
      "version": 3,
      "name": "old",
      "graph": {
        "nodes": [{"id": 1, "name": "Simulation", "type": "simulation", "substeps": 2}],
        "links": []
      }
    }"#;
    let document = Document::parse_json(old).expect("old document loads");
    let params = match &document.graph.nodes()[0].kind {
        NodeKind::Simulation(params) => params,
        _ => panic!("a simulation"),
    };
    assert_eq!(
        params.max_substeps, 0,
        "missing field is the legacy sentinel"
    );
    assert_eq!(
        params.to_sim_params().max_substeps,
        2,
        "ceiling is the old substeps"
    );
    assert_eq!(params.cfl, 0.5);
}

#[test]
fn simulation_and_scene_write_and_read_the_new_controls() {
    let params = SimulationParams {
        adaptive_substeps: false,
        cfl: 0.3,
        max_substeps: 12,
        turbulence_frequency: 0.5,
        turbulence_octaves: 3,
        turbulence_time_scale: 2.0,
        substeps: 4,
        ..SimulationParams::default()
    };
    let graph = {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Simulation(params.clone()))
            .expect("sim");
        graph
    };
    let document = Document::new("v053", graph);
    let project = Project {
        document,
        ..Project::default()
    };
    let text = project.to_json().expect("project writes");
    let back = Project::parse_json(&text).expect("project reads");
    let loaded = match &back.document.graph.nodes()[0].kind {
        NodeKind::Simulation(params) => params.clone(),
        _ => panic!("a simulation"),
    };
    assert_eq!(loaded, params);
}

#[test]
fn turbulence_force_maps_frequency_and_time_scale_into_the_solver() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Turbulence,
            strength: 2.0,
            scale: 0.3,
            frequency: 0.5,
            time_scale: 2.0,
            speed: 1.5,
            octaves: 3,
            seed: 7,
            ..ForceParams::default()
        }))
        .expect("force");
    link(&mut graph, force, PinKind::Force, sim);
    let document = Document::new("field", graph);
    let compiled = document.compile().expect("compiles");
    let field = &compiled.forces[0];
    assert_eq!(field.kind, ForceKind::Turbulence);
    assert!(
        (field.scale - 2.0).abs() < 1e-6,
        "frequency 0.5 -> 2 m scale"
    );
    assert!((field.speed - 3.0).abs() < 1e-6, "speed * time_scale");
    assert_eq!(field.octaves, 3);
    assert_eq!(field.seed, 7);

    // Animated mode off freezes the curl-noise pattern at time zero.
    let mut still = ForceParams {
        kind: ForceKind::Turbulence,
        animated: false,
        speed: 1.5,
        time_scale: 2.0,
        ..ForceParams::default()
    };
    assert_eq!(still.effective_speed(), 0.0);
    still.animated = true;
    assert!((still.effective_speed() - 3.0).abs() < 1e-6);
    assert!(ForceParams::default().animated);
    // A file without the field keeps the animated curl noise.
    let old_force = serde_json::json!({
        "kind": "turbulence",
        "strength": 2.0,
        "scale": 0.3,
        "speed": 1.0
    });
    let parsed: ForceParams = serde_json::from_value(old_force).expect("old force");
    assert!(parsed.animated);

    // New files write both scale and frequency, so the new frequency wins.
    let text = document.to_json().expect("json");
    let loaded = Document::parse_json(&text).expect("loads");
    let loaded = loaded.compile().expect("compiles");
    assert_eq!(loaded.forces, compiled.forces);

    // The label is its own node name in the graph and inspector.
    let kind = NodeKind::Force(ForceParams::default());
    assert_eq!(kind.label(), "Turbulence Force");
}

#[test]
fn emission_curves_sample_over_normalized_age_and_keep_constant_defaults() {
    let flat = EmissionCurve::default();
    assert_eq!(flat.factor(0.0), 1.0);
    assert_eq!(flat.factor(0.5), 1.0);
    let ramp = EmissionCurve {
        enabled: true,
        points: vec![EmissionPoint::new(0.0, 0.2), EmissionPoint::new(1.0, 1.0)],
    };
    assert!((ramp.sample(0.0) - 0.2).abs() < 1e-6);
    assert!((ramp.sample(0.5) - 0.6).abs() < 1e-6);
    assert!((ramp.sample(1.0) - 1.0).abs() < 1e-6);
    assert!((ramp.sample(-1.0) - 0.2).abs() < 1e-6, "clamped low");
    assert!((ramp.sample(2.0) - 1.0).abs() < 1e-6, "clamped high");
    let off = EmissionCurve {
        enabled: false,
        ..ramp.clone()
    };
    assert_eq!(
        off.factor(0.5),
        1.0,
        "disabled curve keeps constant emission"
    );
    assert_eq!(normalized_age(1.0, 0.0, Some(2.0), 10.0), 0.5);
    assert_eq!(
        normalized_age(5.0, 0.0, None, 10.0),
        0.5,
        "no duration uses span"
    );
    assert_eq!(
        normalized_age(0.5, 0.0, None, 0.0),
        0.5,
        "no span falls back to 1 s"
    );
}

#[test]
fn emitter_curves_scale_density_and_temperature_each_step() {
    let shape = ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]);
    let base = EmitterParams {
        fuel: 2.0,
        temperature: 3.0,
        duration: Some(2.0),
        shape,
        ..EmitterParams::default()
    };
    let sum = |values: &[f32]| values.iter().map(|&v| v as f64).sum::<f64>();
    let constant = Document::new("constant", emitter_graph(base.clone()));
    let constant = constant.compile().expect("c");
    let const_zero = emitter_fields(grid(), &constant.emitters, 0.0);
    let const_two = emitter_fields(grid(), &constant.emitters, 2.0);
    assert!(sum(&const_zero.density) > 0.0);
    assert!(sum(&const_zero.temperature) > 0.0);

    let mut curved = base;
    curved.density_curve = EmissionCurve {
        enabled: true,
        points: vec![EmissionPoint::new(0.0, 0.25), EmissionPoint::new(1.0, 1.0)],
    };
    curved.temperature_curve = EmissionCurve {
        enabled: true,
        points: vec![EmissionPoint::new(0.0, 1.0), EmissionPoint::new(1.0, 0.0)],
    };
    let document = Document::new("curved", emitter_graph(curved));
    let save = document.to_json().expect("json");
    let loaded = Document::parse_json(&save).expect("loads");
    let compiled = loaded.compile().expect("compiles");
    let source = &compiled.emitters[0];
    assert!(source.density_curve.enabled);
    assert!(source.temperature_curve.enabled);

    let start = emitter_fields(grid(), &compiled.emitters, 0.0);
    let end = emitter_fields(grid(), &compiled.emitters, 2.0);
    assert!(sum(&start.density) > 0.0);
    assert!(
        (sum(&start.density) / sum(&const_zero.density) - 0.25).abs() < 1e-4,
        "density starts at 0.25 of the constant emitter"
    );
    assert!(
        (sum(&end.density) / sum(&const_two.density) - 1.0).abs() < 1e-4,
        "density ends at 1.0 of the constant emitter"
    );
    assert!((sum(&start.temperature) / sum(&const_zero.temperature) - 1.0).abs() < 1e-4);
    assert_eq!(sum(&end.temperature), 0.0, "temperature curve reaches zero");

    // The fuel field follows the density curve too.
    let const_fuel_zero = sum(&emitter_field(grid(), &constant.emitters, 0.0));
    let const_fuel_two = sum(&emitter_field(grid(), &constant.emitters, 2.0));
    let start_fuel = sum(&emitter_field(grid(), &compiled.emitters, 0.0));
    let end_fuel = sum(&emitter_field(grid(), &compiled.emitters, 2.0));
    assert!((start_fuel / const_fuel_zero - 0.25).abs() < 1e-4);
    assert!((end_fuel / const_fuel_two - 1.0).abs() < 1e-4);
}

#[test]
fn falloff_shapes_round_trip_compile_and_keep_old_files_as_boxes() {
    assert_eq!(ForceParams::default().falloff_shape, ForceFalloffShape::Box);
    let old: ForceParams = serde_json::from_value(serde_json::json!({
        "kind": "turbulence",
        "strength": 2.0,
        "scale": 0.3,
        "speed": 1.0
    }))
    .expect("old force");
    assert_eq!(old.falloff_shape, ForceFalloffShape::Box);

    for shape in ForceFalloffShape::ALL {
        let params = ForceParams {
            kind: ForceKind::Wind,
            falloff_shape: shape,
            strength: 2.0,
            size: [2.0, 2.0, 2.0],
            falloff: 0.2,
            ..ForceParams::default()
        };
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        let force = graph.add_node(NodeKind::Force(params)).expect("force");
        link(&mut graph, force, PinKind::Force, sim);
        let document = Document::new("shape", graph);
        let json = document.to_json().expect("json");
        let loaded = Document::parse_json(&json).expect("loads");
        let compiled = loaded.compile().expect("compiles");
        assert_eq!(compiled.forces[0].falloff_shape, shape);
        let text = serde_json::to_string(&params).expect("params");
        let back: ForceParams = serde_json::from_str(&text).expect("params back");
        assert_eq!(back.falloff_shape, shape);
    }
}

#[test]
fn falloff_shape_changes_the_volume_weight() {
    let compile = |shape: ForceFalloffShape| {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        let force = graph
            .add_node(NodeKind::Force(ForceParams {
                kind: ForceKind::Wind,
                mode: openember_graph::ForceMode::Volume,
                strength: 3.0,
                direction: [1.0, 0.0, 0.0],
                size: [2.0, 2.0, 2.0],
                falloff: 0.0,
                falloff_shape: shape,
                mask: openember_graph::ChannelMask::velocity_only(),
                ..ForceParams::default()
            }))
            .expect("force");
        link(&mut graph, force, PinKind::Force, sim);
        Document::new("shape", graph)
            .compile()
            .expect("compiles")
            .forces
    };
    let run = |shape: ForceFalloffShape| {
        let forces = compile(shape);
        let cells = 16 * 16 * 16;
        let mut volume = openember_core::Volume {
            density: vec![0.0; cells],
            temperature: vec![0.0; cells],
            velocity: vec![[0.0; 3]; cells],
        };
        let cell = 0.25;
        let applied = openember_graph::volume_forces::apply_volume_forces(
            &mut volume,
            &forces,
            1.0,
            0.0,
            1.0 / 60.0,
            cell,
            [16, 16, 16],
        );
        assert_eq!(applied, 1, "{shape:?} applied");
        volume.velocity.iter().map(|v| v[0].abs()).sum::<f32>()
    };
    let boxed = run(ForceFalloffShape::Box);
    let spherical = run(ForceFalloffShape::Sphere);
    let cylindrical = run(ForceFalloffShape::Cylinder);
    assert!(boxed > 0.0 && spherical > 0.0 && cylindrical > 0.0);
    assert!(
        boxed > spherical + 1.0e-4,
        "the box reaches its corners: {boxed} vs {spherical}"
    );
    assert!(
        (boxed - cylindrical).abs() > 1.0e-4,
        "the cylinder removes the corners too: {boxed} vs {cylindrical}"
    );
    assert!(
        (spherical - cylindrical).abs() > 1.0e-4,
        "sphere and cylinder differ: {spherical} vs {cylindrical}"
    );
}

#[test]
fn emission_curve_presets_mirror_and_reverse() {
    assert_eq!(EmissionPreset::ALL.len(), 4);
    assert_eq!(
        EmissionPreset::from_name("ease-in"),
        Some(EmissionPreset::EaseIn)
    );
    assert_eq!(
        EmissionPreset::from_name("ease_out"),
        Some(EmissionPreset::EaseOut)
    );
    assert_eq!(EmissionPreset::from_name("bogus"), None);

    let linear = EmissionPreset::curve(EmissionPreset::Linear);
    assert!(linear.enabled);
    assert_eq!(linear.sample(0.0), 0.0);
    assert_eq!(linear.sample(0.5), 0.5);
    assert_eq!(linear.sample(1.0), 1.0);
    let ease_in = EmissionPreset::curve(EmissionPreset::EaseIn);
    assert!((ease_in.sample(0.25) - 0.0625).abs() < 1e-6);
    let ease_out = EmissionPreset::curve(EmissionPreset::EaseOut);
    assert!((ease_out.sample(0.25) - 0.4375).abs() < 1e-6);
    let pulse = EmissionPreset::curve(EmissionPreset::Pulse);
    assert_eq!(pulse.sample(0.0), 0.0);
    assert_eq!(pulse.sample(0.5), 1.0);
    assert_eq!(pulse.sample(1.0), 0.0);
    assert_eq!(pulse.sample(0.25), 0.5);

    let mut ramp = EmissionCurve {
        enabled: true,
        points: vec![EmissionPoint::new(0.0, 0.2), EmissionPoint::new(1.0, 0.8)],
    };
    let original = ramp.clone();
    ramp.mirror();
    assert!((ramp.sample(0.0) - 1.8).abs() < 1e-6, "mirror around 1");
    assert!((ramp.sample(1.0) - 1.2).abs() < 1e-6);
    assert!((ramp.sample(0.5) - 1.5).abs() < 1e-6);
    let mut clamp = EmissionCurve {
        enabled: true,
        points: vec![EmissionPoint::new(0.0, 2.5), EmissionPoint::new(1.0, 1.0)],
    };
    clamp.mirror();
    assert_eq!(clamp.sample(0.0), 0.0, "mirror never goes below zero");

    ramp.reverse();
    assert!((ramp.points[0].age - 0.0).abs() < 1e-6);
    assert!((ramp.points[1].age - 1.0).abs() < 1e-6);
    assert!((ramp.sample(0.25) - (2.0 - original.sample(0.75))).abs() < 1e-5);
    let reversed_twice = {
        let mut same = original.clone();
        same.reverse();
        same.reverse();
        same
    };
    assert!((reversed_twice.sample(0.3) - original.sample(0.3)).abs() < 1e-6);
    let text = serde_json::to_string(&original).expect("curve json");
    let back: EmissionCurve = serde_json::from_str(&text).expect("curve back");
    assert_eq!(back, original);
}
