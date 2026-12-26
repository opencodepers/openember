//! Keyframes on numeric parameters, plus the playback range. A key names a
//! parameter by path (`sim.buoyancy`), a frame, a value and how it reaches the
//! next key. A path with no keys is not animated.
//!
//! A `bezier` key carries two handles, `handle_out` toward the next key and
//! `handle_in` toward the previous key. Both are offsets in (frames, value)
//! from the key itself. A zero handle means "use the automatic handle", which
//! is derived from the neighbouring keys, so an old project with smooth keys
//! and a new bezier key both stay simple to author and deterministic to
//! evaluate.

use serde::{Deserialize, Serialize};

/// How a key reaches the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interpolation {
    /// Straight line between the two keys.
    #[default]
    Linear,
    /// Smoothstep between the two keys.
    Smooth,
    /// Cubic Bezier between the two keys, using the keys' handles.
    Bezier,
    /// Hold this value until the next key.
    Step,
}

impl Interpolation {
    /// Word used in the UI and in the CLI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Smooth => "smooth",
            Self::Bezier => "bezier",
            Self::Step => "step",
        }
    }

    /// All four, in menu order.
    pub const ALL: [Interpolation; 4] = [Self::Linear, Self::Smooth, Self::Bezier, Self::Step];

    /// Reads a word from the CLI. `None` for an unknown word.
    pub fn from_label(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.label().eq_ignore_ascii_case(text.trim()))
    }
}

fn snap_on() -> bool {
    true
}

fn snap_one() -> u32 {
    1
}

/// One keyframe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    /// Parameter path, for example `sim.buoyancy`.
    pub path: String,
    /// Frame the key sits on.
    pub frame: u32,
    /// Value at that frame.
    pub value: f32,
    /// How it reaches the next key.
    #[serde(default)]
    pub interpolation: Interpolation,
    /// Handle toward the previous key, relative to this key: (frames, value).
    /// Zero means automatic.
    #[serde(default)]
    pub handle_in: [f32; 2],
    /// Handle toward the next key, relative to this key: (frames, value).
    /// Zero means automatic.
    #[serde(default)]
    pub handle_out: [f32; 2],
}

impl Default for Key {
    fn default() -> Self {
        Self {
            path: String::new(),
            frame: 0,
            value: 0.0,
            interpolation: Interpolation::Linear,
            handle_in: [0.0, 0.0],
            handle_out: [0.0, 0.0],
        }
    }
}

/// The playback range and every key in the scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    /// First frame of the range.
    pub start: u32,
    /// Last frame of the range.
    pub end: u32,
    /// Frames per second used for stepping and for the export default.
    pub fps: u32,
    /// True when playback wraps from the end to the start.
    pub looping: bool,
    /// True when key and loop-mark drags snap to whole frames.
    #[serde(default = "snap_on")]
    pub snap: bool,
    /// Frame step for snapping when `snap` is on. One snaps to frames.
    #[serde(default = "snap_one")]
    pub snap_step: u32,
    /// First frame of the loop area; `None` uses the range start.
    #[serde(default)]
    pub loop_in: Option<u32>,
    /// Last frame of the loop area; `None` uses the range end.
    #[serde(default)]
    pub loop_out: Option<u32>,
    /// Keys, in the order they were added.
    pub keys: Vec<Key>,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            start: 0,
            end: 119,
            fps: 60,
            looping: false,
            snap: true,
            snap_step: 1,
            loop_in: None,
            loop_out: None,
            keys: Vec::new(),
        }
    }
}

impl Timeline {
    /// Frames in the range, end included.
    pub fn frame_count(&self) -> u32 {
        self.end.saturating_sub(self.start) + 1
    }

    /// The frame inside the range, rounded to the nearest whole frame.
    pub fn clamp(&self, frame: f32) -> u32 {
        (frame.round() as u32).clamp(self.start, self.end)
    }

