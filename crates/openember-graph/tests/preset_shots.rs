use openember_graph::NodeKind;
use openember_graph::presets::{CATALOGUE, graph_preset};

const SHOWCASE: [&str; 12] = [
    "look_fire",
    "campfire_ring",
    "explosion_box",
    "dusk_plume",
    "candle",
    "fire_tornado",
    "jet_engine",
    "muzzle_flash",
    "steam_vent",
    "chimney_smoke",
    "ghost_wisp",
    "thin_haze",
];

#[test]
fn every_preset_has_a_saved_showcase_camera_and_spec_look() {
    for name in SHOWCASE {
        assert!(
            graph_preset(name).is_some(),
            "showcase preset {name} is missing"
        );
    }
    for meta in CATALOGUE {
        let document =
            graph_preset(meta.name).unwrap_or_else(|| panic!("{} is missing", meta.name));
        let render = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Render(params) => Some(params),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{} has no Render node", meta.name));
        assert!(render.camera_on, "{}: saved camera is off", meta.name);
        assert!(
            render.camera_radius >= 1.5 && render.camera_radius <= 8.0,
            "{}: camera radius {}",
            meta.name,
            render.camera_radius
        );
        assert!(
            render
                .camera_target
                .iter()
                .any(|value| value.abs() > 1.0e-4),
            "{}: camera target is zero",
            meta.name
        );
        let focal = (36.0 * 9.0 / 16.0 * 0.5) / (render.camera_fov.to_radians() * 0.5).tan();
        assert!(
            (40.0..=50.0).contains(&focal),
            "{}: camera fov {} is {} mm, not 40-50 mm",
            meta.name,
            render.camera_fov,
            focal
        );
        assert!(
            render.camera_pitch > 3.0 && render.camera_pitch < 30.0,
            "{}: camera is not a low 3/4 view (pitch {})",
            meta.name,
            render.camera_pitch
        );
        assert!(
            render.camera_yaw.abs() > 10.0,
            "{}: camera is not a 3/4 view (yaw {})",
            meta.name,
            render.camera_yaw
        );
        assert!(render.stage_on, "{}: stage is off", meta.name);
        assert!(render.stage_ground, "{}: ground is off", meta.name);
        assert!(render.rim_on, "{}: rim is off", meta.name);
        assert!(
            (0.25..=0.45).contains(&render.rim_ratio),
            "{}: rim ratio {}",
            meta.name,
            render.rim_ratio
        );
        assert!(
            (2500.0..=3500.0).contains(&render.key_temperature),
            "{}: key temperature {}",
            meta.name,
            render.key_temperature
        );
        assert!(
            (6000.0..=9000.0).contains(&render.rim_temperature),
            "{}: rim temperature {}",
            meta.name,
            render.rim_temperature
        );
        assert_eq!(render.background, "gradient", "{}: flat sky", meta.name);
        // v0.58.0 raises the blue sky top so the dark smoke column reads
        // against it; keep the backdrop below a flat bright wall.
        assert!(
            render.background_top.iter().cloned().fold(0.0f32, f32::max) < 0.45,
            "{}: bright flat backdrop",
            meta.name
        );
        assert!(
            render.stage_ground_color[2] >= render.stage_ground_color[0],
            "{}: beige ground",
            meta.name
        );
        assert!(
            render.exposure >= 0.1 && render.exposure <= 6.0,
            "{}: exposure {} out of range",
            meta.name,
            render.exposure
        );
        assert!(
            (0.0..=0.4).contains(&render.bloom_strength),
            "{}: bloom {} out of range",
            meta.name,
            render.bloom_strength
        );
        assert!(
            (1.0..=1.5).contains(&render.bloom_threshold),
            "{}: bloom threshold {} out of range",
            meta.name,
            render.bloom_threshold
        );
    }
}
