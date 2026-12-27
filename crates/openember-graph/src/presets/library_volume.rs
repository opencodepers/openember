//! A preset that shows the volume processing: a thin haze plume, blurred and
//! cut back by a remap.

use crate::params::{
    BlurParams, EmitterParams, RemapParams, RenderParams, ShadeParams, ShapeParams,
    SimulationParams, ToneCurveParams, TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A thin plume of haze, softened by a blur and trimmed by a remap.
pub fn thin_haze_document() -> Document {
    let shape = ShapeParams::sphere(0.20, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        // A light feed, so the plume comes out thin and full of soft edges.
        fuel: 2.2,
        temperature: 0.35,
        velocity: [0.0, 2.6, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.4,
        vorticity_confinement: 1.5,
        turbulence: 0.43,
        smoke_dissipation: 0.08,
        pressure_iterations: 14,
        ..base_sim()
    };
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        emission_strength: 0.0,
        exposure: 0.2,
        bloom_strength: 0.04,
        ..RenderParams::default()
    };
    let blur = BlurParams {
        radius: 2.0,
        passes: 2,
    };
    let remap = RemapParams {
        // The thin end goes away and the dense core stays.
        low: 0.045,
        high: 0.75,
        curve: 1.4,
        clamp: true,
    };
    let tone = ToneCurveParams {
        exposure: 0.3,
        contrast: 1.1,
        ..ToneCurveParams::from_preset(TonePreset::Filmic)
    };

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, primitive, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    // The chain runs solver, blur, remap, render.
    let blur_id = graph
        .add_node(NodeKind::Blur(blur))
        .expect("a blur always fits");
    let remap_id = graph
        .add_node(NodeKind::Remap(remap))
        .expect("a remap always fits");
    link(&mut graph, simulation, PinKind::Simulation, blur_id);
    link(&mut graph, blur_id, PinKind::Volume, remap_id);
    link(&mut graph, remap_id, PinKind::Volume, render);

    let tone_id = graph
        .add_node(NodeKind::ToneCurve(tone))
        .expect("a tone curve always fits");
    link(&mut graph, tone_id, PinKind::Scene, render);
    // The shade node holds the march step count, which is what sets the cost.
    let shade_id = graph
        .add_node(NodeKind::VolumeShade(ShadeParams::default()))
        .expect("a shade node always fits");
    link(&mut graph, shade_id, PinKind::Scene, render);

    ranged(Document::new("thin_haze", graph), 0, 120)
}