    /// The frame inside the range, snapped when snapping is on.
    pub fn snap_frame(&self, frame: f32) -> u32 {
        if !self.snap {
            return self.clamp(frame);
        }
        let step = self.snap_step.max(1) as f32;
        let origin = self.start as f32;
        let snapped = origin + ((frame - origin) / step).round() * step;
        self.clamp(snapped)
    }

    /// The frame step the timeline snaps to: one when snapping is off.
    pub fn snap_step(&self) -> u32 {
        if self.snap { self.snap_step.max(1) } else { 1 }
    }

    /// The loop area as (in, out), clamped to the range and in order.
    pub fn loop_range(&self) -> (u32, u32) {
        let a = self
            .loop_in
            .unwrap_or(self.start)
            .clamp(self.start, self.end);
        let b = self
            .loop_out
            .unwrap_or(self.end)
            .clamp(self.start, self.end);
        if a <= b { (a, b) } else { (b, a) }
    }

    /// Sets the loop area. Frames are clamped; a crossed pair is put in order.
    pub fn set_loop_area(&mut self, first: Option<u32>, last: Option<u32>) {
        let first = first.map(|frame| frame.clamp(self.start, self.end));
        let last = last.map(|frame| frame.clamp(self.start, self.end));
        match (first, last) {
            (Some(a), Some(b)) if a > b => {
                self.loop_in = Some(b);
                self.loop_out = Some(a);
            }
            _ => {
                self.loop_in = first;
                self.loop_out = last;
            }
        }
    }

    /// Keys of one path, sorted by frame.
    pub fn keys_of(&self, path: &str) -> Vec<Key> {
        let mut keys: Vec<Key> = self
            .keys
            .iter()
            .filter(|key| key.path == path)
            .cloned()
            .collect();
        keys.sort_by_key(|key| key.frame);
        keys
    }

    /// Every animated path, sorted, without repeats.
    pub fn keyed_paths(&self) -> Vec<String> {
        let mut paths: Vec<String> = self.keys.iter().map(|key| key.path.clone()).collect();
        paths.sort();
        paths.dedup();
        paths
    }

    /// True when the path has a key on that frame.
    pub fn has_key_at(&self, path: &str, frame: u32) -> bool {
        self.keys
            .iter()
            .any(|key| key.path == path && key.frame == frame)
    }

    /// Automatic handles for the key on `frame` of `path`: one third of the
    /// gap to each neighbour, along the slope through the key.
    fn auto_handles(&self, path: &str, frame: u32) -> ([f32; 2], [f32; 2]) {
        let keys = self.keys_of(path);
        let Some(index) = keys.iter().position(|key| key.frame == frame) else {
            return ([0.0, 0.0], [0.0, 0.0]);
        };
        let key = &keys[index];
        let before = index.checked_sub(1).map(|i| &keys[i]);
        let after = keys.get(index + 1);
        let slope = match (before, after) {
            (Some(a), Some(b)) => {
                let span = (b.frame as f32 - a.frame as f32).max(1.0);
                (b.value - a.value) / span
            }
            (None, Some(b)) => {
                let span = (b.frame as f32 - key.frame as f32).max(1.0);
                (b.value - key.value) / span
            }
            (Some(a), None) => {
                let span = (key.frame as f32 - a.frame as f32).max(1.0);
                (key.value - a.value) / span
            }
            (None, None) => 0.0,
        };
        let in_dx = before
            .map(|a| (key.frame as f32 - a.frame as f32) / 3.0)
            .unwrap_or(0.0);
        let out_dx = after
            .map(|b| (b.frame as f32 - key.frame as f32) / 3.0)
            .unwrap_or(0.0);
        ([-in_dx, -slope * in_dx], [out_dx, slope * out_dx])
    }

