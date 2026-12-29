//! The Scene view: its view menu, the draw lists of its overlays and the two
//! corner controls.
//!
//! Every switch here is a real one. The density switch and the unlit switch go
//! to the renderer, the quality sets the raymarch scale and the light count,
//! and the bounds, shapes, mask blocks, entity dots and axis dots are egui
//! shapes built in the same camera the renderer draws with, so they line up
//! with the volume.

use egui::{ClippedPrimitive, Color32, Pos2, Rect, Shape, Stroke, pos2, vec2};
use glam::Vec3;
use openember_core::{Grid, Volume};
use openember_graph::{NodeId, ShapeParams};
use openember_library::settings::ViewSettings;
use openember_ui::theme;

use openember_render::ViewCamera;

use crate::collider_gizmo::project;
use crate::shortcuts::{Command, KeyMap};

/// The three transform tools, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Move the shape.
    Move,
    /// Turn the shape.
    Rotate,
    /// Scale the shape.
    Scale,
}

impl Tool {
    /// The three tools, in menu order.
    pub const ALL: [Self; 3] = [Self::Move, Self::Rotate, Self::Scale];

    /// The name on the menu row.
    pub fn label(self) -> &'static str {
        match self {
            Self::Move => "Move",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
        }
    }

    /// The key map command of the tool.
    pub fn command(self) -> Command {
        match self {
            Self::Move => Command::MoveTool,
            Self::Rotate => Command::RotateTool,
            Self::Scale => Command::ScaleTool,
        }
    }

    fn index(self) -> u8 {
        match self {
            Self::Move => 0,
            Self::Rotate => 1,
            Self::Scale => 2,
        }
    }

    fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Rotate,
            2 => Self::Scale,
            _ => Self::Move,
        }
    }
}

/// How much of the render the viewport draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// Half the steps and one light.
    Low,
    /// Three quarters of the steps and two lights.
    Medium,
    /// Every step and every light.
    High,
}

impl Quality {
    /// The three levels, in menu order.
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    /// The name on the menu row.
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    /// The scale of the raymarch steps.
    pub fn scale(self) -> f32 {
        match self {
            Self::Low => 0.5,
            Self::Medium => 0.75,
            Self::High => 1.0,
        }
    }

    /// How many point lights the look keeps.
    pub fn lights(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => usize::MAX,
        }
    }

    /// The key map command of the level.
    pub fn command(self) -> Command {
        match self {
            Self::Low => Command::QualityLow,
            Self::Medium => Command::QualityMedium,
            Self::High => Command::QualityHigh,
        }
    }

    fn index(self) -> u8 {
        match self {
            Self::Low => 0,
            Self::Medium => 1,
            Self::High => 2,
        }
    }

    fn from_index(index: u8) -> Self {
        match index {
            0 => Self::Low,
            1 => Self::Medium,
            _ => Self::High,
        }
    }
}

/// The tool the view is set to.
pub fn tool(view: &ViewSettings) -> Tool {
    Tool::from_index(view.tool)
}

/// The quality the view is set to.
pub fn quality(view: &ViewSettings) -> Quality {
    Quality::from_index(view.quality)
}

/// Applies a key map command to the view. True when the command is a view
/// command and the view changed.
pub fn apply(view: &mut ViewSettings, command: Command) -> bool {
    match command {
        Command::SimulationView => view.simulation = !view.simulation,
        Command::Unlit => view.unlit = !view.unlit,
        Command::BoundingBox => view.bounds = !view.bounds,
        Command::Grid => view.grid = !view.grid,
        Command::Wireframe => view.masking = !view.masking,
        Command::ShapesView => view.shapes = !view.shapes,
        Command::ParticlesView => view.particles = !view.particles,
        Command::Backplates => {
            // There is no backplate in this build, so the key says nothing.
            if !backplate_available() {
                return false;
            }
            view.backplates = !view.backplates;
        }
        Command::Manipulators => view.manipulators = !view.manipulators,
        Command::MoveTool => view.tool = Tool::Move.index(),
        Command::RotateTool => view.tool = Tool::Rotate.index(),
        Command::ScaleTool => view.tool = Tool::Scale.index(),
        Command::QualityLow => view.quality = Quality::Low.index(),
        Command::QualityMedium => view.quality = Quality::Medium.index(),
        Command::QualityHigh => view.quality = Quality::High.index(),
        _ => return false,
    }
    true
}

/// False in this build: the app has no backplate image yet.
pub fn backplate_available() -> bool {
    false
}

