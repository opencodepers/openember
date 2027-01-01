//! Turns a graph into the frozen solver parameters, an emitter list and a
//! force list.

mod colliders;
mod forces;
mod masks;

use std::path::{Path, PathBuf};

use openember_core::SimParams;

use crate::masks::CompiledMask;
use crate::params::{ColliderParams, Mask, MeshMode, ShapeParams};
use crate::pin::{Pin, PinKind};
use crate::{Graph, GraphError, NodeId, NodeKind, PinRef, RenderParams};

/// One emitter, ready for the app to inject.
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterSource {
    /// Id of the Emitter or Particle Emitter node.
    pub node: crate::NodeId,
    /// Name of the Emitter node.
    pub name: String,
    /// Shape of the source volume.
    pub shape: ShapeParams,
    /// Fuel injected per second.
    pub fuel: f32,
    /// Temperature injected per second.
    pub temperature: f32,
    /// Seconds before the emitter fires.
    pub start_time: f32,
    /// Seconds the emitter fires; `None` is the whole run.
    pub duration: Option<f32>,
    /// Direction of the push on the injected fuel.
    pub velocity: [f32; 3],
    /// Speed of that push in metres per second.
    pub velocity_rate: f32,
    /// Region that limits injection.
    pub mask: Mask,
    /// Surface points of a mesh shape, in metres from the box centre. Empty
    /// for a primitive shape.
    pub samples: Vec<[f32; 3]>,
    /// Fuel of each sample, 0 to 1.
    pub sample_density: f32,
    /// Temperature of each sample.
    pub sample_temperature: f32,
    /// Forces linked to this emitter alone, applied to what it injects.
    pub forces: Vec<CompiledForce>,
    /// Masks linked to this emitter alone, applied to what it injects.
    pub masks: Vec<CompiledMask>,
    /// Set when this source is a particle emitter.
    pub particles: Option<crate::params::ParticleParams>,
    /// Set when this source is a Shapes: Burst node.
    pub burst: Option<crate::params::BurstParams>,
    /// Blend weight of this emitter in the mix, 0 to 1.
    pub weight: f32,
    /// Outward pressure push in metres per second, 0 is off.
    pub pressure: f32,
    /// Distance in metres beyond the shape where the pressure fades to zero.
    pub pressure_falloff: f32,
    /// Density multiplier over the emitter's normalized life.
    pub density_curve: crate::params::EmissionCurve,
    /// Temperature multiplier over the emitter's normalized life.
    pub temperature_curve: crate::params::EmissionCurve,
    /// Thin flame sheet strength above the reaction zone, 0 to 1.
    pub flame_sheet: f32,
    /// Upward speed of the flame sheet, metres per second.
    pub sheet_speed: f32,
    /// Height of the flame sheet above the shape, metres.
    pub sheet_height: f32,
    /// Soot carried by the emitter, 0 to 2.
    pub soot: f32,
    /// Lean angle of the emitter path in degrees, -45 to 45.
    pub lean_angle: f32,
}

impl EmitterSource {
    /// True when the emitter fires at `time`, in seconds since the run start.
    pub fn is_active(&self, time: f32) -> bool {
        if time < self.start_time {
            return false;
        }
        match self.duration {
            Some(duration) => time <= self.start_time + duration,
            None => true,
        }
    }

    /// Fuel load per cell: fuel alone, clamped to a usable range.
    ///
    /// Temperature no longer scales the fuel, so two emitters with the same
    /// fuel give the same density and differ in heat alone.
    pub fn load(&self) -> f32 {
        self.fuel.clamp(0.0, 4.0)
    }
}

use colliders::collect_colliders;
pub use forces::CompiledForce;
use forces::{collect_forces, forces_into};
use masks::collect_masks;
use masks::masks_into;

/// What the app needs to run the document.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledGraph {
    /// Frozen solver parameters.
    pub params: SimParams,
    /// Emitters, in node id order.
    pub emitters: Vec<EmitterSource>,
    /// Forces, in node id order.
    pub forces: Vec<CompiledForce>,
    /// Colliders, in node id order. Voxelise them with `voxelise`.
    pub colliders: Vec<ColliderParams>,
    /// Volume masks, upstream masks first.
    pub masks: Vec<CompiledMask>,
    /// Look of the Render node, or its default when no Render node is linked.
    pub render: RenderParams,
    /// Cells along one axis of the grid.
    pub resolution: u32,
}

