//! Presets that show the Force node: wind, vortex, and the newer line and
//! toroidal forces together.

use crate::params::{
    ChannelMask, EmitterParams, Falloff, ForceKind, ForceParams, RenderParams, ShapeParams,
    SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::{base_sim, smoke_look};
use super::{link, ranged};

/// A flame on the floor, bent to one side by a steady wind.
pub fn wind_bent_flame_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::cylinder(0.16, 0.30, true, [0.0, -0.85, 0.0])
        .with_falloff(Falloff::radial(0.05));
    let emitter = EmitterParams {
        fuel: 2.4,
        temperature: 3.2,
        velocity: [0.0, 3.0, 0.0],
        velocity_rate: 2.2,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    // A box across the whole upper half, pushing +x.
    let wind = ForceParams {
        kind: ForceKind::Wind,
        strength: 4.5,
        position: [0.0, 0.10, 0.0],
        size: [2.0, 1.6, 2.0],
        falloff: 0.6,
        direction: [1.0, 0.0, 0.0],
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 3.4,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.20,
        temperature_dissipation: 0.9,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.61,
        turbulence_seed: 2_654_435_769,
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
    };
    let look = RenderParams {
        blackbody_ramp_position: 1.4,
        emission_strength: 1.4,
        ambient_light: 0.0,
        exposure: 2.1,
        ..RenderParams::default()
    };
    scene(&mut graph, shape, emitter, vec![wind], sim, look);
    ranged(Document::new("wind_bent_flame", graph), 30, 120)
}

/// A smoke plume spun by a vortex column around the up axis.
pub fn vortex_spin_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::cylinder(0.12, 0.40, true, [0.0, -0.80, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let emitter = EmitterParams {
        fuel: 3.2,
        temperature: 0.0,
        velocity: [0.0, 5.0, 0.0],
        velocity_rate: 2.5,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    // A tall box around the column, swirl + a gentle inward pull.
    let vortex = ForceParams {
        kind: ForceKind::Vortex,
        strength: 9.0,
        position: [0.0, -0.10, 0.0],
        size: [1.6, 2.2, 1.6],
        falloff: 0.7,
        axis: [0.0, 1.0, 0.0],
        radius: 0.42,
        pull: -0.35,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 1.6,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.10,
        temperature_dissipation: 1.0,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.29,
        turbulence_seed: 2_654_435_769,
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
    };
    let look = RenderParams {
        blackbody_ramp_position: 0.5,
        emission_strength: 0.0,
        ambient_light: 0.0,
        exposure: 2.6,
        ..RenderParams::default()
    };
    scene(&mut graph, shape, emitter, vec![vortex], sim, look);
    ranged(Document::new("vortex_spin", graph), 45, 135)
}

/// Simulation, one Shape and Emitter pair, the forces, then Render.
fn scene(
    graph: &mut Graph,
    shape: ShapeParams,
    emitter: EmitterParams,
    forces: Vec<ForceParams>,
    sim: SimulationParams,
    look: RenderParams,
) {
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape_node = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    link(graph, emitter_node, PinKind::Emitter, simulation);
    for force in forces {
        let force_node = graph
            .add_node(NodeKind::Force(force))
            .expect("a force always fits");
        link(graph, force_node, PinKind::Force, simulation);
    }
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(graph, simulation, PinKind::Simulation, render_node);
}

/// The plume, with or without the two forces.
fn document(name: &str, forces: bool) -> Document {
    let shape = ShapeParams::sphere(0.3, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 14.0,
        temperature: 0.35,
        velocity: [0.0, 2.6, 0.0],
        velocity_rate: 1.6,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.4,
        vorticity_confinement: 1.5,
        turbulence: 0.43,
        smoke_dissipation: 0.02,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(3.0, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);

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

    if forces {
        // A line wind: a sideways push, strongest along a line up the plume.
        let line = graph
            .add_node(NodeKind::Force(ForceParams {
                kind: ForceKind::Line,
                strength: 3.4,
                position: [0.0, -0.2, 0.0],
                size: [1.6, 2.0, 1.6],
                direction: [1.0, 0.0, 0.0],
                length: 1.0,
                radius: 0.55,
                ..ForceParams::default()
            }))
            .expect("a force always fits");
        link(&mut graph, line, PinKind::Force, simulation);

        // A toroidal swirl: a ring around the plume that twists it.
        let ring = graph
            .add_node(NodeKind::Force(ForceParams {
                kind: ForceKind::Toroidal,
                strength: 2.6,
                position: [0.0, 0.35, 0.0],
                size: [1.6, 1.6, 1.6],
                axis: [0.0, 1.0, 0.0],
                radius: 0.45,
                swirl: 0.9,
                pull: 0.1,
                ..ForceParams::default()
            }))
            .expect("a force always fits");
        link(&mut graph, ring, PinKind::Force, simulation);
    }

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new(name, graph), 0, 110)
}

/// A plume pushed by a line wind and twisted by a toroidal swirl.
pub fn line_and_swirl_document() -> Document {
    document("line_and_swirl", true)
}

/// The same plume with both forces left out, for the comparison shot.
pub fn line_and_swirl_off_document() -> Document {
    document("line_and_swirl_off", false)
}

/// A plume whose emitter rate is pushed up and down by an oscillator, so the
/// smoke comes in pulses.
pub fn pulse_rate_document() -> Document {
    use crate::params::{ModulatorParams, WaveShape};

    let shape = ShapeParams::sphere(0.28, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 16.0,
        temperature: 0.5,
        velocity: [0.0, 2.6, 0.0],
        velocity_rate: 1.4,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.4,
        vorticity_confinement: 1.5,
        turbulence: 0.43,
        smoke_dissipation: 0.02,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(3.0, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);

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

    // The oscillator: one pulse a second, swinging the rate between 0 and twice
    // its typed value.
    let osc = graph
        .add_node(NodeKind::Modulator(ModulatorParams::oscillator(
            WaveShape::Sine,
            1.0,
            0.25,
            1.0,
        )))
        .expect("a modulator always fits");
    link(&mut graph, osc, PinKind::Modulator, emitter);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("pulse_rate", graph), 0, 110)
}
