//! The plume preset: one soft sphere, one noise force, one look.

use crate::params::{
    EmitterParams, ForceKind, ForceParams, Mask, RenderParams, ShapeParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::link;

/// Turbulence seed that the frozen `SimParams::default` uses.
const PLUME_SEED: u32 = 2_654_435_769;

/// The plume preset as a graph: one shape, one emitter, one force, one render.
///
/// The parameter values are the ones `presets/plume.json` and the app's
/// `ScenePreset::Plume` use today. A test compares every field.
pub fn plume_graph() -> Graph {
    let mut graph = Graph::default();

    let shape = ShapeParams::sphere(0.07, [0.0, -1.05, 0.0]);
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("the first node always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            // Fuel is the old fuel times the old temperature, so the fuel field
            // the solver burns is the same as before. The heat comes from that
            // burn, so the fuel is the old fuel times the old heat.
            fuel: 0.325,
            temperature: 0.50,
            start_time: 0.0,
            duration: None,
            shape,
            mask: Mask::default(),
            ..EmitterParams::default()
        }))
        .expect("the first emitter always fits");
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Turbulence,
            strength: 2.5,
            seed: PLUME_SEED,
            scale: 1.0,
            ..ForceParams::default()
        }))
        .expect("the first force always fits");
    let simulation = graph
        .add_node(NodeKind::Simulation(plume_sim()))
        .expect("the graph has no Simulation node yet");
    let render = graph
        .add_node(NodeKind::Render(RenderParams {
            blackbody_ramp_position: 2.0,
            emission_strength: 0.0,
            ambient_light: 0.0,
            exposure: 2.4,
            ..RenderParams::default()
        }))
        .expect("the first render node always fits");

    link(&mut graph, shape_node, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    link(&mut graph, force, PinKind::Force, simulation);
    link(&mut graph, simulation, PinKind::Simulation, render);
    graph
}

/// The plume preset as a version 1 document.
pub fn plume_document() -> Document {
    Document::new("plume", plume_graph())
}

/// Solver values of the plume preset.
pub fn plume_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 1.6,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.0,
        temperature_dissipation: 0.7,
        pressure_iterations: 16,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.29,
        turbulence_seed: PLUME_SEED,
        confinement: 1.5,
        wind: [0.0, 0.0, 0.0],
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        ignition_temperature: 1.0,
        mac_cormack: false,
        rk4: false,
        adaptive_substeps: true,
        burner_holes: 3,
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
