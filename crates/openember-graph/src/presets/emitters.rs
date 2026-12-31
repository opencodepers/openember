//! The two emitter presets: a cool sideways dust jet and a hot slow one.
//!
//! The point of both is the emitter velocity: `velocity` times
//! `velocity_rate` now moves the smoke, so a fast sideways jet stays
//! sideways, and a slow hot one curls up by its own lift.

use crate::params::{EmitterParams, Falloff, RenderParams, ShapeParams, SimulationParams};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::{link, ranged};

/// Turbulence seed that the frozen `SimParams::default` uses.
const SEED: u32 = 2_654_435_769;

fn base_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 0.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.10,
        temperature_dissipation: 0.5,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.5,
        turbulence_seed: SEED,
        confinement: 0.8,
        wind: [0.0, 0.0, 0.0],
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        ignition_temperature: 0.0,
        mac_cormack: false,
        rk4: false,
        adaptive_substeps: true,
        burner_holes: 1,
        burner_spacing: 0.18,
        grids: crate::params::GridSettings::default(),
        projection_relax: 1.0,
        subgrid_strength: 0.0,
        subgrid_scale: 4.0,
        subgrid_octaves: 1,
        cfl: 0.5,
        max_substeps: 2,
        turbulence_frequency: 0.25,
        turbulence_octaves: 2,
        turbulence_time_scale: 1.0,
        reaction_sheet: 0.0,
        sheet_thickness: 0.25,
        flame_curl: 0.0,
        flame_tear: 0.0,
        fast_projection: false,
        pressure_tolerance: 0.05,
    }
}

fn render(exposure: f32, emission: f32, ramp: f32) -> RenderParams {
    RenderParams {
        blackbody_ramp_position: ramp,
        emission_strength: emission,
        ambient_light: 0.0,
        exposure,
        ..RenderParams::default()
    }
}

/// Builds one emitter preset: Simulation, Shape, Emitter and Render.
fn scene(
    graph: &mut Graph,
    shape: ShapeParams,
    emitter: EmitterParams,
    sim: SimulationParams,
    look: RenderParams,
) {
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    link(graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(graph, simulation, PinKind::Simulation, render_node);
}

/// A cool, fast jet that shoots sideways and never catches fire.
///
/// The fuel is low on purpose: burning fuel is what makes fire, so a dust jet
/// has to stay thin. The speed comes from `velocity_rate`, not from lift.
pub fn dust_jet_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::boxed([0.16, 0.16, 0.16], [-0.75, -0.10, 0.0])
        .with_falloff(Falloff::radial(0.02));
    let emitter = EmitterParams {
        fuel: 0.25,
        temperature: 0.01,
        velocity: [1.0, 0.0, 0.0],
        velocity_rate: 6.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    scene(
        &mut graph,
        shape,
        emitter,
        base_sim(),
        render(2.4, 0.0, 2.0),
    );
    ranged(Document::new("dust_jet", graph), 45, 135)
}

/// A hot, dense source that barely moves, so it curls up slowly.
pub fn hot_lowjet_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::sphere(0.30, [0.0, -0.85, 0.0]);
    let emitter = EmitterParams {
        fuel: 1.4,
        temperature: 3.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 0.3,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.6,
        turbulence: 0.29,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.12,
        temperature_dissipation: 0.6,
        ..base_sim()
    };
    scene(&mut graph, shape, emitter, sim, render(2.2, 0.8, 1.2));
    ranged(Document::new("hot_lowjet", graph), 45, 135)
}
