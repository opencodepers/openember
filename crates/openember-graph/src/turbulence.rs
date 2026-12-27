//! The turbulence and noise library: named presets that write the real solver
//! fields of the Simulation node and of every Turbulence Force node.
//!
//! Every number here lands on a field the solver reads: `turbulence`,
//! `vorticity_confinement`, `confinement`, `wind`, `velocity_damping`,
//! `subgrid_strength`, `subgrid_scale` and `turbulence_seed` on the Simulation
//! node, and `strength`, `scale`, `speed`, `octaves`, `seed` and `falloff` on a
//! Turbulence Force node. No row is stored without a consumer.

use crate::params::{ForceKind, ForceParams, SimulationParams};
use crate::{Graph, NodeId, NodeKind};

/// Seed the default solver uses. A preset XORs its offset onto this value,
/// so applying the same preset twice always gives the same field.
pub const BASE_SEED: u32 = 2_654_435_769;

/// One named turbulence profile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbulencePreset {
    /// Stable id, used in tests and settings.
    pub id: &'static str,
    /// Title for the dropdown.
    pub name: &'static str,
    /// One line about the motion it makes.
    pub description: &'static str,
    /// Words a search can match.
    pub tags: &'static [&'static str],
    /// Simulation turbulence strength, m/s^2.
    pub turbulence: f32,
    /// Vorticity confinement strength.
    pub vorticity: f32,
    /// Large-scale confinement strength.
    pub confinement: f32,
    /// Constant wind, m/s.
    pub wind: [f32; 3],
    /// Velocity damping per second.
    pub velocity_damping: f32,
    /// Sub-grid turbulence strength, m/s^2.
    pub subgrid_strength: f32,
    /// Sub-grid turbulence wavelength, in cells.
    pub subgrid_scale: f32,
    /// Turbulence Force strength, m/s^2.
    pub force_strength: f32,
    /// Turbulence Force spatial scale, in metres.
    pub noise_scale: f32,
    /// Turbulence Force animation speed, in cycles per second.
    pub noise_speed: f32,
    /// Turbulence Force octaves, 1 to 4.
    pub octaves: u32,
    /// Seed offset, XORed onto [`BASE_SEED`].
    pub seed_offset: u32,
    /// Soft edge of the Turbulence Force box, 0 to 1.
    pub falloff: f32,
}

