//! A preset that shows the MIDI import: a drum channel drives the fuel.

use crate::params::{
    ChannelRoute, EmitterParams, MidiImportParams, MidiTarget, RenderParams, ShadeParams,
    ShapeParams, SimulationParams, ToneCurveParams, TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A plume whose fuel is pulsed by a drum channel in a `.mid` file.
pub fn midi_pulse_document() -> Document {
    let shape = ShapeParams::sphere(0.22, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 0.4,
        temperature: 0.4,
        velocity: [0.0, 2.4, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        domains: Vec::new(),
        buoyancy: 2.0,
        vorticity_confinement: 1.5,
        turbulence: 0.36,
        smoke_dissipation: 0.1,
        pressure_iterations: 14,
        ..base_sim()
    };
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        emission_strength: 0.0,
        exposure: 0.25,
        bloom_strength: 0.05,
        ..RenderParams::default()
    };
    let tone = ToneCurveParams {
        exposure: 0.3,
        contrast: 1.1,
        ..ToneCurveParams::from_preset(TonePreset::Filmic)
    };
    let midi = MidiImportParams {
        path: "assets/midi/pulse.mid".to_string(),
        routes: vec![ChannelRoute {
            channel: 9,
            target: MidiTarget::Fuel,
            gain: 3.2,
            offset: 0.1,
        }],
        ..MidiImportParams::default()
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
    link(&mut graph, simulation, PinKind::Simulation, render);
    let tone_id = graph
        .add_node(NodeKind::ToneCurve(tone))
        .expect("a tone curve always fits");
    link(&mut graph, tone_id, PinKind::Scene, render);
    let shade_id = graph
        .add_node(NodeKind::VolumeShade(ShadeParams::default()))
        .expect("a shade node always fits");
    link(&mut graph, shade_id, PinKind::Scene, render);
    let midi_id = graph
        .add_node(NodeKind::MidiImport(midi))
        .expect("a MIDI import always fits");
    link(&mut graph, midi_id, PinKind::Scene, render);

    ranged(Document::new("midi_pulse", graph), 0, 120)
}
