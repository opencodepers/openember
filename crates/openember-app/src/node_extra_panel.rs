//! Inspector tabs for the Simulation and Render nodes.
//!
//! The Simulation grid list stays on its own Grids tab (drawn before the
//! inspector). The rows here cover the solver controls on Simulation/Output and
//! the Render node's Render, Output and Passes tabs.

use egui::{RichText, Ui};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// True for the node kinds this panel owns.
pub fn owns(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Simulation(_) | NodeKind::Render(_))
}

/// Draws one tab of a Simulation or Render node. True when something changed.
pub fn panel(
    ui: &mut Ui,
    graph: &mut Graph,
    id: NodeId,
    tab: usize,
    look: &mut openember_render::LookSettings,
) -> bool {
    // The turbulence library on the Shredding tab writes the whole graph, so
    // it draws before the node is borrowed.
    let library_changed = if tab == 10
        && graph
            .node(id)
            .is_some_and(|node| matches!(node.kind, NodeKind::Simulation(_)))
    {
        section(ui, "Shredding", "turbulence strength and seed");
        crate::force_panel::turbulence_library(ui, graph, id, "simulation")
    } else {
        false
    };
    let Some(node) = graph.node_mut(id) else {
        return library_changed;
    };
    match &mut node.kind {
        NodeKind::Simulation(params) => {
            let mut changed = library_changed;
            match tab {
                0 => {
                    // The Domains list and its per-domain rows draw in
                    // `domain_panel` before this inspector; the solver rows of
                    // the node stay on their own tabs.
                }
                1 => {
                    section(ui, "Simulation", "substeps and time step control");
                    changed |= bool_row(ui, "Adaptive substeps", &mut params.adaptive_substeps);
                    if params.adaptive_substeps {
                        changed |= num_row(ui, "CFL number", &mut params.cfl, 0.01, 0.01..=2.0);
                        let mut max_substeps = if params.max_substeps == 0 {
                            params.substeps
                        } else {
                            params.max_substeps
                        };
                        if int_row(ui, "Max substeps", &mut max_substeps, 1..=64) {
                            params.max_substeps = max_substeps;
                            changed = true;
                        }
                        changed |= int_row(ui, "Fixed substeps", &mut params.substeps, 1..=16);
                    } else {
                        changed |= int_row(ui, "Substeps", &mut params.substeps, 1..=16);
                    }
                }
                2 => {
                    section(ui, "Time Control", "timestep");
                    let mut timestep = 1.0 / params.frame_rate.max(1.0e-4);
                    if num_row(ui, "Timestep", &mut timestep, 0.0005, 0.001..=1.0) {
                        params.frame_rate = 1.0 / timestep.max(1.0e-4);
                        changed = true;
                    }
                }
                3 => {
                    changed |= solver_tab(ui, params);
                }
                4 => {
                    section(ui, "Combustion", "ignition and ambient temperature");
                    changed |= num_row(
                        ui,
                        "Combustion ignition temp",
                        &mut params.ignition_temperature,
                        0.01,
                        0.0..=10.0,
                    );
                    changed |= num_row(
                        ui,
                        "Ambient temperature",
                        &mut params.ambient_temperature,
                        0.01,
                        -4.0..=10.0,
                    );
                }
                5 => {
                    section(ui, "Dissipation", "smoke and temperature loss");
                    changed |= num_row(
                        ui,
                        "Smoke dissipation",
                        &mut params.smoke_dissipation,
                        0.005,
                        0.0..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "Temperature dissipation",
                        &mut params.temperature_dissipation,
                        0.005,
                        0.0..=4.0,
                    );
                }
                6 => {
                    section(ui, "Diffusion", "velocity damping");
                    changed |= num_row(
                        ui,
                        "Velocity Diffusion Speed",
                        &mut params.velocity_damping,
                        0.005,
                        0.0..=4.0,
                    );
                }
                7 => {
                    section(ui, "Vorticity", "small and large vortices");
                    changed |= num_row(
                        ui,
                        "Vorticity intensity",
                        &mut params.vorticity_confinement,
                        0.01,
                        0.0..=10.0,
                    );
                    changed |= num_row(
                        ui,
                        "Large vorticity intensity",
                        &mut params.confinement,
                        0.01,
                        0.0..=10.0,
                    );
                }
                8 => {
                    section(ui, "Force", "gravity and buoyancy");
                    changed |= xyz_row(ui, "Gravity", &mut params.gravity);
                    changed |= num_row(ui, "Buoyancy", &mut params.buoyancy, 0.01, -10.0..=10.0);
                }
                9 => {
                    section(ui, "Wind", "constant wind");
                    changed |= xyz_row(ui, "Wind direction", &mut params.wind);
                }
                10 => {
                    // The Shredding header and the turbulence library dropdown
                    // already drew above the node borrow.
                    changed |= num_row(ui, "Turbulence", &mut params.turbulence, 0.01, 0.0..=50.0);
                    changed |= num_row(
                        ui,
                        "Turbulence frequency (1/cell)",
                        &mut params.turbulence_frequency,
                        0.01,
                        0.01..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "Turbulence time scale",
                        &mut params.turbulence_time_scale,
                        0.01,
                        0.0..=100.0,
                    );
                    changed |= int_row(
                        ui,
                        "Turbulence octaves",
                        &mut params.turbulence_octaves,
                        1..=4,
                    );
                    changed |= int_row(
                        ui,
                        "Turbulence seed",
                        &mut params.turbulence_seed,
                        0..=100_000,
                    );
                }
                11 => {
                    section(ui, "Mask", "burner holes and spacing");
                    changed |= int_row(ui, "Burner holes", &mut params.burner_holes, 0..=64);
                    changed |= num_row(
                        ui,
                        "Burner spacing",
                        &mut params.burner_spacing,
                        0.01,
                        0.0..=2.0,
                    );
                }
                _ => {}
            }
            changed
        }
        NodeKind::Render(params) => {
            let mut changed = false;
            match tab {
                0 => {
                    section(
                        ui,
                        "Render Settings",
                        "resolution, samples and the render quality tier",
                    );
                    changed |= int_row(ui, "Resolution", &mut params.render_resolution, 16..=1024);
                    changed |= int_row(ui, "Samples", &mut params.render_samples, 1..=1024);
                    changed |= choice_row(
                        ui,
                        "Render quality",
                        &mut params.render_quality,
                        &["draft", "balanced", "high"],
                    );
                    section(
                        ui,
                        "Lighting",
                        "key light direction and colour, ambient, shadows and self-shadowing",
                    );
                    changed |= num_row(
                        ui,
                        "Key azimuth",
                        &mut params.light_azimuth,
                        0.5,
                        -180.0..=180.0,
                    );
                    changed |= num_row(
                        ui,
                        "Key elevation",
                        &mut params.light_elevation,
                        0.5,
                        -90.0..=90.0,
                    );
                    if xyz_row(ui, "Key direction", &mut params.key_direction) {
                        changed = true;
                    }
                    changed |= num_row(
                        ui,
                        "Key temperature",
                        &mut params.key_temperature,
                        10.0,
                        1000.0..=40_000.0,
                    );
                    let mut key_colour = if params.key_color.iter().any(|v| *v != 0.0) {
                        params.key_color
                    } else {
                        [1.0, 0.6949, 0.431]
                    };
                    if color_row(ui, "Key colour", &mut key_colour) {
                        params.key_color = key_colour;
                        changed = true;
                    }
                    changed |= num_row(
                        ui,
                        "Ambient light",
                        &mut params.ambient_light,
                        0.005,
                        0.0..=4.0,
                    );
                    let mut ambient_colour = if params.ambient_color.iter().any(|v| *v != 0.0) {
                        params.ambient_color
                    } else {
                        [0.8675, 0.9011, 1.0]
                    };
                    if color_row(ui, "Ambient colour", &mut ambient_colour) {
                        params.ambient_color = ambient_colour;
                        changed = true;
                    }
                    changed |= bool_row(ui, "Shadows", &mut params.shadows);
                    changed |= num_row(
                        ui,
                        "Shadow strength",
                        &mut params.shadow_strength,
                        0.01,
                        0.0..=2.0,
                    );
                    changed |= num_row(
                        ui,
                        "Shadow softness",
                        &mut params.shadow_softness,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= bool_row(ui, "Self shadow", &mut params.self_shadow);
                    changed |= num_row(
                        ui,
                        "Self-shadow strength",
                        &mut params.self_shadow_strength,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Self-shadow distance",
                        &mut params.self_shadow_distance,
                        0.01,
                        0.05..=4.0,
                    );
                    section(
                        ui,
                        "Scattering",
                        "single-scatter albedo, anisotropy and the multiple-scatter fill",
                    );
                    changed |= bool_row(ui, "Scattering", &mut params.scattering);
                    changed |= num_row(
                        ui,
                        "Scatter amount",
                        &mut params.scatter_amount,
                        0.01,
                        0.0..=4.0,
                    );
                    let mut albedo = params.scatter_albedo;
                    if color_row(ui, "Scatter albedo", &mut albedo) {
                        params.scatter_albedo = albedo;
                        changed = true;
                    }
                    let mut scatter_tint = params.scatter_color;
                    if color_row(ui, "Scatter tint", &mut scatter_tint) {
                        params.scatter_color = scatter_tint;
                        changed = true;
                    }
                    changed |= num_row(
                        ui,
                        "Scatter anisotropy",
                        &mut params.scatter_anisotropy,
                        0.005,
                        -0.99..=0.99,
                    );
                    changed |= num_row(
                        ui,
                        "Multiple scattering",
                        &mut params.multiple_scattering,
                        0.01,
                        0.0..=1.0,
                    );
                    section(ui, "Colour mapping", "exposure, gamma and the tone map");
                    changed |= num_row(
                        ui,
                        "Exposure adjustment",
                        &mut params.exposure,
                        0.01,
                        -8.0..=8.0,
                    );
                    changed |= num_row(ui, "Gamma", &mut params.gamma, 0.01, 0.6..=4.0);
                    changed |= choice_row(
                        ui,
                        "Tone map",
                        &mut params.tonemap,
                        &["linear", "aces", "reinhard", "filmic"],
                    );
                    section(
                        ui,
                        "Emission intensity ramps",
                        "colour and value stops over temperature and over density",
                    );
                    changed |= bool_row(ui, "Emission ramp", &mut params.emission_ramp_on);
                    ui.add_enabled_ui(params.emission_ramp_on, |ui| {
                        changed |= crate::ramp_editor::gradient(
                            ui,
                            "node_emission_ramp",
                            &mut params.emission_ramp,
                        );
                        ui.label(
                            RichText::new("Temperature ramp (colour and value)")
                                .size(theme::FONT_SMALL)
                                .color(theme::muted()),
                        );
                        let fallback: Vec<[f32; 5]> = params
                            .emission_ramp
                            .iter()
                            .map(|stop| [stop[0], stop[1], stop[2], stop[3], 1.0])
                            .collect();
                        changed |= crate::ramp_editor::value_gradient(
                            ui,
                            "node_emission_temperature_ramp",
                            &mut params.emission_temperature_ramp,
                            &fallback,
                        );
                        ui.label(
                            RichText::new("Density ramp (colour and value)")
                                .size(theme::FONT_SMALL)
                                .color(theme::muted()),
                        );
                        let density_fallback = [
                            [1.0, 1.0, 1.0, 0.0, 0.2],
                            [1.0, 1.0, 1.0, 0.35, 0.55],
                            [1.0, 1.0, 1.0, 0.70, 0.85],
                            [1.0, 1.0, 1.0, 1.0, 1.0],
                        ];
                        changed |= crate::ramp_editor::value_gradient(
                            ui,
                            "node_emission_density_ramp",
                            &mut params.emission_density_ramp,
                            &density_fallback,
                        );
                    });
                    section(ui, "Render Passes", "the output pass and its layers");
                    changed |= pass_row(ui, &mut params.pass);
                    changed |= num_row(
                        ui,
                        "Iso threshold",
                        &mut params.iso_threshold,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= bool_row(ui, "Export all passes", &mut params.export_all_passes);
                    changed |= bool_row(ui, "Shadows", &mut params.shadows);
                    changed |= num_row(
                        ui,
                        "Shadowing intensity",
                        &mut params.shadow_strength,
                        0.01,
                        0.0..=2.0,
                    );
                    changed |= bool_row(ui, "Self shadow", &mut params.self_shadow);
                    changed |= num_row(
                        ui,
                        "Self shadow strength",
                        &mut params.self_shadow_strength,
                        0.01,
                        0.0..=2.0,
                    );
                    changed |= bool_row(ui, "Scattering", &mut params.scattering);
                    changed |= num_row(
                        ui,
                        "Scatter amount",
                        &mut params.scatter_amount,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= int_row(ui, "Shadow steps", &mut params.shadow_steps, 0..=256);
                    changed |= num_row(
                        ui,
                        "Smoke range min",
                        &mut params.smoke_range_min,
                        0.01,
                        0.0..=10.0,
                    );
                    changed |= num_row(
                        ui,
                        "Smoke range max",
                        &mut params.smoke_range_max,
                        0.01,
                        0.0..=10.0,
                    );
                    changed |= num_row(
                        ui,
                        "Flames range min",
                        &mut params.flames_range_min,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Flames range max",
                        &mut params.flames_range_max,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Temperature range min",
                        &mut params.temperature_range_min,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Temperature range max",
                        &mut params.temperature_range_max,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= bool_u32_row(ui, "Render volume", &mut params.render_volume);
                    changed |= bool_u32_row(ui, "Render particles", &mut params.render_particles);
                    changed |= bool_u32_row(
                        ui,
                        "Particles Occlude Volume",
                        &mut params.particles_occlude_volume,
                    );
                    changed |= bool_u32_row(
                        ui,
                        "Volume Occlude Particles",
                        &mut params.volume_occlude_particles,
                    );
                    changed |= num_row(ui, "Motion blur", &mut params.motion_blur, 0.01, 0.0..=4.0);
                    changed |= num_row(
                        ui,
                        "MV outer blur radius",
                        &mut params.mv_outer_blur,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "MV inner blur radius",
                        &mut params.mv_inner_blur,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= bool_u32_row(ui, "Render fuel", &mut params.render_fuel);
                    changed |= num_row(
                        ui,
                        "Fuel density min limit",
                        &mut params.fuel_min_limit,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Fuel density scale",
                        &mut params.fuel_density_scale,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "Fuel range min",
                        &mut params.fuel_range_min,
                        0.01,
                        0.0..=1.0,
                    );
                    changed |= num_row(
                        ui,
                        "Fuel range max",
                        &mut params.fuel_range_max,
                        0.01,
                        0.0..=1.0,
                    );
                }
                1 => {
                    section(ui, "Export", "exposure, glow, grade and layers");
                    changed |= num_row(
                        ui,
                        "Exposure adjustment",
                        &mut params.exposure,
                        0.01,
                        -8.0..=8.0,
                    );
                    changed |= num_row(
                        ui,
                        "Bloom strength",
                        &mut params.bloom_strength,
                        0.005,
                        0.0..=2.0,
                    );
                    changed |= num_row(
                        ui,
                        "Bloom threshold",
                        &mut params.bloom_threshold,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "Bloom radius",
                        &mut params.bloom_radius,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(ui, "Vibrance", &mut params.vibrance, 0.01, -1.0..=1.0);
                    changed |= num_row(ui, "Brightness", &mut params.brightness, 0.01, 0.0..=4.0);
                    changed |= num_row(ui, "Saturation", &mut params.saturation, 0.01, 0.0..=2.0);
                    changed |= num_row(
                        ui,
                        "Vignette intensity",
                        &mut params.vignette_intensity,
                        0.01,
                        0.0..=2.0,
                    );
                    changed |= num_row(ui, "Dithering", &mut params.dithering, 0.01, 0.0..=1.0);
                    changed |= toggle_row(ui, "Render volume", &mut params.render_volume);
                    changed |= toggle_row(ui, "Render particles", &mut params.render_particles);
                }
                _ => {
                    section(ui, "Render Settings", "the volume look");
                    changed |= num_row(
                        ui,
                        "Exposure adjustment",
                        &mut params.exposure,
                        0.01,
                        -8.0..=8.0,
                    );
                    changed |= num_row(
                        ui,
                        "Ambient light",
                        &mut params.ambient_light,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(
                        ui,
                        "Emission strength",
                        &mut params.emission_strength,
                        0.01,
                        0.0..=8.0,
                    );
                    changed |= num_row(
                        ui,
                        "Blackbody ramp position",
                        &mut params.blackbody_ramp_position,
                        0.01,
                        0.0..=4.0,
                    );
                    changed |= num_row(ui, "Gamma adjustment", &mut params.gamma, 0.01, 0.6..=4.0);
                    changed |= choice_row(
                        ui,
                        "Colour ramp",
                        &mut params.ramp,
                        &["blackbody", "fire", "smoke", "ember"],
                    );
                    changed |= choice_row(
                        ui,
                        "Tone map",
                        &mut params.tonemap,
                        &["linear", "aces", "reinhard", "filmic"],
                    );
                    changed |= int_row(
                        ui,
                        "Self-shadow steps",
                        &mut params.self_shadow_steps,
                        0..=32,
                    );
                    changed |= num_row(ui, "Motion blur", &mut params.motion_blur, 0.01, 0.0..=4.0);
                    changed |= num_row(
                        ui,
                        "Shutter angle",
                        &mut params.motion_shutter,
                        1.0,
                        0.0..=360.0,
                    );
                    changed |= int_row(ui, "Motion samples", &mut params.motion_samples, 1..=16);
                    changed |= choice_row(
                        ui,
                        "Background",
                        &mut params.background,
                        &["flat", "gradient"],
                    );
                }
            }
            if changed {
                *look = crate::look_map::look_from(params);
            }
            changed
        }
        _ => false,
    }
}

/// The Solver tab: projection quality presets, pressure iteration count,
/// MacCormack advection and sub-grid turbulence strength, with Octicon badges
/// and the shared row chips.
pub(crate) fn solver_tab(ui: &mut Ui, params: &mut openember_graph::SimulationParams) -> bool {
    use openember_core::ProjectionPreset;
    let mut changed = false;
    section(
        ui,
        "Solver tuning",
        "projection quality, advection and sub-grid turbulence",
    );
    ui.horizontal_wrapped(|ui| {
        for (preset, icon, tip) in [
            (
                ProjectionPreset::Draft,
                "rocket",
                "Fast: 6 iterations, relaxation 1.0, 1 sweep per level",
            ),
            (
                ProjectionPreset::Normal,
                "sliders",
                "Balanced: 20 iterations, relaxation 1.0, 2 sweeps per level",
            ),
            (
                ProjectionPreset::High,
                "beaker",
                "Quality: 64 iterations, relaxation 0.9, 4 sweeps per level",
            ),
        ] {
            let selected = params.projection_preset() == Some(preset);
            let colour = if selected {
                theme::accent()
            } else {
                theme::text()
            };
            let response = openember_ui::icons::icon_text_button(
                ui,
                icon,
                14.0,
                preset.label(),
                theme::FONT_LABEL,
                colour,
                &format!("{} ({})", tip, preset.summary()),
            );
            if selected {
                openember_ui::icons::icon(ui, "check", 11.0, theme::accent());
            }
            if response.clicked() {
                params.set_projection_preset(preset);
                changed = true;
            }
        }
    });
    let summary = match params.projection_preset() {
        Some(preset) => format!("{} · {}", preset.label(), preset.summary()),
        None => format!(
            "Custom · {} iterations, relaxation {:.2}",
            params.pressure_iterations, params.projection_relax
        ),
    };
    ui.label(
        RichText::new(summary)
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    // Pressure iterations: a slider for the sweep and a number field for the
    // exact value. Both clamp to 1 through 128. A preset writes the starting
    // value; an edit here stays until a preset is pressed again.
    if openember_ui::details::row_visible(ui, "Pressure iterations") {
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "hash", 14.0, theme::muted());
            ui.label(
                RichText::new("Pressure iterations")
                    .size(theme::FONT_LABEL)
                    .color(theme::text()),
            );
            ui.add_space(theme::SPACE_8);
            let slider = ui.add(
                egui::Slider::new(&mut params.pressure_iterations, 1..=128)
                    .clamping(egui::SliderClamping::Always)
                    .show_value(false),
            );
            let number = ui.add(
                egui::DragValue::new(&mut params.pressure_iterations)
                    .speed(1.0)
                    .range(1..=128),
            );
            if slider.changed() || number.changed() {
                params.set_pressure_iterations(params.pressure_iterations);
                changed = true;
            }
            openember_ui::details::chip(ui, "Pressure iterations");
        });
    }
    changed |= icon_num_row(
        ui,
        "sliders",
        "Projection relaxation",
        &mut params.projection_relax,
        0.01,
        0.1..=1.0,
    );
    // v0.59.0 pressure paths: the fast single-level projection with a switch
    // to keep the recursive V-cycle, and its residual threshold.
    changed |= bool_row(ui, "Fast projection", &mut params.fast_projection);
    changed |= icon_num_row(
        ui,
        "zap",
        "Pressure tolerance",
        &mut params.pressure_tolerance,
        0.005,
        0.0..=1.0,
    );
    if openember_ui::details::row_visible(ui, "Advection scheme") {
        ui.horizontal(|ui| {
            openember_ui::icons::icon(ui, "workflow", 14.0, theme::muted());
            ui.label(
                RichText::new("Advection scheme")
                    .size(theme::FONT_LABEL)
                    .color(theme::text()),
            );
            ui.add_space(theme::SPACE_8);
            egui::ComboBox::from_id_salt("openember_node_advection")
                .selected_text(
                    RichText::new(params.advection_scheme().label()).size(theme::FONT_SMALL),
                )
                .width(130.0)
                .show_ui(ui, |ui| {
                    for scheme in openember_graph::DomainAdvection::ALL {
                        if ui
                            .selectable_label(params.advection_scheme() == scheme, scheme.label())
                            .on_hover_text(match scheme {
                                openember_graph::DomainAdvection::SemiLagrangian => {
                                    "first-order backtrace; the default"
                                }
                                openember_graph::DomainAdvection::MacCormack => {
                                    "second-order correction, limited to the local stencil"
                                }
                                openember_graph::DomainAdvection::Rk4 => {
                                    "four-stage Runge-Kutta, velocity and scalars, clamped step"
                                }
                            })
                            .clicked()
                            && params.advection_scheme() != scheme
                        {
                            params.set_advection_scheme(scheme);
                            changed = true;
                        }
                    }
                });
            openember_ui::details::chip(ui, "Advection scheme");
        });
    }
    changed |= icon_num_row(
        ui,
        "graph",
        "Sub-grid strength",
        &mut params.subgrid_strength,
        0.01,
        0.0..=2.0,
    );
    changed |= icon_num_row(
        ui,
        "diamond",
        "Sub-grid scale",
        &mut params.subgrid_scale,
        0.01,
        0.1..=4.0,
    );
    changed |= icon_int_row(
        ui,
        "graph",
        "Sub-grid octaves",
        &mut params.subgrid_octaves,
        1..=4,
    );
    // 0.58.0 flame sheets: a thin reaction-sheet term in combust. Zero keeps
    // the old front term and the golden solver hashes.
    changed |= icon_num_row(
        ui,
        "sliders",
        "Reaction sheet",
        &mut params.reaction_sheet,
        0.1,
        0.0..=32.0,
    );
    changed |= icon_num_row(
        ui,
        "diamond",
        "Sheet thickness (T)",
        &mut params.sheet_thickness,
        0.01,
        0.02..=2.0,
    );
    changed |= icon_num_row(
        ui,
        "sync",
        "Curl strength (1/s)",
        &mut params.flame_curl,
        0.1,
        0.0..=8.0,
    );
    changed |= icon_num_row(
        ui,
        "zap",
        "Tear threshold (1/s)",
        &mut params.flame_tear,
        0.5,
        0.0..=50.0,
    );
    ui.label(
        RichText::new("Curl and tear shape the flame without quenching it and run on the GPU solver and on the CPU reference solver; zero keeps the old path. Without a usable GPU adapter the headless CPU solver and the browser CPU reference solver apply the same terms.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    ui.label(
        RichText::new("Semi-Lagrangian advection and zero sub-grid strength are the defaults; the golden solver hashes hold there.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn icon_num_row(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, icon, 14.0, theme::muted());
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::text()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(speed).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

fn icon_int_row(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        openember_ui::icons::icon(ui, icon, 14.0, theme::muted());
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::text()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(1.0).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

fn num_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(speed).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

fn int_row(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(1.0).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

fn bool_u32_row(ui: &mut Ui, label: &str, value: &mut u32) -> bool {
    let mut on = *value > 0;
    let changed = bool_row(ui, label, &mut on);
    if changed {
        *value = u32::from(on);
    }
    changed
}

fn bool_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let changed = ui.checkbox(value, label).changed();
    openember_ui::details::chip(ui, label);
    changed
}

fn toggle_row(ui: &mut Ui, label: &str, value: &mut u32) -> bool {
    let mut on = *value != 0;
    if bool_row(ui, label, &mut on) {
        *value = u32::from(on);
        true
    } else {
        false
    }
}

fn xyz_row(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    let mut changed = false;
    for (axis, name) in ["X", "Y", "Z"].iter().enumerate() {
        changed |= num_row(
            ui,
            &format!("{label} {name}"),
            &mut value[axis],
            0.01,
            -20.0..=20.0,
        );
    }
    changed
}

fn color_row(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui.color_edit_button_rgb(value).changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}

fn choice_row(ui: &mut Ui, label: &str, value: &mut String, choices: &[&str]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for choice in choices {
            if ui.selectable_label(value == choice, *choice).clicked() {
                *value = (*choice).to_string();
                changed = true;
            }
        }
    });
    changed
}

fn pass_row(ui: &mut Ui, value: &mut String) -> bool {
    let mut changed = false;
    ui.label(
        RichText::new("Output pass")
            .size(theme::FONT_LABEL)
            .color(theme::muted()),
    );
    ui.horizontal_wrapped(|ui| {
        for choice in [
            "beauty",
            "density",
            "temperature",
            "velocity",
            "pressure",
            "matte",
            "depth",
            "isosurface",
            "shaded",
            "six-point",
            "fuel",
            "emission",
            "motion-vector",
            "normal",
            "shadow",
            "scattering",
        ] {
            if ui.selectable_label(value == choice, choice).clicked() {
                *value = choice.to_string();
                changed = true;
            }
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_tab_draws_adaptive_cfl_and_max_substeps() {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(openember_graph::SimulationParams {
                adaptive_substeps: true,
                cfl: 0.35,
                max_substeps: 6,
                substeps: 2,
                ..openember_graph::SimulationParams::default()
            }))
            .expect("sim");
        let mut look = openember_render::LookSettings::default();
        let context = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(420.0, 900.0),
                )),
                ..egui::RawInput::default()
            };
            let mut result = context.run_ui(input, |ui| {
                assert!(!panel(ui, &mut graph, sim, 1, &mut look));
            });
            result.textures_delta.clear();
        }
        let NodeKind::Simulation(params) = &graph.node(sim).expect("node").kind else {
            panic!("simulation kind");
        };
        assert!(params.adaptive_substeps);
        assert!((params.cfl - 0.35).abs() < 1e-6);
        assert_eq!(params.max_substeps, 6);
    }
}
