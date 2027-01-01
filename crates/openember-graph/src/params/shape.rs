//! The shape that a source injects into.

use serde::{Deserialize, Serialize};

use super::Falloff;
use super::Hole;
use super::shape_nodes::{ShapeBlend, ShapeNoise};

/// A primitive source volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    /// A box with extents `size`.
    Box,
    /// A ball of `radius`, hollow when `shell` is above zero.
    #[default]
    Sphere,
    /// A cylinder of `radius` and `height`, solid or a tube wall.
    Cylinder,
    /// A ring of `major_radius` with a tube of `minor_radius`.
    Torus,
    /// A cone of `radius` at its base, `height` tall, point up.
    Cone,
    /// A flat plate `size[0]` by `size[2]`, `shell` thick.
    Plane,
    /// A cylinder of `radius` with a round cap at each end, `height` tall.
    Capsule,
    /// A thin flat annulus in the xz plane, like a ring of logs: `ring_inner`
    /// at the inside, `ring_width` radial and `ring_thickness` tall, with
    /// seeded noise that tears fuel rate and injection velocity into tongues.
    Ring,
}

impl ShapeKind {
    /// Every primitive, in menu order.
    pub const ALL: [Self; 8] = [
        Self::Box,
        Self::Sphere,
        Self::Cylinder,
        Self::Cone,
        Self::Torus,
        Self::Plane,
        Self::Capsule,
        Self::Ring,
    ];

    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Cylinder => "cylinder",
            Self::Torus => "torus",
            Self::Cone => "cone",
            Self::Plane => "plane",
            Self::Capsule => "capsule",
            Self::Ring => "ring",
        }
    }
}

/// What a mesh shape does: emit from its surface, or stand in as a solid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshMode {
    /// Fire the emitter from points on the mesh surface.
    #[default]
    Emit,
    /// Treat the closed mesh as a solid the smoke cannot enter.
    Collide,
}

impl MeshMode {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Emit => "emit",
            Self::Collide => "collide",
        }
    }
}

/// A small shape record used as the fallback of a shape node.
///
/// A `Shape: Transform`, `Shape: Blend`, `Shape: Modifier` or `Shape: Noise`
/// node needs a shape of its own for the case where nothing is linked into it,
/// and this is that shape: a primitive and where it sits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeSource {
    /// Which primitive this is.
    pub kind: ShapeKind,
    /// Box extents, also the plate size of a plane.
    pub size: [f32; 3],
    /// Sphere, cylinder, cone and capsule radius.
    pub radius: f32,
    /// Cylinder, cone and capsule height.
    pub height: f32,
    /// Centre in metres from the middle of the simulation box.
    pub position: [f32; 3],
}

impl Default for ShapeSource {
    fn default() -> Self {
        Self {
            kind: ShapeKind::Sphere,
            size: [0.3; 3],
            radius: 0.2,
            height: 0.4,
            position: [0.0; 3],
        }
    }
}

impl ShapeSource {
    /// A ball of 0.2 m at the middle.
    pub fn sphere() -> Self {
        Self::default()
    }

    /// A 0.3 m box at the middle.
    pub fn boxed() -> Self {
        Self {
            kind: ShapeKind::Box,
            ..Self::default()
        }
    }

    /// The shape itself, ready to compile.
    pub fn resolve(&self) -> ShapeParams {
        ShapeParams {
            kind: self.kind,
            size: self.size,
            radius: self.radius,
            height: self.height,
            position: self.position,
            ..ShapeParams::default()
        }
    }
}

/// An OBJ mesh used by a shape, with the placement and injection settings.
///
/// The mesh is centred on its own bounds, scaled by `scale` and moved by
/// `offset`, so the file does not have to sit at the origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshShape {
    /// Emit from the surface, or act as a solid.
    pub mode: MeshMode,
    /// OBJ file, relative to the working folder. Empty means "no mesh".
    pub path: String,
    /// Surface points to sample when emitting.
    pub samples: u32,
    /// Placement offset in metres.
    pub offset: [f32; 3],
    /// Uniform scale of the file.
    pub scale: f32,
    /// Euler rotation about x, y and z in degrees, applied after centring and
    /// scaling and before the offset, the same order as ShapeParams rotation.
    pub rotation: [f32; 3],
    /// Fuel of every emitted sample, 0 to 1.
    pub density: f32,
    /// Temperature of every emitted sample.
    pub temperature: f32,
    /// Seed of the surface sampling; the same seed gives the same points.
    pub seed: u64,
    /// Per-axis gate on the velocity a mesh emitter injects, 0 or 1. Set by
    /// the mesh import mask; not saved, because the mask rows hold the switch.
    #[serde(skip)]
    pub velocity_mask: [f32; 3],
}

