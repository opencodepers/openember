//! A small OBJ reader and surface sampler.
//!
//! The crate is used by the graph's Shape node: a mesh can emit from its
//! surface or stand in as a solid. Nothing here touches the GPU or the file
//! system beyond reading one text file.

mod obj;
mod sample;

pub use obj::{MAX_BYTES, MAX_TRIANGLES, load, parse, parse_named};
pub use sample::{Surface, rotate_point};

/// What went wrong while reading a mesh, with the path it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeshError {
    /// Path that was read, or `(text)` for a string.
    pub path: String,
    /// One sentence about the problem.
    pub reason: String,
}

impl MeshError {
    /// An error for `path` with `reason`.
    pub fn new(path: &str, reason: impl Into<String>) -> Self {
        Self {
            path: path.to_string(),
            reason: reason.into(),
        }
    }
}

impl std::fmt::Display for MeshError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.path, self.reason)
    }
}

impl std::error::Error for MeshError {}

/// Reads a mesh file into a [`Surface`].
pub fn load_surface(path: &std::path::Path) -> Result<Surface, MeshError> {
    load(path).map(Surface::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: &str = "\
# two triangles
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
vt 0 0
vn 0 0 1
usemtl none
f 1/1/1 2/1/1 3/1/1
f 1 3 4
";

    #[test]
    fn an_obj_with_two_triangles_parses_two_faces() {
        let surface = Surface::new(parse(TWO).expect("two triangles parse"));
        assert_eq!(surface.triangle_count(), 2);
        assert_eq!(surface.triangles[0].len(), 3);
        let (low, high) = surface.bounds();
        assert_eq!(low, [0.0, 0.0, 0.0]);
        assert_eq!(high, [1.0, 1.0, 0.0]);
    }

    #[test]
    fn a_quad_is_fanned_into_two_triangles() {
        let text = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let triangles = parse(text).expect("a quad parses");
        assert_eq!(triangles.len(), 2);
        // Fan from vertex 1: triangles 123 and 134 cover the whole square
        // without overlapping (the old sliding window gave 123 and 234).
        assert_eq!(
            triangles[0],
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]
        );
        assert_eq!(
            triangles[1],
            [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
        );
    }

    #[test]
    fn sampled_points_sit_on_the_mesh_surface() {
        let surface = Surface::new(parse(TWO).expect("two triangles parse"));
        let points = surface.sample_surface(500, 7, [0.0; 3], 1.0, [0.0; 3]);
        assert_eq!(points.len(), 500);
        for point in points {
            // The mesh is centred on its bounds, so the square runs -0.5..0.5.
            assert!(point[2].abs() < 1.0e-5, "off the plane: {point:?}");
            assert!((-0.5 - 1.0e-5..=0.5 + 1.0e-5).contains(&point[0]));
            assert!((-0.5 - 1.0e-5..=0.5 + 1.0e-5).contains(&point[1]));
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_points() {
        let surface = Surface::new(parse(TWO).expect("two triangles parse"));
        let first = surface.sample_surface(64, 42, [0.1, 0.2, 0.3], 2.0, [0.0; 3]);
        let second = surface.sample_surface(64, 42, [0.1, 0.2, 0.3], 2.0, [0.0; 3]);
        assert_eq!(first, second);
        let other = surface.sample_surface(64, 43, [0.1, 0.2, 0.3], 2.0, [0.0; 3]);
        assert_ne!(first, other);
    }

    #[test]
    fn the_offset_and_scale_place_the_mesh() {
        let text = "v -1 -1 -1\nv 1 -1 -1\nv 0 1 1\nf 1 2 3\n";
        let surface = Surface::new(parse(text).expect("one triangle parses"));
        let points = surface.sample_surface(8, 1, [0.0, 5.0, 0.0], 0.5, [0.0; 3]);
        for point in points {
            // Centred first, then halved, then moved up by five metres.
            assert!((point[0]).abs() <= 0.5 + 1.0e-5);
            assert!((4.5..=5.5).contains(&point[1]));
        }
    }

    #[test]
    fn rotation_turns_centred_scaled_points_about_x_then_y_then_z() {
        let surface = Surface::new(parse(TWO).expect("two triangles parse"));
        let base = surface.sample_surface(300, 11, [0.0; 3], 1.0, [0.0; 3]);
        let rotated = surface.sample_surface(300, 11, [0.5, 0.0, 0.0], 2.0, [0.0, 0.0, 90.0]);
        assert_eq!(base.len(), 300, "unrotated sample count");
        assert_eq!(rotated.len(), 300, "rotated sample count");
        for (before, after) in base.iter().zip(rotated.iter()) {
            // Z rotation +90 maps (x, y, 0) -> (-y, x, 0); then scale 2 and offset.
            let want = [0.5 - 2.0 * before[1], 2.0 * before[0], 0.0];
            for axis in 0..3 {
                assert!(
                    (after[axis] - want[axis]).abs() < 1.0e-5,
                    "rotated point {after:?} should be {want:?}"
                );
            }
        }
        let y = rotate_point([0.0, 90.0, 0.0], [1.0, 0.0, 0.0]);
        assert!(y[0].abs() < 1.0e-6 && y[1].abs() < 1.0e-6 && (y[2] + 1.0).abs() < 1.0e-6);
        let x = rotate_point([90.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!(x[0].abs() < 1.0e-6 && x[1].abs() < 1.0e-6 && (x[2] - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn a_file_without_faces_is_refused() {
        let error = parse("v 0 0 0\n").expect_err("no faces is an error");
        assert!(error.reason.contains("no triangles"), "{error}");
    }

    #[test]
    fn a_closed_cube_has_an_inside() {
        let cube = cube();
        let surface = Surface::new(parse(&cube).expect("cube parses"));
        assert!(surface.contains([0.0, 0.0, 0.0]));
        assert!(!surface.contains([0.9, 0.0, 0.0]));
        assert!(!surface.contains([2.0, 2.0, 2.0]));
    }

    /// A unit cube from eight corners and twelve triangles.
    fn cube() -> String {
        let mut text =
            String::from("v -0.5 -0.5 -0.5\nv 0.5 -0.5 -0.5\nv 0.5 0.5 -0.5\nv -0.5 0.5 -0.5\n");
        text.push_str("v -0.5 -0.5 0.5\nv 0.5 -0.5 0.5\nv 0.5 0.5 0.5\nv -0.5 0.5 0.5\n");
        for face in [
            [1, 4, 3, 2],
            [5, 6, 7, 8],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 4, 8, 7],
            [4, 1, 5, 8],
        ] {
            text.push_str(&format!(
                "f {} {} {} {}\n",
                face[0], face[1], face[2], face[3]
            ));
        }
        text
    }
}
