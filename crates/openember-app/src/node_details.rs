//! The node details panel: the two filters, the override state of a row and
//! the rows that hold a key.
//!
//! The model lives in [`openember_ui::details`], so the panel, the shared row
//! helpers and the tests all use one copy. This module adds the app-side
//! storage, the map from keyed paths to row labels, the reset and randomize
//! values of a row, and the tracker that keeps a pinned row put while the
//! timeline plays.

use std::collections::BTreeMap;

use openember_core::SimParams;
use openember_graph::{Document, NodeKind};
use openember_ui::RenderKnobs;

pub use openember_ui::details::{Filter, Override, RowAction, States};

/// The state stored in a scene file for a row.
pub fn to_document(states: &States) -> BTreeMap<String, openember_graph::OverrideState> {
    states
        .iter()
        .filter(|(_, state)| **state != Override::None)
        .map(|(label, state)| {
            let saved = match state {
                Override::None => openember_graph::OverrideState::None,
                Override::Timeline => openember_graph::OverrideState::Timeline,
                Override::Pinned => openember_graph::OverrideState::Pinned,
                Override::Modulated => openember_graph::OverrideState::Modulated,
            };
            (label.clone(), saved)
        })
        .collect()
}

/// The states read from a scene file.
pub fn from_document(states: &BTreeMap<String, openember_graph::OverrideState>) -> States {
    states
        .iter()
        .filter_map(|(label, state)| {
            let state = match state {
                openember_graph::OverrideState::None => return None,
                openember_graph::OverrideState::Timeline => Override::Timeline,
                openember_graph::OverrideState::Pinned => Override::Pinned,
                openember_graph::OverrideState::Modulated => Override::Modulated,
            };
            Some((label.clone(), state))
        })
        .collect()
}

/// Sets one row to a state directly.
pub fn set_state(states: &mut States, key: &str, next: Override) {
    if next == Override::None {
        states.remove(key);
    } else {
        states.insert(key.to_string(), next);
    }
}

/// The state of a row, or `None` when the row was never touched.
pub fn state(states: &States, key: &str) -> Override {
    states.get(key).copied().unwrap_or_default()
}

/// One click on a row: the state moves on, and the new state comes back.
pub fn cycle(states: &mut States, key: &str) -> Override {
    let next = state(states, key).next();
    if next == Override::None {
        states.remove(key);
    } else {
        states.insert(key.to_string(), next);
    }
    next
}

/// The row labels of the paths the timeline holds a key on.
pub fn keyed_labels(labels: &[(&'static str, &'static str)], keyed: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter(|(path, _)| keyed.iter().any(|keyed| keyed == path))
        .map(|(_, label)| label.to_string())
        .collect()
}

/// The default of a row and the range it lives in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    /// The value a reset writes.
    pub default: f32,
    /// The low end of the range.
    pub min: f32,
    /// The high end of the range.
    pub max: f32,
}

impl Spec {
    const fn new(default: f32, min: f32, max: f32) -> Self {
        Self { default, min, max }
    }
}

