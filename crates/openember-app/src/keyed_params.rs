//! Keyed numeric parameters: the rows, the diamond buttons and the values.

use egui::{RichText, Ui};
use openember_core::SimParams;
use openember_graph::{ForceParams, Graph, NodeId, NodeKind, Timeline};
use openember_render::{LookSettings, RenderSettings};
use openember_ui::RenderKnobs;
use openember_ui::details::{Override, States};
use openember_ui::theme;

/// Simulation paths the inspector can key.
pub const SIM: [(&str, &str); 13] = [
    ("sim.buoyancy", "Buoyancy"),
    ("sim.vorticity", "Vorticity"),
    ("sim.gravity[0]", "Gravity x"),
    ("sim.gravity[1]", "Gravity y"),
    ("sim.gravity[2]", "Gravity z"),
    ("sim.dt", "dt (s)"),
    ("sim.cooling", "Cooling"),
    ("sim.turbulence", "Turbulence"),
    ("sim.pressure_iterations", "Pressure iterations"),
    ("sim.projection_relax", "Projection smooth weight"),
    ("sim.mac_cormack", "MacCormack advection"),
    ("sim.subgrid_strength", "Sub-grid turbulence strength"),
    ("sim.subgrid_scale", "Sub-grid turbulence scale"),
];

/// Emitter paths the inspector can key.
pub const EMITTER: [(&str, &str); 5] = [
    ("emitter.fuel", "Fuel"),
    ("emitter.rate", "Rate ×"),
    ("emitter.temperature", "Temperature"),
    ("emitter.weight", "Blend weight"),
    ("emitter.lean_angle", "Lean angle (deg)"),
];

/// The emitter field behind a path.
pub fn emitter_field<'a>(
    params: &'a mut openember_graph::EmitterParams,
    path: &str,
) -> Option<&'a mut f32> {
    Some(match path {
        "emitter.fuel" => &mut params.fuel,
        "emitter.rate" => &mut params.rate,
        "emitter.temperature" => &mut params.temperature,
        "emitter.weight" => &mut params.weight,
        "emitter.lean_angle" => &mut params.lean_angle,
        _ => return None,
    })
}

/// Render paths the inspector can key.
pub const RENDER: [(&str, &str); 6] = [
    ("render.exposure", "Exposure"),
    ("render.bloom_strength", "Bloom"),
    ("render.bloom_threshold", "Bloom threshold"),
    ("render.smoke_sigma", "Smoke sigma"),
    ("render.emission", "Emission"),
    ("render.fire_threshold", "Fire threshold"),
];

/// The simulation field behind a path.
pub fn sim_field<'a>(sim: &'a mut SimParams, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "sim.buoyancy" => &mut sim.buoyancy,
        "sim.vorticity" => &mut sim.vorticity,
        "sim.gravity[0]" => &mut sim.gravity[0],
        "sim.gravity[1]" => &mut sim.gravity[1],
        "sim.gravity[2]" => &mut sim.gravity[2],
        "sim.dt" => &mut sim.dt,
        "sim.cooling" => &mut sim.cooling,
        "sim.turbulence" => &mut sim.turbulence,
        "sim.projection_relax" => &mut sim.projection_relax,
        "sim.subgrid_strength" => &mut sim.subgrid_strength,
        "sim.subgrid_scale" => &mut sim.subgrid_scale,
        _ => return None,
    })
}

/// The render field behind a path.
pub fn render_field<'a>(render: &'a mut RenderKnobs, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "render.exposure" => &mut render.exposure,
        "render.bloom_strength" => &mut render.bloom,
        "render.bloom_threshold" => &mut render.bloom_threshold,
        "render.smoke_sigma" => &mut render.smoke_sigma,
        "render.emission" => &mut render.emission,
        "render.fire_threshold" => &mut render.fire_threshold,
        _ => return None,
    })
}

/// The collider fields a curve can drive, by path.
pub fn collider_field<'a>(
    collider: &'a mut openember_graph::ColliderParams,
    path: &str,
) -> Option<&'a mut f32> {
    Some(match path {
        "collider.position.0" => &mut collider.position[0],
        "collider.position.1" => &mut collider.position[1],
        "collider.position.2" => &mut collider.position[2],
        "collider.size.0" => &mut collider.size[0],
        "collider.size.1" => &mut collider.size[1],
        "collider.size.2" => &mut collider.size[2],
        "collider.rotation.0" => &mut collider.rotation[0],
        "collider.rotation.1" => &mut collider.rotation[1],
        "collider.rotation.2" => &mut collider.rotation[2],
        "collider.bounce" => &mut collider.bounce,
        "collider.friction" => &mut collider.friction,
        _ => return None,
    })
}

/// Collider paths the inspector can key.
pub const COLLIDER: [(&str, &str); 11] = [
    ("collider.position.0", "Collider x"),
    ("collider.position.1", "Collider y"),
    ("collider.position.2", "Collider z"),
    ("collider.size.0", "Collider size x"),
    ("collider.size.1", "Collider size y"),
    ("collider.size.2", "Collider size z"),
    ("collider.rotation.0", "Collider pitch"),
    ("collider.rotation.1", "Collider yaw"),
    ("collider.rotation.2", "Collider roll"),
    ("collider.bounce", "Bounce"),
    ("collider.friction", "Friction"),
];

/// Writes every keyed value into the live values for one frame.
pub fn apply(
    timeline: &Timeline,
    frame: u32,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
    look: &mut LookSettings,
) {
    let at = frame as f32;
    for (path, _) in SIM {
        if let Some(value) = timeline.value(path, at)
            && let Some(field) = sim_field(sim, path)
        {
            *field = value;
        }
    }
    if let Some(value) = timeline.value("sim.pressure_iterations", at) {
        sim.pressure_iterations = value.round().clamp(1.0, 128.0) as u32;
    }
    if let Some(value) = timeline.value("sim.mac_cormack", at) {
        sim.mac_cormack = value >= 0.5;
    }
    for (path, _) in RENDER {
        if let Some(value) = timeline.value(path, at)
            && let Some(field) = render_field(render, path)
        {
            *field = value;
        }
    }
    look.exposure = render.exposure;
    look.bloom = render.bloom;
    look.bloom_threshold = render.bloom_threshold;
}

/// Writes keyed camera position, target and field of view into the look.
/// True when the look changed.
pub fn apply_camera_keys(timeline: &Timeline, frame: u32, look: &mut LookSettings) -> bool {
    let sample = openember_graph::camera_keys::sample(timeline, frame as f32);
    let mut changed = false;
    if sample.has_pose() {
        if look.camera_look_on == 0 || look.camera_look_space != 0 {
            look.camera_look_on = 1;
            look.camera_look_space = 0;
            changed = true;
        }
        for axis in 0..3 {
            if let Some(value) = sample.position[axis]
                && look.camera_look_position[axis] != value
            {
                look.camera_look_position[axis] = value;
                changed = true;
            }
            if let Some(value) = sample.target[axis]
                && look.camera_look_at[axis] != value
            {
                look.camera_look_at[axis] = value;
                changed = true;
            }
        }
    }
    if let Some(fov) = sample.fov
        && look.camera_look_fov != fov
    {
        look.camera_look_fov = fov;
        changed = true;
    }
    changed
}

