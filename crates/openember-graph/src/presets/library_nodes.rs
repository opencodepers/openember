//! Presets that show the 0.4.0 nodes: the import node, the particles node,
//! and the oscillator and modulator writing onto a parameter.

use crate::params::{
    EmitterParams, ForceKind, ForceParams, ImportParams, MeshShape, ModulatorParams,
    OscillatorParams, ParticleParams, ParticleRender, RenderParams, ShapeParams, SimulationParams,
    VdbImportParams, WaveShape,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::{base_sim, smoke_look};
use super::{link, ranged};

/// A fire that climbs out of a VDB volume and parts around an OBJ sphere.
///
/// The import node carries both files: the mesh stands in the viewport as a
/// solid, and the volume's cells are written into the box before the first
/// step, so the flame starts from a shape that was made in another tool.
pub fn import_fire_document() -> Document {
    let source_shape = ShapeParams::sphere(0.22, [0.0, -0.75, 0.0]);
    let source = EmitterParams {
        fuel: 2.6,
        temperature: 3.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 2.0,
        shape: source_shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.8,
        vorticity_confinement: 1.5,
        turbulence: 0.32,
        smoke_dissipation: 0.05,
        pressure_iterations: 16,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(1.4, [0.06, 0.05, 0.05], [0.02, 0.02, 0.02]);
    let import = ImportParams {
        mesh: MeshShape::collide("assets/meshes/sphere.obj", [0.0, -0.1, 0.0], 0.6),
        volume: VdbImportParams {
            path: "assets/volumes/blob.vdb".to_string(),
            scale: 1.0,
            threshold: 0.05,
            offset: [0.0, -0.35, 0.0],
            ..VdbImportParams::default()
        },
        use_mesh: true,
        use_volume: true,
        ..ImportParams::default()
    };

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape = graph
        .add_node(NodeKind::Shape(source_shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, shape, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    let import = graph
        .add_node(NodeKind::Import(import))
        .expect("an import always fits");
    link(&mut graph, import, PinKind::Collider, simulation);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("import_fire", graph), 0, 120)
}

/// A veil of slow puffs that drag to a stop: the particles node with a rate,
/// a drag, a gravity and the point render mode.
pub fn particle_veil_document() -> Document {
    let puffs = ParticleParams {
        rate: 320.0,
        count: 512,
        life: 2.4,
        size: 0.05,
        fuel: 0.18,
        heat: 0.5,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 1.6,
        drag: 1.4,
        gravity: 0.35,
        spread: 0.18,
        seed: 31,
        render: ParticleRender::Point,
        lit: false,
        shadows: false,
        roundness: 1.0,
        sharpness: 0.3,
        ..ParticleParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.6,
        vorticity_confinement: 1.5,
        turbulence: 0.11,
        smoke_dissipation: 0.04,
        pressure_iterations: 14,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(0.8, [0.05, 0.05, 0.06], [0.01, 0.01, 0.01]);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(puffs))
        .expect("a particle emitter always fits");
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("particle_veil", graph), 0, 120)
}

/// A jet that breathes: an oscillator drives the wind, and a modulator writes
/// its own output onto the emitter's fuel.
pub fn oscillator_breath_document() -> Document {
    let source_shape = ShapeParams::sphere(0.18, [0.0, -0.8, 0.0]);
    let source = EmitterParams {
        fuel: 2.4,
        temperature: 2.6,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 1.4,
        shape: source_shape.clone(),
        ..EmitterParams::default()
    };
    let wind = ForceParams {
        kind: ForceKind::Wind,
        strength: 0.6,
        direction: [1.0, 0.0, 0.0],
        ..ForceParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.6,
        vorticity_confinement: 1.5,
        turbulence: 0.29,
        smoke_dissipation: 0.05,
        pressure_iterations: 16,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(1.2, [0.06, 0.05, 0.05], [0.02, 0.02, 0.02]);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape = graph
        .add_node(NodeKind::Shape(source_shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, shape, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    let force = graph
        .add_node(NodeKind::Force(wind))
        .expect("a force always fits");
    link(&mut graph, force, PinKind::Force, simulation);

    // The oscillator swings the wind, so the jet leans left and right.
    let oscillator = graph
        .add_node(NodeKind::Oscillator(OscillatorParams::new(
            WaveShape::Sine,
            0.4,
            1.4,
        )))
        .expect("an oscillator always fits");
    link(&mut graph, oscillator, PinKind::Modulator, force);

    // The modulator writes its own number straight onto the emitter fuel, so
    // the jet also breathes.
    let modulator = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: crate::params::ModulatorKind::Oscillator,
            shape: WaveShape::Triangle,
            rate: 0.25,
            value: 0.9,
            amount: 0.6,
            target: Some(crate::params::WriteTarget {
                node: emitter,
                path: crate::params::WritePath::EmitterFuel,
            }),
            ..ModulatorParams::default()
        }))
        .expect("a modulator always fits");
    let _ = modulator;

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("oscillator_breath", graph), 0, 120)
}
