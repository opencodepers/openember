//! The imported mesh in the viewport: a shaded triangle fill and its wireframe.
//!
//! The volume is drawn by the renderer's own pass, so the mesh is built as
//! egui shapes in the same camera the renderer uses, with the same placement as
//! the emitter (centred on the mesh bounds, rotated, then offset and scale). Nothing here
//! changes the volume look. Mesh Import and Import nodes carry the Rendering
//! rows (Show in viewport, Shaded fill, Wireframe, Mesh color, Opacity); other
//! meshes keep the old accent wireframe.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{ClippedPrimitive, Color32, Rect, Shape, Stroke};
use glam::Vec3;
use openember_graph::{Graph, NodeKind};
use openember_ui::theme;

use openember_render::ViewCamera;

use crate::collider_gizmo::project;

/// Edges drawn at most, so a dense file cannot slow the viewport down.
const MAX_SEGMENTS: usize = 4_000;
/// Filled triangles drawn at most.
const MAX_FILLED: usize = 6_000;

/// Triangles of one mesh, or `None` when the file did not load.
type Cached = Option<Vec<[[f32; 3]; 3]>>;

thread_local! {
    /// Triangles read from disk, by path. A mesh is read once.
    static CACHE: RefCell<HashMap<String, Cached>> = RefCell::new(HashMap::new());
}

/// How one mesh should be drawn.
#[derive(Clone, Copy)]
struct Look {
    colour: Color32,
    shaded: bool,
    wireframe: bool,
    opacity: f32,
}

/// One mesh that should be drawn: its triangles and its placement.
pub(crate) struct Placed {
    pub triangles: Vec<[[f32; 3]; 3]>,
    pub offset: [f32; 3],
    pub scale: f32,
    pub rotation: [f32; 3],
    look: Look,
}

impl Look {
    fn accent() -> Self {
        Self {
            colour: theme::accent(),
            shaded: false,
            wireframe: true,
            opacity: 1.0,
        }
    }
}

fn flow_look(flow: &openember_graph::params::MeshFlowParams) -> Look {
    let lift = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    Look {
        colour: Color32::from_rgb(
            lift(flow.mesh_color[0]),
            lift(flow.mesh_color[1]),
            lift(flow.mesh_color[2]),
        ),
        shaded: flow.shaded,
        wireframe: flow.wireframe,
        opacity: flow.opacity.clamp(0.0, 1.0),
    }
}

fn with_alpha(colour: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        colour.r(),
        colour.g(),
        colour.b(),
        (colour.a() as f32 * alpha.clamp(0.0, 1.0)).round() as u8,
    )
}

/// Every Shape in the graph that has a mesh path that loads, plus every Mesh
/// Import and Import node whose Rendering rows show it.
pub(crate) fn placed(graph: &Graph) -> Vec<Placed> {
    let mut out = Vec::new();
    for node in graph.nodes() {
        // A Shape node's mesh, a Mesh Import node and an Import node all draw.
        let (mesh, look) = match &node.kind {
            NodeKind::Shape(shape) => (shape.mesh.clone(), Look::accent()),
            NodeKind::MeshImport(params) => {
                if !params.flow.show_in_viewport {
                    continue;
                }
                (params.effective_mesh(), flow_look(&params.flow))
            }
            NodeKind::Import(params) if params.mesh_active() => {
                if !params.flow.show_in_viewport {
                    continue;
                }
                (params.effective_mesh(), flow_look(&params.flow))
            }
            _ => continue,
        };
        if mesh.path.is_empty() {
            continue;
        }
        let path = mesh.path.clone();
        let triangles = CACHE.with(|cache| {
            cache
                .borrow_mut()
                .entry(path.clone())
                .or_insert_with(|| openember_mesh::load(std::path::Path::new(&path)).ok())
                .clone()
        });
        if let Some(triangles) = triangles {
            out.push(Placed {
                triangles,
                offset: mesh.offset,
                scale: mesh.scale,
                rotation: mesh.rotation,
                look,
            });
        }
    }
    out
}