/// The current value of a keyed path, for the timeline's add-key button.
/// A keyed path returns its value at the frame; an unkeyed path reads the
/// live value the scene holds now.
pub fn current_value(
    path: &str,
    timeline: &Timeline,
    frame: u32,
    sim: &SimParams,
    render: &RenderKnobs,
    graph: &Graph,
) -> Option<f32> {
    if let Some(value) = timeline.value(path, frame as f32) {
        return Some(value);
    }
    let mut sim = *sim;
    if let Some(field) = sim_field(&mut sim, path) {
        return Some(*field);
    }
    let mut render = *render;
    if let Some(field) = render_field(&mut render, path) {
        return Some(*field);
    }
    for node in graph.nodes() {
        match &node.kind {
            NodeKind::Emitter(params) => {
                let mut params = params.clone();
                if let Some(field) = emitter_field(&mut params, path) {
                    return Some(*field);
                }
            }
            NodeKind::ParticleEmitter(params) => {
                let mut params = params.clone();
                if let Some(field) = particle_field(&mut params, path) {
                    return Some(*field);
                }
                if path == "particle.shape_radius" {
                    return Some(params.shape.radius);
                }
                if path == "particle.lit" {
                    return Some(f32::from(params.lit));
                }
                if path == "particle.shadows" {
                    return Some(f32::from(params.shadows));
                }
            }
            NodeKind::Burst(params) => {
                let mut params = params.clone();
                if let Some(field) = burst_field(&mut params, path) {
                    return Some(*field);
                }
            }
            NodeKind::Blur(params) if path == "blur.radius" => return Some(params.radius),
            NodeKind::PointLight(params) if path == "light.intensity" => {
                return Some(params.intensity);
            }
            NodeKind::DirectionalLight(params) if path == "light.intensity" => {
                return Some(params.intensity);
            }
            NodeKind::Collider(params) => {
                let mut params = params.clone();
                if let Some(field) = collider_field(&mut params, path) {
                    return Some(*field);
                }
            }
            NodeKind::CylinderCollider(params) => {
                let mut params = params.clone();
                if let Some(field) = collider_field(&mut params, path) {
                    return Some(*field);
                }
            }
            NodeKind::Force(params) => {
                let mut params = *params;
                if let Some(field) = force_field(&mut params, path) {
                    return Some(*field);
                }
            }
            NodeKind::Shape(params) => {
                let mut params = params.clone();
                if let Some(field) = openember_graph::shape_keys::field(&mut params, path) {
                    return Some(*field);
                }
            }
            _ => {}
        }
    }
    None
}

/// Writes the simulation and render keys into the live values, honouring the
/// override state of every row.
///
/// A pinned row keeps the value it holds, a timeline row takes the keyed
/// value, and a row with no state goes back to the untracked value it had when
/// it was first seen. True when a value changed.
pub fn apply_tracked(
    timeline: &Timeline,
    frame: u32,
    tracker: &mut crate::node_details::Tracker,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
    look: &mut LookSettings,
) -> bool {
    let at = frame as f32;
    let mut changed = false;
    for (path, label) in SIM {
        if let Some(field) = sim_field(sim, path) {
            tracker.see(label, *field);
            let value = tracker.value(label, timeline.value(path, at), *field);
            if *field != value {
                *field = value;
                changed = true;
            }
        }
    }
    for (path, label) in RENDER {
        if let Some(field) = render_field(render, path) {
            tracker.see(label, *field);
            let value = tracker.value(label, timeline.value(path, at), *field);
            if *field != value {
                *field = value;
                changed = true;
            }
        }
    }
    if changed {
        look.exposure = render.exposure;
        look.bloom = render.bloom;
        look.bloom_threshold = render.bloom_threshold;
    }
    changed
}

/// Writes keyed emitter values onto the compiled emitters for one frame.
///
/// The fuel and the rate multiply, so a rate key fades the source without
/// moving the fuel. A scene with no emitter keys writes the values it already
/// had, so the frame is unchanged.
fn keys_win(states: &States, label: &str) -> bool {
    // A row with no entry follows the timeline as before. An explicit None,
    // Pinned or Modulated state stops the key from writing the row.
    !matches!(
        states.get(label),
        Some(Override::None | Override::Pinned | Override::Modulated)
    )
}

pub fn apply_emitter_keys(
    timeline: &Timeline,
    frame: u32,
    graph: &Graph,
    emitters: &mut [openember_graph::EmitterSource],
    states: &States,
) {
    let at = frame as f32;
    for source in emitters.iter_mut() {
        let Some(node) = graph.node(source.node) else {
            continue;
        };
        if let NodeKind::ParticleEmitter(params) = &node.kind {
            source.particles = Some(params.clone());
            source.shape = params.shape.clone();
            source.velocity = params.velocity;
            source.velocity_rate = params.velocity_rate;
            source.fuel = params.fuel;
            source.temperature = params.heat;
            source.weight = timeline
                .value("particle.weight", at)
                .unwrap_or(params.weight)
                .clamp(0.0, 1.0);
            continue;
        }
        if let NodeKind::Burst(params) = &node.kind {
            source.burst = Some(params.clone());
            let fuel = timeline.value("burst.fuel", at).unwrap_or(params.fuel);
            let heat = timeline.value("burst.heat", at).unwrap_or(params.heat);
            source.fuel = fuel;
            source.temperature = heat;
            source.weight = timeline
                .value("burst.weight", at)
                .unwrap_or(params.weight)
                .clamp(0.0, 1.0);
            if let Some(burst) = source.burst.as_mut() {
                burst.fuel = fuel;
                burst.heat = heat;
            }
            continue;
        }
        let NodeKind::Emitter(params) = &node.kind else {
            continue;
        };
        let fuel = if keys_win(states, "Fuel") {
            timeline.value("emitter.fuel", at).unwrap_or(params.fuel)
        } else {
            params.fuel
        };
        let rate = if keys_win(states, "Rate ×") {
            timeline.value("emitter.rate", at).unwrap_or(params.rate)
        } else {
            params.rate
        };
        source.fuel = fuel * rate;
        if keys_win(states, "Temperature") {
            if let Some(temperature) = timeline.value("emitter.temperature", at) {
                source.temperature = temperature;
            }
        } else {
            source.temperature = params.temperature;
        }
        source.weight = if keys_win(states, "Blend weight") {
            timeline
                .value("emitter.weight", at)
                .unwrap_or(params.weight)
                .clamp(0.0, 1.0)
        } else {
            params.weight.clamp(0.0, 1.0)
        };
        source.sample_density = params.shape.mesh.density * rate;
    }
}

