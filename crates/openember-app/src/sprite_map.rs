//! The particle emitters of the graph, as camera-facing sprites or as dots.

use openember_graph::params::ParticleParams;
use openember_graph::sample::sprite_puffs_with_scene;
use openember_graph::{ColliderParams, CompiledForce, EmitterSource, Graph, ParticleRender};
use openember_render::SpriteInstance;

/// Every particle emitter's puffs at `time`, in seconds.
///
/// Each sprite carries the roundness, sharpness, colour over life, opacity over
/// life and blend mode of its own emitter, and the compiled graph's forces and
/// colliders shape its flight. A point emitter draws small hard dots instead of
/// soft cards. `show` is the Particles row of the view menu: when it is off, no
/// sprite pass is drawn at all. None when the graph has no particle emitter that
/// glows.
#[allow(dead_code)]
pub fn sprites(graph: &Graph, time: f32, show: bool) -> Option<Vec<SpriteInstance>> {
    sprites_with_bounds(graph, time, show, None)
}

/// As [`sprites`], with the half extents of the simulation box for boundary
/// collisions. None leaves the boundary bounds ignored.
pub fn sprites_with_bounds(
    graph: &Graph,
    time: f32,
    show: bool,
    bounds: Option<[f32; 3]>,
) -> Option<Vec<SpriteInstance>> {
    if !show {
        return None;
    }
    let compiled = openember_graph::compile(graph).ok()?;
    let mut list = Vec::new();
    for emitter in &compiled.emitters {
        collect_emitter(
            emitter,
            &compiled.forces,
            &compiled.colliders,
            bounds,
            time,
            &mut list,
        );
    }
    if list.is_empty() { None } else { Some(list) }
}

/// Builds the sprites of every particle emitter of a compiled scene.
///
/// The export pass and the viewport both call this, so both draw the same
/// positions, colours and sizes for the same time and seed.
pub fn sprites_of(
    emitters: &[EmitterSource],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    time: f32,
    show: bool,
) -> Option<Vec<SpriteInstance>> {
    if !show {
        return None;
    }
    let mut list = Vec::new();
    for emitter in emitters {
        collect_emitter(emitter, forces, colliders, bounds, time, &mut list);
    }
    if list.is_empty() { None } else { Some(list) }
}

/// Adds the sprites of one compiled emitter to `list`.
fn collect_emitter(
    emitter: &EmitterSource,
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    time: f32,
    list: &mut Vec<SpriteInstance>,
) {
    let Some(params) = emitter.particles.as_ref() else {
        return;
    };
    if !params.render_particles
        || params.brightness <= 0.0
        || (!params.continuous_emission && !params.burst_emission)
        || params.opacity <= 0.0
    {
        return;
    }
    let mut local_forces: Vec<CompiledForce> = forces.to_vec();
    for force in &emitter.forces {
        if !local_forces
            .iter()
            .any(|present| present.node == force.node)
        {
            local_forces.push(force.clone());
        }
    }
    for puff in sprite_puffs_with_scene(
        params,
        time,
        &emitter.samples,
        &local_forces,
        colliders,
        bounds,
        &emitter.masks,
    ) {
        push_sprite(params, puff, list);
    }
}

/// Turns one puff into a renderer sprite with the emitter's look.
fn push_sprite(
    params: &ParticleParams,
    puff: openember_graph::sample::SpritePuff,
    list: &mut Vec<SpriteInstance>,
) {
    let (radius, roundness, sharpness) = match params.render {
        // A point is a small, crisp dot: the same pass, a harder shape, so the
        // puffs read as sparks or grains.
        ParticleRender::Point => (puff.radius * params.size_scale.max(0.0) * 0.35, 0.1, 1.0),
        ParticleRender::Sprite => (
            puff.radius * params.size_scale.max(0.0),
            params.roundness,
            params.sharpness,
        ),
    };
    list.push(
        SpriteInstance::new(
            puff.at,
            radius,
            puff.life,
            params.brightness,
            roundness,
            sharpness,
        )
        .with_colour(puff.colour, puff.opacity)
        .with_blend(puff.blend.code())
        .with_lighting(params.lit)
        .with_shadows(params.shadows)
        .with_shadow_strength(params.shadow_strength),
    );
}

