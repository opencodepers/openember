//! Runs a graph document's emitters, masks, colliders and forces against the
//! device solver.
//!
//! Every frame this module samples the emitters into three fields, density,
//! temperature and velocity, lets the volume masks scale them, and hands them
//! to the solver's field injection. The colliders clear the cells they own,
//! then the compiled forces run at every substep.

use std::path::Path;

use openember_core::{Grid, SimParams};
use openember_gpu::{ColliderField, FieldSource, ForceSpec, GpuSolver, MaskField};

use crate::solver::{AppSolver, CpuThread};
use openember_graph::colliders::voxelise;
use openember_graph::{
    ColliderParams, CompiledForce, EmitterSource, ForceKind, MaskGrid, Timeline,
    emitter_fields_over,
};

/// Frames a graph preset runs before the window shows it.
pub(crate) const SEED_FRAMES: u64 = 3;

/// One collider as the solver takes it: its solid mask and its one-way axis.
pub(crate) struct SolidField {
    /// 1.0 solid, 0.0 free, row-major over the grid.
    pub solid: Vec<f32>,
    /// Blocks only flow that moves along this axis.
    pub one_way: Option<[f32; 3]>,
    /// Feel of the surface: bounce, friction and kill on contact.
    pub feel: (f32, f32, bool),
    /// Downward pull near the surface.
    pub gravity: f32,
}

impl SolidField {
    fn field(&self) -> ColliderField<'_> {
        ColliderField::new(&self.solid, self.one_way)
            .with_feel(self.feel.0, self.feel.1, self.feel.2)
            .with_gravity(self.gravity)
    }
}

/// Everything one graph preset runs.
pub(crate) struct GraphScene<'a> {
    /// Active emitter sources.
    pub emitters: &'a [EmitterSource],
    /// Keys of the scene, so a moving shape is read at each substep.
    pub timeline: &'a Timeline,
    /// Compiled forces.
    pub forces: &'a [CompiledForce],
    /// Per-cell volume masks, one per chain.
    pub masks: &'a [MaskGrid],
    /// Product of the force-channel masks, for the force strengths.
    pub force_scale: f32,
    /// Solid masks, one per collider.
    pub colliders: &'a [SolidField],
}

/// Voxelises every collider of a document onto `grid`.
pub(crate) fn load_colliders(
    grid: Grid,
    colliders: &[ColliderParams],
    root: Option<&Path>,
) -> Result<Vec<SolidField>, String> {
    let masks = voxelise(grid, colliders, root).map_err(|error| error.to_string())?;
    Ok(colliders
        .iter()
        .zip(masks)
        .map(|(collider, solid)| SolidField {
            solid,
            one_way: collider.one_way.then_some(collider.normal),
            feel: (collider.bounce, collider.friction, collider.kill_on_contact),
            gravity: collider.gravity,
        })
        .collect())
}

/// Kind codes of the solver's force pass.
fn kind_code(kind: ForceKind) -> u32 {
    match kind {
        ForceKind::Turbulence => 0,
        ForceKind::Wind => 1,
        ForceKind::Vortex => 2,
        ForceKind::Drag => 3,
        ForceKind::Line => 4,
        ForceKind::Toroidal => 5,
        ForceKind::Point => 6,
        ForceKind::VectorField => 7,
        ForceKind::Vorticles => 8,
    }
}

/// The forces that act on the smoke volume. A force set to particle mode only
/// stays out of the solver, the EmberGen Mode row.
fn solver_forces(forces: &[CompiledForce]) -> impl Iterator<Item = &CompiledForce> {
    forces.iter().filter(|force| force.mode.hits_volume())
}

/// One compiled force as the solver takes it. The solver fills `dt` and
/// `cell` itself.
fn spec(force: &CompiledForce, time: f32, scale: f32) -> ForceSpec {
    ForceSpec {
        kind: kind_code(force.kind),
        mask: force.mask.bits(),
        octaves: force.octaves.clamp(1, 4),
        pull: force.pull,
        size: [force.size[0], force.size[1], force.size[2], force.falloff],
        strength: force.strength * scale,
        scale: force.scale,
        speed: force.speed,
        radius: force.radius,
        centre: [force.centre[0], force.centre[1], force.centre[2], 0.0],
        axis: [force.axis[0], force.axis[1], force.axis[2], 0.0],
        seed: force.seed,
        time,
        dt: 0.0,
        cell: 0.0,
        falloff_mode: force.falloff_mode.code(),
        falloff_shape: force.falloff_shape.code(),
        region_kind: force.region.kind,
        vorticles: force.vorticles,
        spin: force.spin,
        length: force.length,
        swirl: force.swirl,
        vorticle_size: force.vorticle_size,
        region_centre: [
            force.region.centre[0],
            force.region.centre[1],
            force.region.centre[2],
            0.0,
        ],
        region_size: [
            force.region.size[0],
            force.region.size[1],
            force.region.size[2],
            force.region.softness,
        ],
        region_axis: [
            force.region.axis[0],
            force.region.axis[1],
            force.region.axis[2],
            0.0,
        ],
    }
}

