//! The six smoke and mist presets of the library.

use crate::Document;
use crate::params::{ChannelMask, Falloff, ForceKind, ForceParams, ShapeParams, SimulationParams};

use super::library::{
    SEED, add_forces, base_sim, build, emitter, floor_box, smoke_look, soft_sphere,
};

/// A thin column of steam from a small vent.
pub fn steam_vent_document() -> Document {
    let shape = ShapeParams::cylinder(0.10, 0.14, true, [0.0, -0.95, 0.0])
        .with_falloff(Falloff::radial(0.03));
    let source = emitter(&shape, 7.0, 2.0, [0.0, 5.0, 0.0], 2.0);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 5.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.01,
        temperature_dissipation: 0.25,
        pressure_iterations: 18,
        turbulence: 0.90,
        confinement: 0.8,
        ..base_sim()
    };
    build(
        "steam_vent",
        vec![(shape, source)],
        sim,
        smoke_look(3.0, [0.10, 0.11, 0.13], [0.02, 0.02, 0.03]),
        (48, 138),
    )
}

/// A narrow spinning column of dust, wide at the floor, that never burns.
pub fn dust_devil_document() -> Document {
    let base = floor_box([0.34, 0.05, 0.34], -1.0);
    let base_source = emitter(&base, 6.0, 0.10, [0.0, 3.0, 0.0], 1.4);
    let shaft = ShapeParams::cylinder(0.09, 0.55, true, [0.0, -0.55, 0.0])
        .with_falloff(Falloff::radial(0.06));
    let shaft_source = emitter(&shaft, 5.0, 0.05, [0.0, 5.0, 0.0], 2.6);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 4.0,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.015,
        temperature_dissipation: 0.2,
        pressure_iterations: 18,
        turbulence: 0.72,
        confinement: 1.0,
        wind: [0.0, 0.0, 0.0],
        ..base_sim()
    };
    build(
        "dust_devil",
        vec![(base, base_source), (shaft, shaft_source)],
        sim,
        smoke_look(3.6, [0.10, 0.09, 0.07], [0.02, 0.02, 0.02]),
        (50, 140),
    )
}

/// Mist that falls from a wide lip and spreads at the bottom.
pub fn waterfall_mist_document() -> Document {
    let shape = ShapeParams::boxed([0.60, 0.08, 0.15], [0.0, 0.60, 0.0])
        .with_falloff(Falloff::radial(0.06));
    let source = emitter(&shape, 5.0, 0.2, [0.0, -1.0, 0.0], 1.5);
    let sim = SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, -2.0, 0.0],
        buoyancy: 0.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.05,
        temperature_dissipation: 1.0,
        pressure_iterations: 18,
        turbulence: 0.6,
        confinement: 0.8,
        ..base_sim()
    };
    build(
        "waterfall_mist",
        vec![(shape, source)],
        sim,
        smoke_look(3.0, [0.08, 0.10, 0.13], [0.01, 0.02, 0.03]),
        (40, 130),
    )
}

/// Cold fog that pours over the floor and sinks.
pub fn dry_ice_document() -> Document {
    let shape = floor_box([0.80, 0.08, 0.80], -1.0);
    let source = emitter(&shape, 26.0, 0.2, [0.0, 0.3, 0.0], 1.2);
    let sim = SimulationParams {
        domains: Vec::new(),
        gravity: [0.0, -0.6, 0.0],
        buoyancy: 0.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.02,
        temperature_dissipation: 0.3,
        pressure_iterations: 18,
        turbulence: 0.3,
        confinement: 0.6,
        ..base_sim()
    };
    build(
        "dry_ice",
        vec![(shape, source)],
        sim,
        smoke_look(3.6, [0.04, 0.06, 0.09], [0.01, 0.01, 0.02]),
        (80, 170),
    )
}

/// A thin column of smoke from a chimney, bent by the wind.
pub fn chimney_smoke_document() -> Document {
    let shape = ShapeParams::cylinder(0.09, 0.16, true, [0.0, -0.94, 0.0])
        .with_falloff(Falloff::radial(0.03));
    let source = emitter(&shape, 9.0, 2.5, [0.0, 6.0, 0.0], 1.8);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 5.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.01,
        temperature_dissipation: 0.2,
        pressure_iterations: 18,
        turbulence: 0.90,
        confinement: 0.9,
        wind: [0.25, 0.0, 0.0],
        ..base_sim()
    };
    build(
        "chimney_smoke",
        vec![(shape, source)],
        sim,
        smoke_look(3.6, [0.08, 0.09, 0.11], [0.02, 0.02, 0.03]),
        (55, 145),
    )
}

/// A thin pale ribbon that drifts sideways and curls.
pub fn ghost_wisp_document() -> Document {
    // A small source and a low rate: the wisp must stay thin.
    let shape = soft_sphere(0.09, [0.0, -0.30, 0.0]);
    let source = emitter(&shape, 8.0, 0.05, [0.5, 0.6, 0.0], 1.2);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.2,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.005,
        temperature_dissipation: 0.3,
        pressure_iterations: 18,
        turbulence: 0.04,
        confinement: 0.6,
        wind: [0.55, 0.12, 0.0],
        ..base_sim()
    };
    // A slow noise force curls the ribbon as the wind carries it.
    let curl = ForceParams {
        kind: ForceKind::Turbulence,
        strength: 3.0,
        scale: 0.40,
        speed: 1.0,
        octaves: 2,
        seed: SEED,
        mask: ChannelMask::velocity_only(),
        ..ForceParams::default()
    };
    let mut document = build(
        "ghost_wisp",
        vec![(shape, source)],
        sim,
        smoke_look(3.2, [0.05, 0.06, 0.09], [0.01, 0.01, 0.02]),
        (30, 120),
    );
    add_forces(&mut document, vec![curl]);
    document
}