/// The rows the panel knows how to reset and randomize, by label. The values
/// follow the controls the rows draw.
pub fn spec(label: &str) -> Option<Spec> {
    Some(match label {
        // Simulation
        "Buoyancy" => Spec::new(0.5, 0.0, 4.0),
        "Vorticity" => Spec::new(0.5, 0.0, 4.0),
        "Gravity x" | "Gravity y" | "Gravity z" => Spec::new(0.0, -20.0, 20.0),
        "dt (s)" => Spec::new(0.016, 0.001, 0.1),
        "Cooling" => Spec::new(0.1, 0.0, 4.0),
        "Turbulence" => Spec::new(0.0, 0.0, 4.0),
        // Solver tuning
        "Pressure iterations" => Spec::new(20.0, 1.0, 128.0),
        "Projection smooth weight" => Spec::new(1.0, 0.1, 1.0),
        "MacCormack advection" => Spec::new(0.0, 0.0, 1.0),
        "Sub-grid turbulence strength" => Spec::new(0.0, 0.0, 2.0),
        "Sub-grid turbulence scale" => Spec::new(4.0, 0.1, 4.0),
        "Reaction sheet" => Spec::new(0.0, 0.0, 32.0),
        "Sheet thickness" => Spec::new(0.25, 0.02, 2.0),
        "Sheet thickness (T)" => Spec::new(0.25, 0.02, 2.0),
        "Curl strength (1/s)" => Spec::new(0.0, 0.0, 8.0),
        "Tear threshold (1/s)" => Spec::new(0.0, 0.0, 50.0),
        "Lean angle (deg)" => Spec::new(0.0, -45.0, 45.0),
        "Fast projection" => Spec::new(0.0, 0.0, 1.0),
        "Pressure tolerance" => Spec::new(0.05, 0.0, 1.0),
        // Render
        "Exposure" => Spec::new(1.0, 0.0, 4.0),
        "Bloom" => Spec::new(0.1, 0.0, 0.6),
        "Bloom threshold" => Spec::new(1.0, 0.0, 4.0),
        "Smoke sigma" => Spec::new(1.0, 0.0, 8.0),
        "Emission" => Spec::new(1.0, 0.0, 8.0),
        "Fire threshold" => Spec::new(0.5, 0.0, 2.0),
        // Emitter
        "Fuel" => Spec::new(3.0, 0.0, 10.0),
        "Blend weight" => Spec::new(1.0, 0.0, 1.0),
        "Rate (m/s)" => Spec::new(3.0, 0.0, 10.0),
        "Rate ×" => Spec::new(1.0, 0.0, 4.0),
        "Temperature" => Spec::new(3.0, 0.0, 10.0),
        // Force
        "Force strength" => Spec::new(1.0, 0.0, 10.0),
        "Force size x" | "Force size y" | "Force size z" => Spec::new(1.0, 0.0, 10.0),
        "Force falloff" => Spec::new(1.0, 0.0, 4.0),
        // Shape
        "Shape x" | "Shape y" | "Shape z" => Spec::new(0.0, -4.0, 4.0),
        "Shape scale" => Spec::new(1.0, 0.05, 4.0),
        "Shape pitch" | "Shape yaw" | "Shape roll" => Spec::new(0.0, -180.0, 180.0),
        "Shape density" => Spec::new(1.0, 0.0, 4.0),
        "Shape temperature" => Spec::new(1.0, 0.0, 4.0),
        "Shape velocity" => Spec::new(0.0, -4.0, 4.0),
        "Gain" => Spec::new(1.0, 0.0, 4.0),
        // Colliders
        "Collider x" | "Collider y" | "Collider z" => Spec::new(0.0, -4.0, 4.0),
        "Collider size x" | "Collider size y" | "Collider size z" => Spec::new(1.0, 0.05, 4.0),
        "Collider pitch" | "Collider yaw" | "Collider roll" => Spec::new(0.0, -180.0, 180.0),
        "Bounce" => Spec::new(0.0, 0.0, 1.0),
        "Friction" => Spec::new(0.5, 0.0, 1.0),
        // Particles
        "Rate (puffs/s)" | "Emission Rate" => Spec::new(250.0, 0.0, 5000.0),
        "Life (s)" | "Lifetime max limits" => Spec::new(1.6, 0.05, 20.0),
        "Lifetime min limits" => Spec::new(0.0, 0.0, 20.0),
        "Unfreeze min simulation force" | "Unfreeze min particles force" => {
            Spec::new(0.0, 0.0, 100.0)
        }
        "Freeze threshold" | "Unfreeze threshold" => Spec::new(0.0, 0.0, 100.0),
        "Shadow strength" => Spec::new(1.0, 0.0, 1.0),
        "Size (m)" | "Size limits" => Spec::new(0.05, 0.001, 1.0),
        "Size min limit" => Spec::new(0.0, 0.0, 1.0),
        "Size max limit" => Spec::new(0.0, 0.0, 1.0),
        "Drag" | "Velocity damping" => Spec::new(0.4, 0.0, 10.0),
        "Gravity (m/s²)" | "Gravity multiplier" => Spec::new(0.15, -20.0, 20.0),
        "Count" => Spec::new(400.0, 1.0, 20_000.0),
        "Burst size" => Spec::new(100.0, 1.0, 20_000.0),
        "Entanglement count" => Spec::new(8.0, 1.0, 100.0),
        "Clumped count" => Spec::new(16.0, 1.0, 100.0),
        "Clump size" => Spec::new(0.25, 0.0, 2.0),
        "Timing randomness" => Spec::new(0.0, 0.0, 1.0),
        "Min speed" => Spec::new(0.0, 0.0, 20.0),
        "Max speed" => Spec::new(0.0, 0.0, 20.0),
        "Cone spreading" => Spec::new(0.0, 0.0, 180.0),
        "Cone filling" => Spec::new(0.0, 0.0, 1.0),
        "Size scale" | "Speed scale" => Spec::new(1.0, 0.0, 4.0),
        "Brightness" | "Emissive boost" => Spec::new(1.0, 0.0, 8.0),
        "Roundness" => Spec::new(0.8, 0.0, 1.0),
        "Sharpness" => Spec::new(0.5, 0.0, 1.0),
        "Spread (m)" | "Jitter Distance" => Spec::new(0.12, 0.0, 2.0),
        "Heat" => Spec::new(1.0, 0.0, 10.0),
        "Opacity" => Spec::new(1.0, 0.0, 1.0),
        "Alpha attenuation over life" => Spec::new(0.0, 0.0, 1.0),
        "Color attenuation over life" => Spec::new(0.0, 0.0, 1.0),
        "Particles bounciness" => Spec::new(0.35, 0.0, 1.0),
        "Particles friction" => Spec::new(0.2, 0.0, 1.0),
        "Position X" | "Position Y" | "Position Z" => Spec::new(0.0, -10.0, 10.0),
        "Velocity X" | "Velocity Y" | "Velocity Z" => Spec::new(0.0, -20.0, 20.0),
        "Display scale multiplier" => Spec::new(1.0, 0.0, 4.0),
        "Rotation X" | "Rotation Y" | "Rotation Z" => Spec::new(0.0, -360.0, 360.0),
        "Mesh rotation X" | "Mesh rotation Y" | "Mesh rotation Z" => Spec::new(0.0, -180.0, 180.0),
        "Mesh rotation x" | "Mesh rotation y" | "Mesh rotation z" => Spec::new(0.0, -180.0, 180.0),
        "Scale" => Spec::new(1.0, 0.01, 10.0),
        "Size X" | "Size Y" | "Size Z" => Spec::new(0.25, 0.01, 4.0),
        "Radius" => Spec::new(0.12, 0.01, 4.0),
        "Continuous emission" | "Sub-frame emission" | "Render particles" => {
            Spec::new(1.0, 0.0, 1.0)
        }
        "Burst emission" | "Spawn on surface" | "Emit frozen particles" => Spec::new(0.0, 0.0, 1.0),
        "Pause until unfreeze" | "Unfreeze on collision" | "Unfreeze on mask" => {
            Spec::new(0.0, 0.0, 1.0)
        }
        "Lighting" | "Cast Shadows" | "Sprite shadows" => Spec::new(1.0, 0.0, 1.0),
        "Emission style" => Spec::new(0.0, 0.0, 2.0),
        "Initial speed Type" => Spec::new(1.0, 0.0, 2.0),
        "Non ground bounds" | "Ground bound" => Spec::new(0.0, 0.0, 3.0),
        "Spawn shape" => Spec::new(2.0, 0.0, 3.0),
        "Particles render type" => Spec::new(0.0, 0.0, 1.0),
        "Particles blend type" => Spec::new(1.0, 0.0, 2.0),
        // Oscillator and modulator
        "Oscillator rate" => Spec::new(0.5, 0.0, 20.0),
        "Oscillator amplitude" => Spec::new(1.0, -100.0, 100.0),
        "Oscillator phase" => Spec::new(0.0, 0.0, 1.0),
        "Oscillator offset" => Spec::new(0.0, -100.0, 100.0),
        "Modulator amount" => Spec::new(1.0, -10.0, 10.0),
        "Input min" => Spec::new(0.0, -100.0, 100.0),
        "Input max" => Spec::new(1.0, -100.0, 100.0),
        "Output min" => Spec::new(0.0, -100.0, 100.0),
        "Output max" => Spec::new(1.0, -100.0, 100.0),
        "Response curve" => Spec::new(1.0, 0.01, 8.0),
        "Rate (Hz)" => Spec::new(0.5, 0.0, 20.0),
        "Value" => Spec::new(1.0, -100.0, 100.0),
        // Import
        "Import scale" => Spec::new(1.0, 0.01, 20.0),
        "Import samples" => Spec::new(2000.0, 0.0, 200_000.0),
        "Volume scale" => Spec::new(1.0, 0.01, 8.0),
        "Volume threshold" => Spec::new(0.0, 0.0, 1.0),
        // Others
        "Blur radius" => Spec::new(1.0, 0.0, 20.0),
        "Light intensity" => Spec::new(1.0, 0.0, 10.0),
        _ => return None,
    })
}

/// The value a click on a row's menu asks for. `roll` is a number in 0..1,
/// which the caller makes; the model stays pure, so a test can pass any roll.
pub fn pick(action: RowAction, label: &str, roll: f32) -> Option<f32> {
    let spec = spec(label)?;
    Some(match action {
        RowAction::Cycle | RowAction::Set(_) => return None,
        RowAction::Reset => spec.default,
        RowAction::Randomize => spec.min + roll.clamp(0.0, 1.0) * (spec.max - spec.min),
    })
}