/// The density scale the renderer applies: zero hides the field.
pub fn density_scale(view: &ViewSettings) -> f32 {
    if view.simulation && !view.masking {
        1.0
    } else {
        0.0
    }
}

/// The view setting a menu row drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The density field.
    Simulation,
    /// The unlit mode.
    Unlit,
    /// The simulation bounds.
    Bounds,
    /// The emitter shapes.
    Shapes,
    /// The particle puffs.
    Particles,
    /// The camera backplate.
    Backplates,
    /// The voxel mask wireframe.
    Masking,
    /// The floor grid.
    Grid,
    /// The transform handles.
    Manipulators,
    /// The transform tool.
    Tool,
    /// The dots of the shape and force nodes.
    EntityIcons,
    /// The axis dots.
    CameraGizmo,
    /// The render quality.
    Quality,
}

/// One line of the view menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// The row text, in EmberGen's wording.
    pub label: &'static str,
    /// The setting the row drives.
    pub field: Field,
    /// The key map command of the row, when it has a key.
    pub command: Option<Command>,
    /// True when the row is ticked or picked.
    pub checked: bool,
    /// False for a row that cannot be used in this build.
    pub enabled: bool,
    /// A short note beside the row, for example why it is greyed.
    pub note: Option<&'static str>,
}

/// The rows of the view menu, in order: the toggles, then the tool, then the
/// dots, then the quality.
pub fn menu_rows(view: &ViewSettings) -> Vec<Row> {
    let toggle = |label, field, command, on| Row {
        label,
        field,
        command: Some(command),
        checked: on,
        enabled: true,
        note: None,
    };
    let plain = |label, field, on| Row {
        label,
        field,
        command: None,
        checked: on,
        enabled: true,
        note: None,
    };
    let mut rows = vec![
        toggle(
            "Simulation",
            Field::Simulation,
            Command::SimulationView,
            view.simulation,
        ),
        toggle("Unlit mode", Field::Unlit, Command::Unlit, view.unlit),
        toggle(
            "Bounding box",
            Field::Bounds,
            Command::BoundingBox,
            view.bounds,
        ),
        toggle("Shapes", Field::Shapes, Command::ShapesView, view.shapes),
        toggle(
            "Particles",
            Field::Particles,
            Command::ParticlesView,
            view.particles,
        ),
        Row {
            label: "Backplates",
            field: Field::Backplates,
            command: Some(Command::Backplates),
            checked: view.backplates,
            enabled: backplate_available(),
            note: if backplate_available() {
                None
            } else {
                Some("no backplate")
            },
        },
        toggle("Masking", Field::Masking, Command::Wireframe, view.masking),
        toggle("Grid", Field::Grid, Command::Grid, view.grid),
        toggle(
            "Manipulators",
            Field::Manipulators,
            Command::Manipulators,
            view.manipulators,
        ),
    ];
    let picked = tool(view);
    for option in Tool::ALL {
        rows.push(Row {
            label: option.label(),
            field: Field::Tool,
            command: Some(option.command()),
            checked: picked == option,
            enabled: true,
            note: None,
        });
    }
    rows.push(plain("Entity icons", Field::EntityIcons, view.entity_icons));
    rows.push(plain("Camera gizmo", Field::CameraGizmo, view.camera_gizmo));
    let level = quality(view);
    for option in Quality::ALL {
        rows.push(Row {
            label: option.label(),
            field: Field::Quality,
            command: Some(option.command()),
            checked: level == option,
            enabled: true,
            note: None,
        });
    }
    rows
}

/// What a click on a menu row does: a switch flips, a radio row picks one.
pub fn click(view: &mut ViewSettings, row: &Row) {
    if !row.enabled {
        return;
    }
    match row.field {
        Field::Simulation => view.simulation = !view.simulation,
        Field::Unlit => view.unlit = !view.unlit,
        Field::Bounds => view.bounds = !view.bounds,
        Field::Shapes => view.shapes = !view.shapes,
        Field::Particles => view.particles = !view.particles,
        Field::Backplates => view.backplates = !view.backplates,
        Field::Masking => view.masking = !view.masking,
        Field::Grid => view.grid = !view.grid,
        Field::Manipulators => view.manipulators = !view.manipulators,
        Field::EntityIcons => view.entity_icons = !view.entity_icons,
        Field::CameraGizmo => view.camera_gizmo = !view.camera_gizmo,
        Field::Tool | Field::Quality => {
            if let Some(command) = row.command {
                apply(view, command);
            }
        }
    }
}