/// The placed point of a mesh vertex: centred on the bounds, scaled, rotated
/// about x then y then z (degrees), then moved by the offset.
fn place(point: [f32; 3], offset: [f32; 3], scale: f32, rotation: [f32; 3], centre: Vec3) -> Vec3 {
    let local = (Vec3::from(point) - centre) * scale;
    Vec3::from(offset) + Vec3::from(openember_mesh::rotate_point(rotation, local.to_array()))
}

fn centre_of(triangles: &[[[f32; 3]; 3]]) -> Vec3 {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for triangle in triangles {
        for point in triangle {
            low = low.min(Vec3::from(*point));
            high = high.max(Vec3::from(*point));
        }
    }
    (low + high) * 0.5
}

/// One filled triangle, or nothing when it falls outside the viewport.
fn filled_triangle(
    a: Vec3,
    b: Vec3,
    c: Vec3,
    camera: &ViewCamera,
    rect: Rect,
    look: Look,
) -> Option<Shape> {
    let normal = (b - a).cross(c - a).normalize_or_zero();
    let (Some(a), Some(b), Some(c)) = (
        project(a, camera, rect),
        project(b, camera, rect),
        project(c, camera, rect),
    ) else {
        return None;
    };
    if !rect.contains(a) || !rect.contains(b) || !rect.contains(c) {
        return None;
    }
    let light = Vec3::new(0.3, 0.8, 0.5).normalize();
    let lambert = 0.45 + 0.55 * normal.dot(light).abs();
    let colour = with_alpha(
        Color32::from_rgb(
            (look.colour.r() as f32 * lambert).round() as u8,
            (look.colour.g() as f32 * lambert).round() as u8,
            (look.colour.b() as f32 * lambert).round() as u8,
        ),
        look.opacity,
    );
    let mut mesh = egui::Mesh::default();
    for pos in [a, b, c] {
        mesh.colored_vertex(pos, colour);
    }
    mesh.add_triangle(0, 1, 2);
    Some(Shape::mesh(mesh))
}

/// Tessellated meshes and wireframes for the frame's paint jobs.
pub(crate) fn jobs(
    ctx: &egui::Context,
    graph: &Graph,
    camera: &ViewCamera,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let meshes = placed(graph);
    if meshes.is_empty() {
        return Vec::new();
    }
    let mut shapes: Vec<Shape> = Vec::new();
    let mut drawn = 0usize;
    let mut filled = 0usize;
    for mesh in &meshes {
        let centre = centre_of(&mesh.triangles);
        if mesh.look.wireframe {
            let stroke = Stroke::new(
                1.0,
                with_alpha(mesh.look.colour, 0.9 * mesh.look.opacity.max(0.35)),
            );
            for triangle in &mesh.triangles {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    if drawn >= MAX_SEGMENTS {
                        break;
                    }
                    let from = place(triangle[a], mesh.offset, mesh.scale, mesh.rotation, centre);
                    let to = place(triangle[b], mesh.offset, mesh.scale, mesh.rotation, centre);
                    let (Some(from), Some(to)) =
                        (project(from, camera, rect), project(to, camera, rect))
                    else {
                        continue;
                    };
                    if !rect.contains(from) || !rect.contains(to) {
                        continue;
                    }
                    shapes.push(Shape::line_segment([from, to], stroke));
                    drawn += 1;
                }
                if drawn >= MAX_SEGMENTS {
                    break;
                }
            }
        }
        if mesh.look.shaded && mesh.look.opacity > 0.0 {
            for triangle in &mesh.triangles {
                if filled >= MAX_FILLED {
                    break;
                }
                let a = place(triangle[0], mesh.offset, mesh.scale, mesh.rotation, centre);
                let b = place(triangle[1], mesh.offset, mesh.scale, mesh.rotation, centre);
                let c = place(triangle[2], mesh.offset, mesh.scale, mesh.rotation, centre);
                if let Some(shape) = filled_triangle(a, b, c, camera, rect, mesh.look) {
                    shapes.push(shape);
                    filled += 1;
                }
            }
        }
    }
    if shapes.is_empty() {
        return Vec::new();
    }
    let clipped: Vec<egui::epaint::ClippedShape> = shapes
        .into_iter()
        .map(|shape| egui::epaint::ClippedShape {
            shape,
            clip_rect: rect,
            transform_after_tessellation: Default::default(),
        })
        .collect();
    ctx.tessellate(clipped, ctx.pixels_per_point())
}