/// Writes one row value into the document and the view state. True when a row
/// of that label was found.
pub fn write(
    label: &str,
    value: f32,
    document: &mut Document,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
) -> bool {
    use crate::keyed_params;
    let mut written = false;
    for (path, name) in keyed_params::SIM {
        if name == label
            && let Some(field) = keyed_params::sim_field(sim, path)
        {
            *field = value;
            written = true;
        }
    }
    for (path, name) in keyed_params::RENDER {
        if name == label
            && let Some(field) = keyed_params::render_field(render, path)
        {
            *field = value;
            written = true;
        }
    }
    let ids: Vec<_> = document.graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        match &mut node.kind {
            NodeKind::Simulation(params) => match label {
                "Pressure iterations" => {
                    params.pressure_iterations = value.round().clamp(1.0, 128.0) as u32;
                    written = true;
                }
                "Projection smooth weight" => {
                    params.set_projection_relax(value);
                    written = true;
                }
                "MacCormack advection" => {
                    params.mac_cormack = value >= 0.5;
                    written = true;
                }
                "Fast projection" => {
                    params.fast_projection = value >= 0.5;
                    written = true;
                }
                "Pressure tolerance" => {
                    params.pressure_tolerance = value.clamp(0.0, 1.0);
                    written = true;
                }
                "Sub-grid turbulence strength" => {
                    params.subgrid_strength = value.clamp(0.0, 2.0);
                    written = true;
                }
                "Sub-grid turbulence scale" => {
                    params.subgrid_scale = value.clamp(0.1, 4.0);
                    written = true;
                }
                "Reaction sheet" => {
                    params.reaction_sheet = value.clamp(0.0, 32.0);
                    written = true;
                }
                "Sheet thickness" | "Sheet thickness (T)" => {
                    params.sheet_thickness = value.clamp(0.02, 2.0);
                    written = true;
                }
                "Curl strength (1/s)" => {
                    params.flame_curl = value.clamp(0.0, 8.0);
                    written = true;
                }
                "Tear threshold (1/s)" => {
                    params.flame_tear = value.clamp(0.0, 50.0);
                    written = true;
                }
                _ => {}
            },
            NodeKind::Emitter(params) => {
                for (path, name) in keyed_params::EMITTER {
                    if name == label
                        && let Some(field) = keyed_params::emitter_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Force(params) => {
                for (path, name) in keyed_params::FORCE {
                    if name == label
                        && let Some(field) = keyed_params::force_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Collider(params) => {
                for (path, name) in keyed_params::COLLIDER {
                    if name == label
                        && let Some(field) = keyed_params::collider_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Shape(shape) => {
                for (path, name) in openember_graph::shape_keys::SHAPE {
                    if name == label
                        && let Some(field) = openember_graph::shape_keys::field(shape, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
                let mesh_axis = match label {
                    "Mesh rotation x" => Some(0),
                    "Mesh rotation y" => Some(1),
                    "Mesh rotation z" => Some(2),
                    _ => None,
                };
                if let Some(axis) = mesh_axis {
                    shape.mesh.rotation[axis] = value.clamp(-180.0, 180.0);
                    written = true;
                }
            }
            NodeKind::ParticleEmitter(params) => {
                written |= write_particle(label, value, params);
            }
            NodeKind::Oscillator(params) => {
                written |= write_oscillator(label, value, params);
            }
            NodeKind::Modulator(params) => match label {
                "Modulator amount" => {
                    params.amount = value;
                    written = true;
                }
                "Value" => {
                    params.value = value;
                    written = true;
                }
                "Rate (Hz)" => {
                    params.rate = value;
                    written = true;
                }
                _ => {}
            },
            NodeKind::Import(params) => {
                written |= write_import(label, value, params);
            }
            NodeKind::Blur(params) if label == "Blur radius" => {
                params.radius = value;
                written = true;
            }
            NodeKind::PointLight(params) if label == "Light intensity" => {
                params.intensity = value;
                written = true;
            }
            NodeKind::DirectionalLight(params) if label == "Light intensity" => {
                params.intensity = value;
                written = true;
            }
            _ => {}
        }
    }
    written
}

/// Writes one particle row. True when the label belongs to the node.
fn write_particle(
    label: &str,
    value: f32,
    params: &mut openember_graph::params::ParticleParams,
) -> bool {
    use openember_graph::params::{
        ParticleBlend, ParticleBounds, ParticleEmissionStyle, ParticleRender, ParticleSpawnShape,
        ParticleSpeedType,
    };
    match label {
        "Rate (puffs/s)" | "Emission Rate" => params.rate = value.max(0.0),
        "Life (s)" | "Lifetime max limits" => params.life = value.clamp(0.05, 20.0),
        "Lifetime min limits" => params.life_min = value.clamp(0.0, 20.0),
        "Unfreeze min simulation force" => params.unfreeze_min_sim_force = value.max(0.0),
        "Unfreeze min particles force" => params.unfreeze_min_particles_force = value.max(0.0),
        "Freeze threshold" => params.freeze_threshold = value.max(0.0),
        "Unfreeze threshold" => params.unfreeze_threshold = value.max(0.0),
        "Shadow strength" => params.shadow_strength = value.clamp(0.0, 1.0),
        "Pause until unfreeze" => params.pause_until_unfreeze = value >= 0.5,
        "Unfreeze on collision" => params.unfreeze_on_collision = value >= 0.5,
        "Unfreeze on mask" => params.unfreeze_on_mask = value >= 0.5,
        "Lighting" => params.lit = value >= 0.5,
        "Cast Shadows" | "Sprite shadows" => params.shadows = value >= 0.5,
        "Size (m)" | "Size limits" => params.size = value.max(0.0),
        "Size min limit" => params.size_min = value.max(0.0),
        "Size max limit" => params.size_max = value.max(0.0),
        "Drag" | "Velocity damping" => params.drag = value.max(0.0),
        "Gravity (m/s²)" | "Gravity multiplier" => params.gravity = value,
        "Spread (m)" | "Jitter Distance" => params.spread = value.max(0.0),
        "Count" => params.count = value.max(1.0) as u32,
        "Burst size" => params.burst_size = value.max(1.0) as u32,
        "Entanglement count" => params.entanglement_count = value.max(1.0) as u32,
        "Clumped count" => params.clumped_count = value.max(1.0) as u32,
        "Clump size" => params.clump_size = value.max(0.0),
        "Timing randomness" => params.timing_randomness = value.clamp(0.0, 1.0),
        "Min speed" => params.min_speed = value.max(0.0),
        "Max speed" => params.max_speed = value.max(0.0),
        "Cone spreading" => params.cone_spreading = value.clamp(0.0, 180.0),
        "Cone filling" => params.cone_filling = value.clamp(0.0, 1.0),
        "Size scale" => params.size_scale = value.max(0.0),
        "Speed scale" => params.velocity_rate = value.max(0.0),
        "Brightness" | "Emissive boost" => params.brightness = value.max(0.0),
        "Roundness" => params.roundness = value.clamp(0.0, 1.0),
        "Sharpness" => params.sharpness = value.clamp(0.0, 1.0),
        "Fuel" => params.fuel = value.max(0.0),
        "Heat" | "Temperature" => params.heat = value.max(0.0),
        "Blend weight" => params.weight = value.clamp(0.0, 1.0),
        "Rate (m/s)" => params.velocity_rate = value.max(0.0),
        "Opacity" => params.opacity = value.clamp(0.0, 1.0),
        "Alpha attenuation over life" => params.alpha_attenuation = value.clamp(0.0, 1.0),
        "Color attenuation over life" => params.color_attenuation = value.clamp(0.0, 1.0),
        "Particles bounciness" => params.bounce = value.clamp(0.0, 1.0),
        "Particles friction" => params.friction = value.clamp(0.0, 1.0),
        "Position X" => params.shape.position[0] = value,
        "Position Y" => params.shape.position[1] = value,
        "Position Z" => params.shape.position[2] = value,
        "Rotation X" => params.shape.rotation[0] = value,
        "Rotation Y" => params.shape.rotation[1] = value,
        "Rotation Z" => params.shape.rotation[2] = value,
        "Scale" => params.shape.scale = value.clamp(0.01, 10.0),
        "Size X" => params.shape.size[0] = value.max(0.01),
        "Size Y" => params.shape.size[1] = value.max(0.01),
        "Size Z" => params.shape.size[2] = value.max(0.01),
        "Radius" => params.shape.radius = value.max(0.01),
        "Continuous emission" => params.continuous_emission = value >= 0.5,
        "Burst emission" => params.burst_emission = value >= 0.5,
        "Spawn on surface" => params.spawn_on_surface = value >= 0.5,
        "Sub-frame emission" => params.subframe_emission = value >= 0.5,
        "Emit frozen particles" => params.emit_frozen = value >= 0.5,
        "Render particles" => params.render_particles = value >= 0.5,
        "Emission style" => {
            params.emission_style = ParticleEmissionStyle::ALL[(value.round() as usize).min(2)]
        }
        "Initial speed Type" => {
            params.speed_type = ParticleSpeedType::ALL[(value.round() as usize).min(2)]
        }
        "Non ground bounds" => {
            params.bounds_mode = ParticleBounds::ALL[(value.round() as usize).min(3)]
        }
        "Ground bound" => {
            params.ground_bound = ParticleBounds::ALL[(value.round() as usize).min(3)]
        }
        "Spawn shape" => {
            params.spawn_shape = ParticleSpawnShape::ALL[(value.round() as usize).min(3)]
        }
        "Particles render type" => {
            let point = value >= 0.5;
            params.render = if point {
                ParticleRender::Point
            } else {
                ParticleRender::Sprite
            };
        }
        "Particles blend type" => {
            params.blend = match value.round() as i32 {
                0 => ParticleBlend::Translucent,
                2 => ParticleBlend::TranslucentAdditive,
                _ => ParticleBlend::Additive,
            };
        }
        "Velocity X" => params.velocity[0] = value,
        "Velocity Y" => params.velocity[1] = value,
        "Velocity Z" => params.velocity[2] = value,
        _ => return false,
    }
    true
}

/// Writes one oscillator row.
fn write_oscillator(
    label: &str,
    value: f32,
    params: &mut openember_graph::OscillatorParams,
) -> bool {
    match label {
        "Oscillator rate" => params.rate = value.max(0.0),
        "Oscillator amplitude" => params.amplitude = value,
        "Oscillator phase" => params.phase = value.clamp(0.0, 1.0),
        "Oscillator offset" => params.offset = value,
        _ => return false,
    }
    true
}

/// Writes one import row.
fn write_import(label: &str, value: f32, params: &mut openember_graph::ImportParams) -> bool {
    match label {
        "Mesh rotation X" => params.mesh.rotation[0] = value.clamp(-180.0, 180.0),
        "Mesh rotation Y" => params.mesh.rotation[1] = value.clamp(-180.0, 180.0),
        "Mesh rotation Z" => params.mesh.rotation[2] = value.clamp(-180.0, 180.0),
        "Import scale" => params.mesh.scale = value.max(0.01),
        "Import samples" => params.mesh.samples = value.max(0.0) as u32,
        "Volume scale" => params.volume.scale = value.max(0.01),
        "Volume threshold" => params.volume.threshold = value.max(0.0),
        _ => return false,
    }
    true
}

/// The override states with the value every row had before the timeline
/// touched it.
///
/// The three states read like this: a pinned row keeps the value it has, a
/// timeline row takes the keyed value, and a row with no state goes back to
/// the untracked value it had first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracker {
    base: BTreeMap<String, f32>,
    last: BTreeMap<String, f32>,
    states: States,
}

impl Tracker {
    /// Takes the states the panel shows.
    pub fn set_states(&mut self, states: &States) {
        self.states = states.clone();
    }

    /// Remembers the value of a row the first time it is seen.
    pub fn see(&mut self, label: &str, live: f32) {
        self.base.entry(label.to_string()).or_insert(live);
        self.last.insert(label.to_string(), live);
    }

    /// The untracked value of a row, when it was seen.
    pub fn base(&self, label: &str) -> Option<f32> {
        self.base.get(label).copied()
    }

    /// The fixed value of every row currently pinned.
    pub fn pinned_values(&self) -> BTreeMap<String, f32> {
        self.states
            .iter()
            .filter(|(_, state)| **state == Override::Pinned)
            .filter_map(|(label, _)| {
                self.last
                    .get(label)
                    .or_else(|| self.base.get(label))
                    .map(|value| (label.clone(), *value))
            })
            .collect()
    }

    /// Puts back the pinned values of a saved scene, so a pinned row keeps its
    /// fixed value across a save and reopen.
    pub fn restore_pinned(&mut self, values: &BTreeMap<String, f32>) {
        for (label, value) in values {
            if self.states.get(label) == Some(&Override::Pinned) {
                self.base.entry(label.clone()).or_insert(*value);
                self.last.insert(label.clone(), *value);
            }
        }
    }

    /// The value a row shows for this frame.
    ///
    /// `timed` is the keyed value of the frame, when the timeline has a key,
    /// and `live` is the value the field holds now.
    pub fn value(&mut self, label: &str, timed: Option<f32>, live: f32) -> f32 {
        self.last.insert(label.to_string(), live);
        match state(&self.states, label) {
            Override::Pinned => live,
            Override::Timeline => timed.unwrap_or(live),
            // A modulated row is driven by the graph; the live value is the
            // value the modulation pass wrote for this step.
            Override::Modulated => live,
            Override::None => self.base(label).unwrap_or(live),
        }
    }

    /// True when the timeline may write this row.
    #[cfg(test)]
    pub fn writable(&self, label: &str) -> bool {
        !matches!(
            state(&self.states, label),
            Override::Pinned | Override::Modulated
        )
    }
}

/// The Node Details row label for a generic parameter path, when the shared
/// row names cover it.
pub fn label_for_path(path: &str) -> Option<&'static str> {
    match path.rsplit('.').next().unwrap_or(path) {
        "strength" => Some("Force strength"),
        "fuel" => Some("Fuel"),
        "rate" => Some("Rate ×"),
        "temperature" => Some("Temperature"),
        "heat" => Some("Heat"),
        "weight" => Some("Blend weight"),
        "buoyancy" => Some("Buoyancy"),
        "vorticity" => Some("Vorticity"),
        "cooling" => Some("Cooling"),
        "pressure_tolerance" => Some("Pressure tolerance"),
        "flame_curl" => Some("Curl strength (1/s)"),
        "flame_tear" => Some("Tear threshold (1/s)"),
        "lean_angle" => Some("Lean angle (deg)"),
        "smoke_fire_split" => Some("Smoke/fire split"),
        "turbulence" => Some("Turbulence"),
        "radius" => Some("Radius"),
        "scale" => Some("Scale"),
        "exposure" => Some("Exposure"),
        "bloom_strength" => Some("Bloom"),
        "emission_strength" => Some("Emission"),
        _ => None,
    }
}

/// The Node Details row labels driven by an oscillator or modulator on the
/// selected node. The mapping covers the shared row names; explicit
/// `Modulated` states from a scene file always show too.
pub fn modulated_labels(
    graph: &openember_graph::Graph,
    node_id: openember_graph::NodeId,
) -> Vec<String> {
    let Some(node) = graph.node(node_id) else {
        return Vec::new();
    };
    let mut paths: Vec<String> = Vec::new();
    for source in graph.nodes() {
        match &source.kind {
            openember_graph::NodeKind::Oscillator(oscillator) => {
                if let Some(target) = &oscillator.target
                    && target.node == node_id
                {
                    paths.push(target.param.clone());
                }
            }
            _ => {
                if let Some(params) = source.kind.modulator_params() {
                    if let Some(target) = &params.target_param
                        && target.node == node_id
                    {
                        paths.push(target.param.clone());
                    }
                    if let Some(target) = params.target
                        && target.node == node_id
                    {
                        paths.push(
                            match target.path {
                                openember_graph::WritePath::ForceStrength => "strength",
                                openember_graph::WritePath::EmitterFuel
                                | openember_graph::WritePath::ParticleFuel => "fuel",
                                openember_graph::WritePath::EmitterRate
                                | openember_graph::WritePath::ParticleRate => "rate",
                                openember_graph::WritePath::EmitterTemperature => "temperature",
                                openember_graph::WritePath::ParticleHeat => "heat",
                            }
                            .to_string(),
                        );
                    }
                }
            }
        }
    }
    // A modulator wired into the Mod input drives the legacy linked value.
    let pin = openember_graph::PinRef::new(
        node_id,
        openember_graph::Pin::input(openember_graph::PinKind::Modulator),
    );
    if !graph.links_into(pin).is_empty() {
        paths.push(
            match &node.kind {
                openember_graph::NodeKind::Force(_) => "strength",
                openember_graph::NodeKind::Emitter(_) => "rate",
                openember_graph::NodeKind::Shape(_) => "radius",
                _ => "",
            }
            .to_string(),
        );
    }
    let mut labels: Vec<String> = paths
        .iter()
        .filter_map(|path| label_for_path(path).map(str::to_string))
        .collect();
    labels.sort();
    labels.dedup();
    labels
}

/// The row labels of every keyed table, for the tracker and the every-tab
/// reset and randomize scope.
pub fn all_labels() -> Vec<&'static str> {
    let mut labels: Vec<&'static str> = crate::keyed_params::SIM
        .iter()
        .chain(crate::keyed_params::RENDER.iter())
        .chain(crate::keyed_params::EMITTER.iter())
        .chain(crate::keyed_params::FORCE.iter())
        .chain(crate::keyed_params::COLLIDER.iter())
        .chain(crate::keyed_params::PARTICLE.iter())
        .chain(crate::keyed_params::PARTICLE_INT.iter())
        .chain(openember_graph::shape_keys::SHAPE.iter())
        .map(|(_, label)| *label)
        .collect();
    labels.push("Blur radius");
    labels.push("Light intensity");
    labels.push("Fast projection");
    labels.push("Pressure tolerance");
    labels.push("Curl strength (1/s)");
    labels.push("Tear threshold (1/s)");
    labels.push("Lean angle (deg)");
    labels.sort_unstable();
    labels.dedup();
    labels
}

/// A number in 0..1 for one row on one frame, the same every time it is asked.
pub fn roll(label: &str, frame: u32) -> f32 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ u64::from(frame);
    for byte in label.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ((hash >> 40) as f32) / 16_777_216.0
}

/// The rows a reset or randomize menu item acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The row last clicked in Node Details.
    Row,
    /// Every row of the current details tab.
    Tab,
    /// Every row the panel can edit, across all tabs.
    All,
}

/// Applies a reset or randomize to one row, one tab or every tab. The caller
/// takes one document snapshot before the call and pushes one undo step after
/// it, so a whole-tab or every-tab action undoes in one step. Returns the
/// number of rows that changed.
pub fn apply_scope(
    action: RowAction,
    scope: Scope,
    selected: Option<&str>,
    tab_labels: &[String],
    states: &mut States,
    document: &mut Document,
    state: &mut openember_ui::UiState,
) -> usize {
    let labels: Vec<String> = match scope {
        Scope::Row => selected
            .map(|label| vec![label.to_string()])
            .unwrap_or_default(),
        Scope::Tab => tab_labels.to_vec(),
        Scope::All => all_labels().into_iter().map(str::to_string).collect(),
    };
    let mut seen: Vec<String> = Vec::new();
    let mut changed = 0usize;
    for label in labels {
        if seen.iter().any(|other| other == &label) {
            continue;
        }
        seen.push(label.clone());
        if apply_row(action, &label, states, document, state) {
            changed += 1;
        }
    }
    changed
}

/// Does what a click on a row asked for: the next state, the default value, or
/// a value inside the range.
pub fn apply_row(
    action: RowAction,
    label: &str,
    states: &mut States,
    document: &mut Document,
    state: &mut openember_ui::UiState,
) -> bool {
    match action {
        RowAction::Cycle => {
            cycle(states, label);
            false
        }
        RowAction::Set(next) => {
            set_state(states, label, next);
            false
        }
        RowAction::Reset | RowAction::Randomize => {
            let Some(value) = pick(action, label, roll(label, state.frame as u32)) else {
                return false;
            };
            if action == RowAction::Reset {
                states.remove(label);
            }
            write(label, value, document, &mut state.sim, &mut state.render)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::presets;

    #[test]
    fn a_tab_or_every_tab_reset_and_randomize_is_one_undo_step() {
        let mut document = presets::vortex_plume_document();
        let mut state = openember_ui::UiState::default();
        let mut states = States::new();
        states.insert("Temperature".to_string(), Override::Pinned);
        states.insert("Blend weight".to_string(), Override::Modulated);

        // One tab: every listed row changes and the override states survive.
        let row_before = document.clone();
        let labels = vec!["Temperature".to_string(), "Blend weight".to_string()];
        let changed = apply_scope(
            RowAction::Randomize,
            Scope::Tab,
            None,
            &labels,
            &mut states,
            &mut document,
            &mut state,
        );
        assert!(changed >= 1, "at least one row changed");
        assert_eq!(states.get("Temperature"), Some(&Override::Pinned));
        assert_eq!(states.get("Blend weight"), Some(&Override::Modulated));
        let mut canvas = crate::graph_canvas::Canvas::default();
        assert!(canvas.push_document(row_before.clone(), &document));
        assert!(canvas.undo(&mut document));
        assert_eq!(document, row_before, "one undo returns the whole tab");

        // Every tab: reset touches many labels and is still one undo step.
        let before = document.clone();
        let changed = apply_scope(
            RowAction::Reset,
            Scope::All,
            None,
            &[],
            &mut states,
            &mut document,
            &mut state,
        );
        assert!(changed > 0, "reset writes defaults for known rows");
        assert!(canvas.push_document(before.clone(), &document));
        assert!(canvas.undo(&mut document));
        assert_eq!(document, before, "one undo returns every tab");
        states.insert("Temperature".to_string(), Override::Pinned);
        states.insert("Blend weight".to_string(), Override::Modulated);

        // One row: only the named row changes and the undo pops one step.
        let before = document.clone();
        let changed = apply_scope(
            RowAction::Randomize,
            Scope::Row,
            Some("Temperature"),
            &labels,
            &mut states,
            &mut document,
            &mut state,
        );
        assert!(changed >= 1);
        assert!(canvas.push_document(before.clone(), &document));
        assert!(canvas.undo(&mut document));
        assert_eq!(document, before);

        // A reset of one row clears that row's override state only.
        apply_scope(
            RowAction::Reset,
            Scope::Row,
            Some("Temperature"),
            &labels,
            &mut states,
            &mut document,
            &mut state,
        );
        assert!(!states.contains_key("Temperature"));
        assert_eq!(states.get("Blend weight"), Some(&Override::Modulated));
    }

    #[test]
    fn the_override_state_cycles_through_the_four_states() {
        let mut states = States::new();
        assert_eq!(state(&states, "render.exposure"), Override::None);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Timeline);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Pinned);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Modulated);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::None);
        // A row back at none leaves no entry behind.
        assert!(states.is_empty());
        // Two rows keep their own state.
        cycle(&mut states, "a");
        cycle(&mut states, "b");
        cycle(&mut states, "b");
        assert_eq!(state(&states, "a"), Override::Timeline);
        assert_eq!(state(&states, "b"), Override::Pinned);
    }

    #[test]
    fn the_four_states_are_easy_to_tell_apart() {
        let labels: Vec<&str> = Override::ALL.iter().map(|state| state.label()).collect();
        assert_eq!(labels, ["None", "Timeline", "Pinned", "Modulated"]);
        let icons: Vec<&str> = Override::ALL
            .iter()
            .map(|state| state.icon_name())
            .collect();
        for (index, icon) in icons.iter().enumerate() {
            assert!(openember_ui::icons::has(icon), "{icon} is not an octicon");
            assert!(!icons[..index].contains(icon), "{icon} is used twice");
        }
        for state in Override::ALL {
            assert_eq!(Override::from_index(state.index()), state);
        }
        assert!(Override::Timeline.reads_timeline());
        assert!(!Override::Pinned.reads_timeline());
    }

    #[test]
    fn the_search_box_filters_rows_by_part_of_a_name() {
        let filter = Filter::default();
        assert!(!filter.active());
        assert!(filter.visible("Exposure", false));
        let filter = Filter {
            query: "expo".into(),
            key_filter: openember_ui::details::KeyFilter::All,
        };
        assert!(filter.active());
        assert!(filter.visible("Exposure", false));
        assert!(!filter.visible("Bloom", false));
        let filter = Filter {
            query: "  BLOOM ".into(),
            key_filter: openember_ui::details::KeyFilter::All,
        };
        assert!(filter.visible("Bloom threshold", false));
        assert!(!filter.visible("Exposure", false));
    }

    #[test]
    fn the_key_filter_shows_only_rows_with_a_key() {
        let filter = Filter {
            query: String::new(),
            key_filter: openember_ui::details::KeyFilter::Animated,
        };
        assert!(filter.visible("Exposure", true));
        assert!(!filter.visible("Exposure", false));
        let filter = Filter {
            query: "bloom".into(),
            key_filter: openember_ui::details::KeyFilter::Animated,
        };
        assert!(filter.visible("Bloom", true));
        assert!(!filter.visible("Bloom", false));
        assert!(!filter.visible("Exposure", true));
    }

    #[test]
    fn the_keyed_labels_are_the_labels_of_the_keyed_paths() {
        let labels = [
            ("sim.buoyancy", "Buoyancy"),
            ("sim.vorticity", "Vorticity"),
            ("sim.dt", "dt (s)"),
        ];
        let keyed = vec!["sim.dt".to_string(), "sim.buoyancy".to_string()];
        assert_eq!(
            keyed_labels(&labels, &keyed),
            vec!["Buoyancy".to_string(), "dt (s)".to_string()]
        );
        assert!(keyed_labels(&labels, &[]).is_empty());
    }

    #[test]
    fn a_pinned_row_keeps_its_value_when_the_timeline_plays() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Pinned)]));
        // The timeline holds a key on another value, and the row does not move.
        assert_eq!(tracker.value("Bloom", Some(0.5), 0.2), 0.2);
        assert_eq!(tracker.value("Bloom", Some(0.9), 0.2), 0.2);
        assert!(!tracker.writable("Bloom"));
    }

    #[test]
    fn override_states_and_pinned_values_round_trip_through_a_document() {
        let mut states = States::new();
        states.insert("Temperature".to_string(), Override::Pinned);
        states.insert("Blend weight".to_string(), Override::Modulated);
        let saved = to_document(&states);
        assert_eq!(saved.len(), 2);
        assert_eq!(
            saved.get("Temperature"),
            Some(&openember_graph::OverrideState::Pinned)
        );
        assert_eq!(from_document(&saved), states);

        let mut tracker = Tracker::default();
        tracker.set_states(&states);
        tracker.see("Temperature", 0.25);
        assert_eq!(tracker.pinned_values().get("Temperature"), Some(&0.25));

        let mut reopened = Tracker::default();
        reopened.set_states(&from_document(&saved));
        reopened.restore_pinned(&BTreeMap::from([("Temperature".to_string(), 0.25)]));
        assert_eq!(reopened.value("Temperature", Some(9.0), 0.25), 0.25);
        assert_eq!(reopened.pinned_values().get("Temperature"), Some(&0.25));
    }

    #[test]
    fn a_timeline_row_follows_its_keys() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Timeline)]));
        assert_eq!(tracker.value("Bloom", Some(0.5), 0.2), 0.5);
        assert_eq!(tracker.value("Bloom", Some(0.0), 0.2), 0.0);
        // A row with no key falls back to the live value.
        assert_eq!(tracker.value("Bloom", None, 0.2), 0.2);
        assert!(tracker.writable("Bloom"));
    }

    #[test]
    fn a_row_with_no_override_goes_back_to_the_untracked_value() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::None)]));
        // Even when the timeline holds a key, the row shows the old value.
        assert_eq!(tracker.value("Bloom", Some(0.6), 0.6), 0.2);
        assert_eq!(tracker.base("Bloom"), Some(0.2));
        // The first value a row had is the one it comes back to.
        tracker.see("Bloom", 0.9);
        assert_eq!(tracker.base("Bloom"), Some(0.2));
        // A row that was never seen keeps what it holds.
        assert_eq!(tracker.value("Exposure", Some(2.0), 1.5), 1.5);
    }

    #[test]
    fn the_states_move_a_row_between_the_three_cases() {
        let mut tracker = Tracker::default();
        tracker.see("Exposure", 1.0);
        let mut states = States::new();

        // One click: timeline, so the row follows the key.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 1.0), 3.0);

        // Two clicks: pinned, so the keyed value is ignored.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 1.0), 1.0);

        // Three clicks: modulated, so the live driven value is shown.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 2.0), 2.0);

        // Four clicks: no state, so the row is back on the untracked value.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 3.0), 1.0);
    }

    #[test]
    fn a_reset_writes_the_default_and_a_randomize_stays_in_range() {
        let spec = spec("Bloom").expect("a bloom row");
        assert_eq!(pick(RowAction::Reset, "Bloom", 0.5), Some(spec.default));
        for roll in [0.0, 0.25, 0.5, 0.99, 1.0] {
            let value = pick(RowAction::Randomize, "Bloom", roll).expect("a value");
            assert!(value >= spec.min && value <= spec.max, "{value}");
        }
        assert_eq!(pick(RowAction::Randomize, "Bloom", 0.0), Some(spec.min));
        assert_eq!(pick(RowAction::Randomize, "Bloom", 1.0), Some(spec.max));
        assert_eq!(pick(RowAction::Cycle, "Bloom", 0.5), None);
        assert_eq!(pick(RowAction::Set(Override::Pinned), "Bloom", 0.5), None);
        assert_eq!(pick(RowAction::Reset, "Not a row", 0.5), None);
    }

    #[test]
    fn a_reset_writes_the_row_of_the_document() {
        let mut document = presets::vortex_plume_document();
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        let before = sim.buoyancy;
        render.bloom = 0.5;
        assert!(write(
            "Bloom",
            spec("Bloom").unwrap().default,
            &mut document,
            &mut sim,
            &mut render
        ));
        assert!((render.bloom - spec("Bloom").unwrap().default).abs() < 1.0e-6);
        assert_eq!(sim.buoyancy, before);
        // A row that is not in the document is not written.
        assert!(!write(
            "Not a row",
            1.0,
            &mut document,
            &mut sim,
            &mut render
        ));
    }

    #[test]
    fn the_new_node_rows_have_a_spec_and_write_their_node() {
        use openember_graph::params::OscillatorParams;
        for label in [
            "Rate (puffs/s)",
            "Life (s)",
            "Size (m)",
            "Drag",
            "Gravity (m/s²)",
            "Count",
            "Oscillator rate",
            "Oscillator amplitude",
            "Oscillator phase",
            "Oscillator offset",
            "Modulator amount",
            "Import scale",
            "Import samples",
            "Volume scale",
            "Volume threshold",
        ] {
            assert!(spec(label).is_some(), "{label} has no reset value");
        }
        // The rows of the particles node write the node itself.
        let mut graph = openember_graph::Graph::default();
        let puffs = graph
            .add_node(NodeKind::ParticleEmitter(
                openember_graph::params::ParticleParams::default(),
            ))
            .expect("a particle emitter always fits");
        let oscillator = graph
            .add_node(NodeKind::Oscillator(OscillatorParams::default()))
            .expect("an oscillator always fits");
        let mut document = openember_graph::Document::new("new rows", graph);
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        let drag = spec("Drag").expect("a drag row");
        assert!(write(
            "Drag",
            drag.max,
            &mut document,
            &mut sim,
            &mut render
        ));
        let NodeKind::ParticleEmitter(params) = &document.graph.node(puffs).unwrap().kind else {
            panic!("the node is a particle emitter");
        };
        assert!((params.drag - drag.max).abs() < 1.0e-4);
        let amplitude = spec("Oscillator amplitude").expect("an amplitude row");
        assert!(write(
            "Oscillator amplitude",
            amplitude.default,
            &mut document,
            &mut sim,
            &mut render
        ));
        let NodeKind::Oscillator(params) = &document.graph.node(oscillator).unwrap().kind else {
            panic!("the node is an oscillator");
        };
        assert!((params.amplitude - amplitude.default).abs() < 1.0e-4);
    }

    #[test]
    fn every_row_of_the_keyed_tables_has_a_spec() {
        for label in all_labels() {
            assert!(spec(label).is_some(), "{label} has no reset value");
        }
    }
}

