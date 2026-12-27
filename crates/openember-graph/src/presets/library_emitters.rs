//! A preset that shows the Emitter's own Force and Mask pins.
//!
//! One emitter feeds the Simulation. The emitter carries its own wind, which
//! pushes only what that emitter injects, and its own box mask, which cuts the
//! top of the source. The Simulation has neither, so the plume leans from the
//! source alone.

use crate::Document;
use crate::params::{
    EmitterParams, ForceKind, ForceParams, MaskChannel, ParticleParams, RenderParams, ShapeParams,
    SimulationParams, VolumeMaskParams,
};
use crate::pin::PinKind;
use crate::{Graph, NodeKind};

use super::library::{base_sim, smoke_look};
use super::{link, ranged};

/// A jet that leans, because its own wind and its own box mask are on the
/// Emitter and not on the Simulation.
pub fn split_jet_document() -> Document {
    let shape = ShapeParams::sphere(0.34, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 16.0,
        temperature: 0.4,
        velocity: [0.0, 3.0, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.6,
        vorticity_confinement: 1.5,
        turbulence: 0.47,
        smoke_dissipation: 0.02,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(3.2, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, primitive, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    // The emitter's own wind: a steady push towards +x.
    let wind = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            strength: 3.0,
            direction: [1.0, 0.15, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    link(&mut graph, wind, PinKind::Force, emitter);

    // The emitter's own mask: a box that keeps only one side of the source.
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength: 0.0,
        invert: false,
        shape: ShapeParams::boxed([2.16, 2.16, 1.0], [0.0, 0.0, 0.55]),
    };
    mask.set_softness(0.06);
    let cut = graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask always fits");
    link(&mut graph, cut, PinKind::Mask, emitter);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("split_jet", graph), 0, 110)
}

/// A plume of lit puffs: the particle emitter writes straight into the density
/// and temperature fields, so the solver and the passes read it as smoke.
pub fn ember_puffs_document() -> Document {
    let puffs = ParticleParams {
        rate: 389.0,
        count: 700,
        life: 1.8,
        size: 0.055,
        fuel: 0.22,
        heat: 1.6,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 0.9,
        drag: 0.5,
        gravity: 0.12,
        render: crate::params::ParticleRender::Sprite,
        spread: 0.16,
        seed: 11,
        lit: true,
        shadows: true,
        roundness: 0.85,
        sharpness: 0.35,
        size_over_life: [0.35, 1.0, 0.75, 0.15],
        colour_over_life: vec![
            crate::params::ColourStop::new(0.0, [1.0, 0.9, 0.6]),
            crate::params::ColourStop::new(0.45, [1.0, 0.42, 0.12]),
            crate::params::ColourStop::new(1.0, [0.3, 0.28, 0.3]),
        ],
        size_scale: 1.0,
        brightness: 1.0,
        shape: ShapeParams::sphere(0.18, [0.0, -0.8, 0.0]),
        ..ParticleParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        smoke_dissipation: 0.03,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(3.0, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(puffs))
        .expect("an emitter always fits");
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("ember_puffs", graph), 0, 110)
}
