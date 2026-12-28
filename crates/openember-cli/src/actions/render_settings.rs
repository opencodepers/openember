//! `render settings`: read or set the 0.37.0 render quality fields of an
//! `.ember` project. Every field is printed with `--json`; assignments use
//! `field=value` pairs. `volume_light.*` edits the first Volumetric Light node.

use std::path::PathBuf;

use openember_graph::params::RenderParams;
use openember_graph::{NodeKind, Pin, PinKind, PinRef, Project, VolumeLightParams};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::Output;

/// Runs the `render settings` command.
pub fn render_settings(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("render settings needs <project>"))?,
    );
    let mut project = Project::load(&path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", path.display()),
        )
    })?;
    let assignments: Vec<String> = parsed.args.iter().skip(1).cloned().collect();
    let render_id = project
        .document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id)
        .ok_or_else(|| CliError::new("param", "this project has no Render node"))?;
    let Some(NodeKind::Render(mut render)) = project
        .document
        .graph
        .node(render_id)
        .map(|node| node.kind.clone())
    else {
        return Err(CliError::new("param", "this project has no Render node"));
    };
    let mut volume_id = project
        .document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::VolumeLight(_)))
        .map(|node| node.id);
    let mut volume: Option<VolumeLightParams> = volume_id.and_then(|id| {
        project
            .document
            .graph
            .node(id)
            .and_then(|node| match &node.kind {
                NodeKind::VolumeLight(params) => Some(params.clone()),
                _ => None,
            })
    });

    let mut applied: Vec<String> = Vec::new();
    for assignment in &assignments {
        let Some((key, value)) = assignment.split_once('=') else {
            return Err(CliError::usage(format!(
                "assignment {assignment:?} needs the form field=value"
            )));
        };
        let key = key.trim();
        let value = value.trim();
        if let Some(field) = key.strip_prefix("volume_light.") {
            if volume.is_none() {
                // The first volume_light.* assignment adds a Volumetric Light
                // node wired into the Render, so an agent can build a lit
                // render from a plain project without a graph editor.
                let id = project
                    .document
                    .graph
                    .add_node(NodeKind::VolumeLight(VolumeLightParams::default()))
                    .map_err(|error| CliError::new("param", error.to_string()))?;
                let link = project.document.graph.add_link(
                    PinRef::new(id, Pin::output(PinKind::Scene)),
                    PinRef::new(render_id, Pin::input(PinKind::Scene)),
                );
                if let Err(error) = link {
                    let _ = project.document.graph.remove_node(id);
                    return Err(CliError::new("param", error.to_string()));
                }
                volume_id = Some(id);
                volume = Some(VolumeLightParams::default());
            }
            let Some(params) = volume.as_mut() else {
                unreachable!("a volume light was just created");
            };
            apply_volume_light(params, field, value)?;
        } else {
            apply_render(&mut render, key, value)?;
        }
        applied.push(key.to_string());
    }

    if !applied.is_empty() || parsed.flag("--out").is_some() {
        if let Some(node) = project.document.graph.node_mut(render_id)
            && let NodeKind::Render(params) = &mut node.kind
        {
            *params = render.clone();
        }
        if let (Some(id), Some(params)) = (volume_id, volume.as_ref())
            && let Some(node) = project.document.graph.node_mut(id)
        {
            node.kind = NodeKind::VolumeLight(params.clone());
        }
        let out = parsed
            .flag("--out")
            .map(PathBuf::from)
            .unwrap_or_else(|| path.clone());
        project.save(&out).map_err(|error| {
            CliError::new("io", format!("cannot save {}: {error}", out.display()))
        })?;
    }

    let render_value = render_json(&render);
    let volume_value = volume.as_ref().map(volume_json).unwrap_or(Value::Null);
    let text = render_text(&path, &render, volume.as_ref());
    Ok(Output {
        text,
        value: json!({
            "project": path.to_string_lossy(),
            "render": render_value,
            "volume_light": volume_value,
            "set": applied,
        }),
    })
}

