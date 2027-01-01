//! The blend arithmetic the shader runs, checked on the CPU.

use openember_render::{BlendMode, blended};

#[test]
fn mix_at_half_of_one_and_none_is_half() {
    assert!((blended(BlendMode::Mix, 1.0, 0.0, 0.5) - 0.5).abs() < 1.0e-6);
    // The ends are the two volumes themselves.
    assert!((blended(BlendMode::Mix, 1.0, 0.0, 0.0) - 1.0).abs() < 1.0e-6);
    assert!((blended(BlendMode::Mix, 1.0, 0.0, 1.0) - 0.0).abs() < 1.0e-6);
}

#[test]
fn add_clamps() {
    assert!((blended(BlendMode::Add, 0.8, 0.6, 1.0) - 1.0).abs() < 1.0e-6);
    assert!((blended(BlendMode::Add, 0.1, 0.2, 1.0) - 0.3).abs() < 1.0e-6);
}

#[test]
fn max_and_multiply_move_towards_their_ends() {
    assert!((blended(BlendMode::Max, 0.2, 0.9, 0.5) - 0.55).abs() < 1.0e-6);
    assert!((blended(BlendMode::Multiply, 0.5, 0.5, 1.0) - 0.25).abs() < 1.0e-6);
    // A factor outside the range is held to it.
    assert!((blended(BlendMode::Mix, 0.0, 1.0, 3.0) - 1.0).abs() < 1.0e-6);
}

#[test]
fn web_volume_blend_cell_fixture_matches() {
    // Shared with web/scripts/check-node-kinds.mjs: a = 0.4, b = 0.8, factor = 0.25.
    assert!((blended(BlendMode::Mix, 0.4, 0.8, 0.25) - 0.5).abs() < 1.0e-6);
    assert!((blended(BlendMode::Add, 0.4, 0.8, 0.25) - 0.6).abs() < 1.0e-6);
    assert!((blended(BlendMode::Max, 0.4, 0.8, 0.25) - 0.5).abs() < 1.0e-6);
    assert!((blended(BlendMode::Multiply, 0.4, 0.8, 0.25) - 0.38).abs() < 1.0e-6);
}
