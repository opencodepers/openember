//! The force presets, the plume force and the file format.

use openember_graph::document::Document;
use openember_graph::presets;
use openember_graph::{ChannelMask, ForceKind};

#[test]
fn save_load_compile_gives_the_same_forces() {
    let document = presets::vortex_plume_document();
    let before = document.compile().expect("the preset compiles").forces;
    let text = document.to_json().expect("the document writes");
    let loaded = Document::parse_json(&text).expect("the document reads back");
    let after = loaded.compile().expect("the loaded graph compiles").forces;
    assert_eq!(before, after);
    // A vortex and a slow noise force that bends the swirl.
    assert_eq!(before.len(), 2);
}

#[test]
fn the_three_force_presets_compile() {
    // Twenty eight after the twelve library presets and the three collider presets.
    assert_eq!(presets::GRAPH_PRESET_NAMES.len(), 68);
    for name in ["vortex_plume", "wind_gust", "noise_burst"] {
        let document = presets::graph_preset(name).expect("the preset is known");
        assert_eq!(document.name, name);
        let compiled = document.compile().expect("the preset compiles");
        let count = if name == "vortex_plume" { 2 } else { 1 };
        assert_eq!(compiled.forces.len(), count, "{name} force count");
        for force in &compiled.forces {
            assert!(!force.mask.is_empty(), "{name} has a live mask");
            assert!(force.strength > 0.0, "{name} pushes");
        }
        assert_eq!(compiled.emitters.len(), 1, "{name} has one emitter");
    }
    let vortex = presets::vortex_plume_document()
        .compile()
        .expect("vortex compiles");
    assert_eq!(vortex.forces[0].kind, ForceKind::Vortex);
    assert_eq!(vortex.forces[0].axis, [0.0, 1.0, 0.0]);
    let wind = presets::wind_gust_document()
        .compile()
        .expect("wind compiles");
    assert_eq!(wind.forces[0].kind, ForceKind::Wind);
    assert_eq!(wind.forces[0].axis, [1.0, 0.0, 0.0]);
    let noise = presets::noise_burst_document()
        .compile()
        .expect("noise compiles");
    assert_eq!(noise.forces[0].kind, ForceKind::Turbulence);
    assert_eq!(noise.forces[0].octaves, 3);
}

#[test]
fn the_plume_force_still_compiles() {
    let compiled = presets::plume_document()
        .compile()
        .expect("the plume compiles");
    assert_eq!(compiled.forces.len(), 1);
    let force = &compiled.forces[0];
    assert_eq!(force.kind, ForceKind::Turbulence);
    assert_eq!(force.strength, 2.5);
    assert_eq!(force.scale, 1.0);
    assert_eq!(force.mask, ChannelMask::all());
}

#[test]
fn an_old_file_with_frequency_loads() {
    let text = r#"{
      "version": 1,
      "graph": {
        "nodes": [
          { "id": 1, "type": "simulation" },
          {
            "id": 2,
            "type": "force",
            "kind": "noise",
            "strength": 1.9,
            "frequency": 1.5
          }
        ],
        "links": [
          {
            "from": { "node": 2, "pin": { "kind": "force", "direction": "output" } },
            "to": { "node": 1, "pin": { "kind": "force", "direction": "input" } }
          }
        ]
      }
    }"#;
    let document = Document::parse_json(text).expect("an old file loads");
    let compiled = document.compile().expect("the old graph compiles");
    assert_eq!(compiled.forces.len(), 1);
    assert_eq!(compiled.forces[0].scale, 1.5);
    assert_eq!(compiled.forces[0].strength, 1.9);
    assert_eq!(compiled.forces[0].mask, ChannelMask::all());
}
