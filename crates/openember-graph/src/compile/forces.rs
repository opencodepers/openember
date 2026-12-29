//! The force list and the force-mask chain.

use std::collections::HashSet;

use crate::params::{
    ChannelMask, ForceFalloff, ForceFalloffShape, ForceKind, ForceMode, ShapeKind,
};
use crate::pin::{Pin, PinKind};
use crate::{Graph, NodeId, NodeKind, PinRef};

/// One force, ready for the app to apply every substep.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledForce {
    /// Id of the Force node.
    pub node: crate::NodeId,
    /// Name of the Force node.
    pub name: String,
    /// Force kind.
    pub kind: ForceKind,
    /// What the force moves: the smoke, the particles, or both.
    pub mode: ForceMode,
    /// Strength in metres per second squared.
    pub strength: f32,
    /// Spatial scale of the noise, in metres.
    pub scale: f32,
    /// How fast the noise moves, in cycles per second.
    pub speed: f32,
    /// Octaves of noise, 1 to 4.
    pub octaves: u32,
    /// Radius of the vortex swirl in metres.
    pub radius: f32,
    /// Size of the box the force acts in, in metres.
    pub size: [f32; 3],
    /// Soft edge of that box, 0 sharp to 1 faded from the centre.
    pub falloff: f32,
    /// Vortex pull, -1 in to +1 out.
    pub pull: f32,
    /// Centre in metres from the box centre.
    pub centre: [f32; 3],
    /// Push vector, turned by the node rotation and normalised.
    pub axis: [f32; 3],
    /// True pulls towards the centre.
    pub attract: bool,
    /// Random seed for noise forces.
    pub seed: u32,
    /// Channels the force may touch, after the mask chain.
    pub mask: ChannelMask,
    /// Half length of a line force, in metres.
    pub length: f32,
    /// Swirl of a toroidal force, 0 to 1.
    pub swirl: f32,
    /// How the force fades with distance.
    pub falloff_mode: ForceFalloff,
    /// Shape of the region the force acts inside.
    pub falloff_shape: ForceFalloffShape,
    /// Number of vorticles.
    pub vorticles: u32,
    /// Radius of one vorticle, in metres.
    pub vorticle_size: f32,
    /// Spin of a vorticle, -1 to +1.
    pub spin: f32,
    /// Region the force is cut to, from its Shape and Mask inputs.
    pub region: ForceRegion,
}

/// The region a force is cut to. `kind` 0 means the whole box, which is what
/// every force did before the Shape and Mask inputs existed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForceRegion {
    /// 0 none, 1 box, 2 sphere.
    pub kind: u32,
    /// Centre in metres.
    pub centre: [f32; 3],
    /// Full size in metres; a sphere uses `size[0]` as its diameter.
    pub size: [f32; 3],
    /// Soft edge in metres, 0 for a hard cut.
    pub softness: f32,
    /// Axis of a cylinder region, already normalised.
    pub axis: [f32; 3],
}

impl ForceRegion {
    /// True when the force is cut to a region at all.
    pub fn is_set(&self) -> bool {
        self.kind != 0
    }

    /// A cylinder region: radius in `size[0]`, height in `size[1]`.
    fn cut_to_cylinder(
        &mut self,
        centre: [f32; 3],
        radius: f32,
        height: f32,
        axis: [f32; 3],
        softness: f32,
    ) {
        if self.is_set() {
            // Two regions: keep the box that holds both.
            let half = [
                radius.max(self.size[0] * 0.5),
                (height * 0.5).max(self.size[1] * 0.5),
                radius.max(self.size[2] * 0.5),
            ];
            let min = [
                (self.centre[0] - self.size[0] * 0.5).max(centre[0] - half[0]),
                (self.centre[1] - self.size[1] * 0.5).max(centre[1] - half[1]),
                (self.centre[2] - self.size[2] * 0.5).max(centre[2] - half[2]),
            ];
            let max = [
                (self.centre[0] + self.size[0] * 0.5).min(centre[0] + half[0]),
                (self.centre[1] + self.size[1] * 0.5).min(centre[1] + half[1]),
                (self.centre[2] + self.size[2] * 0.5).min(centre[2] + half[2]),
            ];
            self.cut_to_box(min, max, softness, false);
            return;
        }
        self.kind = 3;
        self.centre = centre;
        self.size = [radius * 2.0, height, radius * 2.0];
        self.softness = softness;
        self.axis = axis;
    }

    /// Narrows the region to a box, keeping the smaller of the two.
    fn cut_to_box(&mut self, min: [f32; 3], max: [f32; 3], softness: f32, sphere: bool) {
        let centre = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let size = [
            (max[0] - min[0]).max(1.0e-3),
            (max[1] - min[1]).max(1.0e-3),
            (max[2] - min[2]).max(1.0e-3),
        ];
        if !self.is_set() {
            self.kind = if sphere { 2 } else { 1 };
            self.centre = centre;
            self.size = size;
            self.softness = softness;
            return;
        }
        let low = [
            self.centre[0] - self.size[0] * 0.5,
            self.centre[1] - self.size[1] * 0.5,
            self.centre[2] - self.size[2] * 0.5,
        ];
        let high = [
            self.centre[0] + self.size[0] * 0.5,
            self.centre[1] + self.size[1] * 0.5,
            self.centre[2] + self.size[2] * 0.5,
        ];
        let min = [low[0].max(min[0]), low[1].max(min[1]), low[2].max(min[2])];
        let max = [
            high[0].min(max[0]),
            high[1].min(max[1]),
            high[2].min(max[2]),
        ];
        self.kind = 1;
        self.centre = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        self.size = [
            (max[0] - min[0]).max(1.0e-3),
            (max[1] - min[1]).max(1.0e-3),
            (max[2] - min[2]).max(1.0e-3),
        ];
        self.softness = self.softness.max(softness);
    }
}