/// The shipped turbulence profiles, from quietest to wildest.
pub const TURBULENCE_PRESETS: [TurbulencePreset; 9] = [
    TurbulencePreset {
        id: "calm",
        name: "Calm",
        description: "Still air with the faintest drift: a candle or a slow wisp.",
        tags: &["smoke", "quiet", "slow"],
        turbulence: 0.12,
        vorticity: 0.6,
        confinement: 0.2,
        wind: [0.0, 0.0, 0.0],
        velocity_damping: 0.15,
        subgrid_strength: 0.0,
        subgrid_scale: 1.2,
        force_strength: 0.2,
        noise_scale: 0.55,
        noise_speed: 0.25,
        octaves: 1,
        seed_offset: 0x0000_0011,
        falloff: 0.65,
    },
    TurbulencePreset {
        id: "wispy_smoke",
        name: "Wispy Smoke",
        description: "Thin curling threads that fold and fade.",
        tags: &["smoke", "wisp", "thin"],
        turbulence: 0.55,
        vorticity: 1.6,
        confinement: 0.6,
        wind: [0.15, 0.05, 0.0],
        velocity_damping: 0.08,
        subgrid_strength: 0.15,
        subgrid_scale: 1.6,
        force_strength: 0.9,
        noise_scale: 0.42,
        noise_speed: 0.55,
        octaves: 2,
        seed_offset: 0x0000_0023,
        falloff: 0.55,
    },
    TurbulencePreset {
        id: "billowing_fire",
        name: "Billowing Fire",
        description: "Fat rolling billows that keep a hot core together.",
        tags: &["fire", "billow", "warm"],
        turbulence: 1.4,
        vorticity: 2.4,
        confinement: 1.0,
        wind: [0.0, 0.0, 0.0],
        velocity_damping: 0.0,
        subgrid_strength: 0.25,
        subgrid_scale: 1.4,
        force_strength: 2.0,
        noise_scale: 0.38,
        noise_speed: 0.8,
        octaves: 2,
        seed_offset: 0x0000_0037,
        falloff: 0.5,
    },
    TurbulencePreset {
        id: "rolling_plume",
        name: "Rolling Plume",
        description: "A plume that rolls sideways in large, slow lobes.",
        tags: &["smoke", "plume", "roll"],
        turbulence: 1.05,
        vorticity: 2.0,
        confinement: 1.2,
        wind: [0.45, 0.1, 0.0],
        velocity_damping: 0.03,
        subgrid_strength: 0.10,
        subgrid_scale: 1.8,
        force_strength: 1.5,
        noise_scale: 0.50,
        noise_speed: 0.45,
        octaves: 2,
        seed_offset: 0x0000_0041,
        falloff: 0.45,
    },
    TurbulencePreset {
        id: "chimney_draft",
        name: "Chimney Draft",
        description: "A steady rising column with a light cross wind.",
        tags: &["smoke", "draft", "wind"],
        turbulence: 0.85,
        vorticity: 1.2,
        confinement: 0.5,
        wind: [0.5, 0.35, 0.0],
        velocity_damping: 0.0,
        subgrid_strength: 0.05,
        subgrid_scale: 2.0,
        force_strength: 1.1,
        noise_scale: 0.62,
        noise_speed: 0.6,
        octaves: 2,
        seed_offset: 0x0000_0053,
        falloff: 0.6,
    },
    TurbulencePreset {
        id: "storm_gust",
        name: "Storm Gust",
        description: "Hard side wind with sharp eddies and heavy drag.",
        tags: &["smoke", "wind", "storm"],
        turbulence: 2.6,
        vorticity: 2.8,
        confinement: 1.4,
        wind: [2.4, 0.2, -0.6],
        velocity_damping: 0.25,
        subgrid_strength: 0.35,
        subgrid_scale: 1.1,
        force_strength: 3.2,
        noise_scale: 0.30,
        noise_speed: 1.6,
        octaves: 3,
        seed_offset: 0x0000_0067,
        falloff: 0.35,
    },
    TurbulencePreset {
        id: "vortex_twist",
        name: "Vortex Twist",
        description: "A tight spin around the vertical axis, for funnels and flames.",
        tags: &["fire", "vortex", "spin"],
        turbulence: 1.8,
        vorticity: 3.6,
        confinement: 2.0,
        wind: [0.0, 0.2, 0.0],
        velocity_damping: 0.0,
        subgrid_strength: 0.20,
        subgrid_scale: 1.3,
        force_strength: 2.2,
        noise_scale: 0.34,
        noise_speed: 1.0,
        octaves: 2,
        seed_offset: 0x0000_0071,
        falloff: 0.4,
    },
    TurbulencePreset {
        id: "ember_storm",
        name: "Ember Storm",
        description: "Fast, fine detail and high vorticity, for sparks and embers.",
        tags: &["fire", "sparks", "fast"],
        turbulence: 3.4,
        vorticity: 4.2,
        confinement: 1.8,
        wind: [-0.8, 0.6, 0.9],
        velocity_damping: 0.12,
        subgrid_strength: 0.5,
        subgrid_scale: 0.9,
        force_strength: 4.5,
        noise_scale: 0.24,
        noise_speed: 2.2,
        octaves: 4,
        seed_offset: 0x0000_0083,
        falloff: 0.3,
    },
    TurbulencePreset {
        id: "dense_fog_drift",
        name: "Dense Fog Drift",
        description: "Low, heavy fog that creeps along the floor with a slow roll.",
        tags: &["smoke", "fog", "cold"],
        turbulence: 0.38,
        vorticity: 0.9,
        confinement: 0.3,
        wind: [0.35, -0.05, 0.2],
        velocity_damping: 0.35,
        subgrid_strength: 0.0,
        subgrid_scale: 2.4,
        force_strength: 0.7,
        noise_scale: 0.78,
        noise_speed: 0.3,
        octaves: 2,
        seed_offset: 0x0000_0091,
        falloff: 0.7,
    },
];