/// Writes keyed graph values into the document for one frame. True when a
/// value changed, so the caller can redraw the look.
///
/// The blur radius and a light's strength are node parameters, so a key writes
/// the node and every reader of that node, the viewport and the export alike,
/// sees the value of the frame.
pub fn apply_graph_keys(
    timeline: &Timeline,
    frame: u32,
    graph: &mut Graph,
    states: &States,
) -> bool {
    let radius_win = keys_win(states, "Blur radius");
    let light_win = keys_win(states, "Light intensity");
    if (!radius_win || timeline.keys_of("blur.radius").is_empty())
        && (!light_win || timeline.keys_of("light.intensity").is_empty())
    {
        return false;
    }
    let at = frame as f32;
    let radius = if radius_win {
        timeline.value("blur.radius", at)
    } else {
        None
    };
    let intensity = if light_win {
        timeline.value("light.intensity", at)
    } else {
        None
    };
    let ids: Vec<NodeId> = graph.nodes().iter().map(|node| node.id).collect();
    let mut touched = false;
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        match &mut node.kind {
            NodeKind::Blur(params) => {
                if let Some(value) = radius
                    && params.radius != value
                {
                    params.radius = value.max(0.0);
                    touched = true;
                }
            }
            NodeKind::PointLight(params) => {
                if let Some(value) = intensity
                    && params.intensity != value
                {
                    params.intensity = value.max(0.0);
                    touched = true;
                }
            }
            NodeKind::DirectionalLight(params) => {
                if let Some(value) = intensity
                    && params.intensity != value
                {
                    params.intensity = value.max(0.0);
                    touched = true;
                }
            }
            _ => {}
        }
    }
    touched
}

/// The keyed rows for one node, whatever kind it is. True when a key changed.
pub fn node_key_rows(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut Graph,
    id: NodeId,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let mut changed = false;
    match &mut node.kind {
        NodeKind::Emitter(params) => {
            ui.separator();
            for (path, label) in EMITTER {
                if let Some(field) = emitter_field(params, path) {
                    changed |= row(ui, timeline, frame, path, label, field);
                }
            }
        }
        NodeKind::Burst(params) => {
            ui.separator();
            for (path, label) in BURST {
                if let Some(field) = burst_field(params, path) {
                    changed |= row(ui, timeline, frame, path, label, field);
                }
            }
        }
        NodeKind::Blur(params) => {
            ui.separator();
            changed |= row(
                ui,
                timeline,
                frame,
                "blur.radius",
                "Blur radius",
                &mut params.radius,
            );
        }
        NodeKind::PointLight(params) => {
            ui.separator();
            changed |= row(
                ui,
                timeline,
                frame,
                "light.intensity",
                "Light intensity",
                &mut params.intensity,
            );
        }
        NodeKind::DirectionalLight(params) => {
            ui.separator();
            changed |= row(
                ui,
                timeline,
                frame,
                "light.intensity",
                "Light intensity",
                &mut params.intensity,
            );
        }
        _ => {}
    }
    changed
}

/// The paths a node owns, for the key row under the timeline.
pub fn paths_for(kind: &NodeKind) -> &'static [&'static str] {
    match kind {
        NodeKind::Emitter(_) => &[
            "emitter.fuel",
            "emitter.rate",
            "emitter.temperature",
            "emitter.weight",
        ],
        NodeKind::ParticleEmitter(_) => PARTICLE_PATHS,
        NodeKind::Burst(_) => &["burst.fuel", "burst.heat", "burst.weight"],
        NodeKind::Blur(_) => &["blur.radius"],
        NodeKind::PointLight(_) | NodeKind::DirectionalLight(_) => &["light.intensity"],
        NodeKind::Force(_) => &[
            "force.strength",
            "force.size.0",
            "force.size.1",
            "force.size.2",
            "force.falloff",
        ],
        NodeKind::Collider(_) | NodeKind::CylinderCollider(_) => &[
            "collider.position.0",
            "collider.position.1",
            "collider.position.2",
            "collider.size.0",
            "collider.size.1",
            "collider.size.2",
            "collider.rotation.0",
            "collider.rotation.1",
            "collider.rotation.2",
            "collider.bounce",
            "collider.friction",
        ],
        NodeKind::Simulation(_) => &[
            "sim.buoyancy",
            "sim.vorticity",
            "sim.gravity[0]",
            "sim.gravity[1]",
            "sim.gravity[2]",
            "sim.dt",
            "sim.cooling",
            "sim.turbulence",
            "sim.pressure_iterations",
            "sim.projection_relax",
            "sim.mac_cormack",
            "sim.subgrid_strength",
            "sim.subgrid_scale",
        ],
        NodeKind::Render(_) => &[
            "render.exposure",
            "render.bloom_strength",
            "render.bloom_threshold",
            "render.smoke_sigma",
            "render.emission",
            "render.fire_threshold",
        ],
        _ => &[],
    }
}

/// Writes the keyed render values into the exporter's settings.
pub fn apply_render_settings(timeline: &Timeline, frame: u32, render: &mut RenderSettings) {
    let at = frame as f32;
    if let Some(value) = timeline.value("render.exposure", at) {
        render.exposure = value;
    }
    if let Some(value) = timeline.value("render.bloom_strength", at) {
        render.bloom = value;
    }
    if let Some(value) = timeline.value("render.bloom_threshold", at) {
        render.bloom_threshold = value;
    }
    if let Some(value) = timeline.value("render.smoke_sigma", at) {
        render.smoke_sigma = value;
    }
    if let Some(value) = timeline.value("render.emission", at) {
        render.emission = value;
    }
    if let Some(value) = timeline.value("render.fire_threshold", at) {
        render.fire_threshold = value;
    }
}

