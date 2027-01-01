//! v0.69.0 item 6: desktop fixtures shared with the browser volume-node
//! evaluator (`web/src/node-math.js` and `web/scripts/check-node-kinds.mjs`).
//! The browser evaluates the saved parameters, shows the resulting plan, and
//! since v0.70.0 applies the active wired chain to a copy of the field buffers
//! before upload (`web/src/volume-processing.js`, CPU pass up to 64³).

use openember_graph::params::{
    CurveInterp, ModOperator, ModSource, PostProcessMode, RemapParams, SliceAxis, VolumeBlend,
    VolumeBlendParams, VolumeBlurParams, VolumeRemapParams, VolumeTransformParams, curve_sample,
};

#[test]
fn volume_remap_and_transform_fixtures_match_the_web_check() {
    let remap = RemapParams {
        low: 0.02,
        high: 1.0,
        curve: 1.0,
        clamp: true,
    };
    assert!((remap.sample(0.51) - 0.5).abs() < 1.0e-5);
    let curved = RemapParams {
        curve: 2.0,
        ..RemapParams::default()
    };
    assert!((curved.sample(0.51) - 0.25).abs() < 1.0e-5);
    let open = RemapParams {
        clamp: false,
        ..RemapParams::default()
    };
    assert!((open.sample(1.5) - 1.510204).abs() < 1.0e-5);

    let vr = VolumeRemapParams {
        active: true,
        source: ModSource::Smoke,
        source_range: [0.0, 2.0],
        target_range: [0.1, 1.5],
        interpolation: CurveInterp::Smooth,
        remapping_curve: [0.0, 0.2, 0.8, 1.0],
        operator: ModOperator::AddSub,
        masking_source: ModSource::None,
        masking_range: [0.0, 1.0],
        ..VolumeRemapParams::default()
    };
    assert!(vr.is_on());
    assert!((vr.remap(1.0, 0.1, 0.0) - 0.9).abs() < 1.0e-5);
    let masked = VolumeRemapParams {
        masking_source: ModSource::Height,
        masking_range: [0.1, 0.9],
        ..vr.clone()
    };
    assert!((masked.remap(1.0, 0.1, 0.5) - 0.5).abs() < 1.0e-5);
    for (operator, want) in [
        (ModOperator::Replace, 0.8_f32),
        (ModOperator::Min, 0.1),
        (ModOperator::Max, 0.8),
        (ModOperator::Multiply, 0.08),
    ] {
        let op = VolumeRemapParams {
            operator,
            ..vr.clone()
        };
        assert!((op.remap(1.0, 0.1, 0.0) - want).abs() < 1.0e-5);
    }
    assert!(!VolumeRemapParams::default().is_on());

    let slice = VolumeTransformParams {
        slice_on: true,
        slice_offset: 0.2,
        slice_width: 0.3,
        slice_ramp: 1.5,
        ..VolumeTransformParams::default()
    };
    assert!((slice.slice_sample(0.35) - 0.35355338).abs() < 1.0e-5);
    let slice_off = VolumeTransformParams {
        slice_on: false,
        ..VolumeTransformParams::default()
    };
    assert_eq!(slice_off.slice_sample(0.35), 1.0);
    assert!((curve_sample([0.0, 0.2, 0.8, 1.0], CurveInterp::Smooth, 0.5) - 0.5).abs() < 1.0e-5);
}

#[test]
fn volume_processing_state_fixtures_match_the_web_check() {
    let blur = VolumeBlurParams {
        post_process: PostProcessMode::Sharpen,
        sharpen: [0.0, 0.2, 0.0, 0.0, 0.0],
        ..VolumeBlurParams::default()
    };
    assert!(blur.is_on());
    assert_eq!(blur.post_process.code(), 2);
    assert!(!VolumeBlurParams::default().is_on());

    let tr = VolumeTransformParams {
        position: [0.5, 0.0, 0.0],
        rotation: [0.0, 45.0, 0.0],
        scale: [1.0, 0.0, -0.0005],
        slice_on: true,
        slice_axis: SliceAxis::Z,
        ..VolumeTransformParams::default()
    };
    assert!(tr.is_on() && tr.moves());
    assert_eq!(tr.safe_scale(), [1.0, 0.001, -0.001]);
    assert_eq!(tr.slice_axis.code(), 2);
    assert!(!VolumeTransformParams::default().is_on());

    let blend = VolumeBlendParams {
        on: true,
        mode: VolumeBlend::Add,
        factor: 0.4,
        ..VolumeBlendParams::default()
    };
    assert!(blend.is_on());
    assert!((blend.factor_or_default() - 0.4).abs() < 1.0e-6);
    let off = VolumeBlendParams {
        blend_smoke: false,
        blend_temperature: false,
        blend_age: false,
        ..VolumeBlendParams::default()
    };
    assert!(!off.is_on());
}
