//! Turns collider geometry into a solid mask the solver can read.

use std::path::Path;

use openember_core::Grid;

use crate::GraphError;
use crate::params::{ColliderKind, ColliderParams};

use super::distance::point_triangle;
use super::obj::load_obj;

/// One solid mask per collider: 1.0 solid, 0.0 free, row-major with x fastest.
pub fn voxelise(
    grid: Grid,
    colliders: &[ColliderParams],
    root: Option<&Path>,
) -> Result<Vec<Vec<f32>>, GraphError> {
    let cells = grid.size[0] as usize * grid.size[1] as usize * grid.size[2] as usize;
    let mut out = Vec::with_capacity(colliders.len());
    for collider in colliders {
        let mut mask = vec![0.0; cells];
        match collider.kind {
            ColliderKind::Mesh if collider.needs_mesh() => {
                fill_mesh(grid, collider, root, &mut mask)?
            }
            ColliderKind::Mesh => {
                // A mesh collider with no OBJ file takes a primitive shape.
                let shape = collider.shape.clone();
                fill(grid, &mut mask, |point| {
                    crate::sample::weight(&shape, point) > 0.0
                })
            }
            ColliderKind::Box => fill(grid, &mut mask, |point| {
                box_solid(collider, point, grid.cell_size)
            }),
            ColliderKind::Sphere => fill(grid, &mut mask, |point| sphere_solid(collider, point)),
            ColliderKind::Plane => fill(grid, &mut mask, |point| plane_solid(collider, point)),
            ColliderKind::Cylinder => {
                fill(grid, &mut mask, |point| cylinder_solid(collider, point))
            }
        }
        out.push(mask);
    }
    Ok(out)
}

/// Marks every cell whose centre passes `solid`.
fn fill(grid: Grid, mask: &mut [f32], solid: impl Fn([f32; 3]) -> bool) {
    for z in 0..grid.size[2] {
        for y in 0..grid.size[1] {
            for x in 0..grid.size[0] {
                if solid(centre(grid, [x, y, z])) {
                    mask[index(grid, [x, y, z])] = 1.0;
                }
            }
        }
    }
}

/// Marks the cells near a triangle of the mesh.
fn fill_mesh(
    grid: Grid,
    collider: &ColliderParams,
    root: Option<&Path>,
    mask: &mut [f32],
) -> Result<(), GraphError> {
    let relative = collider.mesh.as_deref().unwrap_or_default();
    if relative.is_empty() {
        return Err(GraphError::Mesh {
            path: "(none)".to_string(),
            reason: "a mesh collider needs a mesh file".to_string(),
        });
    }
    let path = match root {
        Some(root) => root.join(relative),
        None => Path::new(relative).to_path_buf(),
    };
    let triangles = load_obj(&path)?;
    if collider.inside {
        fill_inside(grid, collider, &triangles, mask);
        return Ok(());
    }
    let triangles = scale_triangles(triangles, collider);
    let reach = 0.5 * grid.cell_size * 3.0_f32.sqrt();
    for triangle in triangles {
        let mut low = [f32::MAX; 3];
        let mut high = [f32::MIN; 3];
        for corner in triangle {
            for axis in 0..3 {
                low[axis] = low[axis].min(corner[axis]);
                high[axis] = high[axis].max(corner[axis]);
            }
        }
        for cell in cells_in(grid, low, high, reach) {
            let point = centre(grid, cell);
            let distance = point_triangle(point, triangle[0], triangle[1], triangle[2]);
            if distance <= reach {
                mask[index(grid, cell)] = 1.0;
            }
        }
    }
    Ok(())
}

