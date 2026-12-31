//! The three force presets: a vortex plume, a wind gust and a noise burst.
//! All three start from a jet on the floor, so the force is the difference.

use crate::params::{
    ChannelMask, EmitterParams, Falloff, ForceKind, ForceParams, RenderParams, ShapeParams,
    SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::{link, ranged};

/// Turbulence seed that the frozen `SimParams::default` uses.
const SEED: u32 = 2_654_435_769;

/// The jet every force preset starts from. `ignition_temperature` is 0, so
/// the emitted fuel burns as soon as it lands.
fn jet_sim() -> SimulationParams {
    SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, 0.0, 0.0],
        buoyancy: 3.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.20,
        temperature_dissipation: 0.9,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.54,
        turbulence_seed: SEED,
        confinement: 1.0,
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

/// A wide flat box on the floor, the same source the box jet uses.
fn jet_shape() -> ShapeParams {
    ShapeParams::boxed([0.55, 0.10, 0.55], [0.0, -1.00, 0.0]).with_falloff(Falloff::radial(0.05))
}

fn jet_emitter(shape: ShapeParams) -> EmitterParams {
    EmitterParams {
        // Old fuel times old temperature: the same density as before.
        fuel: 2.2,
        temperature: 2.2,
        velocity: [0.0, 4.0, 0.0],
        velocity_rate: 3.0,
        shape,
        ..EmitterParams::default()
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

/// A tall thin jet with a vortex and a slow noise force, so the column twists.
pub fn vortex_plume_document() -> Document {
    let mut graph = Graph::default();
    let shape = ShapeParams::cylinder(0.10, 0.45, true, [0.0, -0.75, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let emitter = EmitterParams {
        fuel: 3.0,
        temperature: 3.0,
        velocity: [0.0, 6.0, 0.0],
        velocity_rate: 3.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    // A tight, strong swirl at the base of the column.
    let vortex = ForceParams {
        kind: ForceKind::Vortex,
        strength: 8.0,
        position: [0.0, -0.55, 0.0],
        axis: [0.0, 1.0, 0.0],
        radius: 0.30,
        octaves: 1,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    // A slow noise force bends the swirl, so the twist is not a clean spiral.
    let twist = ForceParams {
        kind: ForceKind::Turbulence,
        strength: 2.5,
        scale: 0.25,
        speed: 1.2,
        octaves: 2,
        seed: SEED,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.5,
        turbulence: 0.45,
        vorticity_confinement: 3.0,
        confinement: 0.6,
        ..jet_sim()
    };
    scene(
        &mut graph,
        shape,
        emitter,
        vec![vortex, twist],
        sim,
        render(2.2, 0.8, 1.2),
    );
    ranged(Document::new("vortex_plume", graph), 40, 130)
}

/// The jet with a steady wind that bends it to one side.
pub fn wind_gust_document() -> Document {
    let mut graph = Graph::default();
    let wind = ForceParams {
        kind: ForceKind::Wind,
        strength: 2.5,
        direction: [1.0, 0.0, 0.0],
        radius: 1.0,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    // More lift than the plain jet, so the wind bends it instead of flattening
    // it against the floor.
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.8,
        turbulence: 0.32,
        ..jet_sim()
    };
    scene(
        &mut graph,
        jet_shape(),
        jet_emitter(jet_shape()),
        vec![wind],
        sim,
        render(2.2, 0.8, 1.2),
    );
    ranged(Document::new("wind_gust", graph), 45, 135)
}

/// The jet with a fast noise force that breaks it into puffs.
pub fn noise_burst_document() -> Document {
    let mut graph = Graph::default();
    let noise = ForceParams {
        kind: ForceKind::Turbulence,
        strength: 6.0,
        scale: 0.30,
        speed: 1.5,
        octaves: 3,
        seed: SEED,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    // No turbulence of its own: the noise force is the only stirring.
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.0,
        turbulence: 0.18,
        vorticity_confinement: 1.5,
        ..jet_sim()
    };
    scene(
        &mut graph,
        jet_shape(),
        jet_emitter(jet_shape()),
        vec![noise],
        sim,
        render(2.2, 0.8, 1.2),
    );
    ranged(Document::new("noise_burst", graph), 25, 115)
}