fn apply_render(params: &mut RenderParams, key: &str, value: &str) -> Result<(), CliError> {
    match key {
        "render_resolution" => params.render_resolution = whole(key, value)?.clamp(16, 1024),
        "render_samples" => params.render_samples = whole(key, value)?.clamp(1, 1024),
        "render_quality" => {
            let preset = value.to_ascii_lowercase();
            if !matches!(preset.as_str(), "draft" | "balanced" | "high") {
                return Err(CliError::usage(
                    "render_quality needs draft, balanced or high",
                ));
            }
            params.render_quality = preset;
        }
        "exposure" => params.exposure = number(key, value)?,
        "gamma" => params.gamma = number(key, value)?,
        "tonemap" => {
            let preset = value.to_ascii_lowercase();
            if !matches!(preset.as_str(), "linear" | "filmic" | "aces" | "reinhard") {
                return Err(CliError::usage(
                    "tonemap needs linear, filmic, aces or reinhard",
                ));
            }
            params.tonemap = preset;
        }
        "bloom_strength" => params.bloom_strength = number(key, value)?,
        "bloom_threshold" => params.bloom_threshold = number(key, value)?,
        "bloom_radius" => params.bloom_radius = number(key, value)?,
        "shadows" => params.shadows = boolean(key, value)?,
        "shadow_strength" => params.shadow_strength = number(key, value)?,
        "self_shadow" => params.self_shadow = boolean(key, value)?,
        "self_shadow_strength" => params.self_shadow_strength = number(key, value)?,
        "self_shadow_distance" => {
            params.self_shadow_distance = number(key, value)?.clamp(0.05, 4.0)
        }
        "shadow_softness" => params.shadow_softness = number(key, value)?.clamp(0.0, 1.0),
        "shadow_steps" => params.shadow_steps = whole(key, value)?,
        "self_shadow_steps" => params.self_shadow_steps = whole(key, value)?,
        "light_azimuth" => {
            params.light_azimuth = number(key, value)?;
            params.key_direction = [0.0; 3];
        }
        "light_elevation" => {
            params.light_elevation = number(key, value)?;
            params.key_direction = [0.0; 3];
        }
        "key_direction" => params.key_direction = vector(key, value)?,
        "key_color" | "key_colour" => params.key_color = colour(key, value)?,
        "key_temperature" => {
            params.key_temperature = number(key, value)?.clamp(1000.0, 40000.0);
            params.key_color = [0.0; 3];
        }
        "ambient_light" | "ambient" => params.ambient_light = number(key, value)?.max(0.0),
        "ambient_color" | "ambient_colour" => params.ambient_color = colour(key, value)?,
        "scattering" => params.scattering = boolean(key, value)?,
        "scatter_amount" => params.scatter_amount = number(key, value)?.clamp(0.0, 4.0),
        "scatter_color" => params.scatter_color = vector(key, value)?,
        "scatter_albedo" => params.scatter_albedo = colour(key, value)?,
        "scatter_anisotropy" => params.scatter_anisotropy = number(key, value)?.clamp(-0.99, 0.99),
        "multiple_scattering" => params.multiple_scattering = number(key, value)?.clamp(0.0, 1.0),
        "emission_ramp_on" => params.emission_ramp_on = boolean(key, value)?,
        "emission_source" => {
            let source = value.to_ascii_lowercase();
            if !matches!(source.as_str(), "temperature" | "density") {
                return Err(CliError::usage(
                    "emission_source needs temperature or density",
                ));
            }
            params.emission_source = source;
        }
        "emission_ramp" => params.emission_ramp = ramp(key, value)?,
        "emission_temperature_ramp" => params.emission_temperature_ramp = value_ramp(key, value)?,
        "emission_density_ramp" => params.emission_density_ramp = value_ramp(key, value)?,
        "density_ramp_on" => params.density_ramp_on = boolean(key, value)?,
        "density_ramp" => params.density_ramp = ramp(key, value)?,
        "motion_blur" => params.motion_blur = number(key, value)?,
        "motion_shutter" => params.motion_shutter = number(key, value)?,
        "motion_samples" => params.motion_samples = whole(key, value)?,
        // 0.52.0 render quality: physical fire shading.
        "physical_fire" => params.physical_fire = boolean(key, value)?,
        "fuel_burn_rate" => params.fuel_burn_rate = number(key, value)?.clamp(0.0, 20.0),
        "soot_density" => params.soot_density = number(key, value)?.clamp(0.0, 8.0),
        "soot_emission" => params.soot_emission = number(key, value)?.clamp(0.0, 1.0),
        "blue_emission" => params.blue_emission = number(key, value)?.clamp(0.0, 8.0),
        "blue_temperature" => params.blue_temperature = number(key, value)?.clamp(0.0, 4.0),
        "temperature_min_k" => params.temperature_min_k = number(key, value)?.clamp(300.0, 12000.0),
        "temperature_max_k" => params.temperature_max_k = number(key, value)?.clamp(300.0, 12000.0),
        "detail_warp" => params.detail_warp = number(key, value)?.clamp(0.0, 4.0),
        // 0.52.0 render quality: the scene.
        "scene_on" => params.scene_on = boolean(key, value)?,
        "scene_checker" => params.scene_checker = number(key, value)?.clamp(0.0, 1.0),
        "scene_ground_size" => params.scene_ground_size = number(key, value)?.clamp(0.01, 10.0),
        "scene_ground_a" => params.scene_ground_a = colour(key, value)?,
        "scene_ground_b" => params.scene_ground_b = colour(key, value)?,
        "scene_ground_colors" => {
            let parts: Vec<&str> = value
                .split(';')
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .collect();
            if parts.len() != 2 {
                return Err(CliError::usage(
                    "scene_ground_colors needs two colours as r,g,b;r,g,b",
                ));
            }
            params.scene_ground_a = colour(key, parts[0])?;
            params.scene_ground_b = colour(key, parts[1])?;
        }
        "scene_horizon" => params.scene_horizon = number(key, value)?.clamp(0.001, 2.0),
        "scene_fog" => params.scene_fog = number(key, value)?.clamp(0.0, 10.0),
        "scene_sun" => params.scene_sun = number(key, value)?.clamp(0.0, 1.0),
        "supersample" => params.supersample = whole(key, value)?.clamp(1, 4),
        _ => {
            return Err(CliError::usage(format!(
                "unknown render settings field {key:?}; use render_resolution, render_samples, render_quality, exposure, gamma, tonemap, bloom_strength, bloom_threshold, bloom_radius, shadows, shadow_strength, self_shadow, self_shadow_strength, self_shadow_distance, shadow_softness, shadow_steps, self_shadow_steps, light_azimuth, light_elevation, key_direction, key_color, key_temperature, ambient_light, ambient_color, scattering, scatter_amount, scatter_color, scatter_albedo, scatter_anisotropy, multiple_scattering, emission_ramp_on, emission_source, emission_ramp, emission_temperature_ramp, emission_density_ramp, density_ramp_on, density_ramp, motion_blur, motion_shutter, motion_samples, physical_fire, fuel_burn_rate, soot_density, soot_emission, blue_emission, blue_temperature, temperature_min_k, temperature_max_k, detail_warp, scene_on, scene_checker, scene_ground_size, scene_ground_a, scene_ground_b, scene_ground_colors, scene_horizon, scene_fog, scene_sun, supersample or a volume_light.* field"
            )));
        }
    }
    Ok(())
}

