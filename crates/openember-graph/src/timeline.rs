//! Keyframes on numeric parameters, plus the playback range. A key names a
//! parameter by path (`sim.buoyancy`), a frame, a value and how it reaches the
//! next key. A path with no keys is not animated.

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
    /// Hold this value until the next key.
    Step,
}

impl Interpolation {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Smooth => "smooth",
            Self::Step => "step",
        }
    }

    /// All three, in menu order.
    pub const ALL: [Interpolation; 3] = [Self::Linear, Self::Smooth, Self::Step];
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

    /// Moves a key to another frame and value. Keeps its interpolation.
    pub fn move_key(&mut self, path: &str, from: u32, to: u32, value: f32) -> bool {
        let Some(index) = self
            .keys
            .iter()
            .position(|key| key.path == path && key.frame == from)
        else {
            return false;
        };
        let interpolation = self.keys[index].interpolation;
        self.keys.remove(index);
        self.keys.push(Key {
            path: path.to_string(),
            frame: to,
            value,
            interpolation,
        });
        true
    }
}
