//! The three collider presets: a floor plane, a box in a plume and a sphere in
//! a wind stream.

use crate::params::{
    ColliderParams, EmitterParams, Falloff, RenderParams, ShapeParams, SimulationParams,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::{base_sim, emitter, floor_box, smoke_look};
use super::{link, ranged};

/// Turbulence seed the other library presets share.
const SEED: u32 = 2_654_435_769;

/// Links a simulation, one source, one collider and a render node together.
fn scene(
    name: &str,
    sim: SimulationParams,
    shape: ShapeParams,
    source: EmitterParams,
    collider: ColliderParams,
    look: RenderParams,
) -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape_node = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, shape_node, PinKind::Shape, emitter_node);
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    let collider_node = graph
        .add_node(NodeKind::Collider(collider))
        .expect("a collider always fits");
    link(&mut graph, collider_node, PinKind::Collider, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    Document::new(name, graph)
}

/// Grey smoke that spreads along a floor plane.
pub fn smoke_floor_plane_document() -> Document {
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.1,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.02,
        temperature_dissipation: 0.8,
        pressure_iterations: 18,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.20,
        turbulence_seed: SEED,
        confinement: 0.4,
        ..base_sim()
    };
    let shape = floor_box([0.55, 0.06, 0.55], -0.48);
    let source = emitter(&shape, 24.0, 0.15, [0.0, 0.8, 0.0], 0.8);
    let collider = ColliderParams {
        kind: crate::params::ColliderKind::Plane,
        position: [0.0, -0.62, 0.0],
        radius: 0.02,
        friction: 0.6,
        ..ColliderParams::default()
    };
    let look = smoke_look(3.6, [0.20, 0.22, 0.26], [0.05, 0.05, 0.06]);
    ranged(
        scene("smoke_floor_plane", sim, shape, source, collider, look),
        30,
        120,
    )
}

/// A hot plume that splits around a box and closes above it.
///
/// The source is a ring on the floor around the box, so two tongues climb the
/// box sides and the box itself stays a dark gap in the middle of the still.
pub fn plume_around_box_document() -> Document {
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.02,
        temperature_dissipation: 0.6,
        pressure_iterations: 20,
        substeps: 3,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.36,
        turbulence_seed: SEED,
        confinement: 0.6,
        ..base_sim()
    };
    let shape =
        ShapeParams::torus(0.52, 0.10, [0.0, -0.58, 0.0]).with_falloff(Falloff::radial(0.05));
    let source = emitter(&shape, 22.0, 3.0, [0.0, 1.1, 0.0], 1.8);
    let collider =
        ColliderParams::boxed([0.66, 0.66, 0.66], [0.0, -0.28, 0.0]).with_feel(0.2, 0.5, false);
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 1.6,
        emission_strength: 0.9,
        exposure: 2.4,
        ..RenderParams::default()
    };
    ranged(
        scene("plume_around_box", sim, shape, source, collider, look),
        35,
        125,
    )
}

/// A wind stream that leaves a wake behind a sphere.
///
/// A wide, slow inlet fills the box from the left; the sphere is large enough
/// to leave a dark hole and a wake in the still.
pub fn wind_past_sphere_document() -> Document {
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.15,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.01,
        temperature_dissipation: 0.6,
        pressure_iterations: 20,
        substeps: 2,
        grid_resolution: 128,
        frame_rate: 60.0,
        turbulence: 0.03,
        turbulence_seed: SEED,
        confinement: 0.8,
        wind: [0.0, 0.0, 0.0],
        ..base_sim()
    };
    let shape = ShapeParams::boxed([0.08, 0.24, 0.50], [-0.72, -0.06, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let source = emitter(&shape, 18.0, 0.2, [1.4, 0.0, 0.0], 3.0);
    let collider = ColliderParams::sphere(0.46, [0.05, -0.06, 0.0]).with_feel(0.1, 0.4, false);
    let look = smoke_look(3.2, [0.18, 0.20, 0.24], [0.04, 0.04, 0.05]);
    ranged(
        scene("wind_past_sphere", sim, shape, source, collider, look),
        30,
        110,
    )
}

/// A soft source on the left, for the wind preset.
#[allow(dead_code)]
fn inlet(radius: f32, position: [f32; 3]) -> ShapeParams {
    ShapeParams::sphere(radius, position).with_falloff(Falloff::radial(radius * 0.6))
}

/// A plume that rises into a sphere collider, so the smoke wraps around it.
/// The collider is a mesh collider that takes its shape from a primitive, and
/// its preview is on so the sphere shows in the viewport before a run.
pub fn smoke_hits_sphere_document() -> Document {
    let shape = ShapeParams::sphere(0.26, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 14.0,
        temperature: 0.6,
        velocity: [0.0, 1.9, 0.0],
        velocity_rate: 1.5,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.2,
        vorticity_confinement: 1.5,
        turbulence: 0.40,
        pressure_iterations: 18,
        ..base_sim()
    };
    let mut collider = ColliderParams::primitive(
        ShapeParams::sphere(0.55, [0.0, 0.05, 0.0]),
        [0.0, 0.05, 0.0],
    );
    collider.bounce = 0.35;
    collider.friction = 0.45;
    collider.colour = [0.30, 0.70, 1.0];
    collider.preview = true;
    let look: RenderParams = smoke_look(3.2, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);
    scene("smoke_hits_sphere", sim, shape, source, collider, look)
}
