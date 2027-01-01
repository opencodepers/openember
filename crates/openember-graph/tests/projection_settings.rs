//! The projection presets and the sub-grid rows, as a project stores them.

use openember_core::{ProjectionPreset, SimParams};
use openember_graph::SimulationParams;

fn json_of(params: &SimulationParams) -> String {
    serde_json::to_string(params).expect("encode")
}

#[test]
fn a_default_project_names_the_normal_preset() {
    let node = SimulationParams::default();
    let sim = node.to_sim_params();
    assert_eq!(
        ProjectionPreset::from_settings(sim.pressure_iterations, sim.projection_relax),
        Some(ProjectionPreset::Normal),
        "the default pair must name Normal"
    );
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::Normal));
    // The sub-grid rows start at zero, so an old project steps as it did.
    assert_eq!(sim.subgrid_strength, 0.0);
    assert_eq!(sim.subgrid_scale, 4.0);
    // 0.68.0 fresh-scene default: quiet sheet curl and tear, while every
    // other default stays the old solver default.
    let mut sim = node.to_sim_params();
    assert_eq!((sim.flame_curl, sim.flame_tear), (3.2, 6.0));
    sim.flame_curl = 0.0;
    sim.flame_tear = 0.0;
    assert_eq!(sim, SimParams::default());
}

#[test]
fn a_preset_writes_both_numbers() {
    let mut node = SimulationParams::default();
    node.set_projection_preset(ProjectionPreset::Draft);
    assert_eq!(
        node.pressure_iterations,
        ProjectionPreset::Draft.iterations()
    );
    assert_eq!(node.projection_relax, ProjectionPreset::Draft.relax());
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::Draft));
    let sim = node.to_sim_params();
    assert_eq!(
        sim.pressure_iterations,
        ProjectionPreset::Draft.iterations()
    );
    assert_eq!(sim.projection_relax, ProjectionPreset::Draft.relax());

    node.set_projection_preset(ProjectionPreset::High);
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::High));
    assert!(node.pressure_iterations > ProjectionPreset::Normal.iterations());
    assert!(node.projection_relax < 1.0);
}

#[test]
fn the_relaxation_alone_is_held_to_its_range() {
    let mut node = SimulationParams::default();
    node.set_projection_relax(0.0);
    assert_eq!(node.projection_relax, 0.1);
    node.set_projection_relax(4.0);
    assert_eq!(node.projection_relax, 1.0);
    node.set_projection_relax(f32::NAN);
    assert_eq!(node.projection_relax, 1.0);
    // A pair no preset names reads as none of them.
    node.set_projection_relax(0.75);
    assert_eq!(node.projection_preset(), None);
}

#[test]
fn a_round_trip_keeps_the_three_new_values() {
    let mut node = SimulationParams::default();
    node.set_projection_preset(ProjectionPreset::High);
    node.subgrid_strength = 0.35;
    node.subgrid_scale = 6.0;
    let text = json_of(&node);
    let back: SimulationParams = serde_json::from_str(&text).expect("decode");
    assert_eq!(back, node);
    assert_eq!(
        back.pressure_iterations,
        ProjectionPreset::High.iterations()
    );
    assert_eq!(back.projection_relax, ProjectionPreset::High.relax());
    assert_eq!(back.subgrid_strength, 0.35);
    assert_eq!(back.subgrid_scale, 6.0);
}

#[test]
fn a_file_without_the_new_values_loads_with_the_defaults() {
    // A file written before the presets existed: no projection_relax, no
    // sub-grid rows.
    let text = r#"{
        "gravity": [0.0, -9.81, 0.0],
        "buoyancy": 1.0,
        "pressure_iterations": 16,
        "substeps": 2,
        "grid_resolution": 128,
        "frame_rate": 60.0
    }"#;
    let node: SimulationParams = serde_json::from_str(text).expect("decode an old file");
    assert_eq!(node.pressure_iterations, 16);
    assert_eq!(node.projection_relax, 1.0);
    assert_eq!(node.subgrid_strength, 0.0);
    assert_eq!(node.subgrid_scale, 4.0);
    // A count no preset names keeps the depth it always had, so the step is
    // the one that file made.
    assert_eq!(node.projection_preset(), None);
    assert_eq!(openember_core::level_sweeps(16, 1.0), 2);
}

#[test]
fn the_quality_preset_and_custom_iterations_are_kept() {
    let mut node = SimulationParams::default();
    node.set_projection_preset(ProjectionPreset::High);
    assert_eq!(node.pressure_iterations, 64);
    assert_eq!(node.projection_relax, 0.9);
    // The user edits the count: the value stays, the preset reads Custom.
    node.pressure_iterations = 33;
    assert_eq!(node.projection_preset(), None);
    assert_eq!(openember_core::level_sweeps(33, 0.9), 4);
    let back: SimulationParams = serde_json::from_str(&json_of(&node)).expect("decode after edit");
    assert_eq!(back.pressure_iterations, 33);
    assert_eq!(back.projection_relax, 0.9);
    // A preset sets the starting point again.
    node.set_projection_preset(ProjectionPreset::Draft);
    assert_eq!(node.pressure_iterations, 6);
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::Draft));
}

#[test]
fn pressure_iterations_clamp_to_the_control_range() {
    let mut node = SimulationParams::default();
    node.set_pressure_iterations(0);
    assert_eq!(node.pressure_iterations, 1);
    node.set_pressure_iterations(900);
    assert_eq!(node.pressure_iterations, 128);
    node.set_pressure_iterations(12);
    assert_eq!(node.pressure_iterations, 12);
    assert_eq!(node.projection_preset(), None);
}

#[test]
fn advection_scheme_and_subgrid_octaves_round_trip() {
    let mut node = SimulationParams::default();
    assert_eq!(
        node.advection_scheme(),
        openember_graph::DomainAdvection::SemiLagrangian
    );
    assert_eq!(node.subgrid_octaves, 1);
    node.set_advection_scheme(openember_graph::DomainAdvection::MacCormack);
    node.subgrid_octaves = 3;
    node.subgrid_scale = 2.5;
    let back: SimulationParams = serde_json::from_str(&json_of(&node)).expect("decode tuning");
    assert_eq!(back, node);
    assert_eq!(
        back.advection_scheme(),
        openember_graph::DomainAdvection::MacCormack
    );
    assert_eq!(back.subgrid_octaves, 3);
    let sim = back.to_sim_params();
    assert!(sim.mac_cormack);
    assert_eq!(sim.subgrid_octaves, 3);
    assert_eq!(sim.subgrid_scale, 2.5);
}

#[test]
fn an_old_file_without_advection_or_octaves_uses_the_defaults() {
    let text = r#"{
        "gravity": [0.0, -9.81, 0.0],
        "pressure_iterations": 20,
        "subgrid_strength": 0.4
    }"#;
    let node: SimulationParams = serde_json::from_str(text).expect("decode an old file");
    assert!(!node.mac_cormack);
    assert_eq!(
        node.advection_scheme(),
        openember_graph::DomainAdvection::SemiLagrangian
    );
    assert_eq!(node.subgrid_octaves, 1);
    assert_eq!(node.subgrid_strength, 0.4);
    assert_eq!(node.subgrid_scale, 4.0);
}