impl Default for MeshShape {
    fn default() -> Self {
        Self {
            mode: MeshMode::Emit,
            path: String::new(),
            samples: 2_000,
            offset: [0.0; 3],
            scale: 1.0,
            rotation: [0.0; 3],
            density: 0.6,
            temperature: 0.0,
            seed: 1,
            velocity_mask: [1.0; 3],
        }
    }
}

impl MeshShape {
    /// A mesh that emits from its surface.
    pub fn emit(path: &str, samples: u32, offset: [f32; 3], scale: f32) -> Self {
        Self {
            mode: MeshMode::Emit,
            path: path.to_string(),
            samples,
            offset,
            scale,
            ..Self::default()
        }
    }

    /// A closed mesh that acts as a solid.
    pub fn collide(path: &str, offset: [f32; 3], scale: f32) -> Self {
        Self {
            mode: MeshMode::Collide,
            path: path.to_string(),
            offset,
            scale,
            ..Self::default()
        }
    }

    /// The same mesh with its injection values.
    pub fn with_injection(mut self, density: f32, temperature: f32) -> Self {
        self.density = density.clamp(0.0, 1.0);
        self.temperature = temperature.max(0.0);
        self
    }

    /// True when the shape should read a file.
    pub fn active(&self) -> bool {
        !self.path.trim().is_empty()
    }
}

/// Geometry, placement and falloff of a source shape.
///
/// Every length is in metres. `position` is measured from the centre of the
/// simulation box, so `[0, 0, 0]` is the middle. `rotation` is in degrees,
/// applied about x, then y, then z. Only the fields that `kind` uses are read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeParams {
    /// Which primitive this is.
    pub kind: ShapeKind,
    /// Box extents along x, y and z.
    pub size: [f32; 3],
    /// Sphere radius, also the cylinder radius.
    pub radius: f32,
    /// Wall thickness of a hollow sphere or of an open cylinder.
    pub shell: f32,
    /// Cylinder height.
    pub height: f32,
    /// A solid cylinder when true; a tube wall when false.
    pub capped: bool,
    /// Distance from the torus centre to the middle of its ring.
    pub major_radius: f32,
    /// Radius of the torus tube.
    pub minor_radius: f32,
    /// Inner radius of a `Ring` annulus, in metres.
    pub ring_inner: f32,
    /// Radial thickness of the `Ring` band, in metres.
    pub ring_width: f32,
    /// Vertical thickness of the `Ring` band, in metres.
    pub ring_thickness: f32,
    /// Strength of the seeded noise that tears a `Ring` into separate
    /// tongues, 0 (off) to 1 (full). Zero keeps every older shape identical.
    pub ring_noise: f32,
    /// Feature size of the ring noise, in grid cells per noise cell.
    pub ring_noise_scale: f32,
    /// Octaves of the ring noise, 1 to 4.
    pub ring_noise_octaves: u32,
    /// Seed of the ring noise.
    pub ring_noise_seed: u32,
    /// Centre of the shape in metres.
    pub position: [f32; 3],
    /// Euler rotation about x, y and z in degrees.
    pub rotation: [f32; 3],
    /// Uniform scale of the primitive about its position. 1 by default, so an
    /// older shape keeps its size.
    pub scale: f32,
    /// Multiplier on the fuel of the emitter that uses this shape.
    pub density: f32,
    /// Multiplier on the injected temperature.
    pub temperature: f32,
    /// Multiplier on the emit speed of the emitter that uses this shape.
    ///
    /// The direction always comes from the emitter's own velocity vector; this
    /// value only scales how fast the gas leaves. 0 stops the jet, 1 keeps the
    /// emitter's speed, 6 gives six times that speed. It is a multiplier and
    /// not a speed in metres per second, because 1.0 must keep every older
    /// preset exactly as it was.
    pub emit_velocity: f32,
    /// Falloff towards the edge.
    pub falloff: Falloff,
    /// Regions cut out of the shape.
    pub holes: Vec<Hole>,
    /// An OBJ mesh for this shape. Empty by default, so every older shape
    /// keeps its primitive.
    pub mesh: MeshShape,
    /// Metres added to the surface by a `Shape: Modifier` above this shape.
    /// Zero keeps the primitive it was before.
    pub inflate: f32,
    /// Power on the falloff curve. 1 keeps it.
    pub falloff_power: f32,
    /// A second shape folded in by a `Shape: Blend`.
    pub blend: ShapeBlend,
    /// Surface noise folded in by a `Shape: Noise`.
    pub noise: ShapeNoise,
    /// A region cut out by a `Shape: Modifier`.
    pub clip: Option<Box<ShapeParams>>,
    /// Why the mesh could not be read, when it could not. Not saved.
    #[serde(skip)]
    pub mesh_error: Option<String>,
}

