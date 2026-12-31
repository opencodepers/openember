//! The injection samples: fuel, temperature and velocity, kept apart.

use openember_core::Grid;
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{EmitterSource, Mask, ShapeParams, emitter_fields};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn source(fuel: f32, temperature: f32, shape: ShapeParams) -> EmitterSource {
    EmitterSource {
        node: openember_graph::NodeId(1),
        name: "test".to_string(),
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
        weight: 1.0,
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

#[test]
fn fuel_alone_sets_the_density() {
    let shape = ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]);
    let cold = source(1.0, 0.0, shape.clone());
    let hot = source(1.0, 4.0, shape.clone());
    assert_eq!(cold.load(), hot.load(), "the same fuel gives the same load");

    let a = emitter_fields(grid(), &[cold], 0.0);
    let b = emitter_fields(grid(), &[hot], 0.0);
    assert_eq!(a.density, b.density, "density does not see temperature");
    assert!(a.density.iter().any(|&value| value > 0.0));
}

#[test]
fn temperature_alone_sets_the_heat() {
    let shape = ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]);
    let cold = source(1.0, 0.5, shape.clone());
    let hot = source(1.0, 2.0, shape.clone());
    let a: f32 = emitter_fields(grid(), &[cold], 0.0)
        .temperature
        .iter()
        .sum();
    let b: f32 = emitter_fields(grid(), &[hot], 0.0).temperature.iter().sum();
    assert!(a > 0.0, "a warm emitter adds heat");
    let ratio = b / a;
    assert!((ratio - 4.0).abs() < 0.05, "2.0 / 0.5 gave {ratio}");
}

