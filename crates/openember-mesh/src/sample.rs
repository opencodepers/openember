//! Surface sampling and an inside test for triangle meshes.

/// Rotates a vector by Euler angles in degrees, about x, then y, then z.
/// This matches `ShapeParams::rotation` on desktop and `gzRotXYZ` on web.
pub fn rotate_point(degrees: [f32; 3], vector: [f32; 3]) -> [f32; 3] {
    let [rx, ry, rz] = [
        degrees[0].to_radians(),
        degrees[1].to_radians(),
        degrees[2].to_radians(),
    ];
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    let [x, y, z] = vector;
    [
        cz * cy * x + (cz * sy * sx - sz * cx) * y + (cz * sy * cx + sz * sx) * z,
        sz * cy * x + (sz * sy * sx + cz * cx) * y + (sz * sy * cx - cz * sx) * z,
        -sy * x + cy * sx * y + cy * cx * z,
    ]
}

/// A triangle soup with a deterministic surface sampler and a parity test.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surface {
    /// Every triangle, in metres as the file has them.
    pub triangles: Vec<[[f32; 3]; 3]>,
}

impl Surface {
    /// A surface from triangles.
    pub fn new(triangles: Vec<[[f32; 3]; 3]>) -> Self {
        Self { triangles }
    }

    /// Triangles in the mesh.
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// Axis-aligned bounds of every corner.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut low = [f32::MAX; 3];
        let mut high = [f32::MIN; 3];
        for triangle in &self.triangles {
            for corner in triangle {
                for axis in 0..3 {
                    low[axis] = low[axis].min(corner[axis]);
                    high[axis] = high[axis].max(corner[axis]);
                }
            }
        }
        if self.triangles.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        (low, high)
    }

    /// Centre of the bounds, used to place the mesh around its own origin.
    pub fn centre(&self) -> [f32; 3] {
        let (low, high) = self.bounds();
        [
            (low[0] + high[0]) * 0.5,
            (low[1] + high[1]) * 0.5,
            (low[2] + high[2]) * 0.5,
        ]
    }

    /// Area-weighted sample points on the triangles.
    ///
    /// The mesh is centred on its own bounds, scaled by `scale`, rotated by
    /// `rotation` (degrees, about x then y then z) and moved by `offset`. The
    /// same `seed` gives the same points every run.
    pub fn sample_surface(
        &self,
        count: u32,
        seed: u64,
        offset: [f32; 3],
        scale: f32,
        rotation: [f32; 3],
    ) -> Vec<[f32; 3]> {
        let count = count.min(200_000) as usize;
        if count == 0 || self.triangles.is_empty() {
            return Vec::new();
        }
        let areas = cumulative_areas(&self.triangles);
        let total = *areas.last().unwrap_or(&0.0);
        if !(total.is_finite() && total > 0.0) {
            return Vec::new();
        }
        let centre = self.centre();
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let mut rng = Rng::new(seed ^ 0x9E37_79B9_7F4A_7C15);
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let pick = rng.unit() * total;
            let index = areas
                .partition_point(|area| *area < pick)
                .min(areas.len() - 1);
            let triangle = self.triangles[index];
            let (u, v) = (rng.unit(), rng.unit());
            // Square-root warp keeps the samples uniform over the triangle.
            let su = u.sqrt();
            let (a, b) = (1.0 - su, su * (1.0 - v));
            let c = su * v;
            let mut point = [0.0; 3];
            for axis in 0..3 {
                point[axis] = a * triangle[0][axis] + b * triangle[1][axis] + c * triangle[2][axis];
            }
            let local = [
                scale * (point[0] - centre[0]),
                scale * (point[1] - centre[1]),
                scale * (point[2] - centre[2]),
            ];
            let placed = rotate_point(rotation, local);
            out.push([
                offset[0] + placed[0],
                offset[1] + placed[1],
                offset[2] + placed[2],
            ]);
        }
        out
    }

    /// True when `point` is inside a closed mesh, by a ray-crossing parity test.
    ///
    /// The ray runs along +x with a small tilt, so it does not run along a
    /// face or an edge of an axis-aligned mesh. An open mesh gives whatever
    /// the parity says for its shell, which is close to "inside the volume the
    /// shell encloses" for a funnel and undefined for a flat sheet.
    pub fn contains(&self, point: [f32; 3]) -> bool {
        let direction = normalised([1.0, 1.0e-3, 2.0e-3]);
        let mut hits = 0usize;
        for triangle in &self.triangles {
            if let Some(distance) = hit(point, direction, *triangle)
                && distance > 1.0e-6
            {
                hits += 1;
            }
        }
        hits % 2 == 1
    }
}

/// Distance along `direction` to the triangle, or `None` when the ray misses.
fn hit(origin: [f32; 3], direction: [f32; 3], triangle: [[f32; 3]; 3]) -> Option<f32> {
    let edge1 = sub(triangle[1], triangle[0]);
    let edge2 = sub(triangle[2], triangle[0]);
    let pvec = cross(direction, edge2);
    let det = dot(edge1, pvec);
    if det.abs() < 1.0e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(origin, triangle[0]);
    let u = dot(tvec, pvec) * inv;
    if !(-1.0e-6..=1.0 + 1.0e-6).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, edge1);
    let v = dot(direction, qvec) * inv;
    if v < -1.0e-6 || u + v > 1.0 + 1.0e-6 {
        return None;
    }
    Some(dot(edge2, qvec) * inv)
}

/// Running triangle areas, last value the total.
fn cumulative_areas(triangles: &[[[f32; 3]; 3]]) -> Vec<f32> {
    let mut out = Vec::with_capacity(triangles.len());
    let mut sum = 0.0;
    for triangle in triangles {
        let a = sub(triangle[1], triangle[0]);
        let b = sub(triangle[2], triangle[0]);
        let c = cross(a, b);
        sum += 0.5 * dot(c, c).sqrt();
        out.push(sum);
    }
    out
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalised(v: [f32; 3]) -> [f32; 3] {
    let length = dot(v, v).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// SplitMix64, so a seed always gives the same points.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // Mixing the seed, rather than forcing a bit, keeps seed 42 and seed
        // 43 different.
        Self(seed ^ 0xA076_1D64_78BD_642F)
    }

    /// Next value in `0..1`.
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 40) as f32 / 16_777_216.0
    }
}