/// The key text of a row, from the app's one key map. Empty when the row has
/// no key.
pub fn row_key(keys: &KeyMap, row: &Row) -> String {
    row.command
        .and_then(|command| keys.binding(command))
        .map(|binding| binding.label())
        .unwrap_or_default()
}

/// The lines of the simulation bounds: the twelve edges of the box.
pub fn bounds_lines(grid: Grid) -> Vec<[Vec3; 2]> {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    let low = Vec3::splat(-0.5 * cell);
    let high = Vec3::new(
        (nx as f32 - 0.5) * cell,
        (ny as f32 - 0.5) * cell,
        (nz as f32 - 0.5) * cell,
    );
    let corner = |x: bool, y: bool, z: bool| {
        Vec3::new(
            if x { high.x } else { low.x },
            if y { high.y } else { low.y },
            if z { high.z } else { low.z },
        )
    };
    let mut lines = Vec::with_capacity(12);
    for x in [false, true] {
        for y in [false, true] {
            lines.push([corner(x, y, false), corner(x, y, true)]);
        }
        for z in [false, true] {
            lines.push([corner(x, false, z), corner(x, true, z)]);
        }
    }
    for y in [false, true] {
        for z in [false, true] {
            lines.push([corner(false, y, z), corner(true, y, z)]);
        }
    }
    lines
}

/// The wire lines of one shape: box edges, or three rings for a sphere, a
/// cylinder or a torus.
pub fn shape_lines(shape: &ShapeParams) -> Vec<[Vec3; 2]> {
    use openember_graph::ShapeKind;
    let centre = Vec3::from(shape.position);
    let scale = if shape.scale > 0.0 { shape.scale } else { 1.0 };
    match shape.kind {
        ShapeKind::Box => {
            let half = Vec3::from(shape.size) * 0.5 * scale;
            let corner = |x: bool, y: bool, z: bool| {
                centre
                    + Vec3::new(
                        if x { half.x } else { -half.x },
                        if y { half.y } else { -half.y },
                        if z { half.z } else { -half.z },
                    )
            };
            let mut lines = Vec::with_capacity(12);
            for x in [false, true] {
                for y in [false, true] {
                    lines.push([corner(x, y, false), corner(x, y, true)]);
                }
                for z in [false, true] {
                    lines.push([corner(x, false, z), corner(x, true, z)]);
                }
            }
            for y in [false, true] {
                for z in [false, true] {
                    lines.push([corner(false, y, z), corner(true, y, z)]);
                }
            }
            lines
        }
        _ => {
            let radius = (shape.radius.max(0.0) * scale).max(0.01);
            let mut lines = Vec::new();
            for axis in 0..3 {
                let mut previous: Option<Vec3> = None;
                for step in 0..=24 {
                    let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                    let (sin, cos) = angle.sin_cos();
                    let point = centre
                        + match axis {
                            0 => Vec3::new(0.0, cos, sin),
                            1 => Vec3::new(cos, 0.0, sin),
                            _ => Vec3::new(cos, sin, 0.0),
                        } * radius;
                    if let Some(from) = previous {
                        lines.push([from, point]);
                    }
                    previous = Some(point);
                }
            }
            lines
        }
    }
}

/// The boxes of the voxels that hold something, as world-space corners. One
/// box for a run of `stride` voxels, so a dense grid stays cheap to draw.
pub fn mask_boxes(grid: Grid, volume: &Volume, threshold: f32, stride: u32) -> Vec<[Vec3; 2]> {
    let [nx, ny, nz] = grid.size;
    let stride = stride.max(1);
    let cell = grid.cell_size;
    let mut out = Vec::new();
    let mut z = 0;
    while z < nz {
        let mut y = 0;
        while y < ny {
            let mut x = 0;
            while x < nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let filled = volume.density.get(index).copied().unwrap_or(0.0) > threshold;
                if filled {
                    let low =
                        Vec3::new(x as f32, y as f32, z as f32) * cell - Vec3::splat(0.5 * cell);
                    let high = low + Vec3::splat(cell * stride as f32);
                    out.push([low, high]);
                }
                x += stride;
            }
            y += stride;
        }
        z += stride;
    }
    out
}

/// One dynamic simulation domain, drawn as a bounding box in the Boxes view.
pub struct DomainBox {
    /// Minimum world corner of the domain box.
    pub min: [f32; 3],
    /// Maximum world corner of the domain box.
    pub max: [f32; 3],
    /// False when the domain is skipped.
    pub enabled: bool,
    /// True when this is the domain picked in the viewport picker.
    pub selected: bool,
}

