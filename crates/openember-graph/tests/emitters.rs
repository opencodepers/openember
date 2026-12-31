//! Several emitters at once, and the document round trip of the emitter list.

use openember_core::Grid;
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset, two_emitters_document};
use openember_graph::{Document, EmitterSource, Mask, ShapeParams, sample};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn source(shape: ShapeParams) -> EmitterSource {
    EmitterSource {
        node: openember_graph::NodeId(1),
        name: "test".to_string(),
        shape,
        fuel: 1.0,
        temperature: 1.0,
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

/// Field value at a point in metres from the box centre.
fn at(field: &[f32], point: [f32; 3]) -> f32 {
    let cell = DOMAIN / SIZE as f32;
    let half = SIZE as f32 * 0.5;
    let index = |value: f32| {
        let i = (value / cell + half).floor() as i32;
        i.clamp(0, SIZE as i32 - 1) as u32
    };
    let (x, y, z) = (index(point[0]), index(point[1]), index(point[2]));
    field[(x + SIZE * (y + SIZE * z)) as usize]
}

#[test]
fn two_emitters_both_put_density_in_the_volume() {
    let left = source(ShapeParams::sphere(0.15, [-0.5, 0.0, 0.0]));
    let right = source(ShapeParams::boxed([0.3, 0.3, 0.3], [0.5, 0.0, 0.0]));
    let field = sample::emitter_field(grid(), &[left, right], 0.0);

    assert!(at(&field, [-0.5, 0.0, 0.0]) > 0.0, "the sphere emits");
    assert!(at(&field, [0.5, 0.0, 0.0]) > 0.0, "the box emits");
    assert_eq!(at(&field, [0.0, 0.0, 0.8]), 0.0, "the gap stays empty");
    assert!(field.iter().filter(|&&value| value > 0.0).count() > 100);
}

#[test]
fn an_emitter_outside_its_time_window_writes_nothing() {
    let mut idle = source(ShapeParams::sphere(0.2, [0.0, 0.0, 0.0]));
    idle.start_time = 2.0;
    idle.duration = Some(1.0);
    let field = sample::emitter_field(grid(), &[idle], 0.0);
    assert!(field.iter().all(|&value| value == 0.0));
}

#[test]
fn save_then_load_compiles_to_the_same_emitter_list() {
    let document = two_emitters_document();
    let dir = std::env::temp_dir().join(format!("openember-emitters-{}", std::process::id()));
    let path = dir.join("two_emitters.oeg");
    document.save(&path).expect("save");
    let loaded = Document::load(&path).expect("load");
    assert_eq!(loaded, document);

    let before = document.compile().expect("compile the saved document");
    let after = loaded.compile().expect("compile the loaded document");
    assert_eq!(before.emitters, after.emitters);
    assert_eq!(before.emitters.len(), 2);
    assert_eq!(before, after);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_graph_preset_compiles() {
    for name in GRAPH_PRESET_NAMES {
        let document = graph_preset(name).expect("the preset exists");
        let compiled = document.compile().expect("the preset compiles");
        assert!(!compiled.emitters.is_empty(), "{name} has an emitter");
        // scene_column is the one library preset on the 64^3 preview grid;
        // every other graph preset opens on 128^3 or 256^3.
        assert!(
            matches!(compiled.resolution, 64 | 128 | 256),
            "{name}: grid {}",
            compiled.resolution
        );
        assert!(compiled.params.ignition_temperature < 0.75, "{name} burns");
        let field = sample::emitter_field(grid(), &compiled.emitters, 0.0);
        assert!(field.iter().any(|&value| value > 0.0), "{name} writes fuel");
    }
}

#[test]
fn the_two_emitter_preset_shapes_differ() {
    let compiled = two_emitters_document().compile().expect("compile");
    assert_eq!(compiled.emitters.len(), 2);
    let shapes: Vec<String> = compiled
        .emitters
        .iter()
        .map(|emitter| emitter.shape.summary())
        .collect();
    assert!(shapes[0].contains("sphere"), "{}", shapes[0]);
    assert!(shapes[1].contains("box"), "{}", shapes[1]);
}