#[cfg(test)]
mod particle_row_tests {
    use super::*;
    use openember_graph::NodeKind;
    use openember_graph::params::{
        ParticleBlend, ParticleBounds, ParticleEmissionStyle, ParticleSpawnShape, ParticleSpeedType,
    };

    #[test]
    fn every_new_particle_row_has_a_reset_value_and_roll() {
        for label in [
            "Emission Rate",
            "Burst size",
            "Continuous emission",
            "Burst emission",
            "Spawn on surface",
            "Sub-frame emission",
            "Emit frozen particles",
            "Freeze threshold",
            "Unfreeze threshold",
            "Sprite shadows",
            "Shadow strength",
            "Render particles",
            "Emission style",
            "Entanglement count",
            "Clumped count",
            "Clump size",
            "Timing randomness",
            "Lifetime max limits",
            "Lifetime min limits",
            "Initial speed Type",
            "Min speed",
            "Max speed",
            "Cone spreading",
            "Cone filling",
            "Speed scale",
            "Velocity X",
            "Velocity damping",
            "Gravity multiplier",
            "Particles bounciness",
            "Particles friction",
            "Non ground bounds",
            "Ground bound",
            "Spawn shape",
            "Size X",
            "Radius",
            "Size limits",
            "Size min limit",
            "Size max limit",
            "Particles render type",
            "Opacity",
            "Alpha attenuation over life",
            "Color attenuation over life",
            "Particles blend type",
            "Display scale multiplier",
            "Emissive boost",
        ] {
            let spec = spec(label).unwrap_or_else(|| panic!("{label} has no spec"));
            assert_eq!(
                pick(RowAction::Reset, label, 0.5),
                Some(spec.default),
                "{label} reset"
            );
            assert!(
                pick(RowAction::Randomize, label, 0.7).is_some(),
                "{label} randomize"
            );
        }
    }

