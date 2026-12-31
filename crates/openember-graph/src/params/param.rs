//! Generic numeric parameter addressing for every node kind.
//!
//! The paths are the JSON field paths of the node kind: `strength` for the
//! strength of a Force, `gravity.0` for the first gravity component of a
//! Simulation, and so on. Every number a node kind serialises is reachable,
//! so oscillators and modulators are not tied to a fixed list of parameters.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{NodeId, NodeKind};

/// One numeric parameter of another node: the node and its field path.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParamTarget {
    /// The node that holds the parameter.
    pub node: NodeId,
    /// Field path inside the node kind, for example `strength`.
    pub param: String,
}

impl ParamTarget {
    /// A target on `node` at `param`.
    pub fn new(node: NodeId, param: impl Into<String>) -> Self {
        Self {
            node,
            param: param.into(),
        }
    }
}

/// Collects the paths of every number in a JSON value.
fn collect_numbers(value: &Value, prefix: &str, out: &mut Vec<String>) {
    match value {
        Value::Number(_) => {
            if !prefix.is_empty() {
                out.push(prefix.to_string());
            }
        }
        Value::Object(map) => {
            for (key, child) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                collect_numbers(child, &path, out);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                let path = if prefix.is_empty() {
                    index.to_string()
                } else {
                    format!("{prefix}.{index}")
                };
                collect_numbers(child, &path, out);
            }
        }
        _ => {}
    }
}

/// Every numeric parameter path of `kind`, sorted.
pub fn numeric_paths(kind: &NodeKind) -> Vec<String> {
    let Ok(value) = serde_json::to_value(kind) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    collect_numbers(&value, "", &mut paths);
    paths.sort();
    paths.dedup();
    paths
}

