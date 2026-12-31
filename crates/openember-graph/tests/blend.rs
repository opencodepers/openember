//! Emitter blend weights: several emitters on one Simulation mix in
//! proportion to their per-emitter `weight`.

use openember_core::Grid;
use openember_graph::params::ParticleParams;
use openember_graph::{
    Document, EmitterParams, EmitterSource, Graph, Mask, NodeId, NodeKind, Pin, PinKind, PinRef,
    Project, ShapeParams, SimulationParams, emitter_fields,
};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn source(id: u64, fuel: f32, temperature: f32, weight: f32, shape: ShapeParams) -> EmitterSource {
    EmitterSource {
        node: NodeId(id),
        name: format!("emitter {id}"),
        shape,
        fuel,
        temperature,
        start_time: 0.0,
        duration: None,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 0.0,
        mask: Mask::default(),
        samples: Vec::new(),
        sample_density: 0.0,
        sample_temperature: 0.0,
        forces: Vec::new(),
        masks: Vec::new(),
        particles: None,
        burst: None,
        weight,
        pressure: 0.0,
        pressure_falloff: 0.0,
        density_curve: openember_graph::EmissionCurve::default(),
        temperature_curve: openember_graph::EmissionCurve::default(),
        flame_sheet: 0.0,
        sheet_speed: 1.0,
        sheet_height: 0.25,
        soot: 0.0,
        lean_angle: 0.0,
    }
}

/// Checks that `mixed` is `wa * a + wb * b` divided by `wa + wb` at every cell,
/// wherever the two single-emitter fields cover the same support.
fn assert_mix(label: &str, a: &[f32], b: &[f32], mixed: &[f32], wa: f32, wb: f32) {
    let mut covered = 0usize;
    for index in 0..a.len() {
        let any = a[index] != 0.0 || b[index] != 0.0;
        if !any {
            assert_eq!(
                mixed[index], 0.0,
                "{label}: cell {index} appears from nothing"
            );
            continue;
        }
        covered += 1;
        let expected = (wa * a[index] + wb * b[index]) / (wa + wb);
        assert!(
            (mixed[index] - expected).abs() <= 1.0e-4 * expected.abs().max(1.0),
            "{label}: cell {index} is {}, weights {wa}/{wb} say {expected} ({} and {})",
            mixed[index],
            a[index],
            b[index]
        );
    }
    assert!(covered > 50, "{label}: only {covered} cells are covered");
}