/// The keyed rows for the inspector. True when a key was added or removed.
pub fn panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
) -> bool {
    let mut changed = false;
    ui.label(
        RichText::new("Keyframes")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    for (path, label) in SIM {
        if let Some(field) = sim_field(sim, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    for (path, label) in RENDER {
        if let Some(field) = render_field(render, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

/// The keyed rows for one Shape node: its placement and its injection gain.
///
/// These use the same keys as every other animated value, so they share the
/// diamonds, the linear/smooth/step curve kinds and the scene file.
pub fn shape_key_rows(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut Graph,
    id: NodeId,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Shape(shape) = &mut node.kind else {
        return false;
    };
    ui.separator();
    ui.label(
        RichText::new("Shape")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new("keys placement, scale and gain on the timeline")
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    let mut changed = false;
    for (path, label) in openember_graph::shape_keys::SHAPE {
        if let Some(field) = openember_graph::shape_keys::field(shape, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

/// The keyed rows for the first collider in the document.
pub fn collider_panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut openember_graph::Graph,
) -> bool {
    let Some((id, _)) = crate::collider_gizmo::shapes(graph).into_iter().next() else {
        return false;
    };
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let openember_graph::NodeKind::Collider(collider) = &mut node.kind else {
        return false;
    };
    ui.separator();
    ui.label(
        RichText::new("Collider keys")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    let mut changed = false;
    for (path, label) in COLLIDER {
        if let Some(field) = collider_field(collider, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

pub(crate) fn row(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    field: &mut f32,
) -> bool {
    // A pinned row keeps its own value, so it stays editable and the timeline
    // leaves it alone while it plays.
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let held = matches!(
        openember_ui::details::state(ui.ctx(), label),
        openember_ui::details::Override::Pinned | openember_ui::details::Override::Modulated
    );
    let keyed = !timeline.keys_of(path).is_empty() && !held;
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        let shown = timeline.value(path, frame as f32).unwrap_or(*field);
        let value = if keyed {
            let mut shown = shown;
            ui.add_enabled(false, egui::DragValue::new(&mut shown).speed(0.01))
        } else {
            ui.add(egui::DragValue::new(field).speed(0.01))
        };
        // Right-click the number to key it here, the same as the diamond.
        let mut request: Option<bool> = None;
        value.context_menu(|ui| {
            let here = timeline.has_key_at(path, frame);
            let text = if here {
                format!("Remove the key on frame {frame}")
            } else {
                format!("Key this value on frame {frame}")
            };
            if ui.button(text).clicked() {
                request = Some(!here);
                ui.close();
            }
            ui.label(
                RichText::new(format!("{label}: {:.3}", shown))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            ui.separator();
            openember_ui::details::state_menu(ui, label);
        });
        if let Some(add) = request {
            if add {
                timeline.set_key(path, frame, shown);
            } else {
                timeline.remove_key(path, frame);
            }
            changed = true;
        }
        let here = timeline.has_key_at(path, frame);
        let icon = if here { "diamond" } else { "circle" };
        let colour = if here {
            theme::accent()
        } else {
            theme::faint()
        };
        let button = openember_ui::icons::small_icon_button(
            ui,
            icon,
            12.0,
            colour,
            if here {
                "remove the key on this frame"
            } else {
                "key this value on this frame"
            },
        );
        if button.clicked() {
            if here {
                timeline.remove_key(path, frame);
            } else {
                timeline.set_key(path, frame, shown);
            }
            changed = true;
        }
        openember_ui::details::chip(ui, label);
    });
    changed
}

/// Particle paths the inspector can key.
pub const PARTICLE: [(&str, &str); 46] = [
    ("particle.rate", "Emission Rate"),
    ("particle.spread", "Jitter Distance"),
    ("particle.clump_size", "Clump size"),
    ("particle.timing_randomness", "Timing randomness"),
    ("particle.life", "Lifetime max limits"),
    ("particle.life_min", "Lifetime min limits"),
    (
        "particle.unfreeze_min_sim_force",
        "Unfreeze min simulation force",
    ),
    (
        "particle.unfreeze_min_particles_force",
        "Unfreeze min particles force",
    ),
    ("particle.freeze_threshold", "Freeze threshold"),
    ("particle.unfreeze_threshold", "Unfreeze threshold"),
    ("particle.shadow_strength", "Shadow strength"),
    ("particle.min_speed", "Min speed"),
    ("particle.max_speed", "Max speed"),
    ("particle.cone_spreading", "Cone spreading"),
    ("particle.cone_filling", "Cone filling"),
    ("particle.velocity_rate", "Speed scale"),
    ("particle.velocity.0", "Velocity X"),
    ("particle.velocity.1", "Velocity Y"),
    ("particle.velocity.2", "Velocity Z"),
    ("particle.drag", "Velocity damping"),
    ("particle.gravity", "Gravity multiplier"),
    ("particle.bounce", "Particles bounciness"),
    ("particle.friction", "Particles friction"),
    ("particle.size", "Size limits"),
    ("particle.size_min", "Size min limit"),
    ("particle.size_max", "Size max limit"),
    ("particle.roundness", "Roundness"),
    ("particle.sharpness", "Sharpness"),
    ("particle.size_scale", "Display scale multiplier"),
    ("particle.brightness", "Emissive boost"),
    ("particle.opacity", "Opacity"),
    ("particle.alpha_attenuation", "Alpha attenuation over life"),
    ("particle.color_attenuation", "Color attenuation over life"),
    ("particle.fuel", "Fuel"),
    ("particle.heat", "Heat"),
    ("particle.weight", "Blend weight"),
    ("particle.position.0", "Position X"),
    ("particle.position.1", "Position Y"),
    ("particle.position.2", "Position Z"),
    ("particle.rotation.0", "Rotation X"),
    ("particle.rotation.1", "Rotation Y"),
    ("particle.rotation.2", "Rotation Z"),
    ("particle.scale", "Scale"),
    ("particle.shape_size.0", "Size X"),
    ("particle.shape_size.1", "Size Y"),
    ("particle.shape_size.2", "Size Z"),
];

/// All particle key paths, for the timeline key row.
pub const PARTICLE_PATHS: &[&str] = &[
    "particle.rate",
    "particle.spread",
    "particle.clump_size",
    "particle.timing_randomness",
    "particle.life",
    "particle.life_min",
    "particle.unfreeze_min_sim_force",
    "particle.unfreeze_min_particles_force",
    "particle.freeze_threshold",
    "particle.unfreeze_threshold",
    "particle.shadow_strength",
    "particle.lit",
    "particle.shadows",
    "particle.min_speed",
    "particle.max_speed",
    "particle.cone_spreading",
    "particle.cone_filling",
    "particle.velocity_rate",
    "particle.velocity.0",
    "particle.velocity.1",
    "particle.velocity.2",
    "particle.drag",
    "particle.gravity",
    "particle.bounce",
    "particle.friction",
    "particle.size",
    "particle.size_min",
    "particle.size_max",
    "particle.roundness",
    "particle.sharpness",
    "particle.size_scale",
    "particle.brightness",
    "particle.opacity",
    "particle.alpha_attenuation",
    "particle.color_attenuation",
    "particle.fuel",
    "particle.heat",
    "particle.weight",
    "particle.position.0",
    "particle.position.1",
    "particle.position.2",
    "particle.rotation.0",
    "particle.rotation.1",
    "particle.rotation.2",
    "particle.scale",
    "particle.shape_size.0",
    "particle.shape_size.1",
    "particle.shape_size.2",
    "particle.shape_radius",
    "particle.count",
    "particle.burst_size",
    "particle.entanglement_count",
    "particle.clumped_count",
    "particle.continuous_emission",
    "particle.burst_emission",
    "particle.spawn_on_surface",
    "particle.subframe_emission",
    "particle.emit_frozen",
    "particle.render_particles",
    "particle.blend",
    "particle.spawn_shape",
    "particle.emission_style",
    "particle.speed_type",
    "particle.bounds_mode",
    "particle.ground_bound",
];

/// Burst paths the inspector can key.
pub const BURST: [(&str, &str); 3] = [
    ("burst.fuel", "Fuel"),
    ("burst.heat", "Heat"),
    ("burst.weight", "Blend weight"),
];

/// The burst field behind a path.
pub fn burst_field<'a>(
    params: &'a mut openember_graph::params::BurstParams,
    path: &str,
) -> Option<&'a mut f32> {
    Some(match path {
        "burst.fuel" => &mut params.fuel,
        "burst.heat" => &mut params.heat,
        "burst.weight" => &mut params.weight,
        _ => return None,
    })
}

/// Integer particle paths the inspector can key.
pub const PARTICLE_INT: [(&str, &str); 4] = [
    ("particle.count", "Count"),
    ("particle.burst_size", "Burst size"),
    ("particle.entanglement_count", "Entanglement count"),
    ("particle.clumped_count", "Clumped count"),
];

/// The particle field behind a path.
pub fn particle_field<'a>(
    params: &'a mut openember_graph::params::ParticleParams,
    path: &str,
) -> Option<&'a mut f32> {
    Some(match path {
        "particle.rate" => &mut params.rate,
        "particle.spread" => &mut params.spread,
        "particle.clump_size" => &mut params.clump_size,
        "particle.timing_randomness" => &mut params.timing_randomness,
        "particle.life" => &mut params.life,
        "particle.life_min" => &mut params.life_min,
        "particle.unfreeze_min_sim_force" => &mut params.unfreeze_min_sim_force,
        "particle.unfreeze_min_particles_force" => &mut params.unfreeze_min_particles_force,
        "particle.freeze_threshold" => &mut params.freeze_threshold,
        "particle.unfreeze_threshold" => &mut params.unfreeze_threshold,
        "particle.shadow_strength" => &mut params.shadow_strength,
        "particle.min_speed" => &mut params.min_speed,
        "particle.max_speed" => &mut params.max_speed,
        "particle.cone_spreading" => &mut params.cone_spreading,
        "particle.cone_filling" => &mut params.cone_filling,
        "particle.velocity_rate" => &mut params.velocity_rate,
        "particle.velocity.0" => &mut params.velocity[0],
        "particle.velocity.1" => &mut params.velocity[1],
        "particle.velocity.2" => &mut params.velocity[2],
        "particle.drag" => &mut params.drag,
        "particle.gravity" => &mut params.gravity,
        "particle.bounce" => &mut params.bounce,
        "particle.friction" => &mut params.friction,
        "particle.size" => &mut params.size,
        "particle.size_min" => &mut params.size_min,
        "particle.size_max" => &mut params.size_max,
        "particle.roundness" => &mut params.roundness,
        "particle.sharpness" => &mut params.sharpness,
        "particle.size_scale" => &mut params.size_scale,
        "particle.brightness" => &mut params.brightness,
        "particle.opacity" => &mut params.opacity,
        "particle.alpha_attenuation" => &mut params.alpha_attenuation,
        "particle.color_attenuation" => &mut params.color_attenuation,
        "particle.fuel" => &mut params.fuel,
        "particle.heat" => &mut params.heat,
        "particle.weight" => &mut params.weight,
        "particle.position.0" => &mut params.shape.position[0],
        "particle.position.1" => &mut params.shape.position[1],
        "particle.position.2" => &mut params.shape.position[2],
        "particle.rotation.0" => &mut params.shape.rotation[0],
        "particle.rotation.1" => &mut params.shape.rotation[1],
        "particle.rotation.2" => &mut params.shape.rotation[2],
        "particle.scale" => &mut params.shape.scale,
        "particle.shape_size.0" => &mut params.shape.size[0],
        "particle.shape_size.1" => &mut params.shape.size[1],
        "particle.shape_size.2" => &mut params.shape.size[2],
        "particle.shape_radius" => &mut params.shape.radius,
        _ => return None,
    })
}

/// Writes every keyed particle value into the document for one frame.
///
/// Numeric curves write the f32 rows, and the integer, toggle and choice
/// curves write their rounded or clamped value into the same particle row.
/// True when any live value changed.
pub fn apply_particle_keys(timeline: &Timeline, frame: u32, graph: &mut Graph) -> bool {
    let at = frame as f32;
    let ids: Vec<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::ParticleEmitter(_)))
        .map(|node| node.id)
        .collect();
    let mut touched = false;
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        let NodeKind::ParticleEmitter(params) = &mut node.kind else {
            continue;
        };
        for (path, _) in PARTICLE {
            if let Some(value) = timeline.value(path, at)
                && let Some(field) = particle_field(params, path)
                && *field != value
            {
                *field = value;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.shape_radius", at)
            && params.shape.radius != value
        {
            params.shape.radius = value.max(0.0);
            touched = true;
        }
        for (path, _) in PARTICLE_INT {
            if let Some(value) = timeline.value(path, at) {
                let count = value.round().max(0.0) as u32;
                let target = match path {
                    "particle.count" => &mut params.count,
                    "particle.burst_size" => &mut params.burst_size,
                    "particle.entanglement_count" => &mut params.entanglement_count,
                    _ => &mut params.clumped_count,
                };
                if *target != count {
                    *target = count;
                    touched = true;
                }
            }
        }
        let mut flags = [
            params.continuous_emission,
            params.burst_emission,
            params.spawn_on_surface,
            params.subframe_emission,
            params.emit_frozen,
            params.render_particles,
            params.lit,
            params.shadows,
        ];
        for (index, path) in [
            "particle.continuous_emission",
            "particle.burst_emission",
            "particle.spawn_on_surface",
            "particle.subframe_emission",
            "particle.emit_frozen",
            "particle.render_particles",
            "particle.lit",
            "particle.shadows",
        ]
        .iter()
        .enumerate()
        {
            if let Some(value) = timeline.value(path, at) {
                let on = value >= 0.5;
                if flags[index] != on {
                    flags[index] = on;
                    touched = true;
                }
            }
        }
        params.continuous_emission = flags[0];
        params.burst_emission = flags[1];
        params.spawn_on_surface = flags[2];
        params.subframe_emission = flags[3];
        params.emit_frozen = flags[4];
        params.render_particles = flags[5];
        params.lit = flags[6];
        params.shadows = flags[7];
        if let Some(value) = timeline.value("particle.blend", at) {
            let next = match value.round() as i32 {
                0 => openember_graph::params::ParticleBlend::Translucent,
                2 => openember_graph::params::ParticleBlend::TranslucentAdditive,
                _ => openember_graph::params::ParticleBlend::Additive,
            };
            if params.blend != next {
                params.blend = next;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.spawn_shape", at) {
            let next =
                openember_graph::params::ParticleSpawnShape::ALL[(value.round() as usize).min(3)];
            if params.spawn_shape != next {
                params.spawn_shape = next;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.emission_style", at) {
            let next = openember_graph::params::ParticleEmissionStyle::ALL
                [(value.round() as usize).min(2)];
            if params.emission_style != next {
                params.emission_style = next;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.speed_type", at) {
            let next =
                openember_graph::params::ParticleSpeedType::ALL[(value.round() as usize).min(2)];
            if params.speed_type != next {
                params.speed_type = next;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.bounds_mode", at) {
            let next =
                openember_graph::params::ParticleBounds::ALL[(value.round() as usize).min(3)];
            if params.bounds_mode != next {
                params.bounds_mode = next;
                touched = true;
            }
        }
        if let Some(value) = timeline.value("particle.ground_bound", at) {
            let next =
                openember_graph::params::ParticleBounds::ALL[(value.round() as usize).min(3)];
            if params.ground_bound != next {
                params.ground_bound = next;
                touched = true;
            }
        }
    }
    touched
}

/// The Force fields a curve can drive, by path.
pub fn force_field<'a>(force: &'a mut ForceParams, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "force.strength" => &mut force.strength,
        "force.size.0" => &mut force.size[0],
        "force.size.1" => &mut force.size[1],
        "force.size.2" => &mut force.size[2],
        "force.falloff" => &mut force.falloff,
        _ => return None,
    })
}

/// Force paths the inspector can key.
pub const FORCE: [(&str, &str); 5] = [
    ("force.strength", "Force strength"),
    ("force.size.0", "Force size x"),
    ("force.size.1", "Force size y"),
    ("force.size.2", "Force size z"),
    ("force.falloff", "Force falloff"),
];

/// Writes every keyed force value into the document. True when one changed.
pub fn apply_force_keys(timeline: &Timeline, frame: u32, graph: &mut Graph) -> bool {
    let at = frame as f32;
    let mut touched = false;
    let ids: Vec<_> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Force(_)))
        .map(|node| node.id)
        .collect();
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        let NodeKind::Force(force) = &mut node.kind else {
            continue;
        };
        for (path, _) in FORCE {
            if let Some(value) = timeline.value(path, at)
                && let Some(field) = force_field(force, path)
                && *field != value
            {
                *field = value;
                touched = true;
            }
        }
    }
    touched
}

/// The keyed rows for one Force node. True when a key was added or removed.
pub fn force_key_rows(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    force: &mut ForceParams,
) -> bool {
    let mut changed = false;
    for (path, label) in FORCE {
        if let Some(field) = force_field(force, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

#[cfg(test)]
mod tracked_tests {
    use super::*;
    use crate::node_details::{Override, States, Tracker};
    use openember_graph::Timeline;

    fn timeline() -> Timeline {
        let mut timeline = Timeline::default();
        timeline.set_key("render.bloom_strength", 0, 0.0);
        timeline.set_key("render.bloom_strength", 40, 0.4);
        timeline
    }

    fn bloom(tracker: &mut Tracker, timeline: &Timeline, frame: u32) -> f32 {
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        let mut look = LookSettings::default();
        render.bloom = 0.2;
        tracker.see("Bloom", render.bloom);
        apply_tracked(timeline, frame, tracker, &mut sim, &mut render, &mut look);
        render.bloom
    }

    #[test]
    fn the_three_override_states_read_the_timeline_three_ways() {
        let timeline = timeline();

        // Pinned: the row holds its own value while the timeline plays.
        let mut tracker = Tracker::default();
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Pinned)]));
        assert!((bloom(&mut tracker, &timeline, 0) - 0.2).abs() < 1.0e-6);
        assert!((bloom(&mut tracker, &timeline, 40) - 0.2).abs() < 1.0e-6);

        // Timeline: the row follows the keys.
        let mut tracker = Tracker::default();
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Timeline)]));
        let first = bloom(&mut tracker, &timeline, 0);
        let later = bloom(&mut tracker, &timeline, 40);
        assert!(first.abs() < 1.0e-6, "frame 0 bloom {first}");
        assert!((later - 0.4).abs() < 1.0e-5, "frame 40 bloom {later}");

        // None: the row goes back to the untracked value it started with.
        let mut tracker = Tracker::default();
        tracker.set_states(&States::from([("Bloom".to_string(), Override::None)]));
        let first = bloom(&mut tracker, &timeline, 0);
        let later = bloom(&mut tracker, &timeline, 40);
        assert!((first - 0.2).abs() < 1.0e-6, "{first}");
        assert!((later - 0.2).abs() < 1.0e-6, "{later}");
    }
}

