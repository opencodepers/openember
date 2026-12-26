//! The small decisions a seek and a playback step make.
//!
//! The solver work lives in `app.rs`; this file holds the rules, so they can be
//! tested without a device.

use openember_graph::Timeline;

/// Frames to step forward to reach `target`, or None when the target is behind.
pub fn forward_steps(frame: u64, target: u32) -> Option<u32> {
    if u64::from(target) >= frame {
        Some((u64::from(target) - frame) as u32)
    } else {
        None
    }
}

/// The next frame of playback: the next one, the loop in mark when looping
/// reaches the loop out mark, or None when the range ends without a loop.
pub fn next_frame(frame: u64, timeline: &Timeline) -> Option<u32> {
    let (lo, hi) = timeline.loop_range();
    if frame < u64::from(hi) {
        return Some((frame + 1) as u32);
    }
    if timeline.looping {
        return Some(lo);
    }
    if frame < u64::from(timeline.end) {
        return Some((frame + 1) as u32);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeline() -> Timeline {
        Timeline {
            start: 10,
            end: 20,
            ..Timeline::default()
        }
    }

    #[test]
    fn a_scrub_past_the_end_is_clamped() {
        let timeline = timeline();
        assert_eq!(timeline.clamp(5.0), 10);
        assert_eq!(timeline.clamp(15.6), 16);
        assert_eq!(timeline.clamp(900.0), 20);
    }

    #[test]
    fn a_scrub_backwards_asks_for_a_reset() {
        assert_eq!(forward_steps(30, 12), None);
        assert_eq!(forward_steps(12, 12), Some(0));
        assert_eq!(forward_steps(12, 20), Some(8));
    }

    #[test]
    fn playback_stops_at_the_end_unless_it_loops() {
        let mut timeline = timeline();
        assert_eq!(next_frame(18, &timeline), Some(19));
        assert_eq!(next_frame(20, &timeline), None);
        timeline.looping = true;
        assert_eq!(next_frame(20, &timeline), Some(10));
    }

    #[test]
    fn playback_loops_inside_the_loop_area() {
        let mut timeline = timeline();
        timeline.set_loop_area(Some(12), Some(15));
        timeline.looping = true;
        assert_eq!(next_frame(12, &timeline), Some(13));
        assert_eq!(next_frame(15, &timeline), Some(12));
        assert_eq!(next_frame(18, &timeline), Some(12));
        timeline.looping = false;
        assert_eq!(next_frame(18, &timeline), Some(19));
        assert_eq!(next_frame(15, &timeline), Some(16));
        assert_eq!(next_frame(20, &timeline), None);
    }
}
