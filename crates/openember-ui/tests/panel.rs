use egui::{RawInput, Rect, pos2, vec2};
use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_ui::{UiState, show};

const FIELDS: [&str; 39] = [
    "dt",
    "substeps",
    "buoyancy",
    "vorticity",
    "cooling",
    "ambient_temperature",
    "density_dissipation",
    "gravity",
    "wind",
    "ignition_temperature",
    "turbulence",
    "velocity_damping",
    "pressure_iterations",
    "mac_cormack",
    "turbulence_seed",
    "burner_holes",
    "burner_spacing",
    "confinement",
    "projection_relax",
    "subgrid_strength",
    "subgrid_scale",
    // Render settings, the EmberGen parity rows.
    "tone_map",
    "gamma",
    "shadows",
    "shadow_strength",
    "light_azimuth",
    "light_elevation",
    "self_shadow",
    "self_shadow_strength",
    "smoke_absorption",
    "scattering",
    "scatter_amount",
    "shadow_steps",
    "emission_ramp",
    "emission_source",
    "stop_1",
    "stop_2",
    "stop_3",
    "stop_4",
];

#[test]
fn panel_builds_a_widget_for_every_sim_param() {
    let context = egui::Context::default();
    let mut state = UiState::default();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0))),
        ..RawInput::default()
    };
    let mut output = None;
    let mut result = context.run_ui(input, |ui| {
        output = Some(show(
            ui,
            &mut state,
            "headless test adapter",
            &openember_ui::KeyTips::default(),
        ));
    });
    result.textures_delta.clear();

    // The Shading rows live on eight tabs, so walk every tab and collect the
    // controls each one builds.
    let mut touched: Vec<&'static str> = state.touched().to_vec();
    for tab in openember_ui::ShadingTab::ALL {
        state.shading_tab = tab;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0))),
            ..RawInput::default()
        };
        let mut result = context.run_ui(input, |ui| {
            show(
                ui,
                &mut state,
                "headless test adapter",
                &openember_ui::KeyTips::default(),
            );
        });
        result.textures_delta.clear();
        touched.extend_from_slice(state.touched());
    }
    let missing: Vec<&str> = FIELDS
        .iter()
        .copied()
        .filter(|id| !touched.contains(id))
        .collect();
    assert!(missing.is_empty(), "no widget was built for {missing:?}");
    assert_eq!(
        openember_ui::ALPHA_BLEND_MODES,
        ["Opaque", "Alpha", "Straight Alpha"],
        "the alpha blending mode has three named entries"
    );
    assert_eq!(
        openember_ui::ShadingTab::ALL.map(openember_ui::ShadingTab::label),
        [
            "Lighting",
            "Scattering",
            "AO (adv)",
            "Emissive Masking",
            "Flames",
            "Smoke",
            "Fuel",
            "Rendering"
        ],
        "the Shading tabs are in EmberGen's order"
    );
    assert!(
        state.touched().contains(&"resolution"),
        "the grid control was not built"
    );

    let output = output.expect("the panel did not run");
    assert!(
        output.viewport.width() > 0.0 && output.viewport.height() > 0.0,
        "the viewport is empty: {:?}",
        output.viewport
    );
    assert!(
        output.viewport.min.x >= openember_ui::PANEL_WIDTH - 1.0 && output.viewport.max.x <= 1281.0,
        "the viewport overlaps the panel at 1280x720: {:?}",
        output.viewport
    );
}

#[test]
fn a_top_menu_bar_keeps_the_viewport_below_it() {
    let context = egui::Context::default();
    let mut state = UiState::default();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0))),
        ..RawInput::default()
    };
    let mut output = None;
    let mut result = context.run_ui(input, |ui| {
        egui::Panel::top("menu").show(ui, |ui| {
            ui.label("File");
        });
        output = Some(show(
            ui,
            &mut state,
            "headless test adapter",
            &openember_ui::KeyTips::default(),
        ));
    });
    result.textures_delta.clear();
    let output = output.expect("the panel did not run");
    assert!(
        output.viewport.min.y > 10.0,
        "the viewport starts under the menu: {:?}",
        output.viewport
    );
    assert!(
        output.viewport.height() < 720.0 - 10.0,
        "the menu takes vertical space: {:?}",
        output.viewport
    );
}

fn hot_blob(grid: Grid) -> Volume {
    let [nx, ny, nz] = grid.size;
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    let radius = (0.24 / grid.cell_size).max(2.0);
    let center = [
        (nx.saturating_sub(1)) as f32 * 0.5,
        (ny.saturating_sub(1)) as f32 * 0.5,
        (nz.saturating_sub(1)) as f32 * 0.5,
    ];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let dx = x as f32 - center[0];
                let dy = y as f32 - center[1];
                let dz = z as f32 - center[2];
                if dx * dx + dy * dy + dz * dz > radius * radius {
                    continue;
                }
                let i = (x + nx * (y + ny * z)) as usize;
                volume.density[i] = 1.0;
                volume.temperature[i] = 2.0;
            }
        }
    }
    volume
}