/// Sprites for one particle parameter block, without a graph: used by tests
/// and callers that only have the node.
#[allow(dead_code)]
pub fn sprites_for_params(
    params: &ParticleParams,
    time: f32,
    show: bool,
) -> Option<Vec<SpriteInstance>> {
    if !show || !params.render_particles || params.brightness <= 0.0 || params.opacity <= 0.0 {
        return None;
    }
    let mut list = Vec::new();
    for puff in openember_graph::sample::sprite_puffs(params, time) {
        push_sprite(params, puff, &mut list);
    }
    if list.is_empty() { None } else { Some(list) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::params::{ParticleBlend, ParticleParams};
    use openember_graph::{Document, Graph, Pin, PinKind, PinRef};

    #[test]
    fn a_graph_without_particles_draws_no_sprites() {
        let graph = Graph::default();
        assert!(sprites(&graph, 1.0, true).is_none());
    }

    #[test]
    fn each_emitter_keeps_its_own_falloff() {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(openember_graph::NodeKind::Simulation(Default::default()))
            .expect("a simulation always fits");
        let mut widths = Vec::new();
        for roundness in [0.15f32, 0.95] {
            let params = ParticleParams {
                roundness,
                sharpness: 0.4,
                brightness: 1.0,
                ..ParticleParams::default()
            };
            let emitter = graph
                .add_node(openember_graph::NodeKind::ParticleEmitter(params))
                .expect("a particle emitter always fits");
            graph
                .add_link(
                    PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                    PinRef::new(simulation, Pin::input(PinKind::Emitter)),
                )
                .expect("the link fits");
            widths.push(roundness);
        }
        let document = Document::new("two_styles", graph);
        let list = sprites(&document.graph, 0.5, true).expect("sprites");
        let seen: Vec<f32> = list.iter().map(|sprite| sprite.roundness).collect();
        for width in widths {
            assert!(
                seen.iter().any(|value| (value - width).abs() < 1.0e-6),
                "the {width} falloff is missing from {seen:?}"
            );
        }
    }

    #[test]
    fn the_particles_row_hides_the_sprite_pass() {
        let document = openember_graph::presets::sparks_document();
        assert!(sprites(&document.graph, 0.5, true).is_some());
        assert!(sprites(&document.graph, 0.5, false).is_none());
    }

    #[test]
    fn a_point_emitter_draws_a_harder_smaller_dot() {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(openember_graph::NodeKind::Simulation(Default::default()))
            .expect("a simulation always fits");
        let sprite = graph
            .add_node(openember_graph::NodeKind::ParticleEmitter(
                ParticleParams::default(),
            ))
            .expect("a particle emitter always fits");
        let point = graph
            .add_node(openember_graph::NodeKind::ParticleEmitter(ParticleParams {
                render: ParticleRender::Point,
                ..ParticleParams::default()
            }))
            .expect("a particle emitter always fits");
        for emitter in [sprite, point] {
            graph
                .add_link(
                    PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                    PinRef::new(simulation, Pin::input(PinKind::Emitter)),
                )
                .expect("the link fits");
        }
        let document = Document::new("two_modes", graph);
        let list = sprites(&document.graph, 0.5, true).expect("sprites");
        let hard = list
            .iter()
            .find(|sprite| sprite.sharpness > 0.9)
            .expect("the point puffs are crisp");
        let soft = list
            .iter()
            .find(|sprite| sprite.sharpness < 0.9)
            .expect("the sprite puffs keep the node's sharpness");
        assert!(
            hard.radius < soft.radius,
            "the dot is smaller: {} against {}",
            hard.radius,
            soft.radius
        );
        assert!(hard.roundness < 0.2, "the dot is square-ish");
    }

    #[test]
    fn a_sprite_carries_the_colour_opacity_and_blend_of_its_emitter() {
        let params = ParticleParams {
            brightness: 2.0,
            opacity: 0.75,
            blend: ParticleBlend::Translucent,
            colour_over_life: vec![
                openember_graph::params::ColourStop::new(0.0, [1.0, 0.0, 0.0]),
                openember_graph::params::ColourStop::new(1.0, [0.0, 1.0, 0.0]),
            ],
            ..ParticleParams::default()
        };
        let list = sprites_for_params(&params, 0.3, true).expect("sprites");
        let first = list[0];
        assert!((first.blend - 0.0).abs() < 1.0e-6);
        assert!(first.opacity > 0.0 && first.opacity <= 1.0);
        assert!(first.colour[0] >= first.colour[1]);
    }
}