/// The preset with this id, or `None` when the id is unknown.
pub fn by_id(id: &str) -> Option<&'static TurbulencePreset> {
    TURBULENCE_PRESETS.iter().find(|preset| preset.id == id)
}

/// The preset with this title, or `None` when no title matches.
pub fn by_name(name: &str) -> Option<&'static TurbulencePreset> {
    TURBULENCE_PRESETS
        .iter()
        .find(|preset| preset.name.eq_ignore_ascii_case(name))
}

/// Writes the preset's solver fields onto a Simulation node.
pub fn apply_to_simulation(preset: &TurbulencePreset, params: &mut SimulationParams) {
    params.turbulence = preset.turbulence;
    params.vorticity_confinement = preset.vorticity;
    params.confinement = preset.confinement;
    params.wind = preset.wind;
    params.velocity_damping = preset.velocity_damping;
    params.subgrid_strength = preset.subgrid_strength;
    params.subgrid_scale = preset.subgrid_scale;
    params.turbulence_seed = BASE_SEED ^ preset.seed_offset;
}

/// Writes the preset's noise fields onto a Force node and makes it a
/// Turbulence force. Position, size and channel mask stay as they were.
pub fn apply_to_force(preset: &TurbulencePreset, params: &mut ForceParams) {
    params.kind = ForceKind::Turbulence;
    params.strength = preset.force_strength;
    params.scale = preset.noise_scale;
    params.speed = preset.noise_speed;
    params.octaves = preset.octaves;
    params.seed = preset.seed_offset;
    params.falloff = preset.falloff;
}