#[test]
fn velocity_is_direction_times_rate() {
    let shape = ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]);
    let mut emitter = source(1.0, 0.0, shape);
    emitter.velocity = [1.0, 0.0, 0.0];
    emitter.velocity_rate = 2.0;
    let fields = emitter_fields(grid(), &[emitter], 0.0);

    let inside: Vec<f32> = fields
        .velocity
        .iter()
        .zip(&fields.weight)
        .filter(|(_, w)| **w > 0.5)
        .map(|(v, _)| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
        .collect();
    let outside: Vec<f32> = fields
        .velocity
        .iter()
        .zip(&fields.weight)
        .filter(|(_, w)| **w == 0.0)
        .map(|(v, _)| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
        .collect();
    assert!(!inside.is_empty() && !outside.is_empty(), "both regions");
    let mean = inside.iter().sum::<f32>() / inside.len() as f32;
    assert!((mean - 2.0).abs() < 0.2, "mean speed inside was {mean}");
    assert!(
        outside.iter().all(|&speed| speed == 0.0),
        "no velocity outside the shape"
    );
}

#[test]
fn the_jitter_is_bounded_and_deterministic() {
    let shape = ShapeParams::boxed([0.6, 0.6, 0.6], [0.0, 0.0, 0.0]);
    let mut emitter = source(1.0, 0.0, shape);
    emitter.velocity = [1.0, 0.0, 0.0];
    emitter.velocity_rate = 2.0;
    let a = emitter_fields(grid(), &[emitter.clone()], 0.0);
    let b = emitter_fields(grid(), &[emitter], 0.0);
    assert_eq!(
        a.velocity, b.velocity,
        "the same input gives the same output"
    );

    let mut speeds = std::collections::BTreeSet::new();
    let mut inside = 0;
    for (cell, weight) in a.velocity.iter().zip(&a.weight) {
        if *weight <= 0.0 {
            continue;
        }
        inside += 1;
        assert!(
            (cell[0] - 2.0).abs() <= 2.0 * 0.2,
            "x was {} away from 2.0",
            cell[0]
        );
        assert_eq!(cell[1], 0.0, "no push along y");
        assert_eq!(cell[2], 0.0, "no push along z");
        speeds.insert(cell[0].to_bits());
    }
    assert!(inside > 10, "the box holds cells");
    assert!(speeds.len() > 1, "the jet is not uniform");
}

#[test]
fn an_inactive_emitter_gives_an_empty_box() {
    let mut emitter = source(1.0, 1.0, ShapeParams::sphere(0.2, [0.0, 0.0, 0.0]));
    emitter.start_time = 5.0;
    let fields = emitter_fields(grid(), &[emitter], 0.0);
    assert_eq!(fields.size, [0, 0, 0]);
    assert!(fields.density.is_empty());
    assert!(fields.velocity.is_empty());
}

#[test]
fn the_box_covers_the_emitter() {
    let shape = ShapeParams::sphere(0.2, [0.5, 0.0, 0.0]);
    let fields = emitter_fields(grid(), &[source(1.0, 1.0, shape)], 0.0);
    let half = SIZE as f32 * 0.5;
    let cell = DOMAIN / SIZE as f32;
    let centre = (0.5 / cell + half).round() as u32;
    assert!(fields.min[0] <= centre, "min covers the centre");
    assert!(
        fields.min[0] + fields.size[0] > centre,
        "size reaches the centre"
    );
    assert!(fields.min[0] + fields.size[0] <= SIZE);
    assert_eq!(
        fields.density.len(),
        (fields.size[0] * fields.size[1] * fields.size[2]) as usize
    );
}

#[test]
fn the_two_new_presets_compile() {
    assert_eq!(GRAPH_PRESET_NAMES.len(), 69);
    for name in ["dust_jet", "hot_lowjet"] {
        let compiled = graph_preset(name)
            .expect("the preset exists")
            .compile()
            .expect("the preset compiles");
        assert_eq!(compiled.emitters.len(), 1, "{name}");
        assert_eq!(compiled.resolution, 128, "{name}");
        assert!(compiled.emitters[0].fuel > 0.0, "{name} has fuel");
    }
}

#[test]
fn the_old_fuel_numbers_are_unchanged() {
    // Fuel is the old fuel times the old temperature, so the density each
    // preset injects is the load it used to burn. Temperature is the old heat.
    // Box Jet was retuned on purpose: a slot source at a higher load makes
    // the flat sheet read at thumbnail size.
    let cases = [
        ("box_jet", vec![5.0], vec![5.0]),
        ("hollow_torus", vec![0.6], vec![1.0]),
        ("two_emitters", vec![2.8, 0.15], vec![2.8, 0.3]),
    ];
    for (name, fuels, heats) in cases {
        let compiled = graph_preset(name)
            .expect("preset")
            .compile()
            .expect("compile");
        let got: Vec<f32> = compiled.emitters.iter().map(|e| e.fuel).collect();
        assert_eq!(got, fuels, "{name} fuel");
        let heat: Vec<f32> = compiled.emitters.iter().map(|e| e.temperature).collect();
        assert_eq!(heat, heats, "{name} temperature");
    }
}

#[test]
fn emitter_pressure_pushes_radially_outward_and_zero_is_off() {
    let shape = ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]);
    let rest = emitter_fields(grid(), &[source(1.0, 0.0, shape.clone())], 0.0);
    assert!(
        rest.velocity.iter().all(|value| *value == [0.0; 3]),
        "pressure 0 and velocity rate 0 leave the velocity target at zero"
    );

    let mut pushed = source(1.0, 0.0, shape);
    pushed.pressure = 2.0;
    pushed.pressure_falloff = 0.1;
    let fields = emitter_fields(grid(), &[pushed], 0.0);
    let cell = DOMAIN / SIZE as f32;
    let center = SIZE as f32 * 0.5;
    let [nx, ny, nz] = fields.size;
    let mut checked = 0usize;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let weight = fields.weight[index];
                if weight <= 0.0 {
                    continue;
                }
                let offset = [
                    (fields.min[0] + x) as f32 - center,
                    (fields.min[1] + y) as f32 - center,
                    (fields.min[2] + z) as f32 - center,
                ];
                let cells =
                    (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
                if cells < 1.0 {
                    continue;
                }
                let distance = cells * cell;
                let direction = [offset[0] / cells, offset[1] / cells, offset[2] / cells];
                let velocity = fields.velocity[index];
                let radial = velocity[0] * direction[0]
                    + velocity[1] * direction[1]
                    + velocity[2] * direction[2];
                let expected = 2.0 * (1.0 - distance / (0.3 + 0.1)) * weight;
                assert!(
                    (radial - expected).abs() < 2.0e-3,
                    "cell ({x},{y},{z}): radial {radial} expected {expected}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "checked {checked} cells");
}