fn apply_volume_light(
    params: &mut VolumeLightParams,
    key: &str,
    value: &str,
) -> Result<(), CliError> {
    match key {
        "enabled" => params.enabled = boolean(key, value)?,
        "kind" => {
            let kind = value.to_ascii_lowercase();
            if !matches!(kind.as_str(), "point" | "directional") {
                return Err(CliError::usage(
                    "volume_light.kind needs point or directional",
                ));
            }
            params.kind = kind;
        }
        "color" => params.color = colour(key, value)?,
        "intensity" => params.intensity = number(key, value)?,
        "position" => params.position = vector(key, value)?,
        "direction" => params.direction = vector(key, value)?,
        "falloff" => params.falloff = number(key, value)?,
        "angle" => params.angle = number(key, value)?,
        "shadow_density" => params.shadow_density = number(key, value)?,
        _ => {
            return Err(CliError::usage(format!(
                "unknown volume light field {key:?}; use enabled, kind, color, intensity, position, direction, falloff, angle or shadow_density"
            )));
        }
    }
    Ok(())
}

fn number(key: &str, value: &str) -> Result<f32, CliError> {
    let parsed: f32 = value
        .parse()
        .map_err(|_| CliError::usage(format!("{key} needs a number, got {value:?}")))?;
    if !parsed.is_finite() {
        return Err(CliError::usage(format!("{key} must be finite")));
    }
    Ok(parsed)
}

