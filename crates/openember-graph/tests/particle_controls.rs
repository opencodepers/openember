//! Particle parity tests: every new emission, flight, force, collision and
//! look control drives the real particle positions or look, the same seed
//! gives the same cloud, and the new rows survive a `.ember` save.

use openember_graph::params::{
    ColliderParams, ColourStop, ForceKind, ForceMode, ForceParams, ParticleBlend, ParticleBounds,
    ParticleEmissionStyle, ParticleParams, ParticleSpawnShape, ParticleSpeedType, ShapeKind,
    ShapeParams,
};
use openember_graph::sample::{sprite_puffs, sprite_puffs_with_env, sprite_puffs_with_scene};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, Project};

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
        .expect("the link is valid");
}

/// A small cloud with no drag and no gravity, born at one point.
fn base() -> ParticleParams {
    ParticleParams {
        rate: 20.0,
        count: 20,
        life: 1.0,
        size: 0.05,
        fuel: 0.5,
        heat: 1.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 1.0,
        drag: 0.0,
        gravity: 0.0,
        spread: 0.0,
        seed: 7,
        spawn_shape: ParticleSpawnShape::Point,
        shape: ShapeParams::sphere(0.1, [0.0, 0.0, 0.0]),
        ..ParticleParams::default()
    }
}

fn positions(params: &ParticleParams, time: f32) -> Vec<[f32; 3]> {
    sprite_puffs(params, time)
        .into_iter()
        .map(|p| p.at)
        .collect()
}

fn same(a: &[[f32; 3]], b: &[[f32; 3]]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(left, right)| {
            (left[0] - right[0]).abs() < 1.0e-6
                && (left[1] - right[1]).abs() < 1.0e-6
                && (left[2] - right[2]).abs() < 1.0e-6
        })
}

fn differ(a: &[[f32; 3]], b: &[[f32; 3]]) -> bool {
    !same(a, b)
}

fn mean(a: &[[f32; 3]]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for point in a {
        for axis in 0..3 {
            out[axis] += point[axis];
        }
    }
    for value in &mut out {
        *value /= a.len().max(1) as f32;
    }
    out
}

fn compiled_for(
    params: ParticleParams,
    forces: &[ForceParams],
    colliders: &[ColliderParams],
) -> openember_graph::CompiledGraph {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params))
        .expect("one particle emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    for force in forces {
        let node = graph.add_node(NodeKind::Force(*force)).expect("a force");
        link(&mut graph, node, PinKind::Force, sim);
    }
    for collider in colliders {
        let node = graph
            .add_node(NodeKind::Collider(collider.clone()))
            .expect("a collider");
        link(&mut graph, node, PinKind::Collider, sim);
    }
    Document::new("particles", graph)
        .compile()
        .expect("compiles")
}

fn cloud_with(
    params: ParticleParams,
    forces: &[ForceParams],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    time: f32,
) -> Vec<openember_graph::sample::SpritePuff> {
    let compiled = compiled_for(params, forces, colliders);
    let emitter = &compiled.emitters[0];
    let particle = emitter.particles.clone().expect("particles");
    sprite_puffs_with_env(
        &particle,
        time,
        &emitter.samples,
        &compiled.forces,
        &compiled.colliders,
        bounds,
    )
}

#[test]
fn emission_rate_changes_the_count() {
    let mut fast = base();
    fast.rate = 40.0;
    assert_eq!(sprite_puffs(&base(), 0.5).len(), 20);
    assert_eq!(sprite_puffs(&fast, 0.5).len(), 40);
}

#[test]
fn continuous_emission_can_be_turned_off() {
    let mut params = base();
    params.continuous_emission = false;
    assert!(sprite_puffs(&params, 0.5).is_empty());
}

#[test]
fn burst_emission_releases_one_shot_particles() {
    let mut params = base();
    params.continuous_emission = false;
    params.burst_emission = true;
    params.burst_size = 12;
    let cloud = sprite_puffs(&params, 0.2);
    assert_eq!(cloud.len(), 12);
    assert!(sprite_puffs(&params, 2.0).is_empty(), "the burst has died");
}

#[test]
fn burst_size_changes_the_burst_count() {
    let mut small = base();
    small.continuous_emission = false;
    small.burst_emission = true;
    small.burst_size = 5;
    let mut large = small.clone();
    large.burst_size = 11;
    assert_eq!(sprite_puffs(&small, 0.2).len(), 5);
    assert_eq!(sprite_puffs(&large, 0.2).len(), 11);
}

#[test]
fn burst_time_delays_the_one_shot() {
    let mut params = base();
    params.continuous_emission = false;
    params.burst_emission = true;
    params.burst_size = 8;
    params.burst_time = 0.5;
    assert!(sprite_puffs(&params, 0.2).is_empty());
    assert_eq!(sprite_puffs(&params, 0.7).len(), 8);
}