#[test]
fn two_overlapping_emitters_mix_by_their_weights() {
    let shape = ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]);
    let a = source(1, 4.0, 1.0, 1.0, shape.clone());
    let b = source(2, 1.0, 4.0, 1.0, shape.clone());

    let single_a = emitter_fields(grid(), std::slice::from_ref(&a), 0.0);
    let single_b = emitter_fields(grid(), std::slice::from_ref(&b), 0.0);

    // 75/25 mix: density and temperature are both 0.75 A + 0.25 B.
    let mut a_heavy = a.clone();
    a_heavy.weight = 0.75;
    let mut b_light = b.clone();
    b_light.weight = 0.25;
    let mixed = emitter_fields(grid(), &[a_heavy, b_light], 0.0);
    assert_mix(
        "density 75/25",
        &single_a.density,
        &single_b.density,
        &mixed.density,
        0.75,
        0.25,
    );
    assert_mix(
        "temperature 75/25",
        &single_a.temperature,
        &single_b.temperature,
        &mixed.temperature,
        0.75,
        0.25,
    );

    // Swapping the weights swaps the mix.
    let mut a_light = a.clone();
    a_light.weight = 0.25;
    let mut b_heavy = b.clone();
    b_heavy.weight = 0.75;
    let swapped = emitter_fields(grid(), &[a_light, b_heavy], 0.0);
    assert_mix(
        "density 25/75",
        &single_a.density,
        &single_b.density,
        &swapped.density,
        0.25,
        0.75,
    );
    assert_mix(
        "temperature 25/75",
        &single_a.temperature,
        &single_b.temperature,
        &swapped.temperature,
        0.25,
        0.75,
    );
    assert!(
        mixed.density != swapped.density,
        "the mix follows the weights"
    );

    // Even weights keep the old equal average.
    let even = emitter_fields(grid(), &[a, b], 0.0);
    assert_mix(
        "density 1/1",
        &single_a.density,
        &single_b.density,
        &even.density,
        1.0,
        1.0,
    );
    assert_mix(
        "temperature 1/1",
        &single_a.temperature,
        &single_b.temperature,
        &even.temperature,
        1.0,
        1.0,
    );

    // Half and half gives the plain average of the two fuels: (4 + 1) / 2 = 2.5
    // times the shared gain, so the density is strictly between the two singles.
    let mut a_half = source(1, 4.0, 1.0, 0.5, shape.clone());
    a_half.velocity_rate = 0.0;
    let mut b_half = source(2, 1.0, 4.0, 0.5, shape);
    b_half.velocity_rate = 0.0;
    let half = emitter_fields(grid(), &[a_half, b_half], 0.0);
    for index in 0..half.density.len() {
        if single_a.density[index] > 0.0 {
            let expected = 0.5 * (single_a.density[index] + single_b.density[index]);
            assert!((half.density[index] - expected).abs() < 1.0e-4 * expected);
        }
    }
}

#[test]
fn weights_also_mix_the_velocity_target() {
    let shape = ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]);
    let mut a = source(1, 1.0, 1.0, 1.0, shape.clone());
    a.velocity = [1.0, 0.0, 0.0];
    a.velocity_rate = 4.0;
    let mut b = source(2, 1.0, 1.0, 1.0, shape);
    b.velocity = [0.0, 1.0, 0.0];
    b.velocity_rate = 4.0;

    let single_a = emitter_fields(grid(), std::slice::from_ref(&a), 0.0);
    let single_b = emitter_fields(grid(), std::slice::from_ref(&b), 0.0);
    a.weight = 0.25;
    b.weight = 0.75;
    let mixed = emitter_fields(grid(), &[a, b], 0.0);
    let mut covered = 0usize;
    for index in 0..mixed.velocity.len() {
        if single_a.weight[index] <= 0.0 && single_b.weight[index] <= 0.0 {
            continue;
        }
        covered += 1;
        for axis in 0..3 {
            let expected = (0.25 * single_a.velocity[index][axis]
                + 0.75 * single_b.velocity[index][axis])
                / 1.0;
            assert!(
                (mixed.velocity[index][axis] - expected).abs() <= 1.0e-4,
                "axis {axis} cell {index}: {} vs {expected}",
                mixed.velocity[index][axis]
            );
        }
    }
    assert!(covered > 50, "only {covered} covered cells");
}

#[test]
fn a_zero_weight_emitter_is_the_same_as_no_emitter() {
    let left = ShapeParams::sphere(0.3, [-0.4, 0.0, 0.0]);
    let right = ShapeParams::sphere(0.3, [0.4, 0.0, 0.0]);
    let alone = source(1, 2.0, 1.0, 1.0, left.clone());
    let muted = source(2, 5.0, 5.0, 0.0, right);
    let single = emitter_fields(grid(), std::slice::from_ref(&alone), 0.0);
    let mixed = emitter_fields(grid(), &[alone, muted], 0.0);
    assert_eq!(mixed.density, single.density, "a zero weight adds no fuel");
    assert_eq!(
        mixed.temperature, single.temperature,
        "a zero weight adds no heat"
    );
}