/// Marks the inside of a closed mesh: a cell is solid when a ray from its
/// centre crosses the surface an odd number of times.
///
/// The mesh is centred on its own bounds, scaled by `mesh_scale` and moved to
/// the collider's position, the same placement a mesh shape uses.
fn fill_inside(
    grid: Grid,
    collider: &ColliderParams,
    triangles: &[[[f32; 3]; 3]],
    mask: &mut [f32],
) {
    let surface = openember_mesh::Surface::new(triangles.to_vec());
    let (low, high) = surface.bounds();
    let scale = if collider.mesh_scale.is_finite() && collider.mesh_scale > 0.0 {
        collider.mesh_scale
    } else {
        1.0
    };
    let centre = surface.centre();
    let rotation = collider.rotation;
    let placed = |point: [f32; 3]| {
        let scaled = [
            (point[0] - centre[0]) * scale,
            (point[1] - centre[1]) * scale,
            (point[2] - centre[2]) * scale,
        ];
        let turned = turn(scaled, rotation);
        [
            turned[0] + collider.position[0],
            turned[1] + collider.position[1],
            turned[2] + collider.position[2],
        ]
    };
    // Work in the mesh's own frame: move the cell centre back instead.
    let unplace = |point: [f32; 3]| {
        let moved = [
            point[0] - collider.position[0],
            point[1] - collider.position[1],
            point[2] - collider.position[2],
        ];
        let unturned = rotate(moved, rotation);
        [
            unturned[0] / scale + centre[0],
            unturned[1] / scale + centre[1],
            unturned[2] / scale + centre[2],
        ]
    };
    let mut world_low = [f32::MAX; 3];
    let mut world_high = [f32::MIN; 3];
    let corners = [
        [low[0], low[1], low[2]],
        [high[0], low[1], low[2]],
        [low[0], high[1], low[2]],
        [high[0], high[1], low[2]],
        [low[0], low[1], high[2]],
        [high[0], low[1], high[2]],
        [low[0], high[1], high[2]],
        [high[0], high[1], high[2]],
    ];
    for corner in corners {
        let point = placed(corner);
        for axis in 0..3 {
            world_low[axis] = world_low[axis].min(point[axis]);
            world_high[axis] = world_high[axis].max(point[axis]);
        }
    }
    for cell in cells_in(grid, world_low, world_high, 0.0) {
        let point = centre_of(grid, cell);
        if surface.contains(unplace(point)) {
            mask[index(grid, cell)] = 1.0;
        }
    }
}

/// The triangles moved and scaled like a shell mesh collider.
///
/// Rotation turns the scaled triangle about the collider position; zero
/// rotation keeps the old placement exactly.
fn scale_triangles(triangles: Vec<[[f32; 3]; 3]>, collider: &ColliderParams) -> Vec<[[f32; 3]; 3]> {
    let scale = collider.mesh_scale.max(1.0e-6);
    if (collider.mesh_scale - 1.0).abs() < 1.0e-6
        && collider.rotation.iter().all(|value| *value == 0.0)
    {
        return triangles;
    }
    let position = collider.position;
    let rotation = collider.rotation;
    triangles
        .into_iter()
        .map(|triangle| {
            triangle.map(|corner| {
                let local = [
                    corner[0] * scale - position[0],
                    corner[1] * scale - position[1],
                    corner[2] * scale - position[2],
                ];
                let turned = turn(local, rotation);
                [
                    turned[0] + position[0],
                    turned[1] + position[1],
                    turned[2] + position[2],
                ]
            })
        })
        .collect()
}