/// What the Scene view draws, gathered once a frame.
pub struct Scene<'a> {
    /// The grid the view draws.
    pub grid: Grid,
    /// Shapes of the document, with the colour each outline draws in.
    pub shapes: &'a [(NodeId, ShapeParams, Color32)],
    /// One dot per shape or force node: id, position and colour.
    pub entities: &'a [(NodeId, [f32; 3], Color32)],
    /// The volume, when masking needs it.
    pub volume: Option<&'a Volume>,
    /// The extra grids of the Simulation node, each drawn as a box when its
    /// flag is on.
    pub grids: &'a [(Grid, bool)],
    /// Dynamic simulation domains, drawn when the viewport shows boxes.
    pub domains: &'a [DomainBox],
}

/// The stride that keeps the mask draw cheap on a big grid.
pub fn mask_stride(grid: Grid) -> u32 {
    (grid.size[0] / 24).max(1)
}

/// Every overlay shape of the Scene view, in points.
pub fn shapes_to_draw(
    view: &ViewSettings,
    cam: &ViewCamera,
    rect: Rect,
    scene: &Scene<'_>,
) -> Vec<Shape> {
    let mut out = Vec::new();
    // A segment with one endpoint outside the viewport can still cross it;
    // clip it to the viewport rect instead of dropping the whole segment.
    let clip = |a: Pos2, b: Pos2| -> Option<(Pos2, Pos2)> {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let mut t0 = 0.0f32;
        let mut t1 = 1.0f32;
        for (p, q) in [
            (-dx, a.x - rect.min.x),
            (dx, rect.max.x - a.x),
            (-dy, a.y - rect.min.y),
            (dy, rect.max.y - a.y),
        ] {
            if p.abs() < f32::EPSILON {
                if q < 0.0 {
                    return None;
                }
                continue;
            }
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                t0 = t0.max(r);
            } else {
                if r < t0 {
                    return None;
                }
                t1 = t1.min(r);
            }
        }
        if t0 > t1 {
            return None;
        }
        Some((
            Pos2::new(a.x + dx * t0, a.y + dy * t0),
            Pos2::new(a.x + dx * t1, a.y + dy * t1),
        ))
    };
    // Clip the segment to the near plane in clip space before projecting, so a
    // segment with one endpoint behind the eye still draws its visible part.
    let project_clip = |clip: glam::Vec4| -> Option<Pos2> {
        if !clip.is_finite() || clip.w <= 0.0 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        if !ndc.is_finite() {
            return None;
        }
        Some(Pos2::new(
            rect.min.x + (ndc.x * 0.5 + 0.5) * rect.width(),
            rect.min.y + (0.5 - ndc.y * 0.5) * rect.height(),
        ))
    };
    let plot = |from: Vec3, to: Vec3| -> Option<(Pos2, Pos2)> {
        let vp = cam.view_projection();
        let mut a = vp * from.extend(1.0);
        let mut b = vp * to.extend(1.0);
        for plane in 0..2 {
            let distance = |clip: glam::Vec4| if plane == 0 { clip.z } else { clip.w - 1e-4 };
            let (da, db) = (distance(a), distance(b));
            if da < 0.0 && db < 0.0 {
                return None;
            }
            if da < 0.0 {
                a = a.lerp(b, da / (da - db));
            } else if db < 0.0 {
                b = a.lerp(b, da / (da - db));
            }
        }
        Some((project_clip(a)?, project_clip(b)?))
    };
    let line = |from: Vec3, to: Vec3, stroke: Stroke, out: &mut Vec<Shape>| {
        let Some((a, b)) = plot(from, to) else {
            return;
        };
        let Some((a, b)) = clip(a, b) else {
            return;
        };
        out.push(Shape::line_segment([a, b], stroke));
    };
    if view.bounds {
        let stroke = Stroke::new(1.0, theme::muted());
        for [from, to] in bounds_lines(scene.grid) {
            line(from, to, stroke, &mut out);
        }
    }
    if view.grid {
        // A floor grid under the box, drawn in the same camera as the volume.
        let stroke = Stroke::new(1.0, theme::line());
        let cell = scene.grid.cell_size;
        let low = Vec3::splat(-0.5 * cell);
        let high = Vec3::new(
            (scene.grid.size[0] as f32 - 0.5) * cell,
            low.y,
            (scene.grid.size[2] as f32 - 0.5) * cell,
        );
        let steps = 8;
        for index in 0..=steps {
            let t = index as f32 / steps as f32;
            let x = low.x + (high.x - low.x) * t;
            let z = low.z + (high.z - low.z) * t;
            line(
                Vec3::new(x, low.y, low.z),
                Vec3::new(x, low.y, high.z),
                stroke,
                &mut out,
            );
            line(
                Vec3::new(low.x, low.y, z),
                Vec3::new(high.x, low.y, z),
                stroke,
                &mut out,
            );
        }
    }
    // One box per extra grid the grid list has its box on for, so a half grid
    // reads as the smaller cube it is.
    let grid_stroke = Stroke::new(1.0, theme::accent().gamma_multiply(0.5));
    for (grid, shown) in scene.grids {
        if !shown {
            continue;
        }
        for [from, to] in bounds_lines(*grid) {
            line(from, to, grid_stroke, &mut out);
        }
    }
    // Dynamic domains as boxes: enabled domains in the accent colour, a
    // disabled domain muted, and the picked one brighter and thicker.
    for domain in scene.domains {
        let stroke = if domain.selected {
            Stroke::new(2.0, theme::accent())
        } else if domain.enabled {
            Stroke::new(1.0, theme::accent().gamma_multiply(0.7))
        } else {
            Stroke::new(1.0, theme::faint())
        };
        let corner = |high: [bool; 3]| {
            let mut point = [0.0f32; 3];
            for axis in 0..3 {
                point[axis] = if high[axis] {
                    domain.max[axis]
                } else {
                    domain.min[axis]
                };
            }
            Vec3::from_array(point)
        };
        for x in [false, true] {
            for y in [false, true] {
                line(
                    corner([x, y, false]),
                    corner([x, y, true]),
                    stroke,
                    &mut out,
                );
            }
            for z in [false, true] {
                line(
                    corner([x, false, z]),
                    corner([x, true, z]),
                    stroke,
                    &mut out,
                );
            }
        }
        for y in [false, true] {
            for z in [false, true] {
                line(
                    corner([false, y, z]),
                    corner([true, y, z]),
                    stroke,
                    &mut out,
                );
            }
        }
    }
    if view.masking
        && let Some(volume) = scene.volume
    {
        let stroke = Stroke::new(1.0, theme::accent());
        for [low, high] in mask_boxes(scene.grid, volume, 0.02, mask_stride(scene.grid)) {
            // The eight edges of each block, so a filled voxel reads as a solid.
            let corner = |x: bool, y: bool, z: bool| {
                Vec3::new(
                    if x { high.x } else { low.x },
                    if y { high.y } else { low.y },
                    if z { high.z } else { low.z },
                )
            };
            for x in [false, true] {
                for y in [false, true] {
                    line(corner(x, y, false), corner(x, y, true), stroke, &mut out);
                }
            }
            for y in [false, true] {
                for z in [false, true] {
                    line(corner(false, y, z), corner(true, y, z), stroke, &mut out);
                }
            }
            for x in [false, true] {
                for z in [false, true] {
                    line(corner(x, false, z), corner(x, true, z), stroke, &mut out);
                }
            }
        }
    }
    if view.shapes {
        for (_, shape, colour) in scene.shapes {
            let stroke = Stroke::new(1.2, *colour);
            for [from, to] in shape_lines(shape) {
                line(from, to, stroke, &mut out);
            }
        }
    }
    if view.entity_icons {
        for (_, position, colour) in scene.entities {
            let Some(at) = project(Vec3::from(*position), cam, rect) else {
                continue;
            };
            if !rect.contains(at) {
                continue;
            }
            out.push(Shape::circle_filled(at, 4.0, *colour));
            out.push(Shape::circle_stroke(
                at,
                4.0,
                Stroke::new(1.0, theme::text()),
            ));
        }
    }
    if view.camera_gizmo && rect.width() >= 80.0 && rect.height() >= 80.0 {
        let centre = gizmo_centre(rect);
        for (_, offset) in gizmo_axes() {
            out.push(Shape::circle_filled(centre + offset, 5.0, theme::muted()));
        }
    }
    out
}

