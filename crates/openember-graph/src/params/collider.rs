//! Solids that smoke cannot enter.

use serde::{Deserialize, Serialize};

use super::ShapeParams;

/// The kinds of solid a graph can hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColliderKind {
    /// A box of `size`.
    #[default]
    Box,
    /// A ball of `radius`.
    Sphere,
    /// An endless slab of half thickness `radius` around `position`, facing
    /// `normal`.
    Plane,
    /// A cylinder of `radius` and height `size[1]`, standing on y.
    Cylinder,
    /// A surface read from an OBJ file and turned into solid cells.
    Mesh,
}

impl ColliderKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Plane => "plane",
            Self::Cylinder => "cylinder",
            Self::Mesh => "mesh",
        }
    }
}

/// Geometry and blocking rules of one solid.
///
/// Every length is in metres and `position` is measured from the centre of the
/// simulation box. A one-way collider only stops flow that moves along
/// `normal`; the other direction passes through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColliderParams {
    /// Which solid this is.
    pub kind: ColliderKind,
    /// Box extent along x, y and z.
    pub size: [f32; 3],
    /// Sphere radius, and the half thickness of a plane.
    pub radius: f32,
    /// Centre of the solid in metres.
    pub position: [f32; 3],
    /// Rotation of the solid in degrees, applied x then y then z.
    pub rotation: [f32; 3],
    /// How much of the normal velocity a hit gives back, from 0 to 1.
    pub bounce: f32,
    /// How much of the sliding velocity a hit keeps, 1 is free, 0 is sticky.
    pub friction: f32,
    /// Clear smoke and heat in every cell that touches the solid.
    pub kill_on_contact: bool,
    /// Face direction of a plane, and the blocking direction of a one-way
    /// collider.
    pub normal: [f32; 3],
    /// Block only flow that moves along `normal`.
    pub one_way: bool,
    /// A box with one face left open.
    pub open: bool,
    /// Which face `open` removes: 0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z.
    pub side: u32,
    /// OBJ file for a mesh collider, relative to the document.
    pub mesh: Option<String>,
    /// Mark the inside of a closed mesh solid, instead of a shell near the
    /// surface. A mesh shape that collides uses this.
    pub inside: bool,
    /// Uniform scale applied to a mesh collider's file.
    pub mesh_scale: f32,
    /// Thickness of the wall in metres. 0 is a solid body.
    pub thickness: f32,
    /// Downward pull near the surface, 0 for none.
    pub gravity: f32,
    /// Axis of a cylinder collider, before rotation.
    pub axis: [f32; 3],
    /// Draw this collider's outline in the viewport.
    pub preview: bool,
    /// Colour of that outline, 0 to 1 per channel.
    pub colour: [f32; 3],
    /// Primitive used by a mesh collider that has no OBJ file.
    pub shape: ShapeParams,
    /// Triangles of a mesh collider in its own local frame, filled by the
    /// compiler from the OBJ file. Not saved in `.ember`: compile rebuilds it.
    #[serde(skip)]
    pub triangles: Vec<[[f32; 3]; 3]>,
}

impl Default for ColliderParams {
    fn default() -> Self {
        Self {
            kind: ColliderKind::Box,
            size: [0.4; 3],
            radius: 0.2,
            position: [0.0; 3],
            rotation: [0.0; 3],
            bounce: 0.0,
            friction: 0.2,
            kill_on_contact: false,
            normal: [0.0, 1.0, 0.0],
            one_way: false,
            open: false,
            side: 0,
            mesh: None,
            inside: false,
            mesh_scale: 1.0,
            thickness: 0.0,
            gravity: 0.0,
            axis: [0.0, 1.0, 0.0],
            preview: true,
            colour: [0.95, 0.47, 0.16],
            shape: ShapeParams::sphere(0.25, [0.0, 0.0, 0.0]),
            triangles: Vec::new(),
        }
    }
}

impl ColliderParams {
    /// A box of `size` at `position`.
    pub fn boxed(size: [f32; 3], position: [f32; 3]) -> Self {
        Self {
            kind: ColliderKind::Box,
            size,
            position,
            ..Self::default()
        }
    }

    /// A ball of `radius` at `position`.
    pub fn sphere(radius: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ColliderKind::Sphere,
            radius,
            position,
            ..Self::default()
        }
    }

    /// A cylinder of `radius` and height, at `position`.
    pub fn cylinder(radius: f32, height: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ColliderKind::Cylinder,
            radius,
            size: [radius * 2.0, height, radius * 2.0],
            position,
            ..Self::default()
        }
    }

    /// The same collider, turned by `degrees` about x, then y, then z.
    pub fn with_rotation(mut self, degrees: [f32; 3]) -> Self {
        self.rotation = degrees;
        self
    }

    /// The same collider, with the feel of a hit.
    pub fn with_feel(mut self, bounce: f32, friction: f32, kill_on_contact: bool) -> Self {
        self.bounce = bounce.clamp(0.0, 1.0);
        self.friction = friction.clamp(0.0, 1.0);
        self.kill_on_contact = kill_on_contact;
        self
    }

    /// True when the collider needs an OBJ file. A mesh collider that carries
    /// a primitive shape needs no file.
    pub fn needs_mesh(&self) -> bool {
        self.kind == ColliderKind::Mesh && self.mesh.as_deref().is_some_and(|path| !path.is_empty())
    }

    /// A cylinder collider of `radius` and `height`, along `axis`.
    pub fn cylinder_along(radius: f32, height: f32, axis: [f32; 3], position: [f32; 3]) -> Self {
        Self {
            kind: ColliderKind::Cylinder,
            radius,
            size: [radius * 2.0, height, radius * 2.0],
            position,
            axis,
            ..Self::default()
        }
    }

    /// A mesh collider that takes its shape from a primitive.
    pub fn primitive(shape: ShapeParams, position: [f32; 3]) -> Self {
        Self {
            kind: ColliderKind::Mesh,
            mesh: None,
            shape,
            position,
            ..Self::default()
        }
    }

    /// A closed mesh whose inside is solid, placed at `position`.
    pub fn mesh_solid(path: &str, position: [f32; 3], scale: f32) -> Self {
        Self {
            kind: ColliderKind::Mesh,
            position,
            mesh: Some(path.to_string()),
            inside: true,
            mesh_scale: scale,
            ..Self::default()
        }
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        let blocking = if self.one_way { "one-way" } else { "solid" };
        let open = match (self.open, self.kind) {
            (true, ColliderKind::Box) => format!(", open face {}", self.side),
            _ => String::new(),
        };
        let mesh = match &self.mesh {
            Some(path) => format!(" {path}"),
            None => String::new(),
        };
        let feel = format!(
            ", bounce {:.2}, friction {:.2}{}",
            self.bounce,
            self.friction,
            if self.kill_on_contact { ", kills" } else { "" }
        );
        format!(
            "{} {blocking}, size {:?}, radius {:.2}, at {:?}{feel}{open}{mesh}",
            self.kind.label(),
            self.size,
            self.radius,
            self.position
        )
    }
}
