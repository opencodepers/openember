//! Particles drawn as sprites: fast bright sparks, and slow glowing embers.

use crate::Document;
use crate::params::{
    ColourRampParams, ColourStop, ParticleParams, RampChannel, RampStop, RenderParams, ShapeParams,
    SimulationParams,
};
use crate::pin::PinKind;
use crate::{Graph, NodeKind};

use super::library::{base_sim, smoke_look};
use super::{link, ranged};

/// Small, fast, bright sparks that die young and add up to a hot spray.
pub fn sparks_document() -> Document {
    let puffs = ParticleParams {
        rate: 1111.0,
        count: 500,
        life: 0.45,
        size: 0.03,
        fuel: 0.06,
        heat: 0.8,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 5.5,
        drag: 1.2,
        gravity: 5.0,
        render: crate::params::ParticleRender::Point,
        spread: 0.12,
        seed: 23,
        lit: false,
        shadows: false,
        roundness: 1.0,
        sharpness: 0.15,
        size_over_life: [0.5, 0.9, 0.7, 0.2],
        colour_over_life: vec![
            ColourStop::new(0.0, [1.0, 0.95, 0.75]),
            ColourStop::new(0.5, [1.0, 0.6, 0.2]),
            ColourStop::new(1.0, [0.5, 0.1, 0.05]),
        ],
        size_scale: 1.2,
        brightness: 1.5,
        shape: ShapeParams::sphere(0.06, [0.0, -0.7, 0.0]),
        ..ParticleParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.6,
        vorticity_confinement: 1.5,
        turbulence: 0.29,
        smoke_dissipation: 0.08,
        pressure_iterations: 14,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(1.6, [0.04, 0.03, 0.03], [0.01, 0.01, 0.01]);
    document("sparks", puffs, sim, look, 0, 80)
}

/// Few, drifting embers that live long and cool from orange to dark.
pub fn embers_document() -> Document {
    let puffs = ParticleParams {
        rate: 47.0,
        count: 160,
        life: 3.4,
        size: 0.035,
        fuel: 0.10,
        heat: 0.9,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 0.35,
        drag: 0.15,
        gravity: -0.05,
        render: crate::params::ParticleRender::Point,
        spread: 0.22,
        seed: 41,
        lit: false,
        shadows: false,
        roundness: 1.0,
        sharpness: 0.1,
        size_over_life: [0.7, 1.1, 1.4, 0.9],
        colour_over_life: vec![
            ColourStop::new(0.0, [1.0, 0.55, 0.15]),
            ColourStop::new(0.6, [0.9, 0.25, 0.05]),
            ColourStop::new(1.0, [0.18, 0.05, 0.03]),
        ],
        size_scale: 1.0,
        brightness: 1.1,
        shape: ShapeParams::sphere(0.10, [0.0, -0.8, 0.0]),
        ..ParticleParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.2,
        vorticity_confinement: 1.5,
        turbulence: 0.22,
        smoke_dissipation: 0.05,
        pressure_iterations: 16,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(1.8, [0.05, 0.03, 0.02], [0.01, 0.01, 0.01]);
    document("embers", puffs, sim, look, 0, 140)
}

/// One simulation, one particle emitter and one render.
fn document(
    name: &str,
    puffs: ParticleParams,
    sim: SimulationParams,
    look: RenderParams,
    from: u32,
    to: u32,
) -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(puffs))
        .expect("an emitter always fits");
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    // A warm ramp, read by the sprites along their life and by the volume.
    let ramp = graph
        .add_node(NodeKind::ColourRamp(ColourRampParams {
            stops: vec![
                RampStop::new(0.0, [1.0, 0.85, 0.55]),
                RampStop::new(0.45, [1.0, 0.42, 0.08]),
                RampStop::new(1.0, [0.25, 0.05, 0.02]),
            ],
            channel: RampChannel::Temperature,
            ..ColourRampParams::default()
        }))
        .expect("a colour ramp always fits");
    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);
    link(&mut graph, ramp, PinKind::Colour, render);
    ranged(Document::new(name, graph), from, to)
}