fn whole(key: &str, value: &str) -> Result<u32, CliError> {
    value
        .parse()
        .map_err(|_| CliError::usage(format!("{key} needs a whole number, got {value:?}")))
}

fn boolean(key: &str, value: &str) -> Result<bool, CliError> {
    match value {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err(CliError::usage(format!(
            "{key} needs true or false, got {value:?}"
        ))),
    }
}

fn vector(key: &str, value: &str) -> Result<[f32; 3], CliError> {
    let trimmed = value.trim();
    let body = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(trimmed);
    let parts: Vec<&str> = body.split(',').collect();
    if parts.len() != 3 {
        return Err(CliError::usage(format!("{key} needs x,y,z, got {value:?}")));
    }
    Ok([
        number(key, parts[0].trim())?,
        number(key, parts[1].trim())?,
        number(key, parts[2].trim())?,
    ])
}

/// Four control points as `r,g,b,pos;r,g,b,pos;r,g,b,pos;r,g,b,pos`.
fn ramp(key: &str, value: &str) -> Result<[[f32; 4]; 4], CliError> {
    let parts: Vec<&str> = value
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() != 4 {
        return Err(CliError::usage(format!(
            "{key} needs four stops as r,g,b,pos;r,g,b,pos;r,g,b,pos;r,g,b,pos"
        )));
    }
    let mut stops = [[0.0f32; 4]; 4];
    for (index, part) in parts.iter().enumerate() {
        let channels: Vec<f32> = part
            .split(',')
            .map(|channel| channel.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|_| CliError::usage(format!("{key} stop {} needs four numbers", index + 1)))?;
        if channels.len() != 4 || channels.iter().any(|channel| !channel.is_finite()) {
            return Err(CliError::usage(format!(
                "{key} stop {} needs four finite numbers",
                index + 1
            )));
        }
        stops[index] = [
            channels[0],
            channels[1],
            channels[2],
            channels[3].clamp(0.0, 1.0),
        ];
    }
    Ok(stops)
}

/// Variable emission stops as `r,g,b,pos,intensity;...`, up to 8 stops.
fn value_ramp(key: &str, value: &str) -> Result<Vec<[f32; 5]>, CliError> {
    let parts: Vec<&str> = value
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() > 8 {
        return Err(CliError::usage(format!("{key} holds at most eight stops")));
    }
    let mut stops = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        let channels: Vec<f32> = part
            .split(',')
            .map(|channel| channel.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|_| CliError::usage(format!("{key} stop {} needs five numbers", index + 1)))?;
        if channels.len() != 5 || channels.iter().any(|channel| !channel.is_finite()) {
            return Err(CliError::usage(format!(
                "{key} stop {} needs r,g,b,pos,intensity",
                index + 1
            )));
        }
        stops.push([
            channels[0].clamp(0.0, 1.0),
            channels[1].clamp(0.0, 1.0),
            channels[2].clamp(0.0, 1.0),
            channels[3].clamp(0.0, 1.0),
            channels[4].max(0.0),
        ]);
    }
    stops.sort_by(|a, b| a[3].total_cmp(&b[3]));
    Ok(stops)
}

fn colour(key: &str, value: &str) -> Result<[f32; 3], CliError> {
    let colour = vector(key, value)?;
    for channel in colour {
        if !(0.0..=1.0).contains(&channel) {
            return Err(CliError::usage(format!("{key} channels run from 0 to 1")));
        }
    }
    Ok(colour)
}