/// Cells whose centre can be within `reach` of the given bounds.
fn cells_in(grid: Grid, low: [f32; 3], high: [f32; 3], reach: f32) -> Vec<[u32; 3]> {
    let mut out = Vec::new();
    for axis in 0..3 {
        if !(low[axis].is_finite() && high[axis].is_finite()) {
            return out;
        }
    }
    let mut span = [(0u32, 0u32); 3];
    for axis in 0..3 {
        let count = grid.size[axis];
        let half = count as f32 * 0.5;
        let first = ((low[axis] - reach) / grid.cell_size + half - 0.5).floor();
        let last = ((high[axis] + reach) / grid.cell_size + half - 0.5).ceil();
        let limit = count.saturating_sub(1) as f32;
        let first = first.clamp(0.0, limit) as u32;
        let last = last.clamp(0.0, limit) as u32;
        span[axis] = (first.min(last), last);
    }
    for z in span[2].0..=span[2].1 {
        for y in span[1].0..=span[1].1 {
            for x in span[0].0..=span[0].1 {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Centre of one cell in metres from the centre of the box.
fn centre_of(grid: Grid, cell: [u32; 3]) -> [f32; 3] {
    centre(grid, cell)
}

fn index(grid: Grid, cell: [u32; 3]) -> usize {
    cell[0] as usize
        + grid.size[0] as usize * (cell[1] as usize + grid.size[1] as usize * cell[2] as usize)
}

/// Centre of one cell in metres from the centre of the box.
fn centre(grid: Grid, cell: [u32; 3]) -> [f32; 3] {
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    [
        (cell[0] as f32 + 0.5 - half[0]) * grid.cell_size,
        (cell[1] as f32 + 0.5 - half[1]) * grid.cell_size,
        (cell[2] as f32 + 0.5 - half[2]) * grid.cell_size,
    ]
}

fn box_solid(collider: &ColliderParams, point: [f32; 3], cell: f32) -> bool {
    let local = local(collider, point);
    let inside = (0..3).all(|axis| local[axis].abs() <= collider.size[axis] * 0.5);
    if !inside {
        return false;
    }
    if !collider.open {
        return true;
    }
    // One cell next to the open face is left free, so smoke can pass out.
    let side = collider.side.min(5) as usize;
    let axis = side / 2;
    let sign = if side.is_multiple_of(2) { 1.0 } else { -1.0 };
    let face = collider.size[axis] * 0.5;
    let depth = face - sign * local[axis];
    depth > cell.max(1e-6)
}

fn sphere_solid(collider: &ColliderParams, point: [f32; 3]) -> bool {
    let local = local(collider, point);
    let r = collider.radius;
    local[0] * local[0] + local[1] * local[1] + local[2] * local[2] <= r * r
}

fn cylinder_solid(collider: &ColliderParams, point: [f32; 3]) -> bool {
    let local = along_axis(collider, local(collider, point));
    let radius = collider.radius.max(1.0e-4);
    let half = collider.size[1].abs().max(1.0e-4) * 0.5;
    let radial = local[0] * local[0] + local[2] * local[2];
    if local[1].abs() > half || radial > radius * radius {
        return false;
    }
    // A wall thickness above zero leaves the middle empty, so the smoke can
    // flow through the tube.
    if collider.thickness > 0.0 {
        let inner = (radius - collider.thickness).max(1.0e-4);
        return radial >= inner * inner;
    }
    true
}

/// Turns a point in the collider's frame so `axis` becomes the y axis, which
/// is the frame every cylinder test uses.
fn along_axis(collider: &ColliderParams, local: [f32; 3]) -> [f32; 3] {
    let n = unit(collider.axis);
    if (n[1].abs() - 1.0).abs() < 1.0e-6 {
        return local;
    }
    let helper = if n[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(n, helper));
    let v = cross(n, u);
    [
        local[0] * u[0] + local[1] * u[1] + local[2] * u[2],
        local[0] * n[0] + local[1] * n[1] + local[2] * n[2],
        local[0] * v[0] + local[1] * v[1] + local[2] * v[2],
    ]
}

/// Cross product of two vectors.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A plane is a half-space: everything below the surface, along `normal`, is
/// solid, so smoke above it spreads along the surface.
fn plane_solid(collider: &ColliderParams, point: [f32; 3]) -> bool {
    let local = local(collider, point);
    let normal = unit(collider.normal);
    let distance = local[0] * normal[0] + local[1] * normal[1] + local[2] * normal[2];
    let half = if collider.thickness > 0.0 {
        collider.thickness * 0.5
    } else {
        collider.radius
    };
    distance.abs() <= half
}

/// The point in the collider's own frame: moved to its centre, then turned
/// back by its rotation so the shape tests stay axis aligned.
fn local(collider: &ColliderParams, point: [f32; 3]) -> [f32; 3] {
    let moved = [
        point[0] - collider.position[0],
        point[1] - collider.position[1],
        point[2] - collider.position[2],
    ];
    rotate(moved, collider.rotation)
}

/// Turns a point by `degrees` about x, then y, then z.
fn turn(point: [f32; 3], degrees: [f32; 3]) -> [f32; 3] {
    rotate(point, [-degrees[0], -degrees[1], -degrees[2]])
}

/// Turns a point by the negative of `degrees` about x, then y, then z.
fn rotate(point: [f32; 3], degrees: [f32; 3]) -> [f32; 3] {
    if degrees.iter().all(|value| *value == 0.0) {
        return point;
    }
    let [rx, ry, rz] = degrees.map(|value| -value.to_radians());
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    let x = [
        point[0],
        cx * point[1] - sx * point[2],
        sx * point[1] + cx * point[2],
    ];
    let y = [cy * x[0] + sy * x[2], x[1], -sy * x[0] + cy * x[2]];
    [cz * y[0] - sz * y[1], sz * y[0] + cz * y[1], y[2]]
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return [0.0, 1.0, 0.0];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}