/// Every Force node linked to the Simulation input, by node id.
pub(super) fn collect_forces(graph: &Graph, sim: NodeId) -> Vec<CompiledForce> {
    forces_into(graph, sim)
}

/// Every Force node linked to any node's force input, by node id.
pub(super) fn forces_into(graph: &Graph, node: NodeId) -> Vec<CompiledForce> {
    let input = PinRef::new(node, Pin::input(PinKind::Force));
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
            let NodeKind::Force(params) = &node.kind else {
                return None;
            };
            Some(CompiledForce {
                node: id,
                name: node.name.clone(),
                kind: params.kind,
                mode: params.mode,
                strength: params.strength,
                scale: params.effective_scale(),
                speed: params.effective_speed(),
                octaves: params.octaves.clamp(1, 4),
                radius: params.radius,
                size: params.size,
                falloff: params.falloff.clamp(0.0, 1.0),
                pull: params.pull_amount(),
                centre: params.position,
                axis: params.vector(),
                attract: params.attract,
                seed: params.seed,
                mask: chained_mask(graph, id, params.mask),
                length: params.length,
                swirl: params.swirl,
                falloff_mode: params.falloff_mode,
                falloff_shape: params.falloff_shape,
                vorticles: params.vorticles.clamp(1, 64),
                vorticle_size: params.vorticle_size,
                spin: params.spin,
                region: region_of(graph, id),
            })
        })
        .collect()
}

/// The node's own mask, ANDed with every mask upstream through Force links.
///
/// A Force linked to another Force is limited by the one before it, which is
/// the force-mask chain. A cycle cannot be stored, and the visited set guards
/// a file that was edited by hand.
fn chained_mask(graph: &Graph, start: NodeId, own: ChannelMask) -> ChannelMask {
    let mut mask = own;
    let mut seen = HashSet::new();
    let mut current = start;
    while seen.insert(current) {
        let input = PinRef::new(current, Pin::input(PinKind::Force));
        let Some(link) = graph.links_into(input).first().copied() else {
            break;
        };
        let Some(node) = graph.node(link.from.node) else {
            break;
        };
        let NodeKind::Force(params) = &node.kind else {
            break;
        };
        mask = mask.and(params.mask);
        current = link.from.node;
    }
    mask
}

/// The region a force is cut to, from its Shape and Mask inputs.
///
/// A Shape gives its bounding box. A Mask gives its own shape, a sphere when
/// that shape is a sphere. With both, the force acts only where the two
/// overlap. With neither, the region is unset and the force behaves exactly as
/// it did before these inputs existed.
fn region_of(graph: &Graph, id: NodeId) -> ForceRegion {
    let mut region = ForceRegion::default();
    let first = |kind: PinKind| -> Option<NodeId> {
        graph
            .links_into(PinRef::new(id, Pin::input(kind)))
            .first()
            .map(|link| link.from.node)
    };
    if let Some(node) = first(PinKind::Shape).and_then(|node| graph.node(node))
        && let NodeKind::Shape(shape) = &node.kind
    {
        if shape.kind == ShapeKind::Cylinder {
            // A cylinder is cut to the cylinder itself, not its bounding box.
            let m = crate::sample::rotation_matrix(shape.rotation);
            let axis = [m[0][1], m[1][1], m[2][1]];
            let length = axis[0].hypot(axis[1]).hypot(axis[2]).max(1.0e-6);
            let axis = [axis[0] / length, axis[1] / length, axis[2] / length];
            region.cut_to_cylinder(
                shape.position,
                shape.radius * shape.scale.abs().max(1.0e-4),
                shape.height * shape.scale.abs().max(1.0e-4),
                axis,
                0.0,
            );
        } else if shape.kind == ShapeKind::Box {
            // A box is cut to its own extents, not to the ball around it.
            let scale = shape.scale.abs().max(1.0e-4);
            let half = [
                shape.size[0].abs() * 0.5 * scale,
                shape.size[1].abs() * 0.5 * scale,
                shape.size[2].abs() * 0.5 * scale,
            ];
            let min = [
                shape.position[0] - half[0],
                shape.position[1] - half[1],
                shape.position[2] - half[2],
            ];
            let max = [
                shape.position[0] + half[0],
                shape.position[1] + half[1],
                shape.position[2] + half[2],
            ];
            region.cut_to_box(min, max, 0.0, false);
        } else {
            let (min, max) = crate::sample::bounds(shape);
            region.cut_to_box(min, max, 0.0, shape.kind == ShapeKind::Sphere);
        }
    }
    if let Some(node) = first(PinKind::Mask).and_then(|node| graph.node(node))
        && let NodeKind::VolumeMask(mask) = &node.kind
    {
        let (min, max) = crate::sample::bounds(&mask.shape);
        let sphere = matches!(mask.shape.kind, ShapeKind::Sphere);
        region.cut_to_box(min, max, mask.softness(), sphere);
    }
    region
}