/// The paint jobs of the overlay shapes, for the frame's egui pass.
pub fn jobs(
    ctx: &egui::Context,
    view: &ViewSettings,
    camera: &ViewCamera,
    rect: Rect,
    scene: &Scene<'_>,
) -> Vec<ClippedPrimitive> {
    if rect.width() < 1.0 || rect.height() < 1.0 {
        return Vec::new();
    }
    let shapes = shapes_to_draw(view, camera, rect, scene);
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

/// The centre of the axis dots in the corner of the viewport.
pub fn gizmo_centre(rect: Rect) -> Pos2 {
    pos2(rect.min.x + 34.0, rect.max.y - 34.0)
}

/// The axis dot under the pointer, if any: a click there looks down it.
pub fn axis_at(rect: Rect, pointer: Pos2) -> Option<Command> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return None;
    }
    let centre = gizmo_centre(rect);
    for (command, offset) in gizmo_axes() {
        if centre.distance(pointer) < 1.0 {
            continue;
        }
        let at = centre + offset;
        if at.distance(pointer) <= 9.0 {
            return Some(command);
        }
    }
    None
}

/// The three axes of the camera gizmo: the command, the offset from the
/// corner and the colour.
pub fn gizmo_axes() -> [(Command, egui::Vec2); 3] {
    [
        (Command::Right, vec2(18.0, 6.0)),
        (Command::Top, vec2(0.0, -18.0)),
        (Command::Front, vec2(-18.0, 6.0)),
    ]
}