#[cfg(test)]
mod keyed_graph_tests {
    use super::*;
    use openember_graph::presets;

    #[test]
    fn a_keyed_weight_reaches_the_compiled_emitter() {
        let mut document = presets::graph_preset("keyed_burst").expect("the preset");
        let compiled = document.compile().expect("compiles");
        let mut emitters = compiled.emitters.clone();
        assert_eq!(emitters[0].weight, 1.0, "the preset starts at full weight");
        document.timeline.set_key("emitter.weight", 0, 0.75);
        document.timeline.set_key("emitter.weight", 30, 0.25);
        apply_emitter_keys(
            &document.timeline,
            0,
            &document.graph,
            &mut emitters,
            &States::new(),
        );
        assert!(
            (emitters[0].weight - 0.75).abs() < 1.0e-6,
            "frame 0 weight {}",
            emitters[0].weight
        );
        apply_emitter_keys(
            &document.timeline,
            30,
            &document.graph,
            &mut emitters,
            &States::new(),
        );
        assert!(
            (emitters[0].weight - 0.25).abs() < 1.0e-6,
            "frame 30 weight {}",
            emitters[0].weight
        );
        // The key table maps the row path to the weight field.
        let mut params = openember_graph::EmitterParams {
            weight: 0.6,
            ..openember_graph::EmitterParams::default()
        };
        let field = emitter_field(&mut params, "emitter.weight").expect("the weight path");
        *field = 0.4;
        assert!((params.weight - 0.4).abs() < 1.0e-6);
    }