    /// The handles the curve editor draws and evaluation uses: the key's own
    /// handle when it is set, otherwise the automatic one.
    pub fn handles_of(&self, path: &str, frame: u32) -> ([f32; 2], [f32; 2]) {
        let Some(key) = self
            .keys
            .iter()
            .find(|key| key.path == path && key.frame == frame)
        else {
            return ([0.0, 0.0], [0.0, 0.0]);
        };
        let (auto_in, auto_out) = self.auto_handles(path, frame);
        let pick = |own: [f32; 2], auto: [f32; 2]| {
            if own[0] == 0.0 && own[1] == 0.0 {
                auto
            } else {
                own
            }
        };
        (pick(key.handle_in, auto_in), pick(key.handle_out, auto_out))
    }

    /// The value of a path at a frame, or None when the path has no keys.
    /// Outside the keys the nearest value holds.
    pub fn value(&self, path: &str, frame: f32) -> Option<f32> {
        let keys = self.keys_of(path);
        let first = keys.first()?;
        let last = keys.last()?;
        if frame <= first.frame as f32 {
            return Some(first.value);
        }
        if frame >= last.frame as f32 {
            return Some(last.value);
        }
        let pair = keys
            .windows(2)
            .find(|pair| frame >= pair[0].frame as f32 && frame <= pair[1].frame as f32)?;
        let (left, right) = (pair[0].clone(), pair[1].clone());
        let span = (right.frame - left.frame) as f32;
        let t = if span <= 0.0 {
            0.0
        } else {
            (frame - left.frame as f32) / span
        };
        Some(match left.interpolation {
            Interpolation::Step => left.value,
            Interpolation::Linear => left.value + (right.value - left.value) * t,
            Interpolation::Smooth => {
                let smooth = t * t * (3.0 - 2.0 * t);
                left.value + (right.value - left.value) * smooth
            }
            Interpolation::Bezier => bezier_value(self, &left, &right, frame),
        })
    }

    /// Adds a key, or replaces the value on that frame. True when it is new.
    pub fn set_key(&mut self, path: &str, frame: u32, value: f32) -> bool {
        if let Some(existing) = self
            .keys
            .iter_mut()
            .find(|key| key.path == path && key.frame == frame)
        {
            existing.value = value;
            return false;
        }
        self.keys.push(Key {
            path: path.to_string(),
            frame,
            value,
            interpolation: Interpolation::Linear,
            ..Key::default()
        });
        true
    }

    /// Removes the key on that frame. True when one was there.
    pub fn remove_key(&mut self, path: &str, frame: u32) -> bool {
        let before = self.keys.len();
        self.keys
            .retain(|key| !(key.path == path && key.frame == frame));
        self.keys.len() != before
    }

    /// Sets how the key on that frame reaches the next one.
    pub fn set_interpolation(&mut self, path: &str, frame: u32, kind: Interpolation) -> bool {
        if let Some(key) = self
            .keys
            .iter_mut()
            .find(|key| key.path == path && key.frame == frame)
        {
            key.interpolation = kind;
            return true;
        }
        false
    }

    /// Sets one handle of a key. `out` picks the handle toward the next key;
    /// otherwise the handle toward the previous key. Zero resets to automatic.
    pub fn set_handle(&mut self, path: &str, frame: u32, out: bool, handle: [f32; 2]) -> bool {
        let Some(key) = self
            .keys
            .iter_mut()
            .find(|key| key.path == path && key.frame == frame)
        else {
            return false;
        };
        let handle = if handle[0].is_finite() && handle[1].is_finite() {
            handle
        } else {
            [0.0, 0.0]
        };
        if out {
            key.handle_out = handle;
        } else {
            key.handle_in = handle;
        }
        true
    }

    /// Adds or replaces all three components of a vector path on one frame.
    /// True when every component was new.
    pub fn set_vector(&mut self, path: &str, frame: u32, value: [f32; 3]) -> bool {
        let mut added = true;
        for (axis, component) in value.into_iter().enumerate() {
            added &= self.set_key(&format!("{path}.{axis}"), frame, component);
        }
        added
    }