fn render_json(params: &RenderParams) -> Value {
    json!({
        "render_resolution": params.render_resolution,
        "render_samples": params.render_samples,
        "render_quality": params.render_quality,
        "exposure": params.exposure,
        "gamma": params.gamma,
        "tonemap": params.tonemap,
        "bloom_strength": params.bloom_strength,
        "bloom_threshold": params.bloom_threshold,
        "bloom_radius": params.bloom_radius,
        "shadows": params.shadows,
        "shadow_strength": params.shadow_strength,
        "self_shadow": params.self_shadow,
        "self_shadow_strength": params.self_shadow_strength,
        "shadow_steps": params.shadow_steps,
        "self_shadow_steps": params.self_shadow_steps,
        "self_shadow_distance": params.self_shadow_distance,
        "shadow_softness": params.shadow_softness,
        "light_azimuth": params.light_azimuth,
        "light_elevation": params.light_elevation,
        "key_direction": params.key_direction,
        "key_color": params.key_color,
        "key_temperature": params.key_temperature,
        "ambient_light": params.ambient_light,
        "ambient_color": params.ambient_color,
        "scattering": params.scattering,
        "scatter_amount": params.scatter_amount,
        "scatter_color": params.scatter_color,
        "scatter_albedo": params.scatter_albedo,
        "scatter_anisotropy": params.scatter_anisotropy,
        "multiple_scattering": params.multiple_scattering,
        "emission_ramp_on": params.emission_ramp_on,
        "emission_source": params.emission_source,
        "emission_ramp": params.emission_ramp,
        "emission_temperature_ramp": params.emission_temperature_ramp,
        "emission_density_ramp": params.emission_density_ramp,
        "density_ramp_on": params.density_ramp_on,
        "density_ramp": params.density_ramp,
        "motion_blur": params.motion_blur,
        "motion_shutter": params.motion_shutter,
        "motion_samples": params.motion_samples,
        "physical_fire": params.physical_fire,
        "fuel_burn_rate": params.fuel_burn_rate,
        "soot_density": params.soot_density,
        "soot_emission": params.soot_emission,
        "blue_emission": params.blue_emission,
        "blue_temperature": params.blue_temperature,
        "temperature_min_k": params.temperature_min_k,
        "temperature_max_k": params.temperature_max_k,
        "detail_warp": params.detail_warp,
        "scene_on": params.scene_on,
        "scene_checker": params.scene_checker,
        "scene_ground_size": params.scene_ground_size,
        "scene_ground_a": params.scene_ground_a,
        "scene_ground_b": params.scene_ground_b,
        "scene_horizon": params.scene_horizon,
        "scene_fog": params.scene_fog,
        "scene_sun": params.scene_sun,
        "supersample": params.supersample,
    })
}

fn volume_json(params: &VolumeLightParams) -> Value {
    json!({
        "enabled": params.enabled,
        "kind": if params.directional() { "directional" } else { "point" },
        "color": params.color,
        "intensity": params.intensity,
        "position": params.position,
        "direction": params.direction,
        "falloff": params.falloff,
        "angle": params.angle,
        "shadow_density": params.shadow_density,
    })
}

