//! Two dense presets made for the isosurface pass: a thick flame on a floor
//! and a smoke ball with a hard edge.

use crate::Document;
use crate::params::SimulationParams;

use super::library::{base_sim, build, emitter, fire_look, floor_box, smoke_look, soft_sphere};

/// A broad, hot, dense flame that sits on the floor.
pub fn thick_flame_floor_document() -> Document {
    let shape = floor_box([0.80, 0.12, 0.80], -0.56);
    let source = emitter(&shape, 26.0, 3.4, [0.0, 0.7, 0.0], 1.4);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 3.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.03,
        temperature_dissipation: 0.45,
        pressure_iterations: 20,
        turbulence: 0.54,
        confinement: 0.7,
        ..base_sim()
    };
    build(
        "thick_flame_floor",
        vec![(shape, source)],
        sim,
        fire_look(2.1, 1.4, 1.4),
        (28, 118),
    )
}

/// A compact, dense ball of smoke that keeps a hard edge.
pub fn smoke_ball_hard_document() -> Document {
    let shape = soft_sphere(0.24, [0.0, 0.10, 0.0]);
    let source = emitter(&shape, 30.0, 0.05, [0.0, 0.35, 0.0], 3.0);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 0.6,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.001,
        temperature_dissipation: 0.9,
        pressure_iterations: 18,
        turbulence: 0.11,
        confinement: 0.5,
        ..base_sim()
    };
    build(
        "smoke_ball_hard",
        vec![(shape, source)],
        sim,
        smoke_look(3.4, [0.24, 0.25, 0.28], [0.05, 0.05, 0.06]),
        (28, 108),
    )
}

/// A tall hot flame with a clear orange core, made for the isosurface pass.
pub fn hot_flame_iso_document() -> Document {
    let shape = soft_sphere(0.16, [0.0, -0.78, 0.0]);
    let source = emitter(&shape, 10.0, 4.2, [0.0, 2.0, 0.0], 1.2);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 4.5,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.06,
        temperature_dissipation: 0.10,
        pressure_iterations: 20,
        turbulence: 0.81,
        confinement: 0.8,
        ..base_sim()
    };
    let mut look = fire_look(2.4, 1.6, 0.8);
    look.iso_threshold = 0.42;
    build("hot_flame_iso", vec![(shape, source)], sim, look, (40, 130))
}

/// A thick smoke column with folds, made for the isosurface pass.
pub fn thick_smoke_iso_document() -> Document {
    let shape = floor_box([0.26, 0.10, 0.26], -0.82);
    let source = emitter(&shape, 14.0, 0.10, [0.0, 1.6, 0.0], 1.6);
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.8,
        vorticity_confinement: 1.6,
        smoke_dissipation: 0.004,
        temperature_dissipation: 0.9,
        pressure_iterations: 20,
        turbulence: 0.50,
        confinement: 1.0,
        ..base_sim()
    };
    let mut look = smoke_look(2.6, [0.20, 0.22, 0.26], [0.03, 0.03, 0.04]);
    look.iso_threshold = 0.20;
    build(
        "thick_smoke_iso",
        vec![(shape, source)],
        sim,
        look,
        (92, 170),
    )
}