/// Samples the emitters at every substep moment of `frame`, masks them,
/// injects them, clears the colliders, and steps once with every force applied
/// at each substep.
pub(crate) fn step(
    solver: &mut AppSolver,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    time: f32,
    frame: f32,
) -> Result<(), String> {
    match solver {
        AppSolver::Cpu(cpu) => step_cpu(cpu, grid, scene, sim, time, frame),
        AppSolver::Gpu(solver) => step_gpu(solver, grid, scene, sim, time, frame),
    }
}

/// One frame on the device solver.
pub(crate) fn step_gpu(
    solver: &mut GpuSolver,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    time: f32,
    frame: f32,
) -> Result<(), String> {
    let fields = emitter_fields_over(
        grid,
        scene.emitters,
        scene.timeline,
        frame,
        sim.substeps,
        time,
    );
    let source = FieldSource {
        min: fields.min,
        size: fields.size,
        density: &fields.density,
        temperature: &fields.temperature,
        velocity: &fields.velocity,
        weight: &fields.weight,
    };
    solver
        .inject_fields(&source)
        .map_err(|error| error.to_string())?;
    let masks: Vec<MaskField<'_>> = scene
        .masks
        .iter()
        .filter(|mask| mask.channels != 0)
        .map(|mask| MaskField {
            factor: &mask.factor,
            channels: mask.channels,
        })
        .collect();
    solver
        .apply_masks(&masks)
        .map_err(|error| error.to_string())?;
    let solid: Vec<ColliderField<'_>> = scene.colliders.iter().map(SolidField::field).collect();
    solver
        .apply_colliders(&solid)
        .map_err(|error| error.to_string())?;
    let mut specs: Vec<ForceSpec> = solver_forces(scene.forces)
        .map(|force| spec(force, time, scene.force_scale))
        .collect();
    // An emitter's own forces run over that emitter's region only, so the same
    // Force node reads the same way here as it does on the Simulation.
    for emitter in scene
        .emitters
        .iter()
        .filter(|emitter| emitter.is_active(time))
    {
        let (min, max) = openember_graph::sample::bounds(&emitter.shape);
        let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
        for force in solver_forces(&emitter.forces) {
            let mut regional = force.clone();
            regional.centre = emitter.shape.position;
            regional.size = size;
            regional.falloff = 0.6;
            specs.push(spec(&regional, time, scene.force_scale));
        }
    }
    solver
        .step_with_forces(sim, &specs)
        .map_err(|error| error.to_string())
}

