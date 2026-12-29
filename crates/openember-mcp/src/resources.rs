//! Read-only resources as JSON text.

use openember_core::{PARAMETERS, SimParams};
use openember_io::{PRESET_NAMES, SceneRender};
use serde_json::{Value, json};

use crate::server::{RpcError, Server};

const PARAMS: &str = "openember://params";
const SCENE: &str = "openember://scene";
const PRESETS: &str = "openember://presets";
const BENCHMARK: &str = "openember://benchmark";

/// `resources/list`.
pub fn list() -> Value {
    json!({
        "resources": [
            {
                "uri": PARAMS,
                "name": "Parameter schema",
                "description": "Every simulation and render field with its type, default and current value.",
                "mimeType": "application/json",
            },
            {
                "uri": SCENE,
                "name": "Current scene",
                "description": "The version 1 scene last created or edited by a tool.",
                "mimeType": "application/json",
            },
            {
                "uri": PRESETS,
                "name": "Preset list",
                "description": "The four shipped scene presets.",
                "mimeType": "application/json",
            },
            {
                "uri": BENCHMARK,
                "name": "Last benchmark",
                "description": "The most recent benchmark numbers, or a note that none has run.",
                "mimeType": "application/json",
            },
        ],
    })
}

/// `resources/read`.
pub fn read(server: &Server, params: &Value) -> Result<Value, RpcError> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or_else(|| RpcError::params("resources/read needs a uri"))?;
    let text = match uri {
        PARAMS => pretty(&parameter_schema(server)),
        SCENE => pretty(&serde_json::to_value(&server.scene).unwrap_or(Value::Null)),
        PRESETS => pretty(&json!({
            "version": 1,
            "presets": PRESET_NAMES,
            "count": PRESET_NAMES.len(),
        })),
        BENCHMARK => pretty(
            &server
                .last_benchmark
                .clone()
                .unwrap_or_else(|| json!({"version": 1, "note": "no benchmark has run"})),
        ),
        other => return Err(RpcError::resource(format!("resource not found: {other}"))),
    };
    Ok(json!({
        "contents": [{"uri": uri, "mimeType": "application/json", "text": text}],
    }))
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

/// Types and help come from the shared table; defaults are read from the typed
/// `SimParams` and `SceneRender`, so a changed field breaks the build here.
fn parameter_schema(server: &Server) -> Value {
    let sim = SimParams::default();
    let render = SceneRender::default();
    let defaults = json!({
        "dt": sim.dt,
        "substeps": sim.substeps,
        "adaptive_substeps": sim.adaptive_substeps,
        "cfl": sim.cfl,
        "max_substeps": sim.max_substeps,
        "buoyancy": sim.buoyancy,
        "vorticity": sim.vorticity,
        "cooling": sim.cooling,
        "ambient_temperature": sim.ambient_temperature,
        "density_dissipation": sim.density_dissipation,
        "gravity": sim.gravity,
        "wind": sim.wind,
        "ignition_temperature": sim.ignition_temperature,
        "turbulence": sim.turbulence,
        "turbulence_frequency": sim.turbulence_frequency,
        "turbulence_octaves": sim.turbulence_octaves,
        "turbulence_time_scale": sim.turbulence_time_scale,
        "velocity_damping": sim.velocity_damping,
        "pressure_iterations": sim.pressure_iterations,
        "mac_cormack": sim.mac_cormack,
        "turbulence_seed": sim.turbulence_seed,
        "burner_holes": sim.burner_holes,
        "burner_spacing": sim.burner_spacing,
        "confinement": sim.confinement,
        "projection_relax": sim.projection_relax,
        "advection": if sim.mac_cormack { "mac-cormack" } else { "semi-lagrangian" },
        "subgrid_strength": sim.subgrid_strength,
        "subgrid_scale": sim.subgrid_scale,
        "subgrid_octaves": sim.subgrid_octaves,
        "exposure": render.exposure,
        "smoke_sigma": render.smoke_sigma,
        "emission": render.emission,
        "fire_threshold": render.fire_threshold,
        "zoom": render.zoom,
    });
    let fields: Vec<Value> = PARAMETERS
        .iter()
        .map(|field| {
            json!({
                "name": field.name,
                "type": field.kind,
                "default": field.default,
                "help": field.help,
                "current": current_value(server, field.name),
            })
        })
        .collect();
    json!({
        "version": 1,
        "fields": fields,
        "count": fields.len(),
        "defaults": defaults,
        "voxel_limit": openember_core::MAX_VOXELS,
    })
}

fn current_value(server: &Server, name: &str) -> Value {
    let sim = serde_json::to_value(server.scene.sim).unwrap_or(Value::Null);
    let render = serde_json::to_value(server.scene.render).unwrap_or(Value::Null);
    if name == "advection" {
        return json!(if server.scene.sim.mac_cormack {
            "mac-cormack"
        } else {
            "semi-lagrangian"
        });
    }
    sim.get(name)
        .or_else(|| render.get(name))
        .cloned()
        .unwrap_or(Value::Null)
}