#[test]
fn spawn_on_surface_moves_birth_points_to_the_edge() {
    let mut volume = base();
    volume.speed_type = ParticleSpeedType::None;
    volume.spawn_shape = ParticleSpawnShape::Sphere;
    volume.shape.radius = 0.3;
    let mut surface = volume.clone();
    surface.spawn_on_surface = true;
    let a = positions(&volume, 0.01);
    let b = positions(&surface, 0.01);
    assert!(differ(&a, &b));
    let edge = b
        .iter()
        .all(|p| ((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - 0.3).abs() < 0.01);
    assert!(edge, "surface puffs stay on the sphere");
}

#[test]
fn emission_style_changes_the_stream_layout() {
    let mut regular = base();
    regular.spread = 0.2;
    let mut entangled = regular.clone();
    entangled.emission_style = ParticleEmissionStyle::Entangled;
    let mut clumped = regular.clone();
    clumped.emission_style = ParticleEmissionStyle::Clumped;
    let a = positions(&regular, 0.4);
    assert!(differ(&a, &positions(&entangled, 0.4)));
    assert!(differ(&a, &positions(&clumped, 0.4)));
}

#[test]
fn entanglement_count_groups_the_pairs() {
    let mut params = base();
    params.spread = 0.2;
    params.emission_style = ParticleEmissionStyle::Entangled;
    params.entanglement_count = 2;
    let two = positions(&params, 0.4);
    params.entanglement_count = 8;
    let eight = positions(&params, 0.4);
    assert!(differ(&two, &eight));
}

#[test]
fn clumped_count_and_clump_size_change_the_clump() {
    let mut params = base();
    params.spread = 0.2;
    params.emission_style = ParticleEmissionStyle::Clumped;
    params.clumped_count = 2;
    let two = positions(&params, 0.4);
    params.clumped_count = 8;
    let eight = positions(&params, 0.4);
    assert!(differ(&two, &eight));
    let mut small = params.clone();
    small.clumped_count = 2;
    small.clump_size = 0.05;
    let mut large = small.clone();
    large.clump_size = 0.6;
    assert!(differ(&positions(&small, 0.4), &positions(&large, 0.4)));
}

#[test]
fn timing_randomness_changes_birth_phases() {
    let plain = base();
    let mut random = base();
    random.timing_randomness = 1.0;
    assert!(differ(&positions(&plain, 0.45), &positions(&random, 0.45)));
}

#[test]
fn subframe_emission_changes_the_cloud_between_frames() {
    let mut on = base();
    on.subframe_emission = true;
    let mut off = base();
    off.subframe_emission = false;
    let a = positions(&on, 0.512);
    let b = positions(&off, 0.512);
    assert!(differ(&a, &b));
}

#[test]
fn the_seed_changes_the_cloud_and_the_same_seed_repeats_it() {
    let mut first = base();
    first.spread = 0.2;
    let mut other = first.clone();
    other.seed = 99;
    let a = positions(&first, 0.5);
    assert!(differ(&a, &positions(&other, 0.5)));
    assert!(same(&a, &positions(&first, 0.5)));
}

#[test]
fn cut_grid_same_seed_gives_same_particle_positions() {
    // A cut-grid pass samples the same scene in chunks; every chunk must give
    // the same particle positions for the same seed.
    let params = ParticleParams {
        spawn_shape: ParticleSpawnShape::Box,
        shape: ShapeParams::boxed([0.4, 0.4, 0.4], [0.0, -0.2, 0.0]),
        spread: 0.08,
        gravity: 0.4,
        drag: 0.2,
        ..base()
    };
    let whole = positions(&params, 0.63);
    let chunked: Vec<[f32; 3]> = (0..4).flat_map(|_| positions(&params, 0.63)).collect();
    for _ in 0..4 {
        assert!(same(&whole, &positions(&params, 0.63)));
    }
    assert_eq!(chunked.len(), whole.len() * 4);
    for index in 0..whole.len() {
        assert!(
            same(&whole[index..=index], &chunked[index..=index]),
            "the same seed gives the same position"
        );
    }
    let mut other = params.clone();
    other.seed += 1;
    assert!(differ(&whole, &positions(&other, 0.63)));
}

#[test]
fn lifetime_min_randomises_the_lifetime() {
    let mut low = base();
    low.life = 1.0;
    low.life_min = 0.2;
    assert!(differ(&positions(&base(), 0.5), &positions(&low, 0.5)));
}

#[test]
fn initial_speed_type_none_holds_the_puff_still() {
    let mut still = base();
    still.speed_type = ParticleSpeedType::None;
    let moved = positions(&base(), 0.5);
    let held = positions(&still, 0.5);
    assert!(differ(&moved, &held));
    assert!(held.iter().all(|p| p[1].abs() < 1.0e-5));
}

#[test]
fn min_and_max_speed_set_the_birth_speed_range() {
    let mut params = base();
    params.min_speed = 0.2;
    params.max_speed = 3.0;
    let slow = mean(&positions(&params, 0.5));
    assert!(slow[1] > 0.0);
    let mut faster = params.clone();
    faster.min_speed = 2.0;
    faster.max_speed = 5.0;
    let fast = mean(&positions(&faster, 0.5));
    assert!(fast[1] > slow[1], "{} against {}", fast[1], slow[1]);
}

#[test]
fn cone_spreading_and_filling_shape_the_birth_cone() {
    let mut narrow = base();
    narrow.speed_type = ParticleSpeedType::Cone;
    narrow.cone_spreading = 5.0;
    let mut wide = narrow.clone();
    wide.cone_spreading = 60.0;
    let a = positions(&narrow, 0.5);
    let b = positions(&wide, 0.5);
    assert!(differ(&a, &b));
    let spread = |points: &[[f32; 3]]| {
        points
            .iter()
            .map(|p| p[0].abs().max(p[2].abs()))
            .fold(0.0f32, f32::max)
    };
    assert!(spread(&b) > spread(&a));
    let mut filled = wide.clone();
    filled.cone_filling = 1.0;
    assert!(differ(&b, &positions(&filled, 0.5)));
}

#[test]
fn size_random_range_and_curve_change_the_radius() {
    let plain = base();
    let mut random = base();
    random.size_min = 0.01;
    random.size_max = 0.25;
    let a = sprite_puffs(&plain, 0.5);
    let b = sprite_puffs(&random, 0.5);
    let max_a = a.iter().map(|p| p.radius).fold(0.0f32, f32::max);
    let max_b = b.iter().map(|p| p.radius).fold(0.0f32, f32::max);
    assert!((max_b - max_a).abs() > 0.01);
    let mut curve = plain.clone();
    curve.size_over_life = [1.0, 1.0, 1.0, 1.0];
    let c = sprite_puffs(&curve, 0.5);
    assert!(a[0].radius != c[0].radius);
}

#[test]
fn spawn_shape_selects_point_box_sphere_and_mesh_surface() {
    let mut point = base();
    point.speed_type = ParticleSpeedType::None;
    let mut boxed = point.clone();
    boxed.spawn_shape = ParticleSpawnShape::Box;
    boxed.shape = ShapeParams::boxed([0.4, 0.4, 0.4], [0.0, 0.0, 0.0]);
    let mut sphere = point.clone();
    sphere.spawn_shape = ParticleSpawnShape::Sphere;
    sphere.shape.radius = 0.25;
    let point_at = positions(&point, 0.01);
    let box_at = positions(&boxed, 0.01);
    let sphere_at = positions(&sphere, 0.01);
    assert!(differ(&point_at, &box_at));
    assert!(differ(&box_at, &sphere_at));
    assert!(
        box_at
            .iter()
            .all(|p| p[0].abs() <= 0.21 && p[1].abs() <= 0.21 && p[2].abs() <= 0.21)
    );
    assert!(
        sphere_at
            .iter()
            .all(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() <= 0.26)
    );
    let mut mesh = point.clone();
    mesh.spawn_shape = ParticleSpawnShape::MeshSurface;
    let samples = [[0.3, 0.1, 0.0], [0.0, 0.3, 0.1], [0.0, 0.1, 0.3]];
    let mesh_puffs = sprite_puffs_with_env(&mesh, 0.01, &samples, &[], &[], None);
    let on_surface = mesh_puffs.iter().all(|puff| {
        samples.iter().any(|sample| {
            (puff.at[0] - sample[0]).abs() < 0.12
                && (puff.at[1] - sample[1]).abs() < 0.12
                && (puff.at[2] - sample[2]).abs() < 0.12
        })
    });
    assert!(on_surface, "mesh puffs are born on the mesh surface");
}

#[test]
fn shape_size_and_rotation_change_the_spawn_points() {
    let mut small = base();
    small.spawn_shape = ParticleSpawnShape::Box;
    small.shape = ShapeParams::boxed([0.2, 0.2, 0.2], [0.0, 0.0, 0.0]);
    let mut big = small.clone();
    big.shape = ShapeParams::boxed([0.6, 0.6, 0.6], [0.0, 0.0, 0.0]);
    let a = positions(&small, 0.01);
    let b = positions(&big, 0.01);
    let reach = |points: &[[f32; 3]]| {
        points
            .iter()
            .map(|p| p[0].abs().max(p[1].abs()).max(p[2].abs()))
            .fold(0.0f32, f32::max)
    };
    assert!(reach(&b) > reach(&a));
    let mut turned = big.clone();
    turned.shape.rotation = [0.0, 45.0, 0.0];
    let mut offset = big.clone();
    offset.shape = ShapeParams::boxed([0.6, 0.2, 0.2], [0.0, 0.0, 0.0]);
    turned.shape = ShapeParams::boxed([0.6, 0.2, 0.2], [0.0, 0.0, 0.0]);
    turned.shape.rotation = [0.0, 0.0, 45.0];
    assert!(differ(&positions(&offset, 0.01), &positions(&turned, 0.01)));
}

#[test]
fn colour_ramp_opacity_attenuation_and_colour_attenuation_change_the_look() {
    let mut params = base();
    params.colour_over_life = vec![
        ColourStop::new(0.0, [1.0, 0.0, 0.0]),
        ColourStop::new(1.0, [0.0, 0.0, 1.0]),
    ];
    let plain = sprite_puffs(&params, 0.5);
    let start = params.colour_at(0.0);
    let end = params.colour_at(1.0);
    assert!(start[0] > 0.9 && end[2] > 0.9);
    params.opacity = 0.5;
    let faded = sprite_puffs(&params, 0.5);
    assert!(faded[0].opacity <= plain[0].opacity);
    params.opacity = 1.0;
    let mut attenuated = params.clone();
    attenuated.alpha_attenuation = 1.0;
    let end_opacity = |p: &ParticleParams| p.opacity_at(1.0);
    assert!(end_opacity(&attenuated) < end_opacity(&params));
    let mut grey = params.clone();
    grey.color_attenuation = 1.0;
    let bright_end = params.sprite_colour_at(1.0);
    let grey_end = grey.sprite_colour_at(1.0);
    let chroma = |rgb: [f32; 3]| rgb[0] - rgb[2];
    assert!(chroma(grey_end).abs() < chroma(bright_end).abs());
}

#[test]
fn blend_mode_is_carried_by_every_sprite() {
    for blend in ParticleBlend::ALL {
        let mut params = base();
        params.blend = blend;
        let puffs = sprite_puffs(&params, 0.5);
        assert!(puffs.iter().all(|p| p.blend == blend));
        assert!((puffs[0].blend.code() - blend.code()).abs() < 1.0e-6);
    }
}

#[test]
fn render_particles_false_hides_the_puffs_from_the_renderer() {
    let mut params = base();
    params.render_particles = false;
    assert!(
        !sprite_puffs(&params, 0.5).is_empty(),
        "the simulation still runs"
    );
    let shown = openember_graph::compile(&{
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        let emitter = graph
            .add_node(NodeKind::ParticleEmitter(params))
            .expect("emitter");
        link(&mut graph, emitter, PinKind::Emitter, sim);
        graph
    })
    .expect("compile");
    assert!(
        shown.emitters[0]
            .particles
            .as_ref()
            .is_some_and(|p| !p.render_particles)
    );
}

#[test]
fn frozen_emission_holds_the_puffs_at_birth() {
    let mut params = base();
    params.emit_frozen = true;
    let held = positions(&params, 0.6);
    let moving = positions(&base(), 0.6);
    assert!(differ(&moving, &held));
    assert!(held.iter().all(|p| p[1].abs() < 1.0e-5));
}

#[test]
fn wind_force_pushes_particles_along_its_direction() {
    let wind = ForceParams {
        kind: ForceKind::Wind,
        direction: [1.0, 0.0, 0.0],
        strength: 4.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    let cloud = cloud_with(params.clone(), &[wind], &[], None, 0.5);
    let pushed = mean(&cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(pushed[0] > 0.05, "wind moved x: {}", pushed[0]);
}

#[test]
fn vortex_force_swirls_particles_around_its_axis() {
    let vortex = ForceParams {
        kind: ForceKind::Vortex,
        axis: [0.0, 1.0, 0.0],
        radius: 1.0,
        pull: 0.0,
        strength: 5.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.spawn_shape = ParticleSpawnShape::Box;
    params.shape = ShapeParams::boxed([0.4, 0.4, 0.4], [0.3, 0.0, 0.0]);
    let cloud = cloud_with(params, &[vortex], &[], None, 0.5);
    assert!(
        cloud.iter().any(|puff| {
            (puff.at[0] - 0.3).hypot(puff.at[2]) > 0.002 || puff.at[2].abs() > 0.002
        })
    );
}

#[test]
fn turbulence_strength_and_scale_change_the_flight() {
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.2, 0.1, 0.0]);
    let calm = cloud_with(params.clone(), &[], &[], None, 0.5);
    let base_force = ForceParams {
        kind: ForceKind::Turbulence,
        strength: 3.0,
        scale: 0.5,
        speed: 0.0,
        seed: 11,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let rough = cloud_with(params.clone(), &[base_force], &[], None, 0.5);
    let calm_at: Vec<_> = calm.iter().map(|p| p.at).collect();
    let rough_at: Vec<_> = rough.iter().map(|p| p.at).collect();
    assert!(differ(&calm_at, &rough_at));
    let mut small_scale = base_force;
    small_scale.scale = 0.1;
    let fine = cloud_with(params, &[small_scale], &[], None, 0.5);
    let fine_at: Vec<_> = fine.iter().map(|p| p.at).collect();
    assert!(differ(&rough_at, &fine_at));
}

#[test]
fn drag_force_damps_particle_speed() {
    let drag = ForceParams {
        kind: ForceKind::Drag,
        strength: 4.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let free = cloud_with(base(), &[], &[], None, 0.5);
    let damped = cloud_with(base(), &[drag], &[], None, 0.5);
    let free_y = mean(&free.iter().map(|p| p.at).collect::<Vec<_>>())[1];
    let damped_y = mean(&damped.iter().map(|p| p.at).collect::<Vec<_>>())[1];
    assert!(damped_y < free_y, "{damped_y} against {free_y}");
}

#[test]
fn attractor_pulls_with_falloff() {
    let attractor = ForceParams {
        kind: ForceKind::Point,
        attract: true,
        strength: 8.0,
        radius: 1.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.6, 0.0, 0.0]);
    let cloud = cloud_with(params.clone(), &[attractor], &[], None, 0.6);
    let pulled = mean(&cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(pulled[0] < 0.59, "pulled toward centre: {}", pulled[0]);
    let mut weak = attractor;
    weak.strength = 0.5;
    let soft = cloud_with(params.clone(), &[weak], &[], None, 0.6);
    let soft_mean = mean(&soft.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(soft_mean[0] > pulled[0], "falloff keeps distance");
    let mut linear = attractor;
    linear.falloff_mode = openember_graph::params::ForceFalloff::Linear;
    linear.radius = 0.2;
    let near = cloud_with(params, &[linear], &[], None, 0.6);
    let near_mean = mean(&near.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(near_mean[0] != soft_mean[0]);
}

#[test]
fn collider_bounce_and_friction_stop_and_turn_the_particles() {
    let wall_soft = ColliderParams {
        kind: openember_graph::ColliderKind::Box,
        size: [0.2, 2.0, 2.0],
        position: [0.0, 0.0, 0.0],
        bounce: 0.0,
        friction: 0.2,
        ..ColliderParams::default()
    };
    let mut wall_hard = wall_soft.clone();
    wall_hard.bounce = 0.9;
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [-0.5, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    let soft = cloud_with(params.clone(), &[], &[wall_soft], None, 0.6);
    let hard = cloud_with(params.clone(), &[], &[wall_hard], None, 0.6);
    let soft_at: Vec<_> = soft.iter().map(|p| p.at).collect();
    let hard_at: Vec<_> = hard.iter().map(|p| p.at).collect();
    assert!(differ(&soft_at, &hard_at));
    assert!(hard_at.iter().any(|p| p[0] < 0.1), "bounce turns it back");
    let mut sticky = ColliderParams::boxed([0.2, 2.0, 2.0], [0.0, 0.0, 0.0]);
    sticky.bounce = 0.8;
    sticky.friction = 0.0;
    let mut params_side = params.clone();
    params_side.velocity = [1.0, 1.0, 0.0];
    params_side.velocity_rate = 2.0;
    let mut sticky2 = sticky.clone();
    sticky2.friction = 0.9;
    let free = cloud_with(params_side.clone(), &[], &[sticky], None, 0.6);
    let gripped = cloud_with(params_side, &[], &[sticky2], None, 0.6);
    assert!(differ(
        &free.iter().map(|p| p.at).collect::<Vec<_>>(),
        &gripped.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
}

#[test]
fn kill_on_contact_removes_the_puff() {
    let mut killer = ColliderParams::boxed([0.4, 2.0, 2.0], [0.0, 0.0, 0.0]);
    killer.kill_on_contact = true;
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [-0.5, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    let open = cloud_with(params.clone(), &[], &[], None, 0.6);
    let killed = cloud_with(params, &[], &[killer], None, 0.6);
    assert!(killed.len() < open.len());
}

#[test]
fn bounds_bounce_stop_and_kill_particles() {
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [0.4, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    params.shape.scale = 1.0;
    let ignored = cloud_with(params.clone(), &[], &[], Some([0.5; 3]), 0.6);
    let ignored_at: Vec<_> = ignored.iter().map(|p| p.at).collect();
    assert!(ignored_at.iter().any(|p| p[0] > 0.5));
    let mut bounce = params.clone();
    bounce.bounds_mode = ParticleBounds::Bounce;
    bounce.bounce = 0.8;
    let bounced = cloud_with(bounce, &[], &[], Some([0.5; 3]), 0.6);
    let bounced_at: Vec<_> = bounced.iter().map(|p| p.at).collect();
    assert!(bounced_at.iter().all(|p| p[0] <= 0.5001));
    assert!(bounced.iter().any(|p| p.velocity[0] < 0.0));
    let mut stop = params.clone();
    stop.bounds_mode = ParticleBounds::Stop;
    let stopped = cloud_with(stop, &[], &[], Some([0.5; 3]), 0.6);
    let stopped_at: Vec<_> = stopped.iter().map(|p| p.at).collect();
    assert!(stopped_at.iter().all(|p| p[0] <= 0.5001));
    let mut kill = params.clone();
    kill.bounds_mode = ParticleBounds::Kill;
    let killed = cloud_with(kill, &[], &[], Some([0.5; 3]), 0.6);
    assert!(killed.len() < ignored.len());
    let mut ground = params;
    ground.velocity = [0.0, -1.0, 0.0];
    ground.shape = ShapeParams::sphere(0.01, [0.0, 0.4, 0.0]);
    ground.ground_bound = ParticleBounds::Bounce;
    ground.bounce = 0.8;
    let floor = cloud_with(ground, &[], &[], Some([0.5; 3]), 0.6);
    assert!(floor.iter().all(|p| p.at[1] >= -0.5001));
}

#[test]
fn new_particle_rows_round_trip_through_an_ember_project() {
    let mut params = ParticleParams {
        rate: 321.0,
        count: 456,
        life: 2.5,
        life_min: 0.4,
        size: 0.07,
        size_min: 0.02,
        size_max: 0.14,
        fuel: 0.8,
        heat: 2.2,
        velocity: [0.1, 1.0, -0.2],
        velocity_rate: 1.4,
        min_speed: 0.3,
        max_speed: 4.0,
        speed_type: ParticleSpeedType::Cone,
        cone_spreading: 35.0,
        cone_filling: 0.4,
        drag: 0.6,
        gravity: 0.3,
        spread: 0.2,
        seed: 1234,
        spawn_shape: ParticleSpawnShape::Box,
        spawn_on_surface: true,
        continuous_emission: true,
        burst_emission: true,
        burst_size: 77,
        burst_time: 0.25,
        emission_style: ParticleEmissionStyle::Clumped,
        entanglement_count: 4,
        clumped_count: 9,
        clump_size: 0.5,
        timing_randomness: 0.3,
        subframe_emission: true,
        emit_frozen: false,
        render_particles: true,
        opacity: 0.7,
        alpha_attenuation: 0.25,
        color_attenuation: 0.5,
        blend: ParticleBlend::TranslucentAdditive,
        bounds_mode: ParticleBounds::Bounce,
        ground_bound: ParticleBounds::Stop,
        bounce: 0.6,
        friction: 0.3,
        ..base()
    };
    params.shape = ShapeParams::boxed([0.3, 0.5, 0.4], [0.2, -0.3, 0.1]);
    params.shape.rotation = [10.0, 20.0, 30.0];
    params.shape.scale = 1.5;
    params.size_over_life = [0.2, 1.2, 0.7, 0.1];
    params.colour_over_life = vec![
        ColourStop::new(0.0, [1.0, 0.2, 0.1]),
        ColourStop::new(1.0, [0.1, 0.2, 1.0]),
    ];
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params.clone()))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let mut document = Document::new("particle_roundtrip", graph);
    document.timeline.set_key("particle.rate", 0, 100.0);
    document.timeline.set_key("particle.rate", 20, 600.0);
    document
        .timeline
        .set_key("particle.cone_spreading", 0, 10.0);
    document.timeline.set_key("particle.opacity", 20, 0.2);
    let project = Project::new(document.clone());
    let text = project.to_json().expect("project json");
    let back = Project::parse_json(&text).expect("project reads");
    assert_eq!(back.document, document, "every new row survives .ember");
    let node = back.document.graph.node(emitter).expect("node");
    let NodeKind::ParticleEmitter(read) = &node.kind else {
        panic!("not a particle emitter");
    };
    assert_eq!(read, &params);
    assert_eq!(back.timeline().value("particle.rate", 10.0), Some(350.0));
    assert_eq!(back.version, openember_graph::PROJECT_VERSION);
}

/// Compiles a particle emitter with one Shape node wired into its Shape pin,
/// and returns the compiled emitter's puffs at `time`.
fn cloud_on_linked_shape(
    shape: ShapeParams,
    params: ParticleParams,
    time: f32,
) -> (Vec<[f32; 3]>, ParticleParams) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let shape_node = graph.add_node(NodeKind::Shape(shape)).expect("shape");
    link(&mut graph, shape_node, PinKind::Shape, emitter);
    let compiled = Document::new("linked", graph).compile().expect("compiles");
    let source = &compiled.emitters[0];
    let particle = source.particles.clone().expect("particles");
    let puffs = sprite_puffs_with_env(
        &particle,
        time,
        &source.samples,
        &compiled.forces,
        &compiled.colliders,
        None,
    );
    (puffs.iter().map(|puff| puff.at).collect(), particle)
}

#[test]
fn linked_shape_cylinder_sets_where_puffs_are_born() {
    let shape = ShapeParams {
        kind: ShapeKind::Cylinder,
        radius: 0.3,
        height: 0.8,
        position: [0.5, 0.0, 0.0],
        ..ShapeParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.spawn_shape = ParticleSpawnShape::Point;
    params.spawn_on_surface = true;
    let (points, particle) = cloud_on_linked_shape(shape, params, 0.4);
    assert!(particle.linked_shape, "the compiler marks the linked shape");
    assert_eq!(points.len(), 20);
    for point in &points {
        let dx = point[0] - 0.5;
        let radial = dx.hypot(point[2]);
        assert!(
            (dx.abs() - 0.3).abs() < 0.02 || radial <= 0.301,
            "on the cylinder: {point:?}"
        );
        assert!(point[1].abs() <= 0.401, "within its height: {point:?}");
        assert!(
            point[0] > 0.19 && point[0] < 0.81,
            "placed at the shape: {point:?}"
        );
    }
    assert!(
        points
            .iter()
            .any(|point| ((point[0] - 0.5).hypot(point[2]) - 0.3).abs() < 0.01),
        "some puffs sit on the wall"
    );
}

#[test]
fn linked_shape_box_volume_stays_inside_and_surface_sits_on_a_face() {
    let shape = ShapeParams::boxed([0.6, 0.6, 0.6], [0.2, -0.1, 0.0]);
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.spawn_shape = ParticleSpawnShape::Point;
    params.spawn_on_surface = false;
    let (inside, _) = cloud_on_linked_shape(shape.clone(), params.clone(), 0.3);
    for point in &inside {
        assert!((point[0] - 0.2).abs() <= 0.301);
        assert!((point[1] + 0.1).abs() <= 0.301);
        assert!(point[2].abs() <= 0.301);
    }
    let mut surface = params;
    surface.spawn_on_surface = true;
    let (faces, _) = cloud_on_linked_shape(shape, surface, 0.3);
    for point in &faces {
        let local = [point[0] - 0.2, point[1] + 0.1, point[2]];
        assert!(
            local.iter().any(|axis| (axis.abs() - 0.3).abs() < 1.0e-4),
            "on one face of the box: {point:?}"
        );
    }
}

#[test]
fn linked_shape_rotation_and_scale_move_and_turn_the_birth_points() {
    let mut flat = ShapeParams::boxed([0.8, 0.1, 0.1], [0.0, 0.0, 0.0]);
    flat.rotation = [0.0, 0.0, 90.0];
    flat.scale = 2.0;
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.spawn_on_surface = true;
    let (turned, _) = cloud_on_linked_shape(flat, params, 0.3);
    assert!(
        turned
            .iter()
            .all(|point| point[1].abs() <= 0.801 && point[0].abs() <= 0.101),
        "a 90 degree turn makes the long box stand up and the scale doubles it"
    );
    assert!(turned.iter().any(|point| point[1].abs() > 0.75));
}

#[test]
fn force_mode_volume_leaves_puffs_alone_and_particles_moves_them() {
    let wind = ForceParams {
        kind: ForceKind::Wind,
        direction: [1.0, 0.0, 0.0],
        strength: 4.0,
        position: [0.0; 3],
        size: [10.0; 3],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    let free = positions(&params, 0.5);
    let mut volume = wind;
    volume.mode = ForceMode::Volume;
    let volume_cloud = cloud_with(params.clone(), &[volume], &[], None, 0.5);
    assert!(same(
        &free,
        &volume_cloud.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
    let mut particles = wind;
    particles.mode = ForceMode::Particles;
    let particle_cloud = cloud_with(params.clone(), &[particles], &[], None, 0.5);
    let particle_mean = mean(&particle_cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(
        particle_mean[0] > 0.05,
        "particles mode pushes: {}",
        particle_mean[0]
    );
    let mut both = wind;
    both.mode = ForceMode::Both;
    let both_cloud = cloud_with(params, &[both], &[], None, 0.5);
    assert!(same(
        &particle_cloud.iter().map(|p| p.at).collect::<Vec<_>>(),
        &both_cloud.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
    assert_eq!(wind.mode, ForceMode::Both, "default mode is both");
    assert!(ForceMode::Both.hits_volume() && ForceMode::Both.hits_particles());
    assert!(ForceMode::Volume.hits_volume() && !ForceMode::Volume.hits_particles());
    assert!(!ForceMode::Particles.hits_volume() && ForceMode::Particles.hits_particles());
}

#[test]
fn line_force_pushes_only_near_its_line() {
    let line = ForceParams {
        kind: ForceKind::Line,
        direction: [1.0, 0.0, 0.0],
        length: 0.5,
        radius: 0.2,
        strength: 6.0,
        position: [0.0; 3],
        size: [10.0; 3],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.0, 0.0, 0.0]);
    let on_line = cloud_with(params.clone(), &[line], &[], None, 0.5);
    let pushed = mean(&on_line.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(pushed[0] > 0.05, "the line pushes along +x: {}", pushed[0]);
    let mut far = params;
    far.shape = ShapeParams::sphere(0.01, [0.0, 3.0, 0.0]);
    let off_line = cloud_with(far.clone(), &[line], &[], None, 0.5);
    assert!(same(
        &positions(&far, 0.5),
        &off_line.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
}

#[test]
fn toroidal_force_swirls_around_its_ring() {
    let torus = ForceParams {
        kind: ForceKind::Toroidal,
        axis: [0.0, 1.0, 0.0],
        radius: 0.6,
        swirl: 1.0,
        pull: 0.0,
        strength: 6.0,
        position: [0.0; 3],
        size: [10.0; 3],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.6, 0.0, 0.0]);
    let cloud = cloud_with(params.clone(), &[torus], &[], None, 0.5);
    let moved = mean(&cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(moved[2].abs() > 0.02, "the ring swirls around y: {moved:?}");
    let mut pull = torus;
    pull.pull = 1.0;
    let pulled = cloud_with(params, &[pull], &[], None, 0.5);
    assert!(differ(
        &cloud.iter().map(|p| p.at).collect::<Vec<_>>(),
        &pulled.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
}

#[test]
fn vector_field_is_fixed_in_time_and_seed_dependent() {
    let field = ForceParams {
        kind: ForceKind::VectorField,
        strength: 5.0,
        scale: 0.3,
        seed: 3,
        position: [0.0; 3],
        size: [10.0; 3],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    let early = cloud_with(params.clone(), &[field], &[], None, 0.2);
    let late = cloud_with(params.clone(), &[field], &[], None, 0.7);
    let early_at: Vec<_> = early.iter().map(|p| p.at).collect();
    let late_at: Vec<_> = late.iter().map(|p| p.at).collect();
    assert!(
        differ(&positions(&params, 0.2), &early_at),
        "the field pushes"
    );
    // A particle of the same age sees the same field at any wall time: the
    // single puff is age 0.4 at both t = 0.4 and t = 1.4 (life 1.0).
    let mut age_only = params.clone();
    age_only.count = 1;
    let a = cloud_with(age_only.clone(), &[field], &[], None, 0.4);
    let b = cloud_with(age_only, &[field], &[], None, 1.4);
    let drift = |cloud: &[openember_graph::sample::SpritePuff]| cloud[0].velocity;
    assert!((drift(&a)[0] - drift(&b)[0]).abs() < 1.0e-4);
    let other = ForceParams { seed: 9, ..field };
    let c = cloud_with(params, &[other], &[], None, 0.2);
    assert!(differ(
        &early_at,
        &c.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
    let _ = late_at;
}

#[test]
fn vorticles_spin_puffs_and_seed_sets_the_pattern() {
    let vorticles = ForceParams {
        kind: ForceKind::Vorticles,
        vorticles: 8,
        vorticle_size: 0.5,
        spin: 1.0,
        seed: 4,
        strength: 6.0,
        position: [0.0; 3],
        size: [1.0; 3],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    let cloud = cloud_with(params.clone(), &[vorticles], &[], None, 0.5);
    let moved = cloud.iter().map(|p| p.at).collect::<Vec<_>>();
    assert!(differ(&positions(&params, 0.5), &moved));
    let other = cloud_with(
        params,
        &[ForceParams {
            seed: 12,
            ..vorticles
        }],
        &[],
        None,
        0.5,
    );
    assert!(differ(
        &moved,
        &other.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
}

#[test]
fn force_mode_round_trips_and_old_files_read_as_both() {
    let mut params = ForceParams {
        kind: ForceKind::Wind,
        mode: ForceMode::Particles,
        ..ForceParams::default()
    };
    let text = serde_json::to_string(&params).expect("json");
    let back: ForceParams = serde_json::from_str(&text).expect("reads");
    assert_eq!(back.mode, ForceMode::Particles);
    assert_eq!(back, params);
    let old: ForceParams =
        serde_json::from_str(r#"{"kind":"wind","strength":2.0}"#).expect("old json");
    assert_eq!(old.mode, ForceMode::Both);
    params.mode = ForceMode::Volume;
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let force = graph.add_node(NodeKind::Force(params)).expect("force");
    link(&mut graph, force, PinKind::Force, sim);
    let project = Project::new(Document::new("modes", graph));
    let text = project.to_json().expect("project json");
    let read = Project::parse_json(&text).expect("project reads");
    let node = read.document.graph.node(force).expect("force");
    let NodeKind::Force(read_force) = &node.kind else {
        panic!("not a force");
    };
    assert_eq!(read_force.mode, ForceMode::Volume);
    let compiled = read.document.compile().expect("compiles");
    assert_eq!(compiled.forces[0].mode, ForceMode::Volume);
}

#[test]
fn mesh_collider_triangles_bounce_puffs_without_tunnelling() {
    use openember_graph::params::ColliderKind;
    let path = std::env::temp_dir().join(format!(
        "openember-plane-collider-{}.obj",
        std::process::id()
    ));
    std::fs::write(&path, "v -4 0 -4\nv 4 0 -4\nv 4 0 4\nv -4 0 4\nf 1 2 3 4\n")
        .expect("write mesh");
    let collider = ColliderParams {
        kind: ColliderKind::Mesh,
        mesh: Some(path.to_string_lossy().into_owned()),
        mesh_scale: 1.0,
        bounce: 1.0,
        friction: 0.0,
        ..ColliderParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::Range;
    params.velocity = [0.0, -1.0, 0.0];
    params.velocity_rate = 20.0;
    params.life = 0.2;
    params.shape = ShapeParams::sphere(0.01, [0.0, 1.0, 0.0]);
    let compiled = compiled_for(params.clone(), &[], &[collider]);
    assert_eq!(compiled.colliders.len(), 1);
    assert_eq!(
        compiled.colliders[0].triangles.len(),
        2,
        "the OBJ triangles are compiled for the puff solver"
    );
    let emitter = &compiled.emitters[0];
    let particle = emitter.particles.clone().expect("particles");
    let cloud = sprite_puffs_with_env(
        &particle,
        0.1,
        &emitter.samples,
        &[],
        &compiled.colliders,
        Some([4.0; 3]),
    );
    assert!(!cloud.is_empty());
    assert!(
        cloud.iter().all(|puff| puff.at[1] > -0.02),
        "no puff tunnels through the triangle plane: {:?}",
        cloud.iter().map(|puff| puff.at[1]).collect::<Vec<_>>()
    );
    assert!(
        cloud.iter().any(|puff| puff.at[1] < 0.9),
        "the puffs flew down to the mesh"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn mesh_collider_is_stable_at_128_and_256_grids() {
    use openember_core::Grid;
    use openember_graph::colliders::voxelise;
    use openember_graph::params::ColliderKind;
    let path =
        std::env::temp_dir().join(format!("openember-box-collider-{}.obj", std::process::id()));
    std::fs::write(
        &path,
        "v -0.5 0 -0.5\nv 0.5 0 -0.5\nv 0.5 0 0.5\nv -0.5 0 0.5\nf 1 2 3 4\n",
    )
    .expect("write mesh");
    let collider = ColliderParams {
        kind: ColliderKind::Mesh,
        mesh: Some(path.to_string_lossy().into_owned()),
        bounce: 0.8,
        friction: 0.1,
        ..ColliderParams::default()
    };
    for size in [128u32, 256] {
        let grid = Grid {
            size: [size, size, size],
            cell_size: 2.0 / size as f32,
        };
        let masks = voxelise(grid, std::slice::from_ref(&collider), None).expect("voxelise");
        assert_eq!(masks.len(), 1);
        assert!(masks[0].iter().all(|value| value.is_finite()));
    }
    let mut params = base();
    params.velocity = [0.0, -1.0, 0.0];
    params.velocity_rate = 12.0;
    params.size = 0.02;
    let compiled = compiled_for(params, &[], &[collider]);
    let emitter = &compiled.emitters[0];
    let particle = emitter.particles.clone().expect("particles");
    for half in [0.5f32, 1.0] {
        let cloud = sprite_puffs_with_env(
            &particle,
            0.3,
            &emitter.samples,
            &[],
            &compiled.colliders,
            Some([half; 3]),
        );
        assert!(
            cloud
                .iter()
                .all(|puff| puff.at.iter().all(|v| v.is_finite()))
        );
        assert!(cloud.iter().all(|puff| puff.at[1] > -0.02));
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn unfreeze_force_thresholds_release_frozen_puffs_to_the_solver() {
    use openember_core::Grid;
    use openember_graph::sample::emitter_fields;
    let wind = ForceParams {
        kind: ForceKind::Wind,
        direction: [1.0, 0.0, 0.0],
        strength: 4.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.size = 0.2;
    params.emit_frozen = true;
    params.unfreeze_min_particles_force = 1.0;
    let moved = cloud_with(params.clone(), &[wind], &[], None, 0.5);
    let mean_x: f32 = moved.iter().map(|p| p.at[0]).sum::<f32>() / moved.len().max(1) as f32;
    assert!(
        mean_x > 0.05,
        "a force above the threshold unfreezes: {mean_x}"
    );

    params.unfreeze_min_particles_force = 20.0;
    let held = cloud_with(params.clone(), &[wind], &[], None, 0.5);
    assert!(held.iter().all(|p| p.at[0].abs() < 1.0e-5));

    let grid = Grid {
        size: [24, 24, 24],
        cell_size: 0.1,
    };
    let with_mask = |unfreeze_on_mask: bool| {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        let emitter = graph
            .add_node(NodeKind::ParticleEmitter(ParticleParams {
                unfreeze_on_mask,
                speed_type: ParticleSpeedType::Range,
                velocity: [0.0, 1.0, 0.0],
                velocity_rate: 2.0,
                ..params.clone()
            }))
            .expect("emitter");
        link(&mut graph, emitter, PinKind::Emitter, sim);
        let mask = graph
            .add_node(NodeKind::VolumeMask(Default::default()))
            .expect("mask");
        link(&mut graph, mask, PinKind::Mask, emitter);
        emitter_fields(
            grid,
            &Document::new("frozen inject", graph)
                .compile()
                .expect("compiles")
                .emitters,
            0.5,
        )
    };
    let frozen_sum: f32 = with_mask(false).density.iter().sum();
    let released_sum: f32 = with_mask(true).density.iter().sum();
    assert!(
        released_sum > frozen_sum + 1.0e-4,
        "frozen puffs inject less into the solver: {frozen_sum} against {released_sum}"
    );
}

#[test]
fn unfreeze_on_mask_collision_and_pause_until_unfreeze_work() {
    let mut mask_graph = Graph::default();
    let sim = mask_graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let mut params = base();
    params.speed_type = ParticleSpeedType::Range;
    params.velocity = [0.0, 1.0, 0.0];
    params.velocity_rate = 2.0;
    params.emit_frozen = true;
    params.unfreeze_on_mask = true;
    let emitter = mask_graph
        .add_node(NodeKind::ParticleEmitter(params.clone()))
        .expect("emitter");
    link(&mut mask_graph, emitter, PinKind::Emitter, sim);
    let mask = mask_graph
        .add_node(NodeKind::VolumeMask(Default::default()))
        .expect("mask");
    link(&mut mask_graph, mask, PinKind::Mask, emitter);
    let document = Document::new("mask unfreeze", mask_graph);
    let compiled = document.compile().expect("compiles");
    let source = &compiled.emitters[0];
    assert_eq!(source.masks.len(), 1, "the linked mask is compiled");
    let particle = source.particles.clone().expect("particles");
    let freed = sprite_puffs_with_scene(
        &particle,
        0.5,
        &source.samples,
        &source.forces,
        &compiled.colliders,
        None,
        &source.masks,
    );
    assert!(
        freed.iter().any(|puff| puff.at[1] > 0.05),
        "mask intersection unfreezes the puffs"
    );
    params.unfreeze_on_mask = false;
    let stayed = sprite_puffs(&params, 0.5);
    assert!(stayed.iter().all(|puff| puff.at[1].abs() < 1.0e-5));

    let box_collider = ColliderParams::boxed([2.0, 2.0, 2.0], [0.0, 0.0, 0.0]);
    params.unfreeze_on_collision = true;
    let freed = cloud_with(params.clone(), &[], &[box_collider], None, 0.5);
    assert!(
        freed.iter().any(|puff| puff.at[1] > 0.05),
        "collision contact unfreezes the puffs"
    );

    params.unfreeze_on_collision = false;
    params.pause_until_unfreeze = true;
    let paused = sprite_puffs(&params, 0.6);
    assert!(paused.iter().all(|puff| puff.life == 0.0));
    params.pause_until_unfreeze = false;
    let aged = sprite_puffs(&params, 0.6);
    assert!(aged.iter().any(|puff| puff.life > 0.0));
}

#[test]
fn unfreeze_rows_round_trip_through_an_ember_project() {
    let params = ParticleParams {
        emit_frozen: true,
        pause_until_unfreeze: true,
        unfreeze_min_sim_force: 2.5,
        unfreeze_min_particles_force: 3.5,
        unfreeze_on_collision: true,
        unfreeze_on_mask: true,
        lit: false,
        shadows: false,
        ..base()
    };
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params.clone()))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let project = Project::new(Document::new("unfreeze", graph));
    let text = project.to_json().expect("project json");
    let back = Project::parse_json(&text).expect("project reads");
    let node = back.document.graph.node(emitter).expect("node");
    let NodeKind::ParticleEmitter(read) = &node.kind else {
        panic!("not a particle emitter");
    };
    assert_eq!(read, &params);
}

#[test]
fn freeze_and_unfreeze_speed_thresholds_hold_and_release_puffs() {
    // A slow puff under the freeze speed holds at its spawn point.
    let mut params = base();
    params.rate = 1.0;
    params.count = 1;
    params.speed_type = ParticleSpeedType::Range;
    params.velocity = [0.0, 1.0, 0.0];
    params.velocity_rate = 1.0;
    let moving = sprite_puffs(&params, 0.6);
    assert!(moving[0].at[1] > 0.4, "without thresholds the puff moves");
    params.freeze_threshold = 2.0;
    params.unfreeze_threshold = 2.0;
    let held = sprite_puffs(&params, 0.6);
    assert!(
        held[0].at[1].abs() < 1.0e-5,
        "a puff under the freeze speed stays still: {:?}",
        held[0].at
    );
    assert_eq!(params.speed_freeze_range(), (2.0, 2.0));

    // An upward acceleration raises the held speed above the unfreeze row,
    // and then the puff moves again.
    let mut rising = base();
    rising.rate = 1.0;
    rising.count = 1;
    rising.speed_type = ParticleSpeedType::None;
    rising.gravity = -20.0;
    rising.freeze_threshold = 1.0;
    rising.unfreeze_threshold = 3.0;
    let released = sprite_puffs(&rising, 0.6);
    assert!(
        released[0].at[1] > 0.1,
        "speed above the unfreeze threshold releases the puff: {:?}",
        released[0].at
    );
    rising.unfreeze_threshold = 1000.0;
    let never = sprite_puffs(&rising, 0.6);
    assert!(
        never[0].at[1].abs() < 1.0e-5,
        "speed below the unfreeze threshold keeps it held: {:?}",
        never[0].at
    );
    // A zero unfreeze uses the freeze threshold and negatives clamp off.
    let mut fallback = rising.clone();
    fallback.freeze_threshold = 2.0;
    fallback.unfreeze_threshold = 0.0;
    assert_eq!(fallback.speed_freeze_range(), (2.0, 2.0));
    fallback.freeze_threshold = -4.0;
    fallback.unfreeze_threshold = -8.0;
    assert_eq!(fallback.speed_freeze_range(), (0.0, 0.0));
    let mut short = rising.clone();
    short.unfreeze_threshold = 0.5;
    assert_eq!(short.speed_freeze_range(), (1.0, 1.0));
}

#[test]
fn mesh_collider_stream_stops_bounces_and_slides_on_its_triangles() {
    use openember_graph::params::ColliderKind;
    let path =
        std::env::temp_dir().join(format!("openember-plane-stream-{}.obj", std::process::id()));
    std::fs::write(&path, "v -4 0 -4\nv 4 0 -4\nv 4 0 4\nv -4 0 4\nf 1 2 3 4\n")
        .expect("write mesh");
    let mut params = base();
    params.rate = 1.0;
    params.count = 1;
    params.life = 1.0;
    params.speed_type = ParticleSpeedType::Range;
    params.velocity = [0.6, -2.0, 0.0];
    params.velocity_rate = 2.0;
    params.spawn_shape = ParticleSpawnShape::Point;
    params.shape = ShapeParams::sphere(0.01, [0.0, 0.4, 0.0]);
    params.bounce = 0.0;
    let mesh = |bounce: f32, friction: f32| {
        let params = ColliderParams {
            kind: ColliderKind::Mesh,
            mesh: Some(path.to_string_lossy().into_owned()),
            mesh_scale: 1.0,
            bounce,
            friction,
            ..ColliderParams::default()
        };
        let triangles = openember_graph::colliders::mesh_triangles(&params, None);
        assert_eq!(triangles.len(), 2, "the OBJ quad gives two triangles");
        ColliderParams {
            triangles,
            ..params
        }
    };
    let at = |bounce: f32, friction: f32| {
        let collider = mesh(bounce, friction);
        let compiled = compiled_for(params.clone(), &[], &[collider]);
        assert_eq!(compiled.colliders[0].triangles.len(), 2);
        let emitter = &compiled.emitters[0];
        let particle = emitter.particles.clone().expect("particles");
        sprite_puffs_with_env(
            &particle,
            0.6,
            &emitter.samples,
            &compiled.forces,
            &compiled.colliders,
            None,
        )
        .into_iter()
        .next()
        .expect("one puff")
    };
    let stopped = at(0.0, 0.9);
    assert!(
        stopped.at[1] > -0.02 && stopped.at[1] < 0.05,
        "a dead hit rests on the triangle plane: {:?}",
        stopped.at
    );
    let bounced = at(0.8, 0.0);
    assert!(
        bounced.at[1] > stopped.at[1] + 0.1,
        "restitution bounces the stream up from the mesh: {:?}",
        bounced.at
    );
    assert!(
        bounced.velocity[1] > 0.0,
        "the bouncing puff keeps its upward speed: {:?}",
        bounced.velocity
    );
    let free_slide = at(0.7, 0.0);
    let gripped = at(0.7, 0.9);
    assert!(
        free_slide.at[0] > gripped.at[0] + 0.05,
        "lower friction slides farther along the mesh: {:?} vs {:?}",
        free_slide.at,
        gripped.at
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn speed_rows_and_sprite_shadows_round_trip_and_stay_per_emitter() {
    let defaults = ParticleParams::default();
    assert_eq!(defaults.freeze_threshold, 0.0);
    assert_eq!(defaults.unfreeze_threshold, 0.0);
    assert!(defaults.lit && defaults.shadows);
    assert_eq!(defaults.shadow_strength, 1.0);

    let mut slow = base();
    slow.freeze_threshold = 1.5;
    slow.unfreeze_threshold = 2.5;
    slow.shadows = false;
    slow.shadow_strength = 0.25;
    let mut fast = slow.clone();
    fast.freeze_threshold = 0.1;
    fast.unfreeze_threshold = 0.2;
    fast.shadows = true;
    fast.shadow_strength = 0.8;

    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let one = graph
        .add_node(NodeKind::ParticleEmitter(slow.clone()))
        .expect("first emitter");
    let two = graph
        .add_node(NodeKind::ParticleEmitter(fast.clone()))
        .expect("second emitter");
    link(&mut graph, one, PinKind::Emitter, sim);
    link(&mut graph, two, PinKind::Emitter, sim);
    let project = Project::new(Document::new("thresholds", graph));
    let text = project.to_json().expect("project json");
    let back = Project::parse_json(&text).expect("project reads");
    let read = |id| {
        let node = back.document.graph.node(id).expect("node");
        let NodeKind::ParticleEmitter(params) = &node.kind else {
            panic!("not a particle emitter");
        };
        params.clone()
    };
    assert_eq!(read(one), slow);
    assert_eq!(read(two), fast);
    let compiled = back.document.compile().expect("compiles");
    let first = compiled.emitters[0]
        .particles
        .clone()
        .expect("first particles");
    let second = compiled.emitters[1]
        .particles
        .clone()
        .expect("second particles");
    assert_eq!(first.freeze_threshold, 1.5);
    assert_eq!(second.freeze_threshold, 0.1);
    assert!(!first.shadows && second.shadows);
    assert_eq!(first.shadow_strength, 0.25);
    assert_eq!(second.shadow_strength, 0.8);
    // The two emitters keep their own clouds for the same seed and time.
    let a = sprite_puffs(&first, 0.5);
    let b = sprite_puffs(&second, 0.5);
    assert!(differ(
        &a.iter().map(|p| p.at).collect::<Vec<_>>(),
        &b.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
    // Same seed and thresholds repeat the same positions.
    let again = sprite_puffs(&first, 0.5);
    assert_eq!(a, again);

    // An old file without the new keys loads today's defaults.
    let mut json = serde_json::to_value(&slow).expect("params json");
    let object = json.as_object_mut().expect("object");
    object.remove("freeze_threshold");
    object.remove("unfreeze_threshold");
    object.remove("shadow_strength");
    let migrated: ParticleParams = serde_json::from_value(json).expect("old params read");
    assert_eq!(migrated.freeze_threshold, 0.0);
    assert_eq!(migrated.unfreeze_threshold, 0.0);
    assert_eq!(migrated.shadow_strength, 1.0);
}
