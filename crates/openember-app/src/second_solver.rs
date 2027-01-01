//! The second solver, for a graph with two Simulation nodes.
//!
//! The first Simulation node keeps the solver the app has always had. A second
//! Simulation node gets a solver of its own, with only the emitters that link
//! into it, so a Blend node can put two separate plumes side by side.

use std::path::Path;

use openember_core::Grid;
use openember_graph::{
    CompiledForce, EmitterSource, Graph, MaskGrid, NodeId, NodeKind, Pin, PinKind, PinRef,
    force_scale, mask_fields,
};

/// The emitters that feed a second Simulation node, compiled on their own.
/// The graph's compiled list only walks the first Simulation node.
fn compiled_emitters(state: &State, sim: NodeId) -> Vec<EmitterSource> {
    openember_graph::emitters_for(&state.document.graph, sim, state.document_path.as_deref())
}

use crate::app::{AppError, State};
use crate::graph_scene::{self, SolidField};

/// The physics that belongs to the second Simulation node alone.
///
/// Forces, volume masks and colliders are read from the links into that node,
/// so a force wired to one Simulation bends only that plume and a force wired
/// to neither reaches neither solver.
pub(crate) struct SecondPhysics {
    /// Forces wired to the second node.
    pub(crate) forces: Vec<CompiledForce>,
    /// Per-cell volume masks of the second node.
    pub(crate) masks: Vec<MaskGrid>,
    /// Product of the force-channel masks.
    pub(crate) force_scale: f32,
    /// Solid masks of the second node's colliders.
    pub(crate) colliders: Vec<SolidField>,
}

/// Compiles the second node's own physics. None when it cannot be read, which
/// leaves the second solver with no forces rather than the first one's.
fn physics_for(
    graph: &Graph,
    sim: NodeId,
    root: Option<&Path>,
    grid: Grid,
) -> Option<SecondPhysics> {
    let compiled = openember_graph::compile_for(graph, sim, root).ok()?;
    Some(SecondPhysics {
        masks: mask_fields(grid, &compiled.masks),
        force_scale: force_scale(&compiled.masks),
        colliders: graph_scene::load_colliders(grid, &compiled.colliders, root).ok()?,
        forces: compiled.forces,
    })
}

/// The second Simulation node, when the graph has two. The first one in the
/// node order keeps the main solver.
pub(crate) fn second_simulation(graph: &Graph) -> Option<NodeId> {
    graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .nth(1)
        .map(|node| node.id)
}

/// The first Simulation node, when the graph has one.
pub(crate) fn first_simulation(graph: &Graph) -> Option<NodeId> {
    graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
}

/// The emitters that link into `sim`, from the whole compiled list.
pub(crate) fn emitters_for(
    graph: &Graph,
    sim: NodeId,
    all: &[EmitterSource],
) -> Vec<EmitterSource> {
    let feeds = PinRef {
        node: sim,
        pin: Pin::input(PinKind::Emitter),
    };
    let wired: Vec<NodeId> = graph
        .links_into(feeds)
        .into_iter()
        .map(|link| link.from.node)
        .collect();
    all.iter()
        .filter(|source| wired.contains(&source.node))
        .cloned()
        .collect()
}

impl State {
    /// Builds or drops the second solver to match the graph, and seeds it.
    pub(crate) fn rebuild_second(&mut self) -> Result<(), AppError> {
        let Some(sim) = second_simulation(&self.document.graph) else {
            self.second = None;
            return Ok(());
        };
        let emitters = compiled_emitters(self, sim);
        let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
        self.second_physics = physics_for(&self.document.graph, sim, Some(&mesh_root), self.grid);
        self.second = Some(
            crate::solver::AppSolver::new(
                self.device.clone(),
                self.queue.clone(),
                self.grid,
                self.cpu_mode,
            )
            .map_err(|error| AppError::Simulation(error.to_string()))?,
        );
        if emitters.is_empty() {
            return Ok(());
        }
        let Some(physics) = self.second_physics.as_ref() else {
            return Ok(());
        };
        let scene = graph_scene::GraphScene {
            emitters: &emitters,
            timeline: &self.document.timeline,
            forces: &physics.forces,
            masks: &physics.masks,
            force_scale: physics.force_scale,
            colliders: &physics.colliders,
        };
        let seeded = self.second.as_mut().map(|solver| {
            graph_scene::seed(
                solver,
                self.grid,
                &scene,
                &self.ui.sim,
                graph_scene::SEED_FRAMES,
            )
        });
        match seeded {
            Some(Err(error)) => Err(AppError::Simulation(error)),
            _ => Ok(()),
        }
    }

    /// Recompiles the second node's physics after an edit or a keyed value.
    pub(crate) fn refresh_second_physics(&mut self) {
        let Some(sim) = second_simulation(&self.document.graph) else {
            self.second_physics = None;
            return;
        };
        let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
        self.second_physics = physics_for(&self.document.graph, sim, Some(&mesh_root), self.grid);
    }

    /// Steps the second solver by one frame with the same clock and forces.
    pub(crate) fn step_second(&mut self) -> Result<(), AppError> {
        let Some(sim) = second_simulation(&self.document.graph) else {
            self.second = None;
            return Ok(());
        };
        if self.second.is_none() {
            return Ok(());
        }
        let emitters = compiled_emitters(self, sim);
        if emitters.is_empty() {
            return Ok(());
        }
        let Some(physics) = self.second_physics.as_ref() else {
            return Ok(());
        };
        let time = self.ui.elapsed as f32;
        let frame = self.ui.frame as f32;
        let scene = graph_scene::GraphScene {
            emitters: &emitters,
            timeline: &self.document.timeline,
            forces: &physics.forces,
            masks: &physics.masks,
            force_scale: physics.force_scale,
            colliders: &physics.colliders,
        };
        let stepped = self
            .second
            .as_mut()
            .map(|solver| graph_scene::step(solver, self.grid, &scene, &self.ui.sim, time, frame));
        match stepped {
            Some(Err(error)) => Err(AppError::Simulation(error)),
            _ => Ok(()),
        }
    }
}