#[test]
fn a_zero_weight_emitter_disappears_from_an_overlap() {
    let shape = ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]);
    let a = source(1, 3.0, 2.0, 1.0, shape.clone());
    let b = source(2, 1.0, 4.0, 0.0, shape);
    let single = emitter_fields(grid(), std::slice::from_ref(&a), 0.0);
    let mixed = emitter_fields(grid(), &[a, b], 0.0);
    assert_mix(
        "zero weight",
        &single.density,
        &single.density,
        &mixed.density,
        1.0,
        0.0,
    );
}

#[test]
fn a_particle_emitter_weight_scales_what_its_puffs_add() {
    let particles = ParticleParams {
        weight: 1.0,
        ..ParticleParams::default()
    };
    let make = |weight: f32| {
        let mut source = source(
            1,
            0.0,
            0.0,
            weight,
            ShapeParams::sphere(0.12, [0.0, -0.8, 0.0]),
        );
        let mut params = particles.clone();
        params.weight = weight;
        source.particles = Some(params);
        source
    };
    let full: f32 = emitter_fields(grid(), &[make(1.0)], 0.05)
        .density
        .iter()
        .sum();
    let half: f32 = emitter_fields(grid(), &[make(0.5)], 0.05)
        .density
        .iter()
        .sum();
    let none: f32 = emitter_fields(grid(), &[make(0.0)], 0.05)
        .density
        .iter()
        .sum();
    assert!(full > 0.0, "the puffs add fuel");
    assert!(
        (half - 0.5 * full).abs() <= 0.02 * full,
        "half {half} of {full}"
    );
    assert_eq!(none, 0.0, "weight zero adds nothing");
}

#[test]
fn compile_carries_the_weights_of_emitters_and_particle_emitters() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            weight: 0.25,
            ..EmitterParams::default()
        }))
        .expect("emitter");
    let puffs = graph
        .add_node(NodeKind::ParticleEmitter(ParticleParams {
            weight: 0.4,
            ..ParticleParams::default()
        }))
        .expect("particles");
    for node in [emitter, puffs] {
        graph
            .add_link(
                PinRef::new(node, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .expect("link");
    }
    let document = Document::new("weights", graph);
    let compiled = document.compile().expect("compile");
    assert_eq!(compiled.emitters.len(), 2);
    let weights: Vec<(u64, f32)> = compiled
        .emitters
        .iter()
        .map(|source| (source.node.0, source.weight))
        .collect();
    assert_eq!(weights, vec![(emitter.0, 0.25), (puffs.0, 0.4)]);
}

#[test]
fn old_files_without_a_weight_load_at_one() {
    let bare: EmitterParams = serde_json::from_str("{}").expect("empty emitter");
    assert_eq!(bare.weight, 1.0);
    let old: EmitterParams =
        serde_json::from_str(r#"{"fuel":2.5,"temperature":1.5}"#).expect("old emitter");
    assert_eq!(old.weight, 1.0);
    assert_eq!(old.fuel, 2.5);
    let particle: ParticleParams = serde_json::from_str("{}").expect("empty particles");
    assert_eq!(particle.weight, 1.0);
}

#[test]
fn weight_survives_an_ember_save_and_load() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            weight: 0.35,
            ..EmitterParams::default()
        }))
        .expect("emitter");
    graph
        .add_link(
            PinRef::new(emitter, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .expect("link");
    graph.set_name(emitter, "Flame");
    let project = Project::new(Document::new("blend", graph));
    let json = project.to_json().expect("json");
    assert!(
        json.contains("\"weight\": 0.35"),
        "the weight is written: {json}"
    );
    let dir = std::env::temp_dir().join(format!("openember-blend-{}", std::process::id()));
    let path = dir.join("blend.ember");
    project.save(&path).expect("save");
    let loaded = Project::load(&path).expect("load");
    let weight = loaded
        .document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some(params.weight),
            _ => None,
        })
        .expect("an emitter node");
    assert!((weight - 0.35).abs() < 1.0e-6, "weight {weight}");
    let _ = std::fs::remove_dir_all(&dir);
}
