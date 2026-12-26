//! v0.31.0 parity: mesh animation and masks, the three OpenEmber-only force
//! kinds, the remaining collider rows and the Simulation subset rows.

use openember_graph::params::{
    ChannelMask, ColliderKind, ColliderParams, ForceFalloff, ForceKind, ForceMode, ForceParams,
    ImportParams, MeshFlowParams, MeshImportParams, MeshPlayback, MeshShape, SimulationParams,
    VdbImportParams,
};
use openember_graph::{Document, Graph, NodeKind};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn flow(animation_frames: u32) -> MeshFlowParams {
    MeshFlowParams {
        animation_frames,
        frame_padding: 4,
        animation_fps: 24.0,
        ..MeshFlowParams::default()
    }
}

#[test]
fn mesh_import_frame_paths_follow_the_sequence() {
    let params = MeshImportParams {
        mesh: MeshShape::collide("assets/meshes/anim/pulse.obj", [0.0; 3], 1.0),
        flow: flow(4),
        ..MeshImportParams::default()
    };
    assert_eq!(
        params.mesh_at_frame(0).path,
        "assets/meshes/anim/pulse_0000.obj"
    );
    assert_eq!(
        params.mesh_at_frame(3).path,
        "assets/meshes/anim/pulse_0003.obj"
    );
    let mut token = params.clone();
    token.mesh.path = "assets/meshes/anim/frame_{frame}.obj".to_string();
    token.flow.first_frame = 10;
    assert_eq!(
        token.mesh_at_frame(2).path,
        "assets/meshes/anim/frame_0012.obj"
    );
}

#[test]
fn mesh_import_playback_modes_and_rate() {
    let mut flow = flow(4);
    assert_eq!(flow.frame_at(0.0), 0);
    assert_eq!(flow.frame_at(0.1), 2, "0.1 s at 24 fps is frame 2");
    assert_eq!(flow.frame_at(0.5), 0, "loop wraps after 4 frames");
    flow.playback_mode = MeshPlayback::Once;
    assert_eq!(flow.frame_at(0.5), 3, "once holds the last frame");
    flow.playback_mode = MeshPlayback::PingPong;
    assert_eq!(flow.frame_at(0.2), 2);
    assert_eq!(flow.frame_at(0.25), 0, "ping-pong comes back");
    flow.playback_rate = 2.0;
    flow.playback_offset = 0.05;
    assert_eq!(flow.frame_at(0.05), 0);
    assert_eq!(flow.frame_at(0.15), 2, "double rate halves the time");
    flow.playback_enabled = false;
    assert_eq!(flow.frame_at(1.0), 0, "paused playback holds frame 0");
}

#[test]
fn a_mesh_import_reads_every_animation_frame() {
    let params = MeshImportParams {
        mesh: MeshShape::collide("assets/meshes/anim/pulse.obj", [0.0; 3], 1.0),
        flow: flow(4),
        ..MeshImportParams::default()
    };
    let root = repo_root();
    let frames: Vec<_> = (0..4)
        .map(|index| {
            let path = root.join(params.mesh_at_frame(index).path);
            openember_mesh::load(&path).expect("frame loads")
        })
        .collect();
    assert_eq!(frames.len(), 4);
    let extents: Vec<f32> = frames
        .iter()
        .map(|triangles| {
            triangles
                .iter()
                .flat_map(|triangle| triangle.iter())
                .map(|point| point[0].abs())
                .fold(0.0f32, f32::max)
        })
        .collect();
    assert!(
        extents.iter().any(|size| (*size - extents[0]).abs() > 0.05),
        "frames differ in size: {extents:?}"
    );
}