/// The pieces of the graph that feed one Simulation node.
///
/// A graph with two Simulation nodes runs a solver for each, and each solver
/// takes only the emitters, forces, colliders and masks wired into its own
/// node. A force linked to neither node reaches neither solver.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledSim {
    /// Frozen solver parameters.
    pub params: SimParams,
    /// Emitters, in node id order.
    pub emitters: Vec<EmitterSource>,
    /// Forces wired to this node, in node id order.
    pub forces: Vec<CompiledForce>,
    /// Colliders wired to this node, in node id order.
    pub colliders: Vec<ColliderParams>,
    /// Volume masks wired to this node, upstream masks first.
    pub masks: Vec<CompiledMask>,
    /// Cells along one axis of the grid.
    pub resolution: u32,
}

/// Compiles the graph. One Simulation node is required.
///
/// Mesh paths are read relative to the working folder.
pub fn compile(graph: &Graph) -> Result<CompiledGraph, GraphError> {
    compile_with_root(graph, None)
}

/// Compiles the graph, reading mesh files relative to `root`.
pub fn compile_with_root(graph: &Graph, root: Option<&Path>) -> Result<CompiledGraph, GraphError> {
    graph.validate()?;
    let sim_node = graph.simulation().ok_or(GraphError::NoSimulation)?;
    let NodeKind::Simulation(sim) = &sim_node.kind else {
        return Err(GraphError::NoSimulation);
    };
    let sim_id = sim_node.id;

    let emitters = collect_emitters(graph, sim_id, root);
    let forces = collect_forces(graph, sim_id);
    let mut colliders = collect_colliders(graph, sim_id, root);
    colliders.extend(mesh_solids(graph, root));
    let masks = collect_masks(graph, sim_id);
    let render = render_of(graph, sim_id);
    Ok(CompiledGraph {
        params: sim.to_sim_params(),
        emitters,
        forces,
        colliders,
        masks,
        render,
        resolution: sim.grid_resolution,
    })
}

/// Compiles one Simulation node's own inputs.
///
/// This is the second solver's view of the graph: forces, colliders and masks
/// come from the links into that node, and mesh solids follow that node's own
/// Collider input. `compile` keeps its graph-wide mesh solids for the first
/// solver, so an old scene solves exactly as it did before.
pub fn compile_for(
    graph: &Graph,
    sim: NodeId,
    root: Option<&Path>,
) -> Result<CompiledSim, GraphError> {
    graph.validate()?;
    let node = graph.node(sim).ok_or(GraphError::NoSimulation)?;
    let NodeKind::Simulation(params) = &node.kind else {
        return Err(GraphError::NoSimulation);
    };
    let emitters = collect_emitters(graph, sim, root);
    let forces = collect_forces(graph, sim);
    let mut colliders = collect_colliders(graph, sim, root);
    colliders.extend(mesh_solids_wired(graph, sim, root));
    let masks = collect_masks(graph, sim);
    Ok(CompiledSim {
        params: params.to_sim_params(),
        emitters,
        forces,
        colliders,
        masks,
        resolution: params.grid_resolution,
    })
}

/// Mesh solids linked into a Simulation node's own Collider input.
fn mesh_solids_wired(graph: &Graph, sim: NodeId, root: Option<&Path>) -> Vec<ColliderParams> {
    let input = PinRef::new(sim, Pin::input(PinKind::Collider));
    let wired: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    mesh_solids_in(graph, root, Some(&wired))
}

/// Every Emitter node that feeds `sim`, for a graph with more than one
/// Simulation node. Mesh paths are read relative to `root`.
pub fn emitters_for(graph: &Graph, sim: crate::NodeId, root: Option<&Path>) -> Vec<EmitterSource> {
    collect_emitters(graph, sim, root)
}