/// The value at `path` in a JSON value.
fn at_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = value;
    if !path.is_empty() {
        for part in path.split('.') {
            current = match current {
                Value::Object(map) => map.get(part)?,
                Value::Array(items) => items.get(part.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
    }
    Some(current)
}

/// The mutable value at `path` in a JSON value.
fn at_path_mut<'a>(value: &'a mut Value, path: &str) -> Option<&'a mut Value> {
    let mut current = value;
    if !path.is_empty() {
        for part in path.split('.') {
            current = match current {
                Value::Object(map) => map.get_mut(part)?,
                Value::Array(items) => items.get_mut(part.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
    }
    Some(current)
}

/// Reads one numeric parameter from a node kind.
pub fn read_param(kind: &NodeKind, path: &str) -> Option<f32> {
    let value = serde_json::to_value(kind).ok()?;
    at_path(&value, path)?.as_f64().map(|number| number as f32)
}

/// Writes one numeric parameter into a node kind. True when the path names a
/// numeric field. Non-finite values are refused so a broken graph cannot hold
/// NaN.
pub fn write_param(kind: &mut NodeKind, path: &str, value: f32) -> bool {
    if !value.is_finite() {
        return false;
    }
    let Ok(mut json) = serde_json::to_value(&*kind) else {
        return false;
    };
    let Some(slot) = at_path_mut(&mut json, path) else {
        return false;
    };
    if !slot.is_number() {
        return false;
    }
    *slot = serde_json::json!(f64::from(value));
    match serde_json::from_value::<NodeKind>(json) {
        Ok(updated) => {
            *kind = updated;
            true
        }
        Err(_) => false,
    }
}

/// The value at `path` for a target node in a graph.
pub fn read_target(graph: &crate::Graph, target: &ParamTarget) -> Option<f32> {
    let node = graph.node(target.node)?;
    read_param(&node.kind, &target.param)
}

/// Writes `value` at `target` in a graph. True when it was written.
pub fn write_target(graph: &mut crate::Graph, target: &ParamTarget, value: f32) -> bool {
    let Some(node) = graph.node_mut(target.node) else {
        return false;
    };
    write_param(&mut node.kind, &target.param, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{ForceParams, SimulationParams};

    #[test]
    fn integer_targets_reject_float_writes_like_deserialization() {
        let mut sim = NodeKind::Simulation(SimulationParams::default());
        assert!(!write_param(&mut sim, "substeps", 1.5));
        assert!(!write_param(&mut sim, "substeps", 2.0));
        assert!(!write_param(&mut sim, "pressure_iterations", 7.0));
        assert!(read_param(&sim, "substeps").is_some());
        assert_eq!(
            match &sim {
                NodeKind::Simulation(params) => params.substeps,
                _ => unreachable!(),
            },
            SimulationParams::default().substeps
        );
        // Float targets still accept fractional values.
        let mut force = NodeKind::Force(ForceParams::default());
        let before = read_param(&force, "strength").expect("strength");
        assert!(write_param(&mut force, "strength", before + 1.25));
        assert!((read_param(&force, "strength").unwrap() - (before + 1.25)).abs() < 1.0e-4);
    }

    #[test]
    fn every_numeric_field_of_a_node_is_reachable() {
        let mut kind = NodeKind::Force(ForceParams::default());
        let paths = numeric_paths(&kind);
        assert!(paths.iter().any(|path| path == "strength"), "{paths:?}");
        assert!(paths.iter().any(|path| path == "direction.0"), "{paths:?}");
        let before = read_param(&kind, "strength").expect("strength");
        assert!(write_param(&mut kind, "strength", before + 1.25));
        assert!((read_param(&kind, "strength").unwrap() - (before + 1.25)).abs() < 1.0e-4);
        assert!(!write_param(&mut kind, "not_a_field", 1.0));
    }

    #[test]
    fn shape_and_other_integer_paths_refuse_float_writes() {
        use crate::params::{
            CameraLookAtParams, ColliderParams, EmitterParams, ModulatorParams, ParticleParams,
            ShapeBlend, ShapeNoiseParams, ShapeParams, VolumeMaskParams, VolumeRemapParams,
        };
        let other = ShapeParams {
            clip: Some(Box::new(ShapeParams::default())),
            ..Default::default()
        };
        let shape = ShapeParams {
            blend: ShapeBlend {
                other: Some(Box::new(other)),
                ..Default::default()
            },
            ..Default::default()
        };
        let collider = ColliderParams {
            shape,
            ..Default::default()
        };
        let mask = VolumeMaskParams {
            shape: ShapeParams::default(),
            ..Default::default()
        };
        let emitter = EmitterParams {
            shape: ShapeParams::default(),
            ..Default::default()
        };
        let particle = ParticleParams {
            shape: ShapeParams {
                clip: Some(Box::new(ShapeParams::default())),
                ..Default::default()
            },
            ..Default::default()
        };
        let cases: Vec<(NodeKind, &str)> = vec![
            (NodeKind::ShapeNoise(ShapeNoiseParams::default()), "seed"),
            (
                NodeKind::VolumeRemap(VolumeRemapParams::default()),
                "noise_seed",
            ),
            (
                NodeKind::VolumeRemap(VolumeRemapParams::default()),
                "noise_octaves",
            ),
            (
                NodeKind::Modulator(ModulatorParams::default()),
                "cycle_modes.0",
            ),
            (
                NodeKind::CameraLookAt(CameraLookAtParams::default()),
                "coordinate_space",
            ),
            (NodeKind::Shape(ShapeParams::default()), "noise.seed"),
            (NodeKind::Shape(ShapeParams::default()), "mesh.samples"),
            (
                NodeKind::Collider(collider),
                "shape.blend.other.clip.noise.seed",
            ),
            (
                NodeKind::CylinderCollider(ColliderParams::default()),
                "shape.mesh.seed",
            ),
            (NodeKind::VolumeMask(mask), "shape.ring_noise_seed"),
            (NodeKind::Emitter(emitter), "shape.mesh.seed"),
            (
                NodeKind::ParticleEmitter(particle),
                "shape.clip.mesh.samples",
            ),
        ];
        for (mut kind, path) in cases {
            let before = read_param(&kind, path)
                .unwrap_or_else(|| panic!("{path} must be an existing numeric field"));
            assert!(
                !write_param(&mut kind, path, before + 1.0),
                "{path} must reject float writes"
            );
            assert_eq!(read_param(&kind, path), Some(before), "{path} changed");
        }
    }

    #[test]
    fn array_components_are_reachable() {
        let mut kind = NodeKind::Simulation(SimulationParams::default());
        let paths = numeric_paths(&kind);
        assert!(paths.iter().any(|path| path == "gravity.0"), "{paths:?}");
        assert!(write_param(&mut kind, "gravity.1", -2.5));
        assert!((read_param(&kind, "gravity.1").unwrap() + 2.5).abs() < 1.0e-4);
    }
}