/// One frame on the CPU reference solver: sample the emitters, apply masks
/// and colliders, inject into the host fields, then step with every force at
/// each substep. Mirrors the browser engine and the GPU path.
fn step_cpu(
    cpu: &mut CpuThread,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    time: f32,
    frame: f32,
) -> Result<(), String> {
    let fields = emitter_fields_over(
        grid,
        scene.emitters,
        scene.timeline,
        frame,
        sim.substeps,
        time,
    );
    let fuel_target = fields.density.clone();
    let [nx, ny, nz] = grid.size;
    if !fields.size.contains(&0) {
        for z in 0..fields.size[2] {
            for y in 0..fields.size[1] {
                for x in 0..fields.size[0] {
                    let cx = fields.min[0] + x;
                    let cy = fields.min[1] + y;
                    let cz = fields.min[2] + z;
                    if cx >= nx || cy >= ny || cz >= nz {
                        continue;
                    }
                    let source = x as usize
                        + fields.size[0] as usize
                            * (y as usize + fields.size[1] as usize * z as usize);
                    let index = (cx + nx * (cy + ny * cz)) as usize;
                    let w = fields.weight[source].clamp(0.0, 1.0);
                    if w <= 0.0 {
                        continue;
                    }
                    let density = fields.density[source];
                    let temperature = fields.temperature[source];
                    let velocity = fields.velocity[source];
                    cpu.volume.density[index] += (density - cpu.volume.density[index]) * w;
                    let fuel = cpu.solver.fuel_mut();
                    fuel[index] += (fuel_target[source] - fuel[index]) * w;
                    if w > 0.0 && density > 0.0 {
                        cpu.solver.age_mut()[index] = 0.0;
                    }
                    cpu.volume.temperature[index] +=
                        (temperature - cpu.volume.temperature[index]) * w;
                    for axis in 0..3 {
                        cpu.volume.velocity[index][axis] +=
                            (velocity[axis] - cpu.volume.velocity[index][axis]) * w;
                    }
                }
            }
        }
    }
    // Simulation masks act on the whole solved field after injection, the
    // same order as the GPU pass (inject, masks, colliders). Fuel stays
    // unmasked, as on the device inject pass.
    let cells = grid.cell_count();
    for mask in scene.masks {
        if mask.factor.len() != cells {
            continue;
        }
        for index in 0..cells {
            let factor = mask.factor[index];
            if mask.channels & 1 != 0 {
                cpu.volume.density[index] *= factor;
            }
            if mask.channels & 2 != 0 {
                cpu.volume.temperature[index] *= factor;
            }
            for (axis, value) in cpu.volume.velocity[index].iter_mut().enumerate() {
                if mask.channels & (4 << axis) != 0 {
                    *value *= factor;
                }
            }
        }
    }
    // Collider cells and their surface feel: solid cells clear entering flow
    // (one-way colliders keep flow along the allowed direction), free cells
    // next to a solid bounce, lose friction, feel gravity and can kill smoke.
    const GRAVITY_PER_PASS: f32 = 0.02;
    let cell = grid.cell_size;
    let size = [nx as usize, ny as usize, nz as usize];
    let index_of = |x: i32, y: i32, z: i32| -> Option<usize> {
        if x < 0 || y < 0 || z < 0 || x >= nx as i32 || y >= ny as i32 || z >= nz as i32 {
            return None;
        }
        Some(x as usize + nx as usize * (y as usize + ny as usize * z as usize))
    };
    for solid in scene.colliders {
        if solid.solid.len() != cells {
            continue;
        }
        let is_solid = |x: i32, y: i32, z: i32| -> bool {
            index_of(x, y, z).is_some_and(|i| solid.solid[i] > 0.5)
        };
        for z in 0..nz as i32 {
            for y in 0..ny as i32 {
                for x in 0..nx as i32 {
                    let Some(index) = index_of(x, y, z) else {
                        continue;
                    };
                    if solid.solid[index] > 0.5 {
                        if let Some(n) = solid.one_way {
                            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                            if len > 1.0e-6 {
                                let n = [n[0] / len, n[1] / len, n[2] / len];
                                let v = cpu.volume.velocity[index];
                                let along = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
                                if along > 0.0 {
                                    cpu.volume.velocity[index] = [
                                        v[0] - n[0] * along,
                                        v[1] - n[1] * along,
                                        v[2] - n[2] * along,
                                    ];
                                    cpu.volume.density[index] = 0.0;
                                    cpu.volume.temperature[index] = 0.0;
                                }
                                continue;
                            }
                        }
                        cpu.volume.density[index] = 0.0;
                        cpu.volume.temperature[index] = 0.0;
                        cpu.volume.velocity[index] = [0.0; 3];
                        cpu.solver.fuel_mut()[index] = 0.0;
                        cpu.solver.age_mut()[index] = 0.0;
                        continue;
                    }
                    let mut touch: Option<(usize, f32)> = None;
                    if is_solid(x + 1, y, z) {
                        touch = Some((0, 1.0));
                    } else if is_solid(x - 1, y, z) {
                        touch = Some((0, -1.0));
                    } else if is_solid(x, y + 1, z) {
                        touch = Some((1, 1.0));
                    } else if is_solid(x, y - 1, z) {
                        touch = Some((1, -1.0));
                    } else if is_solid(x, y, z + 1) {
                        touch = Some((2, 1.0));
                    } else if is_solid(x, y, z - 1) {
                        touch = Some((2, -1.0));
                    }
                    let Some((axis, sign)) = touch else {
                        continue;
                    };
                    let bounce = solid.feel.0.clamp(0.0, 1.0);
                    let keep = 1.0 - solid.feel.1.clamp(0.0, 1.0);
                    let mut v = cpu.volume.velocity[index];
                    let normal = v[axis] * sign;
                    if normal > 0.0 && bounce > 0.0 {
                        v[axis] = -normal * bounce;
                    }
                    for (other, value) in v.iter_mut().enumerate() {
                        if other != axis {
                            *value *= keep;
                        }
                    }
                    if solid.gravity > 0.0 {
                        v[1] -= solid.gravity * GRAVITY_PER_PASS;
                    }
                    cpu.volume.velocity[index] = v;
                    if solid.feel.2 {
                        cpu.volume.density[index] = 0.0;
                        cpu.volume.temperature[index] = 0.0;
                    }
                }
            }
        }
    }
    let mut forces: Vec<CompiledForce> = solver_forces(scene.forces).cloned().collect();
    // Emitter-local volume forces act over that emitter's shape box only.
    for emitter in scene
        .emitters
        .iter()
        .filter(|emitter| emitter.is_active(time))
    {
        let (min, max) = openember_graph::sample::bounds(&emitter.shape);
        let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
        for force in solver_forces(&emitter.forces) {
            let mut regional = force.clone();
            regional.centre = emitter.shape.position;
            regional.size = size;
            regional.falloff = 0.6;
            forces.push(regional);
        }
    }
    let force_scale = scene.force_scale;
    cpu.solver
        .step_with_substep_hook(&mut cpu.volume, sim, |vol, dt| {
            openember_graph::volume_forces::apply_volume_forces(
                vol,
                &forces,
                force_scale,
                time,
                dt,
                cell,
                size,
            );
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Runs `frames` frames of a graph preset, with no readback.
pub(crate) fn seed(
    solver: &mut AppSolver,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    frames: u64,
) -> Result<(), String> {
    for frame in 0..frames {
        step(
            solver,
            grid,
            scene,
            sim,
            frame as f32 * sim.dt,
            frame as f32,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{
        Document, ForceKind, ForceMode, ForceParams, Graph, NodeKind, Pin, PinKind, PinRef,
    };

    #[test]
    fn the_solver_sees_only_volume_and_both_mode_forces() {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        for (mode, seed) in [
            (ForceMode::Volume, 1u32),
            (ForceMode::Particles, 2u32),
            (ForceMode::Both, 3u32),
        ] {
            let force = graph
                .add_node(NodeKind::Force(ForceParams {
                    kind: ForceKind::Wind,
                    mode,
                    seed,
                    ..ForceParams::default()
                }))
                .expect("force");
            graph
                .add_link(
                    PinRef::new(force, Pin::output(PinKind::Force)),
                    PinRef::new(sim, Pin::input(PinKind::Force)),
                )
                .expect("link");
        }
        let compiled = Document::new("modes", graph).compile().expect("compiles");
        let seen: Vec<ForceMode> = solver_forces(&compiled.forces)
            .map(|force| force.mode)
            .collect();
        assert_eq!(seen, vec![ForceMode::Volume, ForceMode::Both]);
    }

    #[test]
    fn wind_vortex_and_drag_reach_the_solver_spec() {
        let build = |params: ForceParams| {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(Default::default()))
                .expect("sim");
            let force = graph.add_node(NodeKind::Force(params)).expect("force");
            graph
                .add_link(
                    PinRef::new(force, Pin::output(PinKind::Force)),
                    PinRef::new(sim, Pin::input(PinKind::Force)),
                )
                .expect("link");
            Document::new("spec", graph)
                .compile()
                .expect("compiles")
                .forces
                .remove(0)
        };
        let wind = spec(
            &build(ForceParams {
                kind: ForceKind::Wind,
                strength: 2.0,
                direction: [0.0, 1.0, 0.0],
                size: [2.0, 2.0, 2.0],
                falloff: 0.6,
                ..ForceParams::default()
            }),
            0.5,
            2.0,
        );
        assert_eq!(wind.kind, 1);
        assert_eq!(wind.axis[..3], [0.0, 1.0, 0.0]);
        assert_eq!(wind.strength, 4.0, "strength times the force scale");
        assert_eq!(wind.size, [2.0, 2.0, 2.0, 0.6]);
        let vortex = spec(
            &build(ForceParams {
                kind: ForceKind::Vortex,
                radius: 1.25,
                pull: -0.5,
                ..ForceParams::default()
            }),
            0.0,
            1.0,
        );
        assert_eq!(vortex.kind, 2);
        assert_eq!(vortex.radius, 1.25);
        assert_eq!(vortex.pull, -0.5);
        let drag = spec(
            &build(ForceParams {
                kind: ForceKind::Drag,
                strength: 3.0,
                mask: openember_graph::ChannelMask::velocity_only(),
                ..ForceParams::default()
            }),
            0.0,
            1.0,
        );
        assert_eq!(drag.kind, 3);
        assert_eq!(drag.strength, 3.0);
        assert_eq!(drag.mask, 28, "velocity channels only");
        assert_eq!(args_kinds(), [1, 2, 3]);
    }

    fn args_kinds() -> [u32; 3] {
        [
            kind_code(ForceKind::Wind),
            kind_code(ForceKind::Vortex),
            kind_code(ForceKind::Drag),
        ]
    }
}
