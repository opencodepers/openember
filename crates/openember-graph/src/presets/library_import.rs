//! A preset that shows the mesh import: a stream that parts around a sphere
//! read from an OBJ file.

use crate::params::{
    EmitterParams, ForceKind, ForceParams, MeshImportParams, MeshShape, RenderParams, ShadeParams,
    ShapeParams, SimulationParams, ToneCurveParams, TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A stream of smoke that flows into a sphere read from `sphere.obj`.
///
/// The sphere is a solid, so the smoke has to go around it. The wireframe of
/// the file is drawn in the viewport, which makes the parting easy to see.
pub fn mesh_stream_document() -> Document {
    // The source sits on the left face, so the stream crosses the box.
    let source_shape = ShapeParams::sphere(0.20, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 3.2,
        temperature: 0.4,
        velocity: [0.0, 2.2, 0.0],
        velocity_rate: 1.6,
        shape: source_shape.clone(),
        ..EmitterParams::default()
    };
    let wind = ForceParams {
        kind: ForceKind::Wind,
        strength: 0.4,
        direction: [1.0, 0.0, 0.0],
        ..ForceParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        // A light pull keeps the stream level, so it meets the sphere head on.
        buoyancy: 0.25,
        vorticity_confinement: 1.5,
        turbulence: 0.04,
        smoke_dissipation: 0.03,
        pressure_iterations: 16,
        ..base_sim()
    };
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        emission_strength: 0.0,
        exposure: 0.35,
        bloom_strength: 0.05,
        ..RenderParams::default()
    };
    let mesh = MeshImportParams {
        mesh: MeshShape::collide("assets/meshes/sphere.obj", [0.0, -0.2, 0.0], 0.7),
        ..MeshImportParams::default()
    };
    let tone = ToneCurveParams {
        exposure: 0.35,
        contrast: 1.08,
        ..ToneCurveParams::from_preset(TonePreset::Filmic)
    };

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let shape = graph
        .add_node(NodeKind::Shape(source_shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, shape, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    let force = graph
        .add_node(NodeKind::Force(wind))
        .expect("a force always fits");
    link(&mut graph, force, PinKind::Force, simulation);

    // The sphere stands in the stream as a solid.
    let import = graph
        .add_node(NodeKind::MeshImport(mesh))
        .expect("a mesh import always fits");
    link(&mut graph, import, PinKind::Collider, simulation);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);
    let tone_id = graph
        .add_node(NodeKind::ToneCurve(tone))
        .expect("a tone curve always fits");
    link(&mut graph, tone_id, PinKind::Scene, render);
    let shade_id = graph
        .add_node(NodeKind::VolumeShade(ShadeParams::default()))
        .expect("a shade node always fits");
    link(&mut graph, shade_id, PinKind::Scene, render);

    ranged(Document::new("mesh_stream", graph), 0, 120)
}