/// Every Emitter node linked to the Simulation input, by node id.
fn collect_emitters(graph: &Graph, sim: NodeId, root: Option<&Path>) -> Vec<EmitterSource> {
    let input = PinRef::new(sim, Pin::input(PinKind::Emitter));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();

    ids.into_iter()
        .filter_map(|id| {
            let node = graph.node(id)?;
            let mut burst = None;
            let (params, particles) = match &node.kind {
                NodeKind::Emitter(params) => (params.clone(), None),
                NodeKind::ParticleEmitter(particles) => {
                    let mut params = crate::params::EmitterParams {
                        fuel: particles.fuel,
                        temperature: particles.heat,
                        velocity: particles.velocity,
                        velocity_rate: particles.velocity_rate,
                        shape: particles.shape.clone(),
                        weight: particles.weight,
                        ..crate::params::EmitterParams::default()
                    };
                    params.shape.density = 1.0;
                    (params, Some(particles.clone()))
                }
                NodeKind::Burst(burst_params) => {
                    if !burst_params.active {
                        return None;
                    }
                    let life =
                        burst_params.lifespan * (1.0 + burst_params.lifespan_randomness.max(0.0));
                    let shape =
                        ShapeParams::sphere(burst_params.radius.max(0.01), burst_params.position);
                    let params = crate::params::EmitterParams {
                        fuel: burst_params.fuel,
                        temperature: burst_params.heat,
                        velocity: burst_params.direction,
                        velocity_rate: burst_params.velocity,
                        weight: burst_params.weight,
                        shape,
                        start_time: burst_params.burst_time,
                        duration: Some(burst_params.duration.max(0.0) + life),
                        ..crate::params::EmitterParams::default()
                    };
                    burst = Some(burst_params.clone());
                    (params, None)
                }
                _ => return None,
            };
            let linked = linked_shape(graph, id);
            let from_shape = linked.is_some();
            let mut shape = linked.unwrap_or_else(|| params.shape.clone());
            let samples = resolve_samples(&mut shape, root);
            // A Shape node wired into the Particle Emitter also sets where the
            // puffs are born, the same way it sets a smoke emitter's shape.
            // The flag tells the flight to sample that linked primitive or mesh
            // instead of the node's own Spawn shape fallback.
            let mut particles = particles;
            if let Some(puffs) = particles.as_mut() {
                puffs.shape = shape.clone();
                puffs.linked_shape = from_shape;
            }
            // The rate fades the source without moving its fuel value; 1.0
            // multiplies by exactly one, so an older scene is unchanged.
            let rate = if params.rate.is_finite() && params.rate > 0.0 {
                params.rate
            } else {
                0.0
            };
            let sample_density = shape.mesh.density * rate;
            let sample_temperature = shape.mesh.temperature;
            let forces = forces_into(graph, id);
            let masks = masks_linked(graph, id);
            Some(EmitterSource {
                node: id,
                name: node.name.clone(),
                shape,
                fuel: params.fuel * rate,
                temperature: params.temperature,
                start_time: params.start_time,
                duration: params.duration,
                velocity: params.velocity,
                velocity_rate: params.velocity_rate,
                mask: params.mask,
                sample_density,
                sample_temperature,
                samples,
                forces,
                masks,
                particles,
                burst,
                weight: params.weight.clamp(0.0, 1.0),
                pressure: if params.pressure.is_finite() {
                    params.pressure
                } else {
                    0.0
                },
                pressure_falloff: if params.pressure_falloff.is_finite() {
                    params.pressure_falloff.max(0.0)
                } else {
                    0.0
                },
                density_curve: params.density_curve.clone(),
                temperature_curve: params.temperature_curve.clone(),
                flame_sheet: if params.flame_sheet.is_finite() {
                    params.flame_sheet.clamp(0.0, 1.0)
                } else {
                    0.0
                },
                sheet_speed: if params.sheet_speed.is_finite() {
                    params.sheet_speed.max(0.0)
                } else {
                    1.0
                },
                sheet_height: if params.sheet_height.is_finite() {
                    params.sheet_height.clamp(0.0, 4.0)
                } else {
                    0.25
                },
                lean_angle: if params.lean_angle.is_finite() {
                    params.lean_angle.clamp(-45.0, 45.0)
                } else {
                    0.0
                },
                soot: if params.soot.is_finite() {
                    params.soot.clamp(0.0, 2.0)
                } else {
                    0.0
                },
            })
        })
        .collect()
}