#[test]
fn mesh_import_animation_compiles_the_current_frame_and_saves_its_rows() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let import = graph
        .add_node(NodeKind::MeshImport(MeshImportParams {
            mesh: MeshShape::collide("assets/meshes/anim/pulse.obj", [0.0; 3], 1.0),
            flow: MeshFlowParams {
                animation_frames: 4,
                frame_padding: 4,
                animation_fps: 24.0,
                preview_time: 2.0 / 24.0,
                playback_rate: 1.5,
                ..MeshFlowParams::default()
            },
            ..MeshImportParams::default()
        }))
        .expect("import");
    let document = Document::new("anim", graph);
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    let solid = compiled
        .colliders
        .iter()
        .find(|collider| collider.kind == ColliderKind::Mesh)
        .expect("the frame is a solid");
    assert_eq!(
        solid.mesh.as_deref(),
        Some("assets/meshes/anim/pulse_0003.obj")
    );
    let text = document.to_json().expect("json");
    for key in [
        "animation_frames",
        "playback_rate",
        "playback_mode",
        "preview_time",
        "show_in_viewport",
        "shaded",
        "wireframe",
        "mesh_color",
        "opacity",
        "mask",
    ] {
        assert!(text.contains(key), "{key} is saved");
    }
    let read = Document::parse_json(&text).expect("reads");
    let node = read.graph.node(import).expect("node");
    let NodeKind::MeshImport(params) = &node.kind else {
        panic!("kind");
    };
    assert_eq!(params.flow.preview_time, 2.0 / 24.0);
    assert_eq!(params.flow.playback_rate, 1.5);
    assert!(params.flow.runtime_time.is_none());
}

#[test]
fn mesh_import_mask_gates_emission_values() {
    let mut params = MeshImportParams {
        mesh: MeshShape::emit("assets/meshes/anim/pulse.obj", 40, [0.0; 3], 1.0),
        ..MeshImportParams::default()
    };
    params.mesh.density = 0.6;
    params.mesh.temperature = 2.0;
    params.flow.mask = ChannelMask {
        density: false,
        temperature: true,
        velocity: [true; 3],
    };
    let masked = params.masked_mesh();
    assert_eq!(masked.density, 0.0);
    assert_eq!(masked.temperature, 2.0);
    params.flow.mask.temperature = false;
    assert_eq!(params.masked_mesh().temperature, 0.0);
}

#[test]
fn import_node_shares_the_mesh_flow_rows() {
    let params = ImportParams {
        mesh: MeshShape::emit("assets/meshes/anim/pulse.obj", 80, [0.0; 3], 1.0),
        flow: flow(4),
        volume: VdbImportParams::default(),
        use_mesh: true,
        use_volume: false,
        ..ImportParams::default()
    };
    assert_eq!(
        params.mesh_at_frame(1).path,
        "assets/meshes/anim/pulse_0001.obj"
    );
    let document = Document::new("import", {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        graph.add_node(NodeKind::Import(params)).expect("import");
        graph
    });
    let compiled = document.compile_with_root(&repo_root()).expect("compiles");
    assert_eq!(compiled.colliders.len(), 0, "emit mode is not a solid");
}

#[test]
fn the_three_openember_forces_keep_their_full_parameter_sets() {
    let cases = [
        ForceParams {
            kind: ForceKind::Wind,
            mode: ForceMode::Both,
            strength: 3.5,
            direction: [0.0, 1.0, 0.0],
            rotation: [0.0, 0.0, 45.0],
            size: [2.0, 3.0, 4.0],
            falloff: 0.7,
            falloff_mode: ForceFalloff::Smooth,
            mask: ChannelMask::velocity_only(),
            ..ForceParams::default()
        },
        ForceParams {
            kind: ForceKind::Vortex,
            strength: 2.25,
            axis: [0.0, 0.0, 1.0],
            radius: 1.4,
            pull: -0.6,
            falloff_mode: ForceFalloff::InverseSquare,
            ..ForceParams::default()
        },
        ForceParams {
            kind: ForceKind::Drag,
            strength: 4.0,
            position: [0.1, 0.2, 0.3],
            size: [1.5, 1.5, 1.5],
            falloff: 0.9,
            mask: ChannelMask::velocity_only(),
            ..ForceParams::default()
        },
    ];
    for force in cases {
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        let id = graph.add_node(NodeKind::Force(force)).expect("force");
        graph
            .add_link(
                openember_graph::PinRef::new(
                    id,
                    openember_graph::Pin::output(openember_graph::PinKind::Force),
                ),
                openember_graph::PinRef::new(
                    sim,
                    openember_graph::Pin::input(openember_graph::PinKind::Force),
                ),
            )
            .expect("link");
        let document = Document::new("force", graph);
        let compiled = document.compile().expect("compiles");
        let got = &compiled.forces[0];
        assert_eq!(got.kind, force.kind);
        assert_eq!(got.strength, force.strength);
        assert_eq!(got.size, force.size);
        assert_eq!(got.falloff, force.falloff);
        assert_eq!(got.falloff_mode, force.falloff_mode);
        assert_eq!(got.mask, force.mask);
        assert_eq!(got.radius, force.radius);
        assert_eq!(got.pull.is_sign_negative(), force.pull < 0.0);
        let text = document.to_json().expect("json");
        let read = Document::parse_json(&text).expect("reads");
        let node = read.graph.node(id).expect("node");
        let NodeKind::Force(saved) = &node.kind else {
            panic!("kind");
        };
        assert_eq!(saved, &force, "{} round trip", force.kind.label());
    }
}