    #[test]
    fn a_keyed_fuel_thins_the_compiled_emitter() {
        let document = presets::graph_preset("keyed_burst").expect("the preset");
        let compiled = document.compile().expect("compiles");
        let mut emitters = compiled.emitters.clone();
        apply_emitter_keys(
            &document.timeline,
            0,
            &document.graph,
            &mut emitters,
            &States::new(),
        );
        let first = emitters[0].fuel;
        apply_emitter_keys(
            &document.timeline,
            60,
            &document.graph,
            &mut emitters,
            &States::new(),
        );
        let last = emitters[0].fuel;
        assert!(first > 3.0, "frame 0 fuel {first}");
        assert!(last < 1.0e-4, "frame 60 fuel {last}");
    }

    #[test]
    fn a_keyed_blur_radius_writes_the_node() {
        let mut document = presets::graph_preset("thin_haze").expect("the preset");
        document.timeline.set_key("blur.radius", 0, 1.0);
        document.timeline.set_key("blur.radius", 20, 5.0);
        assert!(apply_graph_keys(
            &document.timeline,
            0,
            &mut document.graph,
            &States::new()
        ));
        let radius = |graph: &Graph| {
            graph
                .nodes()
                .iter()
                .find_map(|node| match &node.kind {
                    NodeKind::Blur(params) => Some(params.radius),
                    _ => None,
                })
                .expect("a blur node")
        };
        assert!((radius(&document.graph) - 1.0).abs() < 1.0e-6);
        assert!(apply_graph_keys(
            &document.timeline,
            20,
            &mut document.graph,
            &States::new()
        ));
        assert!((radius(&document.graph) - 5.0).abs() < 1.0e-6);
    }

