//! v0.66.0 item 5: desktop fixtures shared with the browser import-playback
//! evaluator (`web/src/node-math.js` and `web/scripts/check-node-kinds.mjs`).
//! The browser evaluates saved playback parameters only; it does not read
//! local OBJ, VDB, camera or MIDI files.

use openember_graph::params::{MeshFlowParams, MeshPlayback, VdbImportParams};

fn mesh_flow(frames: u32) -> MeshFlowParams {
    MeshFlowParams {
        animation_frames: frames,
        frame_padding: 4,
        animation_fps: 24.0,
        ..MeshFlowParams::default()
    }
}

#[test]
fn mesh_playback_fixtures_match_the_web_check() {
    let flow = mesh_flow(4);
    assert_eq!(flow.frame_at(0.0), 0);
    assert_eq!(flow.frame_at(0.1), 2);
    assert_eq!(flow.frame_at(0.5), 0);
    let once = MeshFlowParams {
        playback_mode: MeshPlayback::Once,
        ..mesh_flow(4)
    };
    assert_eq!(once.frame_at(0.5), 3);
    let ping = MeshFlowParams {
        playback_mode: MeshPlayback::PingPong,
        ..mesh_flow(4)
    };
    assert_eq!(ping.frame_at(0.2), 2);
    assert_eq!(ping.frame_at(0.25), 0);
    let fast = MeshFlowParams {
        playback_mode: MeshPlayback::PingPong,
        playback_rate: 2.0,
        playback_offset: 0.05,
        ..mesh_flow(4)
    };
    assert_eq!(fast.frame_at(0.05), 0);
    assert_eq!(fast.frame_at(0.15), 2);
    let paused = MeshFlowParams {
        playback_enabled: false,
        ..mesh_flow(4)
    };
    assert_eq!(paused.frame_at(1.0), 0);

    let pulse = "assets/meshes/anim/pulse.obj";
    assert_eq!(
        flow.frame_path(pulse, 0),
        "assets/meshes/anim/pulse_0000.obj"
    );
    assert_eq!(
        flow.frame_path(pulse, 3),
        "assets/meshes/anim/pulse_0003.obj"
    );
    let mut token = mesh_flow(4);
    token.first_frame = 10;
    assert_eq!(
        token.frame_path("assets/meshes/anim/frame_{frame}.obj", 2),
        "assets/meshes/anim/frame_0012.obj"
    );
}

#[test]
fn vdb_playback_fixtures_match_the_web_check() {
    let vdb = VdbImportParams {
        path: "shots/fireball_0002.vdb".to_string(),
        sequence: true,
        first_frame: 2,
        last_frame: 4,
        frame_padding: 4,
        ..VdbImportParams::default()
    };
    assert_eq!(vdb.sequence_count(), 3);
    assert_eq!(vdb.frame_path(2), "shots/fireball_0002.vdb");
    assert_eq!(vdb.frame_path(4), "shots/fireball_0004.vdb");
    assert_eq!(vdb.path_at(3), (3, "shots/fireball_0003.vdb".to_string()));
    assert_eq!(vdb.frame_at(0), 2);
    for frame in 2..=4 {
        assert_eq!(vdb.frame_at(frame), frame);
    }
    assert_eq!(vdb.frame_at(5), 2);
    assert_eq!(vdb.frame_at(7), 4);

    let mut once = vdb.clone();
    once.playback = MeshPlayback::Once;
    assert_eq!(once.frame_at(1), 2);
    assert_eq!(once.frame_at(9), 4);
    once.first_frame = 0;
    once.last_frame = 2;
    assert_eq!([0, 1, 2, 9].map(|frame| once.frame_at(frame)), [0, 1, 2, 2]);

    let mut ping = vdb.clone();
    ping.playback = MeshPlayback::PingPong;
    ping.first_frame = 0;
    ping.last_frame = 2;
    assert_eq!(
        (0..=6)
            .map(|frame| ping.frame_at(frame))
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 1, 0, 1, 2]
    );

    let mut token = vdb.clone();
    token.path = "shots/fireball_{frame}.vdb".to_string();
    assert_eq!(token.frame_path(12), "shots/fireball_0012.vdb");
    token.path = "shots/plume.vdb".to_string();
    assert_eq!(token.frame_path(12), "shots/plume_0012.vdb");
    token.sequence = false;
    assert_eq!(token.frame_path(12), "shots/plume.vdb");
}