/// The wire shapes of a document: one per Shape node, plus every Emitter node
/// that has its Visuals > Show shape row on.
pub type Shapes = Vec<(NodeId, ShapeParams, Color32)>;

/// One dot per shape or force node: its id, its position and its colour.
pub type Dots = Vec<(NodeId, [f32; 3], Color32)>;

/// The shapes and the dots of a document: every Shape node with its wire
/// shape, and one dot for each Shape and Force node.
pub fn scene_lists(graph: &openember_graph::Graph) -> (Shapes, Dots) {
    use openember_graph::NodeKind;
    let mut shapes = Vec::new();
    let mut entities = Vec::new();
    for node in graph.nodes() {
        match &node.kind {
            NodeKind::Shape(shape) => {
                shapes.push((node.id, shape.clone(), theme::notice()));
                entities.push((node.id, shape.position, theme::notice()));
            }
            NodeKind::Force(force) => {
                entities.push((node.id, force.position, theme::accent()));
            }
            NodeKind::Emitter(params) if params.show_shape => {
                let mut shape = params.shape.clone();
                let scale = if params.visual_scale > 0.0 {
                    params.visual_scale
                } else {
                    1.0
                };
                shape.scale = shape.scale.max(0.01) * scale;
                let colour = Color32::from_rgb(
                    (params.visual_color[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (params.visual_color[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (params.visual_color[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                );
                entities.push((node.id, shape.position, colour));
                shapes.push((node.id, shape, colour));
            }
            _ => {}
        }
    }
    (shapes, entities)
}

/// A view with every overlay off, for the tabs that do not show them.
pub fn bare() -> ViewSettings {
    ViewSettings {
        bounds: false,
        shapes: false,
        entity_icons: false,
        camera_gizmo: false,
        masking: false,
        ..ViewSettings::default()
    }
}

/// The node whose dot is under the pointer, if any.
pub fn pick_icon(
    scene: &Scene<'_>,
    camera: &ViewCamera,
    rect: Rect,
    pointer: Pos2,
) -> Option<NodeId> {
    let mut best: Option<(f32, NodeId)> = None;
    for (id, position, _) in scene.entities {
        let Some(at) = project(Vec3::from(*position), camera, rect) else {
            continue;
        };
        let distance = at.distance(pointer);
        if distance < 10.0 && best.is_none_or(|(d, _)| distance < d) {
            best = Some((distance, *id));
        }
    }
    best.map(|(_, id)| id)
}

/// The quality the viewport shows, in the corner, in EmberGen's wording.
pub fn quality_chip(ui: &egui::Ui, rect: Rect, view: &ViewSettings) {
    // The quality label in its own reserved rect at the right of overlay row
    // 0, clear of the Library button (row 1) and shortened if it must be.
    let text = quality(view).label().to_owned();
    let slot = crate::viewport_bar::quality_rect(rect);
    let painter = ui.painter_at(slot);
    let font = egui::FontId::proportional(openember_ui::design_tokens::tier1::FONT_75.0);
    let (shown, _) = openember_ui::primitives::elide(&painter, &text, font.clone(), slot.width());
    painter.text(
        pos2(slot.max.x, slot.center().y),
        egui::Align2::RIGHT_CENTER,
        shown,
        font,
        theme::muted(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::ShapeKind;

    fn view() -> ViewSettings {
        ViewSettings::default()
    }

    #[test]
    fn every_toggle_flips_and_reads_back() {
        for (command, read) in [
            (
                Command::SimulationView,
                (|v: &ViewSettings| v.simulation) as fn(&ViewSettings) -> bool,
            ),
            (Command::Unlit, |v: &ViewSettings| v.unlit),
            (Command::BoundingBox, |v: &ViewSettings| v.bounds),
            (Command::Grid, |v: &ViewSettings| v.grid),
            (Command::Wireframe, |v: &ViewSettings| v.masking),
            (Command::ShapesView, |v: &ViewSettings| v.shapes),
            (Command::Manipulators, |v: &ViewSettings| v.manipulators),
        ] {
            let mut view = view();
            let before = read(&view);
            assert!(apply(&mut view, command), "{} applies", command.label());
            assert_ne!(read(&view), before, "{} flips", command.label());
            assert!(apply(&mut view, command));
            assert_eq!(read(&view), before, "{} flips back", command.label());
        }
        // The backplate has no image in this build, so its key does nothing.
        let mut view = view();
        assert!(!apply(&mut view, Command::Backplates));
        assert!(!view.backplates);
        // A key that is not a view command leaves the view alone.
        assert!(!apply(&mut view, Command::Undo));
    }

    #[test]
    fn a_click_on_each_row_flips_its_setting() {
        let rows = menu_rows(&view());
        for row in &rows {
            if !row.enabled {
                continue;
            }
            let mut view = view();
            let before = menu_rows(&view);
            click(&mut view, row);
            let after = menu_rows(&view);
            let before_row = before.iter().find(|r| r.label == row.label).expect("row");
            let after_row = after.iter().find(|r| r.label == row.label).expect("row");
            match row.field {
                Field::Tool | Field::Quality => {
                    // A radio row that was picked stays picked.
                    if !before_row.checked {
                        assert!(after_row.checked, "{} picks", row.label);
                    }
                }
                _ => assert_ne!(before_row.checked, after_row.checked, "{} flips", row.label),
            }
        }
    }

    #[test]
    fn the_tools_are_one_at_a_time() {
        let mut view = view();
        assert_eq!(tool(&view), Tool::Move);
        apply(&mut view, Command::RotateTool);
        assert_eq!(tool(&view), Tool::Rotate);
        apply(&mut view, Command::ScaleTool);
        assert_eq!(tool(&view), Tool::Scale);
        apply(&mut view, Command::MoveTool);
        assert_eq!(tool(&view), Tool::Move);
    }

    #[test]
    fn quality_sets_the_scale_and_the_lights() {
        let mut view = view();
        apply(&mut view, Command::QualityLow);
        assert_eq!(quality(&view), Quality::Low);
        assert!((quality(&view).scale() - 0.5).abs() < 1e-6);
        assert_eq!(quality(&view).lights(), 1);
        apply(&mut view, Command::QualityMedium);
        assert!((quality(&view).scale() - 0.75).abs() < 1e-6);
        assert_eq!(quality(&view).lights(), 2);
        apply(&mut view, Command::QualityHigh);
        assert!((quality(&view).scale() - 1.0).abs() < 1e-6);
        assert!(quality(&view).lights() >= 3);
    }

    #[test]
    fn the_menu_text_matches_the_key_map() {
        let keys = KeyMap::default();
        let rows = menu_rows(&view());
        for row in &rows {
            let key = row_key(&keys, row);
            match row.command {
                Some(command) => {
                    let expected = keys
                        .binding(command)
                        .map(|binding| binding.label())
                        .unwrap_or_default();
                    assert_eq!(key, expected, "{}", row.label);
                }
                None => assert!(key.is_empty(), "{} has no key", row.label),
            }
        }
        // The rows the user asked for are all there, in order.
        let labels: Vec<&str> = rows.iter().map(|row| row.label).collect();
        for expected in [
            "Simulation",
            "Unlit mode",
            "Bounding box",
            "Shapes",
            "Backplates",
            "Masking",
            "Particles",
            "Manipulators",
            "Move",
            "Rotate",
            "Scale",
            "Entity icons",
            "Camera gizmo",
            "Low",
            "Medium",
            "High",
        ] {
            assert!(labels.contains(&expected), "{expected} is missing");
        }
        // The backplate row is greyed and says why.
        let backplate = rows
            .iter()
            .find(|row| row.label == "Backplates")
            .expect("row");
        assert!(!backplate.enabled);
        assert_eq!(backplate.note, Some("no backplate"));
        // One tool and one quality are ticked.
        let tools = rows
            .iter()
            .filter(|row| {
                [
                    Tool::Move.label(),
                    Tool::Rotate.label(),
                    Tool::Scale.label(),
                ]
                .contains(&row.label)
            })
            .filter(|row| row.checked)
            .count();
        assert_eq!(tools, 1);
        let levels = rows
            .iter()
            .filter(|row| {
                [
                    Quality::Low.label(),
                    Quality::Medium.label(),
                    Quality::High.label(),
                ]
                .contains(&row.label)
            })
            .filter(|row| row.checked)
            .count();
        assert_eq!(levels, 1);
    }

    #[test]
    fn the_view_survives_a_settings_save_and_load() {
        let mut view = view();
        view.unlit = true;
        view.bounds = true;
        view.shapes = false;
        view.masking = true;
        view.tool = 2;
        view.quality = 0;
        let settings = openember_library::Settings {
            view,
            ..Default::default()
        };
        let path = std::env::temp_dir().join(format!(
            "openember-view-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).expect("the settings file is written");
        let back = openember_library::Settings::load(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.view, view);
    }

    fn small_grid() -> Grid {
        Grid {
            size: [4, 4, 4],
            cell_size: 0.5,
        }
    }

    #[test]
    fn the_bounds_draw_list_is_the_twelve_edges_of_the_box() {
        let lines = bounds_lines(small_grid());
        assert_eq!(lines.len(), 12);
        let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for [from, to] in &lines {
            low = low.min(*from).min(*to);
            high = high.max(*from).max(*to);
        }
        // A 4 cell grid of 0.5 m cells runs from -0.25 to 1.75 m.
        assert!((low.x + 0.25).abs() < 1e-5, "{low}");
        assert!((high.x - 1.75).abs() < 1e-5, "{high}");
        // Every edge is a whole cell or more long.
        for [from, to] in &lines {
            assert!((*to - *from).length() > 0.4);
        }
    }

    #[test]
    fn the_mask_draw_list_holds_one_box_for_each_filled_voxel() {
        let grid = small_grid();
        let mut volume = Volume {
            density: vec![0.0; grid.cell_count()],
            temperature: vec![0.0; grid.cell_count()],
            velocity: vec![[0.0; 3]; grid.cell_count()],
        };
        volume.density[0] = 1.0;
        volume.density[21] = 0.5;
        let boxes = mask_boxes(grid, &volume, 0.02, 1);
        assert_eq!(boxes.len(), 2, "one box per filled voxel");
        // The first voxel sits at the corner of the grid.
        let [low, high] = boxes[0];
        assert!((low.x + 0.25).abs() < 1e-5);
        assert!((high.x - 0.25).abs() < 1e-5);
        // An empty volume gives nothing to draw.
        let empty = Volume {
            density: vec![0.0; grid.cell_count()],
            temperature: vec![0.0; grid.cell_count()],
            velocity: vec![[0.0; 3]; grid.cell_count()],
        };
        assert!(mask_boxes(grid, &empty, 0.02, 1).is_empty());
        // A stride of two samples every other voxel.
        assert_eq!(mask_boxes(grid, &volume, 0.02, 2).len(), 1);
    }

    #[test]
    fn a_box_shape_draws_twelve_edges_and_a_sphere_draws_rings() {
        let boxed = ShapeParams {
            kind: ShapeKind::Box,
            size: [1.0, 1.0, 1.0],
            position: [0.0; 3],
            scale: 1.0,
            ..ShapeParams::default()
        };
        assert_eq!(shape_lines(&boxed).len(), 12);
        let sphere = ShapeParams {
            kind: ShapeKind::Sphere,
            radius: 0.5,
            position: [0.0; 3],
            scale: 1.0,
            ..ShapeParams::default()
        };
        let lines = shape_lines(&sphere);
        assert_eq!(lines.len(), 72, "three rings of 24 segments");
        // Every ring point is the radius away from the centre.
        for [from, _] in &lines {
            assert!((from.length() - 0.5).abs() < 1e-4, "{from}");
        }
    }

    #[test]
    fn hiding_the_field_or_masking_hides_the_density() {
        let mut view = view();
        assert_eq!(density_scale(&view), 1.0);
        view.simulation = false;
        assert_eq!(density_scale(&view), 0.0);
        view.simulation = true;
        view.masking = true;
        assert_eq!(density_scale(&view), 0.0);
    }
}