/// Writes the preset onto the graph: the first Simulation node and every
/// Turbulence Force node. Returns true when the graph holds anything to write.
///
/// The force nodes keep their box and channel mask, so a mask stays in force
/// after a library pick. Other Force kinds are left alone.
pub fn apply_to_graph(graph: &mut Graph, preset: &TurbulencePreset) -> bool {
    let mut touched = false;
    let simulation: Vec<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .collect();
    for id in simulation {
        if let Some(node) = graph.node_mut(id)
            && let NodeKind::Simulation(params) = &mut node.kind
        {
            apply_to_simulation(preset, params);
            touched = true;
        }
    }
    let forces: Vec<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| {
            matches!(
                &node.kind,
                NodeKind::Force(params) if params.kind == ForceKind::Turbulence
            )
        })
        .map(|node| node.id)
        .collect();
    for id in forces {
        if let Some(node) = graph.node_mut(id)
            && let NodeKind::Force(params) = &mut node.kind
        {
            apply_to_force(preset, params);
            touched = true;
        }
    }
    touched
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_in(value: f32, low: f32, high: f32, what: &str) {
        assert!(
            value.is_finite() && value >= low && value <= high,
            "{what} is {value}, outside {low}..={high}"
        );
    }

    #[test]
    fn the_library_has_unique_ids_names_and_descriptions() {
        assert!(TURBULENCE_PRESETS.len() >= 8);
        for (index, preset) in TURBULENCE_PRESETS.iter().enumerate() {
            assert!(!preset.id.is_empty());
            assert!(!preset.name.is_empty());
            assert!(
                preset.description.len() >= 12,
                "{} needs a real line",
                preset.id
            );
            assert!(!preset.tags.is_empty());
            for other in &TURBULENCE_PRESETS[..index] {
                assert_ne!(preset.id, other.id, "duplicate id {}", preset.id);
                assert_ne!(preset.name, other.name, "duplicate name {}", preset.name);
            }
            assert_eq!(by_id(preset.id), Some(preset));
            assert_eq!(by_name(preset.name), Some(preset));
        }
        assert_eq!(by_id("missing"), None);
    }

    #[test]
    fn every_value_stays_inside_the_solver_range() {
        for preset in &TURBULENCE_PRESETS {
            let id = preset.id;
            assert_in(preset.turbulence, 0.0, 10.0, "turbulence");
            assert_in(preset.vorticity, 0.0, 10.0, "vorticity");
            assert_in(preset.confinement, 0.0, 10.0, "confinement");
            assert_in(preset.velocity_damping, 0.0, 4.0, "velocity damping");
            assert_in(preset.subgrid_strength, 0.0, 2.0, "subgrid strength");
            assert_in(preset.subgrid_scale, 0.1, 4.0, "subgrid scale");
            assert_in(preset.force_strength, 0.0, 10.0, "force strength");
            assert_in(preset.noise_scale, 0.03, 2.0, "noise scale");
            assert_in(preset.noise_speed, 0.0, 4.0, "noise speed");
            assert_in(preset.falloff, 0.0, 1.0, "falloff");
            assert!((1..=4).contains(&preset.octaves), "{id} octaves");
            assert!(
                preset.wind.iter().all(|value| value.abs() <= 8.0),
                "{id} wind"
            );
        }
    }

    #[test]
    fn applying_onto_a_simulation_writes_the_solver_fields() {
        let mut params = SimulationParams::default();
        let before = params.clone();
        let preset = by_id("ember_storm").expect("preset exists");
        apply_to_simulation(preset, &mut params);
        assert_ne!(params, before);
        assert_eq!(params.turbulence, preset.turbulence);
        assert_eq!(params.vorticity_confinement, preset.vorticity);
        assert_eq!(params.confinement, preset.confinement);
        assert_eq!(params.wind, preset.wind);
        assert_eq!(params.velocity_damping, preset.velocity_damping);
        assert_eq!(params.subgrid_strength, preset.subgrid_strength);
        assert_eq!(params.subgrid_scale, preset.subgrid_scale);
        assert_eq!(params.turbulence_seed, BASE_SEED ^ preset.seed_offset);
        // Applying twice is stable.
        let once = params.clone();
        apply_to_simulation(preset, &mut params);
        assert_eq!(params, once);
    }

    #[test]
    fn applying_onto_a_force_keeps_its_box_and_mask() {
        let mut force = ForceParams {
            kind: ForceKind::Wind,
            position: [0.1, 0.2, 0.3],
            size: [2.0, 3.0, 4.0],
            mask: crate::ChannelMask {
                velocity: [true, false, true],
                temperature: true,
                density: false,
            },
            ..ForceParams::default()
        };
        let preset = by_id("vortex_twist").expect("preset exists");
        apply_to_force(preset, &mut force);
        assert_eq!(force.kind, ForceKind::Turbulence);
        assert_eq!(force.strength, preset.force_strength);
        assert_eq!(force.scale, preset.noise_scale);
        assert_eq!(force.speed, preset.noise_speed);
        assert_eq!(force.octaves, preset.octaves);
        assert_eq!(force.seed, preset.seed_offset);
        assert_eq!(force.falloff, preset.falloff);
        assert_eq!(force.position, [0.1, 0.2, 0.3]);
        assert_eq!(force.size, [2.0, 3.0, 4.0]);
        assert_eq!(force.mask.velocity, [true, false, true]);
        assert!(force.mask.temperature);
        assert!(!force.mask.density);
    }

    #[test]
    fn applying_to_a_graph_reaches_simulation_and_turbulence_forces_only() {
        let mut document = crate::presets::graph_preset("noise_burst").expect("preset exists");
        let preset = by_id("storm_gust").expect("preset exists");
        assert!(apply_to_graph(&mut document.graph, preset));
        let mut found_sim = false;
        for node in document.graph.nodes() {
            match &node.kind {
                NodeKind::Simulation(params) => {
                    found_sim = true;
                    assert_eq!(params.turbulence, preset.turbulence);
                    assert_eq!(params.wind, preset.wind);
                    assert_eq!(params.turbulence_seed, BASE_SEED ^ preset.seed_offset);
                }
                NodeKind::Force(params) if params.kind == ForceKind::Turbulence => {
                    assert_eq!(params.strength, preset.force_strength);
                    assert_eq!(params.seed, preset.seed_offset);
                }
                NodeKind::Force(params) => {
                    assert_ne!(params.kind, ForceKind::Turbulence);
                }
                _ => {}
            }
        }
        assert!(found_sim, "the preset graph has a Simulation node");
    }

    #[test]
    fn applying_to_graph_without_a_simulation_reports_nothing() {
        let mut graph = Graph::default();
        let preset = by_id("calm").expect("preset exists");
        assert!(!apply_to_graph(&mut graph, preset));
    }
}