    #[test]
    fn a_keyed_light_intensity_writes_the_node() {
        let mut document = presets::graph_preset("single_light").expect("the preset");
        document.timeline.set_key("light.intensity", 0, 0.5);
        document.timeline.set_key("light.intensity", 30, 4.0);
        apply_graph_keys(&document.timeline, 0, &mut document.graph, &States::new());
        assert!(apply_graph_keys(
            &document.timeline,
            30,
            &mut document.graph,
            &States::new()
        ));
        let intensity = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::PointLight(params) => Some(params.intensity),
                NodeKind::DirectionalLight(params) => Some(params.intensity),
                _ => None,
            })
            .expect("a light");
        assert!((intensity - 4.0).abs() < 1.0e-6, "{intensity}");
    }

    #[test]
    fn a_scene_with_no_keys_is_left_alone() {
        let mut document = presets::graph_preset("thin_haze").expect("the preset");
        document.timeline.keys.clear();
        let before: Vec<f32> = document
            .graph
            .nodes()
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Blur(params) => Some(params.radius),
                _ => None,
            })
            .collect();
        assert!(!apply_graph_keys(
            &document.timeline,
            10,
            &mut document.graph,
            &States::new()
        ));
        let after: Vec<f32> = document
            .graph
            .nodes()
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Blur(params) => Some(params.radius),
                _ => None,
            })
            .collect();
        assert_eq!(before, after);
    }
}

#[cfg(test)]
mod force_key_tests {
    use super::*;
    use openember_graph::presets;

    fn wind_document() -> openember_graph::Document {
        presets::graph_preset("wind_bent_flame").expect("the wind preset")
    }

    fn strength_at(document: &mut openember_graph::Document, frame: u32) -> f32 {
        apply_force_keys(&document.timeline, frame, &mut document.graph);
        let compiled = document.compile().expect("compile");
        compiled
            .forces
            .first()
            .map(|force| force.strength)
            .unwrap_or(0.0)
    }

    #[test]
    fn a_keyed_force_strength_changes_the_frame() {
        let mut document = wind_document();
        document.timeline.set_key("force.strength", 0, 0.0);
        document.timeline.set_key("force.strength", 20, 6.0);
        let first = strength_at(&mut document, 0);
        let later = strength_at(&mut document, 20);
        assert!((first - 0.0).abs() < 1e-6, "frame 0 strength {first}");
        assert!((later - 6.0).abs() < 1e-6, "frame 20 strength {later}");
        assert!((later - first).abs() > 1.0);
    }

    #[test]
    fn a_force_kind_without_keys_keeps_its_own_value() {
        let mut document = wind_document();
        let before = strength_at(&mut document, 5);
        assert!(before > 0.0, "the preset carries its own strength");
        assert!(!apply_force_keys(
            &document.timeline,
            5,
            &mut document.graph
        ));
    }
}

#[cfg(test)]
mod particle_key_tests {
    use super::*;
    use openember_graph::params::{
        ParticleBlend, ParticleBounds, ParticleEmissionStyle, ParticleSpawnShape, ParticleSpeedType,
    };
    use openember_graph::presets;

    fn particle_id(document: &openember_graph::Document) -> NodeId {
        document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match node.kind {
                NodeKind::ParticleEmitter(_) => Some(node.id),
                _ => None,
            })
            .expect("a particle emitter")
    }

    #[test]
    fn a_keyed_particle_row_reaches_the_node_and_the_compiled_emitter() {
        let mut document = presets::sparks_document();
        let id = particle_id(&document);
        document.timeline.set_key("particle.rate", 0, 10.0);
        document.timeline.set_key("particle.rate", 20, 400.0);
        document.timeline.set_key("particle.opacity", 20, 0.25);
        document
            .timeline
            .set_key("particle.cone_spreading", 20, 42.0);
        document.timeline.set_key("particle.burst_size", 20, 55.0);
        document.timeline.set_key("particle.blend", 20, 0.0);
        document.timeline.set_key("particle.spawn_shape", 20, 1.0);
        document
            .timeline
            .set_key("particle.emission_style", 20, 2.0);
        document.timeline.set_key("particle.speed_type", 20, 2.0);
        document.timeline.set_key("particle.bounds_mode", 20, 3.0);
        document.timeline.set_key("particle.ground_bound", 20, 2.0);
        document
            .timeline
            .set_key("particle.burst_emission", 20, 1.0);
        document
            .timeline
            .set_key("particle.freeze_threshold", 20, 1.25);
        document
            .timeline
            .set_key("particle.unfreeze_threshold", 20, 2.5);
        document
            .timeline
            .set_key("particle.shadow_strength", 20, 0.4);
        document.timeline.set_key("particle.lit", 20, 0.0);
        document.timeline.set_key("particle.shadows", 20, 0.0);
        assert!(apply_particle_keys(
            &document.timeline,
            0,
            &mut document.graph
        ));
        assert!(apply_particle_keys(
            &document.timeline,
            20,
            &mut document.graph
        ));
        let NodeKind::ParticleEmitter(params) = &document.graph.node(id).unwrap().kind else {
            panic!("not a particle emitter");
        };
        assert!((params.rate - 400.0).abs() < 1e-5);
        assert!((params.opacity - 0.25).abs() < 1e-5);
        assert!((params.cone_spreading - 42.0).abs() < 1e-5);
        assert_eq!(params.burst_size, 55);
        assert_eq!(params.blend, ParticleBlend::Translucent);
        assert_eq!(params.spawn_shape, ParticleSpawnShape::Box);
        assert_eq!(params.emission_style, ParticleEmissionStyle::Clumped);
        assert_eq!(params.speed_type, ParticleSpeedType::Cone);
        assert_eq!(params.bounds_mode, ParticleBounds::Bounce);
        assert_eq!(params.ground_bound, ParticleBounds::Stop);
        assert!(params.burst_emission);
        assert_eq!(params.freeze_threshold, 1.25);
        assert_eq!(params.unfreeze_threshold, 2.5);
        assert_eq!(params.shadow_strength, 0.4);
        assert!(!params.lit);
        assert!(!params.shadows);
        let compiled = document.compile().expect("compile");
        let mut emitters = compiled.emitters;
        apply_emitter_keys(
            &document.timeline,
            20,
            &document.graph,
            &mut emitters,
            &States::new(),
        );
        let particles = emitters[0].particles.as_ref().expect("particles");
        assert!((particles.rate - 400.0).abs() < 1e-5);
        assert!((particles.opacity - 0.25).abs() < 1e-5);
        assert_eq!(particles.burst_size, 55);
    }

    #[test]
    fn a_particle_key_change_rebuilds_the_sprite_look() {
        let mut document = presets::sparks_document();
        let id = particle_id(&document);
        let before = document
            .graph
            .node(id)
            .map(|node| format!("{:?}", node.kind))
            .unwrap_or_default();
        document.timeline.set_key("particle.roundness", 5, 0.2);
        document.timeline.set_key("particle.sharpness", 5, 0.9);
        apply_particle_keys(&document.timeline, 5, &mut document.graph);
        let NodeKind::ParticleEmitter(params) = &document.graph.node(id).unwrap().kind else {
            panic!("not a particle emitter");
        };
        assert!((params.roundness - 0.2).abs() < 1e-5);
        assert!((params.sharpness - 0.9).abs() < 1e-5);
        assert_ne!(
            before,
            format!("{:?}", document.graph.node(id).unwrap().kind)
        );
    }
}