#[test]
fn buoyancy_change_alters_density_within_one_step() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.0675,
    };
    let base = hot_blob(grid);
    let mut unchanged_solver = CpuSolver::new(grid).expect("solver");
    let mut changed_solver = CpuSolver::new(grid).expect("solver");
    let mut unchanged = base.clone();
    let mut changed = base;

    let params = SimParams {
        dt: 1.0 / 60.0,
        substeps: 1,
        buoyancy: 1.0,
        vorticity: 0.0,
        cooling: 0.0,
        ambient_temperature: 0.0,
        density_dissipation: 0.0,
        gravity: [0.0, 0.0, 0.0],
        wind: [0.0, 0.0, 0.0],
        ignition_temperature: 1.0,
        turbulence: 0.0,
        velocity_damping: 0.0,
        pressure_iterations: 10,
        mac_cormack: false,
        rk4: false,
        turbulence_seed: 1,
        adaptive_substeps: false,
        burner_holes: 1,
        burner_spacing: 0.22,
        confinement: 0.0,
        projection_relax: 1.0,
        subgrid_strength: 0.0,
        subgrid_scale: 4.0,
        subgrid_octaves: 1,
        cfl: 0.5,
        max_substeps: 8,
        turbulence_frequency: 0.25,
        turbulence_octaves: 2,
        turbulence_time_scale: 1.0,
        reaction_sheet: 0.0,
        flame_curl: 0.0,
        flame_tear: 0.0,
        sheet_thickness: 0.25,
        fast_projection: false,
        pressure_tolerance: 0.05,
    };
    for _ in 0..10 {
        unchanged_solver
            .step(&mut unchanged, &params)
            .expect("step");
        changed_solver.step(&mut changed, &params).expect("step");
    }

    // Forces are applied after advection, so one step changes the velocity and
    // the second substep moves the density. Two substeps make the density
    // response visible inside one `Solver::step` call.
    let mut final_params = params;
    final_params.substeps = 2;
    let mut hot = final_params;
    hot.buoyancy = 8.0;
    unchanged_solver
        .step(&mut unchanged, &final_params)
        .expect("step");
    changed_solver.step(&mut changed, &hot).expect("step");

    let difference = unchanged
        .density
        .iter()
        .zip(&changed.density)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    println!("max density difference after one step, buoyancy 1 vs 8: {difference:e}");
    assert!(
        difference > 1.0e-5,
        "buoyancy did not change the density field within one step: {difference:e}"
    );
}

#[test]
fn menu_presets_match_the_shipped_scene_files() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for preset in openember_ui::ScenePreset::ALL {
        let path = root.join("presets").join(format!("{}.json", preset.name()));
        let scene = openember_io::load_scene(&path).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(scene.preset, preset.name(), "{}", preset.name());
        assert_eq!(scene.sim.to_params(), preset.params(), "{}", preset.name());
        let render = preset.render();
        assert_eq!(scene.render.exposure, render.exposure, "{}", preset.name());
        assert_eq!(
            scene.render.smoke_sigma,
            render.smoke_sigma,
            "{}",
            preset.name()
        );
        assert_eq!(scene.render.emission, render.emission, "{}", preset.name());
        assert_eq!(
            scene.render.fire_threshold,
            render.fire_threshold,
            "{}",
            preset.name()
        );
    }
}

/// Every new render row starts at the value 0.11.0 drew with, so a project
/// made before these rows existed renders as it did.
#[test]
fn the_render_rows_start_at_the_old_look() {
    let extras = openember_ui::RenderExtras::default();
    assert!(extras.shadows, "shadows are on, as the light march was");
    assert_eq!(extras.shadow_strength, 1.0);
    assert_eq!(extras.light_azimuth, -52.0);
    assert_eq!(extras.light_elevation, 55.0);
    assert!(extras.self_shadow);
    assert_eq!(extras.self_shadow_strength, 1.0);
    assert_eq!(extras.smoke_absorption, 0.0, "no extra absorption");
    assert!(extras.scattering);
    assert_eq!(extras.scatter_amount, 1.0);
    assert_eq!(extras.shadow_steps, 0, "auto");
    assert!(!extras.emission_ramp_on, "the blackbody path stays");
    assert_eq!(extras.emission_source, 0, "temperature");
    assert_eq!(extras.tonemap, 0, "aces");
    assert_eq!(extras.gamma, 2.2);
    assert_eq!(extras.emission_ramp, openember_render::emission_stops());
    assert_eq!(extras.emission_ramp.len(), 4, "four stops");
}

/// The default rows leave the look's shading maths on the old numbers.
#[test]
fn the_default_rows_keep_the_old_shading_numbers() {
    let mut look = openember_render::LookSettings::fire();
    let before = look;
    openember_ui::RenderExtras::default().apply(&mut look);
    assert_eq!(look.shadows_on, 1);
    assert_eq!(look.shadow_strength, 1.0);
    assert_eq!(look.self_shadow, 1);
    assert_eq!(look.self_shadow_strength, 1.0);
    assert_eq!(look.smoke_absorption, 0.0);
    assert_eq!(look.scatter_on, 1);
    assert_eq!(look.scatter_amount, 1.0);
    assert_eq!(look.light_steps, 0);
    assert_eq!(look.emission_ramp_on, 0);
    // The light direction stays exactly the key the look ships with.
    assert_eq!(look.key_direction, before.key_direction);
    // One means no shadow at all is taken away. The blend is written so a
    // strength of one leaves the term alone, which keeps the old pixels.
    let term = look.shadow_term(0.4, 1.0);
    assert!(
        (term - 0.4).abs() < 1.0e-7,
        "the default shadow term moved: {term}"
    );
    assert_eq!(look.scatter_term(0.7), 0.7_f32);
    assert_eq!(look.emission_colour(900.0, 0.5), [0.0; 3]);
}
