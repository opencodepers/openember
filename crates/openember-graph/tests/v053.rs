//! v0.53.0 additions: adaptive substepping controls, the turbulence force field
//! parameters and per-emitter density and temperature curves.

use openember_core::Grid;
use openember_graph::sample::{emitter_field, emitter_fields};
use openember_graph::{
    Document, EmissionCurve, EmissionPoint, EmitterParams, ForceKind, ForceParams, Graph, NodeKind,
    Pin, PinKind, PinRef, Project, ShapeParams, SimulationParams, normalized_age,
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
