//! The timeline bar's requests: play, step, seek, loop, keys and turntable.

use crate::app::State;

impl State {
    /// Carries out what the timeline bar asked for this frame.
    pub(crate) fn apply_timeline_actions(&mut self, actions: Vec<crate::timeline_bar::Action>) {
        for action in actions {
            match action {
                crate::timeline_bar::Action::Play => {
                    self.ui.playing = true;
                    self.cancel_seek();
                }
                crate::timeline_bar::Action::Pause => self.ui.playing = false,
                crate::timeline_bar::Action::Step(delta) => {
                    let target = self.ui.frame as i64 + i64::from(delta);
                    self.seek(target.max(0) as u32);
                }
                crate::timeline_bar::Action::Start => self.seek(self.document.timeline.start),
                crate::timeline_bar::Action::End => self.seek(self.document.timeline.end),
                crate::timeline_bar::Action::Seek(frame) => self.seek(frame),
                crate::timeline_bar::Action::Loop(on) => self.document.timeline.looping = on,
                crate::timeline_bar::Action::Curve => {
                    self.timeline_ui.curve_open = !self.timeline_ui.curve_open;
                }
                crate::timeline_bar::Action::AddKey(path) => self.add_key_for_path(&path),
                crate::timeline_bar::Action::RemoveKey(path, frame) => {
                    if openember_graph::camera_keys::is_vector(&path) {
                        self.document.timeline.remove_vector(&path, frame);
                    } else {
                        self.document.timeline.remove_key(&path, frame);
                    }
                    self.apply_keys();
                    self.mark_interacting();
                }
                crate::timeline_bar::Action::Turntable => self.add_turntable(),
                crate::timeline_bar::Action::PrevKey => self.jump_key(false),
                crate::timeline_bar::Action::NextKey => self.jump_key(true),
                crate::timeline_bar::Action::Changed => {
                    self.apply_keys();
                    self.mark_interacting();
                }
                // The window handles this one before the actions arrive.
                crate::timeline_bar::Action::Maximize => {}
            }
        }
    }

    /// The current camera position, target and field of view in the units the
    /// camera keys use: metres from the box centre and degrees.
    pub(crate) fn camera_pose_for_keys(&self) -> ([f32; 3], [f32; 3], f32) {
        let frame = self.ui.frame as f32;
        let lens_fov = crate::scene_map::lens(&self.document.graph)
            .filter(|camera| camera.enabled)
            .map(|camera| camera.fov_degrees())
            .unwrap_or(42.0);
        let fov = self
            .document
            .timeline
            .value("camera.fov", frame)
            .unwrap_or(lens_fov);
        let look = &self.ui.look;
        if look.camera_look_on > 0 && look.camera_look_space == 0 {
            return (look.camera_look_position, look.camera_look_at, fov);
        }
        let centre = crate::camera::centre(self.grid);
        let target = [
            self.document.camera.target[0] - centre[0],
            self.document.camera.target[1] - centre[1],
            self.document.camera.target[2] - centre[2],
        ];
        let distance = crate::camera::distance(self.grid, self.ui.zoom);
        let direction = openember_graph::camera::orbit_direction(self.ui.yaw, self.ui.pitch);
        let position = [
            target[0] + direction[0] * distance,
            target[1] + direction[1] * distance,
            target[2] + direction[2] * distance,
        ];
        (position, target, fov)
    }

    /// Adds a key for one path at the current frame, with the value the scene
    /// holds now. A camera vector path writes all three components.
    pub(crate) fn add_key_for_path(&mut self, path: &str) {
        let frame = self.ui.frame as u32;
        if openember_graph::camera_keys::is_vector(path) {
            let (position, target, _) = self.camera_pose_for_keys();
            let value = if path == "camera.target" {
                target
            } else {
                position
            };
            self.document.timeline.set_vector(path, frame, value);
        } else if path == "camera.fov" {
            let (_, _, fov) = self.camera_pose_for_keys();
            self.document.timeline.set_key(path, frame, fov);
        } else {
            let value = crate::keyed_params::current_value(
                path,
                &self.document.timeline,
                frame,
                &self.ui.sim,
                &self.ui.render,
                &self.document.graph,
            )
            .unwrap_or(0.0);
            self.document.timeline.set_key(path, frame, value);
        }
        self.timeline_ui.selected = Some(path.to_string());
        self.apply_keys();
        self.mark_interacting();
    }

    /// Adds keys for one key on the selected timeline track, or the first
    /// keyable path of the selected node when no track is picked.
    pub(crate) fn add_key_at_playhead(&mut self) {
        let selected = self.timeline_ui.selected.clone().or_else(|| {
            self.selected_node
                .and_then(|id| self.document.graph.node(id))
                .and_then(|node| crate::keyed_params::paths_for(&node.kind).first())
                .map(|path| (*path).to_string())
        });
        let path = selected.unwrap_or_else(|| "sim.buoyancy".to_string());
        self.add_key_for_path(&path);
    }

    /// Adds a full 360 degree orbit of the camera over the timeline range. The
    /// position keys sit at even steps from start to end and the first and last
    /// poses meet, so the orbit loops cleanly.
    pub(crate) fn add_turntable(&mut self) {
        let start = self.document.timeline.start;
        let end = self.document.timeline.end;
        let span = end.saturating_sub(start);
        let (position, target, _) = self.camera_pose_for_keys();
        self.document
            .timeline
            .keys
            .retain(|key| !key.path.starts_with("camera.position."));
        let target_keyed = (0..3).any(|axis| {
            !self
                .document
                .timeline
                .keys_of(&format!("camera.target.{axis}"))
                .is_empty()
        });
        if !target_keyed {
            self.document
                .timeline
                .set_vector("camera.target", start, target);
            self.document
                .timeline
                .set_vector("camera.target", end, target);
        }
        let segments = span.clamp(1, 24);
        let offset = [
            position[0] - target[0],
            position[1] - target[1],
            position[2] - target[2],
        ];
        for step in 0..=segments {
            let frame = start + (u64::from(span) * u64::from(step) / u64::from(segments)) as u32;
            let angle = std::f32::consts::TAU * step as f32 / segments as f32;
            let (sin, cos) = angle.sin_cos();
            let pose = [
                target[0] + offset[0] * cos + offset[2] * sin,
                target[1] + offset[1],
                target[2] - offset[0] * sin + offset[2] * cos,
            ];
            self.document
                .timeline
                .set_vector("camera.position", frame, pose);
        }
        self.timeline_ui.selected = Some("camera.position".to_string());
        self.apply_keys();
        self.mark_interacting();
    }
}
