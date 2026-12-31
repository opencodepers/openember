//! Shape keys: a moving source, the substep trail, and the scene round trip.

use openember_core::Grid;
use openember_graph::presets::two_emitters_document;
use openember_graph::shape_keys;
use openember_graph::{
    Document, EmitterSource, Interpolation, Mask, ShapeParams, Timeline, emitter_fields_over,
    sample,
};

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
        name: "moving".to_string(),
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

/// A timeline that sweeps a shape along x.
fn sweep() -> Timeline {
    let mut timeline = Timeline::default();
    timeline.set_key("shape.position.0", 2, -0.6);
    timeline.set_key("shape.position.0", 40, 0.6);
    timeline
}

#[test]
fn a_keyed_position_really_moves_the_emitter() {
    let timeline = sweep();
    let base = source(ShapeParams::sphere(0.12, [0.0, 0.0, 0.0]));
    let x_at = |frame: f32| shape_keys::animated(&base.shape, &timeline, frame).position[0];

    let (early, middle, late) = (x_at(2.0), x_at(21.0), x_at(40.0));
    assert!((early - -0.6).abs() < 1e-5, "frame 2 x {early}");
    assert!((middle - 0.0).abs() < 1e-5, "half way x {middle}");
    assert!((late - 0.6).abs() < 1e-5, "frame 40 x {late}");

    // The fuel follows the curve: a source at the keyed place writes there.
    let moved = source(shape_keys::animated(&base.shape, &timeline, 40.0));
    let field = sample::emitter_field(grid(), &[moved], 0.0);
    assert!(
        at(&field, [0.6, 0.0, 0.0]) > 0.0,
        "fuel lands where the curve puts the shape"
    );
    assert_eq!(
        at(&field, [-0.6, 0.0, 0.0]),
        0.0,
        "and not where it started"
    );

    // The same values reach the graph and the compiled emitter.
    let mut document = two_emitters_document();
    assert!(shape_keys::apply(&mut document.graph, &timeline, 40.0));
    let compiled = document.compile().expect("compile");
    for emitter in &compiled.emitters {
        assert!((emitter.shape.position[0] - 0.6).abs() < 1e-5);
    }
}

#[test]
fn sub_frame_interpolation_is_used() {
    // A shape that crosses the box in one frame: with sub-frame sampling it
    // leaves a smear of cells, without it only one place is filled.
    let mut timeline = Timeline::default();
    timeline.set_key("shape.position.0", 10, -0.5);
    timeline.set_key("shape.position.0", 11, 0.5);
    let emitters = [source(ShapeParams::sphere(0.1, [0.0, 0.0, 0.0]))];

    let one = emitter_fields_over(grid(), &emitters, &timeline, 10.0, 1, 10.0 * 0.016);
    let four = emitter_fields_over(grid(), &emitters, &timeline, 10.0, 4, 10.0 * 0.016);
    let filled = |fields: &openember_graph::EmitterFields| {
        fields.weight.iter().filter(|&&w| w > 0.0).count()
    };
    assert!(
        filled(&four) > filled(&one) * 2,
        "four substeps leave more cells than one: {} vs {}",
        filled(&four),
        filled(&one)
    );

    // The trail reaches forward from the frame-10 position, so it covers more
    // than one blob.
    let cell = DOMAIN / SIZE as f32;
    let half = SIZE as f32 * 0.5;
    let mut max_x = 0.0f32;
    for z in 0..four.size[2] {
        for y in 0..four.size[1] {
            for x in 0..four.size[0] {
                let index = x as usize
                    + four.size[0] as usize * (y as usize + four.size[1] as usize * z as usize);
                if four.weight[index] > 0.0 {
                    let world = (four.min[0] + x) as f32 - half;
                    max_x = max_x.max(world * cell);
                }
            }
        }
    }
    assert!(
        max_x > -0.2,
        "the trail moves past the start of the frame, reached {max_x}"
    );
}

#[test]
fn a_saved_scene_with_shape_keys_reloads_with_the_keys_intact() {
    let mut document = two_emitters_document();
    document.timeline.set_key("shape.position.0", 0, -0.4);
    document.timeline.set_key("shape.position.1", 12, 0.3);
    document.timeline.set_key("shape.scale", 12, 1.4);
    document.timeline.set_key("shape.density", 30, 0.5);
    document.timeline.set_key("shape.temperature", 30, 2.0);
    document.timeline.set_key("shape.velocity", 30, 1.5);
    document
        .timeline
        .set_interpolation("shape.position.0", 0, Interpolation::Smooth);
    document
        .timeline
        .set_interpolation("shape.scale", 12, Interpolation::Step);
    document
        .timeline
        .set_interpolation("shape.temperature", 30, Interpolation::Linear);

    let folder = std::env::temp_dir().join(format!("openember-shape-keys-{}", std::process::id()));
    let path = folder.join("moving.oeg");
    document.save(&path).expect("save");
    let loaded = Document::load(&path).expect("load");
    assert_eq!(loaded.timeline.keys, document.timeline.keys);
    assert_eq!(
        loaded.timeline.keyed_paths(),
        document.timeline.keyed_paths()
    );
    assert!(loaded.timeline.value("shape.position.0", 6.0).is_some());
    let kinds: Vec<&str> = loaded
        .timeline
        .keys
        .iter()
        .map(|key| key.interpolation.label())
        .collect();
    assert!(kinds.contains(&"smooth"));
    assert!(kinds.contains(&"step"));
    assert!(kinds.contains(&"linear"));

    // The loaded scene still compiles with the animated placement.
    let mut loaded = loaded;
    assert!(shape_keys::apply(&mut loaded.graph, &loaded.timeline, 12.0));
    assert!(loaded.compile().is_ok());

    let _ = std::fs::remove_dir_all(&folder);
}
