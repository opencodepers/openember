//! Two presets that a Mask node makes: a plume cut in half and an explosion
//! with its middle hollowed out.
//!
//! Both cut **density only**, so the heat of the gas stays where it was. The
//! mask carries its own shape, so nothing is linked into its shape input and
//! nothing else can move the cut.

use crate::Document;
use crate::params::{
    EmitterParams, Falloff, MaskChannel, RenderParams, ShapeParams, SimulationParams,
    VolumeMaskParams,
};
use crate::pin::PinKind;
use crate::{Graph, NodeKind};

use super::library::{base_sim, fire_look, smoke_look};
use super::{link, ranged};

/// A mask that wipes the density inside a sphere or a box.
fn cut(shape: ShapeParams, strength: f32, invert: bool, softness: f32) -> VolumeMaskParams {
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength,
        invert,
        shape,
    };
    mask.set_softness(softness);
    mask
}

/// A graph with one source and one mask, linked to the Simulation node.
fn masked_graph(
    name: &str,
    sim: SimulationParams,
    shape: ShapeParams,
    source: EmitterParams,
    mask: VolumeMaskParams,
    look: RenderParams,
    range: (u32, u32),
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
    let mask_node = graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask always fits");
    link(&mut graph, mask_node, PinKind::Mask, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new(name, graph), range.0, range.1)
}

/// A plume that rises from a vent until a box mask wipes its right half, so
/// only the left of the column survives and the plume leans as it climbs.
pub fn half_room_document() -> Document {
    // A wide, slow vent: a thin column is lost at card size, and the cut only
    // reads when there is a broad face of smoke to cut.
    let shape = ShapeParams::cylinder(0.26, 0.16, true, [0.0, -0.95, 0.0])
        .with_falloff(Falloff::radial(0.08));
    let source = EmitterParams {
        fuel: 26.0,
        temperature: 0.4,
        velocity: [0.0, 4.0, 0.0],
        velocity_rate: 2.6,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 5.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.010,
        temperature_dissipation: 0.4,
        pressure_iterations: 18,
        turbulence: 0.90,
        confinement: 0.8,
        ..base_sim()
    };
    // Half of the room: a box from the middle of the domain to its +x wall.
    // A box `size` is the full extent, so these are twice the half-extents.
    let room = ShapeParams::boxed([1.20, 2.16, 2.16], [0.60, 0.0, 0.0]);
    masked_graph(
        "half_room",
        sim,
        shape,
        source,
        cut(room, 0.0, false, 0.12),
        smoke_look(3.4, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]),
        (40, 130),
    )
}

/// A hot ball whose core is drained of heat, so the middle is dark and the
/// shell still glows.
///
/// The mask cuts **heat**, not density: the gas stays, the glow goes. It sits
/// just inside the source and runs every step, so the hole holds while the
/// ball expands.
pub fn hollow_fire_document() -> Document {
    let shape = ShapeParams::sphere(0.40, [0.0, -0.05, 0.0]).with_falloff(Falloff::radial(0.18));
    let source = EmitterParams {
        duration: Some(0.30),
        fuel: 6.0,
        temperature: 4.0,
        // It must stay a compact ball: a blast that expands past the cut has
        // no hole left to show.
        velocity: [0.0, 0.3, 0.0],
        velocity_rate: 0.6,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.5,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.06,
        temperature_dissipation: 0.25,
        pressure_iterations: 20,
        turbulence: 0.09,
        confinement: 1.0,
        substeps: 2,
        ..base_sim()
    };
    // The cut sits in the middle of the ball and is smaller than it, so a
    // shell of glowing gas is left around a dark core.
    // Heat alone leaves the front of the ball glowing over the hole, so the cut
    // takes the smoke as well: the hole is then visible from the side.
    // The cut is nearly as big as the ball, so only a thin rim of gas survives
    // and the middle reads as a hole from any side.
    let core = ShapeParams::sphere(0.30, [0.0, 0.0, 0.0]);
    let mut mask = cut(core, 0.0, false, 0.08);
    mask.channel = MaskChannel::Both;
    masked_graph(
        "hollow_fire",
        sim,
        shape,
        source,
        mask,
        fire_look(1.0, 0.7, 1.1),
        (14, 110),
    )
}

/// An explosion that a sphere mask hollows out: the dense middle is wiped, so
/// the blast burns as a shell with a dark hole in its core.
///
/// The burst follows the plain `explosion_box` preset, and the mask sits just
/// inside the source, so the hole is punched while the ball is still bright.
pub fn ball_cut_document() -> Document {
    let shape = ShapeParams::sphere(0.35, [0.0, -0.10, 0.0]).with_falloff(Falloff::radial(0.20));
    // A short burst, so the blast expands instead of running as a jet.
    let source = EmitterParams {
        duration: Some(0.14),
        fuel: 7.0,
        // Only a little heat: the glow would fill the hole the mask cuts.
        temperature: 0.3,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 3.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 1.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.08,
        temperature_dissipation: 0.4,
        pressure_iterations: 20,
        turbulence: 0.18,
        confinement: 1.0,
        substeps: 2,
        ..base_sim()
    };
    let core = ShapeParams::sphere(0.30, [0.0, 0.02, 0.0]);
    masked_graph(
        "ball_cut",
        sim,
        shape,
        source,
        cut(core, 0.02, false, 0.08),
        smoke_look(2.6, [0.12, 0.10, 0.09], [0.03, 0.02, 0.02]),
        (20, 110),
    )
}
