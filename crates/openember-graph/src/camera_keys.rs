//! Camera animation paths: position, target and field of view.
//!
//! Position and target are vectors in metres from the box centre, stored as
//! three scalar tracks (`camera.position.0`, `.1`, `.2`). The field of view is
//! one scalar track in degrees. The timeline samples them like any other
//! parameter, so playback, the viewport and the exporter all read the same
//! values.

use crate::timeline::Timeline;

/// Camera paths the timeline can animate, in row order.
pub const CAMERA: [(&str, &str); 3] = [
    ("camera.position", "Camera position"),
    ("camera.target", "Camera target"),
    ("camera.fov", "Camera field of view"),
];

/// Vector camera paths, stored as three component tracks.
pub const VECTORS: [&str; 2] = ["camera.position", "camera.target"];

/// True when `path` names a vector camera track.
pub fn is_vector(path: &str) -> bool {
    VECTORS.contains(&path)
}

/// One camera sample at a frame. Each component is present only when that
/// track has a key.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraSample {
    /// Position in metres from the box centre, per axis.
    pub position: [Option<f32>; 3],
    /// Look-at target in metres from the box centre, per axis.
    pub target: [Option<f32>; 3],
    /// Field of view in degrees.
    pub fov: Option<f32>,
}

impl CameraSample {
    /// True when position or target has at least one key.
    pub fn has_pose(&self) -> bool {
        self.position.iter().any(Option::is_some) || self.target.iter().any(Option::is_some)
    }
}

/// Samples every camera track at `frame`.
pub fn sample(timeline: &Timeline, frame: f32) -> CameraSample {
    let axis = |base: &str, index: usize| timeline.value(&format!("{base}.{index}"), frame);
    CameraSample {
        position: [
            axis("camera.position", 0),
            axis("camera.position", 1),
            axis("camera.position", 2),
        ],
        target: [
            axis("camera.target", 0),
            axis("camera.target", 1),
            axis("camera.target", 2),
        ],
        fov: timeline.value("camera.fov", frame),
    }
}

/// The vector value of a vector path at a frame, when all three components
/// have keys.
pub fn vector(timeline: &Timeline, path: &str, frame: f32) -> Option<[f32; 3]> {
    Some([
        timeline.value(&format!("{path}.0"), frame)?,
        timeline.value(&format!("{path}.1"), frame)?,
        timeline.value(&format!("{path}.2"), frame)?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_vectors_sample_at_every_key_time() {
        let mut timeline = Timeline::default();
        timeline.set_vector("camera.position", 0, [1.0, 2.0, 3.0]);
        timeline.set_vector("camera.position", 40, [-1.0, 0.5, 2.0]);
        timeline.set_key("camera.target", 0, 0.25);
        timeline.set_key("camera.fov", 0, 42.0);
        timeline.set_key("camera.fov", 40, 60.0);

        let start = sample(&timeline, 0.0);
        assert_eq!(start.position, [Some(1.0), Some(2.0), Some(3.0)]);
        assert_eq!(
            vector(&timeline, "camera.position", 0.0),
            Some([1.0, 2.0, 3.0])
        );

        let end = sample(&timeline, 40.0);
        assert_eq!(end.position, [Some(-1.0), Some(0.5), Some(2.0)]);
        assert_eq!(end.fov, Some(60.0));
        assert_eq!(
            vector(&timeline, "camera.position", 40.0),
            Some([-1.0, 0.5, 2.0])
        );

        let half = vector(&timeline, "camera.position", 20.0).expect("a vector");
        assert!((half[0] - 0.0).abs() < 1e-6);
        assert!((half[1] - 1.25).abs() < 1e-6);
        assert!((half[2] - 2.5).abs() < 1e-6);
    }
}