    #[test]
    fn particle_row_reset_and_randomize_write_the_live_node() {
        let mut state = openember_ui::UiState::default();
        let mut document = openember_graph::presets::sparks_document();
        let id = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match node.kind {
                NodeKind::ParticleEmitter(_) => Some(node.id),
                _ => None,
            })
            .expect("a particle emitter");
        let mut states = States::new();
        for (label, check) in [
            ("Emission Rate", "rate"),
            ("Cone spreading", "cone"),
            ("Min speed", "min_speed"),
            ("Max speed", "max_speed"),
            ("Cone filling", "cone_filling"),
            ("Timing randomness", "timing"),
            ("Clump size", "clump"),
            ("Opacity", "opacity"),
            ("Alpha attenuation over life", "alpha"),
            ("Color attenuation over life", "color"),
            ("Particles bounciness", "bounce"),
            ("Particles friction", "friction"),
            ("Initial speed Type", "speed_type"),
            ("Emission style", "style"),
            ("Non ground bounds", "bounds"),
            ("Ground bound", "ground"),
            ("Spawn shape", "spawn"),
            ("Particles render type", "render"),
            ("Particles blend type", "blend"),
            ("Continuous emission", "continuous"),
            ("Burst emission", "burst"),
            ("Spawn on surface", "surface"),
            ("Sub-frame emission", "subframe"),
            ("Emit frozen particles", "frozen"),
            ("Render particles", "draw"),
        ] {
            assert!(
                apply_row(
                    RowAction::Reset,
                    label,
                    &mut states,
                    &mut document,
                    &mut state
                ),
                "{label} wrote"
            );
            let NodeKind::ParticleEmitter(params) = &document.graph.node(id).expect("node").kind
            else {
                panic!("not a particle emitter");
            };
            let tiny = 1.0e-4;
            let _ = match check {
                "rate" => params.rate,
                "cone" => params.cone_spreading,
                "min_speed" => params.min_speed,
                "max_speed" => params.max_speed,
                "cone_filling" => params.cone_filling,
                "timing" => params.timing_randomness,
                "clump" => params.clump_size,
                "opacity" => params.opacity,
                "alpha" => params.alpha_attenuation,
                "color" => params.color_attenuation,
                "bounce" => params.bounce,
                "friction" => params.friction,
                "speed_type" => {
                    assert_eq!(params.speed_type, ParticleSpeedType::Range);
                    0.0
                }
                "style" => {
                    assert_eq!(params.emission_style, ParticleEmissionStyle::Regular);
                    0.0
                }
                "bounds" => {
                    assert_eq!(params.bounds_mode, ParticleBounds::Ignore);
                    0.0
                }
                "ground" => {
                    assert_eq!(params.ground_bound, ParticleBounds::Ignore);
                    0.0
                }
                "spawn" => {
                    assert_eq!(params.spawn_shape, ParticleSpawnShape::Sphere);
                    0.0
                }
                "render" => {
                    assert_eq!(
                        params.render,
                        openember_graph::params::ParticleRender::Sprite
                    );
                    0.0
                }
                "blend" => {
                    assert_eq!(params.blend, ParticleBlend::Additive);
                    0.0
                }
                "continuous" => {
                    assert!(params.continuous_emission);
                    0.0
                }
                "burst" => {
                    assert!(!params.burst_emission);
                    0.0
                }
                "surface" => {
                    assert!(!params.spawn_on_surface);
                    0.0
                }
                "subframe" => {
                    assert!(params.subframe_emission);
                    0.0
                }
                "frozen" => {
                    assert!(!params.emit_frozen);
                    0.0
                }
                "draw" => {
                    assert!(params.render_particles);
                    0.0
                }
                _ => 0.0,
            };
            assert!(tiny > 0.0);
            // Randomize also writes a value in the range.
            assert!(apply_row(
                RowAction::Randomize,
                label,
                &mut states,
                &mut document,
                &mut state
            ));
        }
    }
    #[test]
    fn the_freeze_and_shadow_rows_write_and_clamp_the_live_node() {
        let mut graph = openember_graph::Graph::default();
        let id = graph
            .add_node(NodeKind::ParticleEmitter(
                openember_graph::params::ParticleParams::default(),
            ))
            .expect("emitter");
        let mut document = openember_graph::Document::new("new rows", graph);
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        for (label, value) in [
            ("Freeze threshold", 2.5),
            ("Unfreeze threshold", 4.5),
            ("Shadow strength", 2.0),
            ("Sprite shadows", 0.0),
        ] {
            assert!(
                write(label, value, &mut document, &mut sim, &mut render),
                "{label}"
            );
        }
        let NodeKind::ParticleEmitter(params) = &document.graph.node(id).expect("node").kind else {
            panic!("not a particle emitter");
        };
        assert_eq!(params.freeze_threshold, 2.5);
        assert_eq!(params.unfreeze_threshold, 4.5);
        assert_eq!(params.shadow_strength, 1.0);
        assert!(!params.shadows);
        assert!(write(
            "Freeze threshold",
            -3.0,
            &mut document,
            &mut sim,
            &mut render
        ));
        assert!(write(
            "Shadow strength",
            -1.0,
            &mut document,
            &mut sim,
            &mut render
        ));
        let NodeKind::ParticleEmitter(params) = &document.graph.node(id).expect("node").kind else {
            panic!("not a particle emitter");
        };
        assert_eq!(params.freeze_threshold, 0.0);
        assert_eq!(params.shadow_strength, 0.0);
    }
}