#[cfg(test)]
mod camera_key_tests {
    use super::*;

    #[test]
    fn camera_keys_write_the_sampled_value_at_every_key_time() {
        let mut timeline = Timeline::default();
        timeline.set_vector("camera.position", 0, [0.0, 0.4, 3.0]);
        timeline.set_vector("camera.position", 24, [-2.0, 0.4, 1.0]);
        timeline.set_vector("camera.target", 0, [0.0, 0.0, 0.0]);
        timeline.set_key("camera.fov", 0, 42.0);
        timeline.set_key("camera.fov", 24, 60.0);
        for frame in [0u32, 24] {
            let mut look = LookSettings::default();
            assert!(apply_camera_keys(&timeline, frame, &mut look));
            let sample = openember_graph::camera_keys::sample(&timeline, frame as f32);
            for axis in 0..3 {
                assert_eq!(Some(look.camera_look_position[axis]), sample.position[axis]);
                assert_eq!(Some(look.camera_look_at[axis]), sample.target[axis]);
            }
            assert_eq!(Some(look.camera_look_fov), sample.fov);
            assert_eq!(look.camera_look_on, 1);
        }
        // Half way the smooth camera sample sits between the two keys.
        let half = openember_graph::camera_keys::sample(&timeline, 12.0);
        assert_eq!(half.position, [Some(-1.0), Some(0.4), Some(2.0)]);
        assert_eq!(half.fov, Some(51.0));
    }

    #[test]
    fn the_timeline_reads_a_current_value_for_the_key_button() {
        let timeline = Timeline::default();
        let document = openember_graph::presets::plume_document();
        let sim = openember_core::SimParams::default();
        let render = RenderKnobs::default();
        let value = current_value("sim.buoyancy", &timeline, 0, &sim, &render, &document.graph);
        assert_eq!(value, Some(sim.buoyancy));
    }

    #[test]
    fn the_first_toggle_key_records_the_current_value() {
        let mut graph = Graph::default();
        let id = graph
            .add_node(NodeKind::ParticleEmitter(
                openember_graph::params::ParticleParams::default(),
            ))
            .expect("an emitter always fits");
        if let Some(node) = graph.node_mut(id)
            && let NodeKind::ParticleEmitter(params) = &mut node.kind
        {
            params.lit = true;
            params.shadows = false;
        }
        let timeline = Timeline::default();
        let sim = SimParams::default();
        let render = RenderKnobs::default();
        assert_eq!(
            current_value("particle.lit", &timeline, 0, &sim, &render, &graph),
            Some(1.0)
        );
        assert_eq!(
            current_value("particle.shadows", &timeline, 0, &sim, &render, &graph),
            Some(0.0)
        );
    }
}

#[cfg(test)]
mod burst_key_tests {
    use super::*;
    use openember_graph::{BurstParams, Graph, NodeKind, Timeline};

    #[test]
    fn keyed_burst_fuel_heat_and_weight_reach_the_compiled_burst() {
        use openember_graph::{Pin, PinKind, PinRef};
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(
                openember_graph::SimulationParams::default(),
            ))
            .expect("a simulation always fits");
        let burst = graph
            .add_node(NodeKind::Burst(BurstParams::default()))
            .expect("a burst always fits");
        graph
            .add_link(
                PinRef::new(burst, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .expect("the burst feeds the simulation");
        let compiled = openember_graph::compile(&graph).expect("compiles");
        let mut emitters = compiled.emitters.clone();
        assert!(
            (emitters[0].weight - 1.0).abs() < 1.0e-6,
            "the default burst is full weight"
        );
        let mut timeline = Timeline::default();
        timeline.set_key("burst.fuel", 0, 3.0);
        timeline.set_key("burst.heat", 0, 5.0);
        timeline.set_key("burst.weight", 0, 0.4);
        apply_emitter_keys(&timeline, 0, &graph, &mut emitters, &States::new());
        let source = &emitters[0];
        assert!((source.fuel - 3.0).abs() < 1.0e-6, "fuel {}", source.fuel);
        assert!(
            (source.temperature - 5.0).abs() < 1.0e-6,
            "heat {}",
            source.temperature
        );
        assert!(
            (source.weight - 0.4).abs() < 1.0e-6,
            "weight {}",
            source.weight
        );
        let burst = source.burst.as_ref().expect("the compiled burst");
        assert!(
            (burst.fuel - 3.0).abs() < 1.0e-6,
            "burst fuel {}",
            burst.fuel
        );
        assert!(
            (burst.heat - 5.0).abs() < 1.0e-6,
            "burst heat {}",
            burst.heat
        );
        // An unkeyed frame leaves the compiled values alone.
        let mut plain = compiled.emitters.clone();
        apply_emitter_keys(&Timeline::default(), 0, &graph, &mut plain, &States::new());
        assert!((plain[0].fuel - 1.0).abs() < 1.0e-6);
        assert!((plain[0].temperature - 2.0).abs() < 1.0e-6);
        assert!((plain[0].weight - 1.0).abs() < 1.0e-6);
        // The field table and the node path list agree.
        let mut params = BurstParams::default();
        *burst_field(&mut params, "burst.weight").expect("weight path") = 0.25;
        assert!((params.weight - 0.25).abs() < 1.0e-6);
        assert_eq!(
            paths_for(&NodeKind::Burst(params)),
            &["burst.fuel", "burst.heat", "burst.weight"]
        );
        assert_eq!(
            current_value(
                "burst.heat",
                &timeline,
                0,
                &SimParams::default(),
                &RenderKnobs::default(),
                &graph
            ),
            Some(5.0)
        );
    }
}