fn render_text(
    path: &std::path::Path,
    params: &RenderParams,
    volume: Option<&VolumeLightParams>,
) -> String {
    let mut lines = vec![format!("{}", path.display())];
    for (key, value) in [
        ("render_resolution", params.render_resolution.to_string()),
        ("render_samples", params.render_samples.to_string()),
        ("render_quality", params.render_quality.clone()),
        ("exposure", params.exposure.to_string()),
        ("gamma", params.gamma.to_string()),
        ("tonemap", params.tonemap.clone()),
        ("bloom_strength", params.bloom_strength.to_string()),
        ("bloom_threshold", params.bloom_threshold.to_string()),
        ("bloom_radius", params.bloom_radius.to_string()),
        ("shadows", params.shadows.to_string()),
        ("shadow_strength", params.shadow_strength.to_string()),
        ("self_shadow", params.self_shadow.to_string()),
        (
            "self_shadow_strength",
            params.self_shadow_strength.to_string(),
        ),
        ("shadow_steps", params.shadow_steps.to_string()),
        ("self_shadow_steps", params.self_shadow_steps.to_string()),
        (
            "self_shadow_distance",
            params.self_shadow_distance.to_string(),
        ),
        ("shadow_softness", params.shadow_softness.to_string()),
        ("light_azimuth", params.light_azimuth.to_string()),
        ("light_elevation", params.light_elevation.to_string()),
        ("key_temperature", params.key_temperature.to_string()),
        ("ambient_light", params.ambient_light.to_string()),
        ("scattering", params.scattering.to_string()),
        ("scatter_amount", params.scatter_amount.to_string()),
        (
            "scatter_color",
            format!(
                "{}, {}, {}",
                params.scatter_color[0], params.scatter_color[1], params.scatter_color[2]
            ),
        ),
        ("scatter_anisotropy", params.scatter_anisotropy.to_string()),
        (
            "scatter_albedo",
            format!(
                "{}, {}, {}",
                params.scatter_albedo[0], params.scatter_albedo[1], params.scatter_albedo[2]
            ),
        ),
        (
            "multiple_scattering",
            params.multiple_scattering.to_string(),
        ),
        ("emission_ramp_on", params.emission_ramp_on.to_string()),
        ("emission_source", params.emission_source.clone()),
        (
            "emission_ramp",
            params
                .emission_ramp
                .iter()
                .map(|stop| format!("{},{},{},{}", stop[0], stop[1], stop[2], stop[3]))
                .collect::<Vec<_>>()
                .join(";"),
        ),
        ("density_ramp_on", params.density_ramp_on.to_string()),
        (
            "density_ramp",
            params
                .density_ramp
                .iter()
                .map(|stop| format!("{},{},{},{}", stop[0], stop[1], stop[2], stop[3]))
                .collect::<Vec<_>>()
                .join(";"),
        ),
        ("motion_blur", params.motion_blur.to_string()),
        ("motion_shutter", params.motion_shutter.to_string()),
        ("motion_samples", params.motion_samples.to_string()),
        ("physical_fire", params.physical_fire.to_string()),
        ("fuel_burn_rate", params.fuel_burn_rate.to_string()),
        ("soot_density", params.soot_density.to_string()),
        ("soot_emission", params.soot_emission.to_string()),
        ("blue_emission", params.blue_emission.to_string()),
        ("blue_temperature", params.blue_temperature.to_string()),
        ("temperature_min_k", params.temperature_min_k.to_string()),
        ("temperature_max_k", params.temperature_max_k.to_string()),
        ("detail_warp", params.detail_warp.to_string()),
        ("scene_on", params.scene_on.to_string()),
        ("scene_checker", params.scene_checker.to_string()),
        ("scene_ground_size", params.scene_ground_size.to_string()),
        (
            "scene_ground_a",
            format!(
                "{}, {}, {}",
                params.scene_ground_a[0], params.scene_ground_a[1], params.scene_ground_a[2]
            ),
        ),
        (
            "scene_ground_b",
            format!(
                "{}, {}, {}",
                params.scene_ground_b[0], params.scene_ground_b[1], params.scene_ground_b[2]
            ),
        ),
        ("scene_horizon", params.scene_horizon.to_string()),
        ("scene_fog", params.scene_fog.to_string()),
        ("scene_sun", params.scene_sun.to_string()),
        ("supersample", params.supersample.to_string()),
    ] {
        lines.push(format!("{key} = {value}"));
    }
    if let Some(light) = volume {
        lines.push(format!(
            "volume_light.kind = {}",
            if light.directional() {
                "directional"
            } else {
                "point"
            }
        ));
        lines.push(format!("volume_light.enabled = {}", light.enabled));
        lines.push(format!(
            "volume_light.color = {}, {}, {}",
            light.color[0], light.color[1], light.color[2]
        ));
        lines.push(format!("volume_light.intensity = {}", light.intensity));
        lines.push(format!(
            "volume_light.position = {}, {}, {}",
            light.position[0], light.position[1], light.position[2]
        ));
        lines.push(format!(
            "volume_light.direction = {}, {}, {}",
            light.direction[0], light.direction[1], light.direction[2]
        ));
        lines.push(format!("volume_light.falloff = {}", light.falloff));
        lines.push(format!("volume_light.angle = {}", light.angle));
        lines.push(format!(
            "volume_light.shadow_density = {}",
            light.shadow_density
        ));
    } else {
        lines.push("volume_light = none".to_string());
    }
    lines.join("\n")
}