#[test]
fn collider_remaining_rows_survive_a_save() {
    let collider = ColliderParams {
        kind: ColliderKind::Box,
        size: [1.0, 2.0, 3.0],
        open: true,
        side: 4,
        one_way: true,
        normal: [1.0, 0.0, 0.0],
        thickness: 0.08,
        gravity: 0.4,
        preview: true,
        colour: [0.2, 0.6, 0.9],
        ..ColliderParams::default()
    };
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let id = graph
        .add_node(NodeKind::Collider(collider.clone()))
        .expect("collider");
    let sim = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .expect("sim")
        .id;
    graph
        .add_link(
            openember_graph::PinRef::new(
                id,
                openember_graph::Pin::output(openember_graph::PinKind::Collider),
            ),
            openember_graph::PinRef::new(
                sim,
                openember_graph::Pin::input(openember_graph::PinKind::Collider),
            ),
        )
        .expect("link");
    let document = Document::new("collider", graph);
    let compiled = document.compile().expect("compiles");
    assert_eq!(compiled.colliders.len(), 1);
    let got = &compiled.colliders[0];
    assert!(got.open && got.side == 4);
    assert!(got.one_way && got.normal == [1.0, 0.0, 0.0]);
    assert_eq!(got.thickness, 0.08);
    assert_eq!(got.gravity, 0.4);
    let text = document.to_json().expect("json");
    let read = Document::parse_json(&text).expect("reads");
    let node = read.graph.node(id).expect("node");
    let NodeKind::Collider(saved) = &node.kind else {
        panic!("kind");
    };
    assert_eq!(saved, &collider);
    let mesh = ColliderParams {
        kind: ColliderKind::Mesh,
        mesh: Some("assets/meshes/anim/pulse.obj".to_string()),
        mesh_scale: 2.0,
        inside: true,
        ..ColliderParams::default()
    };
    let read = Document::parse_json(
        &Document::new("mesh", {
            let mut graph = Graph::default();
            graph
                .add_node(NodeKind::Simulation(SimulationParams::default()))
                .expect("sim");
            graph
                .add_node(NodeKind::Collider(mesh.clone()))
                .expect("collider");
            graph
        })
        .to_json()
        .expect("json"),
    )
    .expect("reads");
    let saved = read.graph.nodes().iter().find_map(|node| match &node.kind {
        NodeKind::Collider(collider) => Some(collider.clone()),
        _ => None,
    });
    assert_eq!(saved.as_ref(), Some(&mesh));
}

#[test]
fn simulation_subset_rows_reach_the_solver_params() {
    let params = SimulationParams {
        turbulence_seed: 12345,
        adaptive_substeps: false,
        burner_holes: 7,
        burner_spacing: 0.31,
        ..SimulationParams::default()
    };
    let sim = params.to_sim_params();
    assert_eq!(sim.turbulence_seed, 12345);
    assert!(!sim.adaptive_substeps);
    assert_eq!(sim.burner_holes, 7);
    assert_eq!(sim.burner_spacing, 0.31);

    let mut graph = Graph::default();
    graph.add_node(NodeKind::Simulation(params)).expect("sim");
    let compiled = Document::new("sim", graph).compile().expect("compiles");
    assert_eq!(compiled.params.turbulence_seed, 12345);
    assert!(!compiled.params.adaptive_substeps);
    assert_eq!(compiled.params.burner_holes, 7);
    assert_eq!(compiled.params.burner_spacing, 0.31);
}