/// The shapes linked to a node, by node id, with every shape node applied.
pub(super) fn linked_shapes(graph: &Graph, node: NodeId) -> Vec<ShapeParams> {
    upstream(graph, node)
        .into_iter()
        .filter_map(|id| resolve_shape(graph, id, 0))
        .collect()
}

/// The first shape linked to a node.
pub(super) fn linked_shape(graph: &Graph, node: NodeId) -> Option<ShapeParams> {
    linked_shapes(graph, node).into_iter().next()
}

/// Masks linked to a node's own mask input.
fn masks_linked(graph: &Graph, node: NodeId) -> Vec<CompiledMask> {
    masks_into(graph, node)
}

/// Node ids feeding the shape input of `node`, lowest first.
fn upstream(graph: &Graph, node: NodeId) -> Vec<NodeId> {
    let input = PinRef::new(node, Pin::input(PinKind::Shape));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Folds a shape node and everything above it into one [`ShapeParams`].
///
/// Transform, Blend, Modifier and Noise nodes do not reach the solver as
/// separate things: each one edits the shape it reads, so the emitter, the
/// collider, the mask and the viewport all see the same final shape they saw
/// before these nodes existed. `depth` stops a link loop.
fn resolve_shape(graph: &Graph, id: NodeId, depth: u8) -> Option<ShapeParams> {
    if depth > 16 {
        return None;
    }
    let node = graph.node(id)?;
    match &node.kind {
        NodeKind::Shape(shape) => Some(shape.clone()),
        // An import node's mesh stands in as a shape, the same way a mesh
        // import does.
        NodeKind::Import(params) if params.mesh_active() => Some(crate::params::ShapeParams {
            mesh: params.masked_mesh(),
            ..crate::params::ShapeParams::default()
        }),
        // A mesh file is a shape: an emitter linked to the import samples its
        // surface, and a collider linked to it becomes a solid.
        NodeKind::MeshImport(params) => {
            if !params.mesh.active() {
                return None;
            }
            Some(crate::params::ShapeParams {
                mesh: params.masked_mesh(),
                ..crate::params::ShapeParams::default()
            })
        }
        NodeKind::ShapeTransform(params) => {
            let mut shape = linked_shape(graph, id).unwrap_or_else(|| params.shape.resolve());
            for axis in 0..3 {
                shape.position[axis] += params.offset[axis];
                shape.rotation[axis] += params.rotation[axis];
            }
            shape.scale *= params.scale;
            Some(shape)
        }
        NodeKind::ShapeBlend(params) => {
            let mut shapes = linked_shapes(graph, id);
            let second = if shapes.len() > 1 {
                shapes.remove(1)
            } else {
                params.second.resolve()
            };
            let mut first = shapes
                .into_iter()
                .next()
                .unwrap_or_else(|| params.second.resolve());
            first.blend = crate::params::ShapeBlend {
                mode: params.mode,
                weight: params.weight.clamp(0.0, 1.0),
                other: Some(Box::new(second)),
            };
            Some(first)
        }
        NodeKind::ShapeModifier(params) => {
            let mut shape = linked_shape(graph, id).unwrap_or_else(|| params.shape.resolve());
            shape.inflate += params.inflate;
            shape.falloff_power = params.sharpen.max(0.05);
            if params.clip_on {
                shape.clip = Some(Box::new(params.clip.resolve()));
            }
            Some(shape)
        }
        NodeKind::ShapeNoise(params) => {
            let mut shape = linked_shape(graph, id).unwrap_or_else(|| params.shape.resolve());
            shape.noise = crate::params::ShapeNoise {
                amplitude: params.amplitude,
                frequency: params.frequency,
                seed: params.seed,
            };
            Some(shape)
        }
        _ => None,
    }
}

/// The Render node fed by the Simulation output, or its default.
fn render_of(graph: &Graph, sim: NodeId) -> RenderParams {
    let output = PinRef::new(sim, Pin::output(PinKind::Simulation));
    let mut ids: Vec<NodeId> = graph
        .links_out_of(output)
        .iter()
        .map(|link| link.to.node)
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .find_map(|id| match &graph.node(id)?.kind {
            NodeKind::Render(render) => Some(render.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Resolves a shape's mesh into surface points, or records why it could not.
///
/// A missing or broken file leaves the shape's own primitive in place, so the
/// scene still runs, and puts one plain line in `mesh_error` for the panel.
fn resolve_samples(shape: &mut ShapeParams, root: Option<&Path>) -> Vec<[f32; 3]> {
    if !shape.mesh.active() || shape.mesh.mode != MeshMode::Emit {
        return Vec::new();
    }
    let path = mesh_path(&shape.mesh.path, root);
    match openember_mesh::load_surface(&path) {
        Ok(surface) => {
            shape.mesh_error = None;
            // The shape's own scale multiplies the mesh placement, so a keyed
            // `shape.scale` grows a mesh the same way it grows a primitive.
            surface.sample_surface(
                shape.mesh.samples,
                shape.mesh.seed,
                shape.mesh.offset,
                shape.mesh.scale * shape_scale(shape),
                shape.mesh.rotation,
            )
        }
        Err(error) => {
            shape.mesh_error = Some(mesh_reason(&shape.mesh.path, &error));
            Vec::new()
        }
    }
}

/// The one plain line for a mesh that cannot be used.
///
/// A file that cannot be read is reported as missing; a file that reads but
/// does not parse is reported as not being an OBJ.
pub(crate) fn mesh_reason(path: &str, error: &openember_mesh::MeshError) -> String {
    if error.reason.starts_with("cannot read the file") {
        format!("mesh not found: {path}")
    } else {
        format!("mesh is not a valid OBJ: {path}")
    }
}

/// Why a shape's mesh cannot be used, or None when it can.
pub(crate) fn mesh_error_for(shape: &ShapeParams, root: Option<&Path>) -> Option<String> {
    if !shape.mesh.active() {
        return None;
    }
    let path = mesh_path(&shape.mesh.path, root);
    openember_mesh::load_surface(&path)
        .err()
        .map(|error| mesh_reason(&shape.mesh.path, &error))
}

/// A mesh path, joined to `root` when there is one.
pub(crate) fn mesh_path(relative: &str, root: Option<&Path>) -> PathBuf {
    match root {
        Some(root) => root.join(relative),
        None => Path::new(relative).to_path_buf(),
    }
}

/// The shape's own scale, kept positive so a mesh never turns inside out.
fn shape_scale(shape: &ShapeParams) -> f32 {
    if shape.scale.is_finite() && shape.scale > 0.0 {
        shape.scale
    } else {
        1.0
    }
}

/// One solid per Shape node whose mesh is set to collide.
///
/// A closed mesh has a well-defined inside, and the solver already treats a
/// solid cell the same way for every collider, so the inside is marked rather
/// than adding a new boundary rule.
fn mesh_solids(graph: &Graph, root: Option<&Path>) -> Vec<ColliderParams> {
    mesh_solids_in(graph, root, None)
}

/// Mesh solids of the graph, or of the listed nodes only.
fn mesh_solids_in(
    graph: &Graph,
    root: Option<&Path>,
    only: Option<&[NodeId]>,
) -> Vec<ColliderParams> {
    let mut out = Vec::new();
    for node in graph.nodes() {
        if let Some(only) = only
            && !only.contains(&node.id)
        {
            continue;
        }
        // A Shape node's mesh and a Mesh Import node are both solids, so a
        // mesh added as an import collides without a second node.
        let (mesh, base, scale) = match &node.kind {
            NodeKind::Shape(shape) => (
                shape.mesh.clone(),
                shape.position,
                shape.mesh.scale * shape_scale(shape),
            ),
            NodeKind::MeshImport(params) => (
                params.effective_mesh(),
                [0.0; 3],
                params.mesh.scale.max(0.01),
            ),
            NodeKind::Import(params) if params.mesh_active() => (
                params.effective_mesh(),
                [0.0; 3],
                params.mesh.scale.max(0.01),
            ),
            _ => continue,
        };
        if !mesh.active() || mesh.mode != MeshMode::Collide {
            continue;
        }
        let path = mesh_path(&mesh.path, root);
        if openember_mesh::load(&path).is_err() {
            // The panel shows the reason; the rest of the scene still runs.
            continue;
        }
        let position = [
            base[0] + mesh.offset[0],
            base[1] + mesh.offset[1],
            base[2] + mesh.offset[2],
        ];
        out.push(
            ColliderParams::mesh_solid(&mesh.path, position, scale).with_rotation(mesh.rotation),
        );
    }
    out
}