    /// The vector value of a path at a frame, when all three components have
    /// keys. A vector is stored as `<path>.0`, `<path>.1` and `<path>.2`.
    pub fn value_vector(&self, path: &str, frame: f32) -> Option<[f32; 3]> {
        Some([
            self.value(&format!("{path}.0"), frame)?,
            self.value(&format!("{path}.1"), frame)?,
            self.value(&format!("{path}.2"), frame)?,
        ])
    }

    /// Removes all three components of a vector path on one frame. True when
    /// at least one component was there.
    pub fn remove_vector(&mut self, path: &str, frame: u32) -> bool {
        let mut removed = false;
        for axis in 0..3 {
            removed |= self.remove_key(&format!("{path}.{axis}"), frame);
        }
        removed
    }

    /// Moves a key to another frame and value. Keeps its interpolation and
    /// handles. A key already on the new frame is replaced.
    pub fn move_key(&mut self, path: &str, from: u32, to: u32, value: f32) -> bool {
        let Some(index) = self
            .keys
            .iter()
            .position(|key| key.path == path && key.frame == from)
        else {
            return false;
        };
        let mut key = self.keys.remove(index);
        key.frame = to;
        key.value = value;
        if from != to {
            self.keys
                .retain(|other| !(other.path == path && other.frame == to));
        }
        self.keys.push(key);
        true
    }
}

/// Cubic Bezier between two keys, solved along the time axis with a fixed
/// number of bisection steps so the same input always gives the same value.
fn bezier_value(timeline: &Timeline, left: &Key, right: &Key, frame: f32) -> f32 {
    let (left_in, left_out) = timeline.handles_of(&left.path, left.frame);
    let (right_in, right_out) = timeline.handles_of(&right.path, right.frame);
    let _ = (left_in, right_out);
    let x0 = left.frame as f32;
    let x3 = right.frame as f32;
    let y0 = left.value;
    let y3 = right.value;
    // Control points from the handles. X stays inside the segment so time
    // never runs backwards.
    let x1 = (x0 + left_out[0]).clamp(x0, x3);
    let y1 = y0 + left_out[1];
    let x2 = (x3 + right_in[0]).clamp(x0, x3);
    let y2 = y3 + right_in[1];
    let target = frame.clamp(x0, x3);
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    for _ in 0..24 {
        let mid = 0.5 * (low + high);
        let inv = 1.0 - mid;
        let x = inv * inv * inv * x0
            + 3.0 * inv * inv * mid * x1
            + 3.0 * inv * mid * mid * x2
            + mid * mid * mid * x3;
        if x < target {
            low = mid;
        } else {
            high = mid;
        }
    }
    let s = 0.5 * (low + high);
    let inv = 1.0 - s;
    inv * inv * inv * y0 + 3.0 * inv * inv * s * y1 + 3.0 * inv * s * s * y2 + s * s * s * y3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_rounds_to_frames_or_the_snap_step() {
        let mut timeline = Timeline::default();
        assert!(timeline.snap);
        assert_eq!(timeline.snap_step(), 1);
        timeline.snap = false;
        timeline.start = 0;
        timeline.end = 60;
        assert_eq!(timeline.snap_frame(4.6), 5);
        timeline.snap = true;
        timeline.snap_step = 5;
        assert_eq!(timeline.snap_frame(4.6), 5);
        assert_eq!(timeline.snap_frame(12.0), 10);
        assert_eq!(timeline.snap_frame(13.0), 15);
        // Clamps to the range.
        assert_eq!(timeline.snap_frame(999.0), 60);
    }

    #[test]
    fn the_loop_area_is_clamped_and_ordered() {
        let mut timeline = Timeline {
            start: 10,
            end: 50,
            ..Default::default()
        };
        assert_eq!(timeline.loop_range(), (10, 50));
        timeline.set_loop_area(Some(40), Some(20));
        assert_eq!(timeline.loop_range(), (20, 40));
        timeline.set_loop_area(None, None);
        assert_eq!(timeline.loop_range(), (10, 50));
        timeline.set_loop_area(Some(90), Some(0));
        assert_eq!(timeline.loop_range(), (10, 50));
    }
}