impl Default for ShapeParams {
    fn default() -> Self {
        Self {
            kind: ShapeKind::Sphere,
            size: [0.4; 3],
            radius: 0.1,
            shell: 0.0,
            height: 0.4,
            capped: true,
            major_radius: 0.3,
            minor_radius: 0.1,
            ring_inner: 0.30,
            ring_width: 0.08,
            ring_thickness: 0.05,
            ring_noise: 0.0,
            ring_noise_scale: 6.0,
            ring_noise_octaves: 3,
            ring_noise_seed: 1,
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: 1.0,
            density: 1.0,
            temperature: 1.0,
            emit_velocity: 1.0,
            falloff: Falloff::none(),
            holes: Vec::new(),
            mesh: MeshShape::default(),
            inflate: 0.0,
            falloff_power: 1.0,
            blend: ShapeBlend::default(),
            noise: ShapeNoise::default(),
            clip: None,
            mesh_error: None,
        }
    }
}

impl ShapeParams {
    /// A box with extents `size` at the given centre.
    pub fn boxed(size: [f32; 3], position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Box,
            size,
            position,
            ..Self::default()
        }
    }

    /// A ball of `radius` at the given centre.
    pub fn sphere(radius: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Sphere,
            radius,
            position,
            ..Self::default()
        }
    }

    /// A cylinder of `radius` and `height`. `capped` makes it solid; an open
    /// cylinder is a tube wall of `shell` metres.
    pub fn cylinder(radius: f32, height: f32, capped: bool, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Cylinder,
            radius,
            height,
            capped,
            position,
            ..Self::default()
        }
    }

    /// A thin flat ring (annulus) of `ring_inner` inside radius, `width`
    /// radial thickness and `thickness` vertical thickness.
    pub fn ring(inner: f32, width: f32, thickness: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Ring,
            ring_inner: inner,
            ring_width: width,
            ring_thickness: thickness,
            position,
            ..Self::default()
        }
    }

    /// A ring of `major_radius` with a tube of `minor_radius`.
    pub fn torus(major_radius: f32, minor_radius: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Torus,
            major_radius,
            minor_radius,
            position,
            ..Self::default()
        }
    }

    /// Sets a hollow shell thickness.
    pub fn with_shell(mut self, shell: f32) -> Self {
        self.shell = shell;
        self
    }

    /// Sets the falloff.
    pub fn with_falloff(mut self, falloff: Falloff) -> Self {
        self.falloff = falloff;
        self
    }

    /// Moves the surface in and out with a seeded noise, so the emitter
    /// footprint is never a flat primitive.
    pub fn with_noise(mut self, amplitude: f32, frequency: f32, seed: u64) -> Self {
        self.noise = crate::params::ShapeNoise {
            amplitude,
            frequency,
            seed,
        };
        self
    }

    /// Adds one hole.
    pub fn with_hole(mut self, hole: Hole) -> Self {
        self.holes.push(hole);
        self
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        let body = match self.kind {
            ShapeKind::Box => format!("box {:?}", self.size),
            ShapeKind::Sphere if self.shell > 0.0 => {
                format!("sphere r {:.3} shell {:.3}", self.radius, self.shell)
            }
            ShapeKind::Sphere => format!("sphere r {:.3}", self.radius),
            ShapeKind::Cylinder => format!(
                "cylinder r {:.3} h {:.3} {}",
                self.radius,
                self.height,
                if self.capped { "capped" } else { "open" }
            ),
            ShapeKind::Torus => format!(
                "torus R {:.3} r {:.3}",
                self.major_radius, self.minor_radius
            ),
            ShapeKind::Cone => format!("cone r {:.3} h {:.3}", self.radius, self.height),
            ShapeKind::Plane => format!("plane {:.3} × {:.3}", self.size[0], self.size[2]),
            ShapeKind::Capsule => format!("capsule r {:.3} h {:.3}", self.radius, self.height),
            ShapeKind::Ring => format!(
                "ring inner {:.3} width {:.3} thickness {:.3} noise {:.2}",
                self.ring_inner, self.ring_width, self.ring_thickness, self.ring_noise
            ),
        };
        let holes = match self.holes.len() {
            0 => String::new(),
            count => format!(", {count} hole(s)"),
        };
        let mesh = if self.mesh.active() {
            match &self.mesh_error {
                Some(error) => format!(", {} mesh: {error}", self.mesh.mode.label()),
                None => format!(
                    ", {} mesh {} ({} samples)",
                    self.mesh.mode.label(),
                    self.mesh.path,
                    self.mesh.samples
                ),
            }
        } else {
            String::new()
        };
        format!(
            "{body} at {:?}{holes}{mesh}, falloff {}",
            self.position,
            self.falloff.mode.label()
        )
    }
}
