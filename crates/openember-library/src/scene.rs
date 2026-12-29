//! Runs a graph document's emitters (the same code the app uses), masks, colliders and forces against the
//! device solver.
//!
//! Every frame this module samples the emitters into three fields, density,
//! temperature and velocity, lets the volume masks scale them, and hands them
//! to the solver's field injection. The colliders clear the cells they own,
//! then the compiled forces run at every substep.

use std::path::Path;

use openember_core::{Grid, SimParams};
use openember_gpu::{ColliderField, FieldSource, ForceSpec, GpuSolver, MaskField};
use openember_graph::colliders::voxelise;
use openember_graph::{
    ColliderParams, CompiledForce, EmitterSource, ForceKind, MaskGrid, emitter_fields,
};

/// Frames a graph preset runs before the window shows it.
pub const SEED_FRAMES: u64 = 3;

/// One collider as the solver takes it: its solid mask and its one-way axis.
pub struct SolidField {
    /// 1.0 solid, 0.0 free, row-major over the grid.
    pub solid: Vec<f32>,
    /// Blocks only flow that moves along this axis.
    pub one_way: Option<[f32; 3]>,
    /// Feel of the surface: bounce, friction and kill on contact.
    pub feel: (f32, f32, bool),
}

impl SolidField {
    fn field(&self) -> ColliderField<'_> {
        ColliderField::new(&self.solid, self.one_way).with_feel(
            self.feel.0,
            self.feel.1,
            self.feel.2,
        )
    }
}

/// Everything one graph preset runs.
pub struct GraphScene<'a> {
    /// Active emitter sources.
    pub emitters: &'a [EmitterSource],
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
pub fn load_colliders(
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

/// Samples the emitters at `time` seconds, masks them, injects them, clears
/// the colliders, and steps once with every force applied at each substep.
pub fn step(
    solver: &mut GpuSolver,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    time: f32,
) -> Result<(), String> {
    let fields = emitter_fields(grid, scene.emitters, time);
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
    let specs: Vec<ForceSpec> = scene
        .forces
        .iter()
        .map(|force| spec(force, time, scene.force_scale))
        .collect();
    solver
        .step_with_forces(sim, &specs)
        .map_err(|error| error.to_string())
}

/// Runs `frames` frames of a graph preset, with no readback.
pub fn seed(
    solver: &mut GpuSolver,
    grid: Grid,
    scene: &GraphScene<'_>,
    sim: &SimParams,
    frames: u64,
) -> Result<(), String> {
    for frame in 0..frames {
        step(solver, grid, scene, sim, frame as f32 * sim.dt)?;
    }
    Ok(())
}
