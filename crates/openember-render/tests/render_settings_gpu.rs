//! The render settings of 0.12.0 on the device: one switch at a time, and the
//! pixels must follow.
//!
//! Each test renders a smoke ball twice, once at the defaults and once with one
//! row moved, and compares the frames. A frame is `width * height * 4` bytes in
//! RGBA order.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, RenderSettings};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

fn grid() -> Grid {
    Grid {
        size: [24, 24, 24],
        cell_size: 0.06,
    }
}

/// A dense ball of smoke around the centre of the box, warm enough to glow.
fn volume() -> Volume {
    let grid = grid();
    let cells = grid.cell_count();
    let mut density = Vec::with_capacity(cells);
    let mut temperature = Vec::with_capacity(cells);
    let mut velocity = Vec::with_capacity(cells);
    let [nx, ny, nz] = grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let point = [
                    x as f32 / nx as f32 - 0.5,
                    y as f32 / ny as f32 - 0.5,
                    z as f32 / nz as f32 - 0.5,
                ];
                let radius =
                    (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
                let inside = (0.32 - radius).max(0.0) / 0.32;
                density.push(inside * 1.6);
                temperature.push(inside * 6.0);
                velocity.push([0.0, 0.3 * inside, 0.0]);
            }
        }
    }
    Volume {
        density,
        temperature,
        velocity,
    }
}

fn settings() -> RenderSettings {
    RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 4.0,
        smoke_sigma: 5.0,
        emission: 1.6,
        fire_threshold: 0.6,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    }
}

/// The look of the shot: the graded look on its own, with a floor that takes
/// the shadow of the plume.
fn look() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look.ground_on = 1;
    look.ground_height = -0.45;
    look.ground_color = [0.55, 0.55, 0.55];
    look.ground_shadows = 1;
    look.shade_on = 0;
    look
}

/// Renders one frame with `look` and returns the pixels.
fn render(gpu: &openember_gpu::HeadlessGpu, look: LookSettings) -> Vec<u8> {
    render_with(gpu, look, settings())
}

/// Renders one frame with `look` and `settings`.
fn render_with(
    gpu: &openember_gpu::HeadlessGpu,
    look: LookSettings,
    settings: RenderSettings,
) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid(), &volume())
        .expect("volume");
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("settings target"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let bytes_per_row = (WIDTH * 4).div_ceil(256) * 256;
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("settings readback"),
        size: u64::from(bytes_per_row) * u64::from(HEIGHT),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    renderer.render(
        &gpu.device,
        &gpu.queue,
        &mut encoder,
        &view,
        None,
        [WIDTH, HEIGHT],
        WIDTH as f32 / HEIGHT as f32,
        1,
        &settings,
        true,
        true,
    );
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );
    let index = gpu.queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .expect("poll");
    let mapped = slice.get_mapped_range().expect("map");
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for row in mapped.chunks_exact(bytes_per_row as usize) {
        pixels.extend_from_slice(&row[..(WIDTH * 4) as usize]);
    }
    drop(mapped);
    readback.unmap();
    pixels
}

/// The mean of one channel over the frame.
fn mean(pixels: &[u8], channel: usize) -> f64 {
    let total: u64 = pixels
        .iter()
        .skip(channel)
        .step_by(4)
        .map(|&value| u64::from(value))
        .sum();
    total as f64 / (pixels.len() / 4) as f64
}

/// The mean of the whole frame, all three channels.
fn mean_brightness(pixels: &[u8]) -> f64 {
    (mean(pixels, 0) + mean(pixels, 1) + mean(pixels, 2)) / 3.0
}

fn gpu() -> Option<openember_gpu::HeadlessGpu> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    openember_gpu::test_support::ensure_adapter();
    match openember_gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            None
        }
    }
}

#[test]
fn the_default_look_renders_the_same_frame_twice() {
    let Some(gpu) = gpu() else { return };
    let first = render(&gpu, look());
    let second = render(&gpu, look());
    assert_eq!(first, second, "the default frame is not deterministic");
    assert!(mean_brightness(&first) > 1.0, "the frame is empty");
}

#[test]
fn turning_self_shadow_off_brightens_the_smoke() {
    let Some(gpu) = gpu() else { return };
    let shaded = render(&gpu, look());
    let mut free = look();
    free.self_shadow = 0;
    let unshaded = render(&gpu, free);
    assert_ne!(shaded, unshaded, "self shadow changed nothing");
    assert!(
        mean_brightness(&unshaded) > mean_brightness(&shaded),
        "turning self shadow off must let more light into the smoke: {:.2} vs {:.2}",
        mean_brightness(&unshaded),
        mean_brightness(&shaded)
    );
}

#[test]
fn turning_shadows_off_lifts_the_floor() {
    let Some(gpu) = gpu() else { return };
    let shadowed = render(&gpu, look());
    let mut free = look();
    free.shadows_on = 0;
    let lit = render(&gpu, free);
    assert_ne!(shadowed, lit, "the shadow switch changed nothing");
    assert!(
        mean_brightness(&lit) > mean_brightness(&shadowed),
        "without shadows the floor is lighter"
    );
}

#[test]
fn an_exposure_step_brightens_the_frame() {
    let Some(gpu) = gpu() else { return };
    let base = render_with(&gpu, look(), settings());
    let mut brighter = settings();
    brighter.exposure = 1.0;
    let up = render_with(&gpu, look(), brighter);
    let mut darker = settings();
    darker.exposure = -1.0;
    let down = render_with(&gpu, look(), darker);
    assert!(
        mean_brightness(&up) > mean_brightness(&base),
        "one stop up is brighter: {:.2} vs {:.2}",
        mean_brightness(&up),
        mean_brightness(&base)
    );
    assert!(
        mean_brightness(&down) < mean_brightness(&base),
        "one stop down is darker"
    );
}

#[test]
fn a_red_emission_ramp_paints_the_fire_red() {
    let Some(gpu) = gpu() else { return };
    let mut colour = look();
    colour.emission_ramp_on = 1;
    colour.emission_ramp = [
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 0.05, 0.0, 0.4],
        [1.0, 0.05, 0.0, 0.7],
        [1.0, 0.05, 0.0, 1.0],
    ];
    let red = render(&gpu, colour);
    let mut rough = colour;
    rough.emission_ramp = [
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.05, 1.0, 0.4],
        [0.0, 0.05, 1.0, 0.7],
        [0.0, 0.05, 1.0, 1.0],
    ];
    let blue = render(&gpu, rough);
    assert!(
        mean(&red, 0) > mean(&red, 2) + 8.0,
        "the red ramp must leave red above blue: {:.1} vs {:.1}",
        mean(&red, 0),
        mean(&red, 2)
    );
    assert!(
        mean(&blue, 2) > mean(&blue, 0) + 8.0,
        "the blue ramp must leave blue above red"
    );
    let plain = render(&gpu, look());
    assert_ne!(red, plain, "the ramp must change the frame");
}

#[test]
fn scattering_off_and_the_amount_move_the_frame() {
    let Some(gpu) = gpu() else { return };
    let base = render(&gpu, look());
    let mut off = look();
    off.scatter_on = 0;
    let dark = render(&gpu, off);
    assert!(
        mean_brightness(&dark) < mean_brightness(&base),
        "no scattering must be darker"
    );
    let mut more = look();
    more.scatter_amount = 2.0;
    let bright = render(&gpu, more);
    assert!(
        mean_brightness(&bright) > mean_brightness(&base),
        "more scattering must be brighter"
    );
}

#[test]
fn shadow_softness_and_self_shadow_distance_change_pixels() {
    let Some(gpu) = gpu() else { return };
    let base = render(&gpu, look());
    let mut soft = look();
    soft.shadow_softness = 0.85;
    let softer = render(&gpu, soft);
    assert_ne!(base, softer, "shadow softness changed nothing");
    let mut close = look();
    close.self_shadow_distance = 0.15;
    let nearer = render(&gpu, close);
    assert_ne!(base, nearer, "self shadow distance changed nothing");
    let mut far = look();
    far.self_shadow_distance = 2.5;
    let farther = render(&gpu, far);
    assert_ne!(
        nearer, farther,
        "self shadow distance did not extend the reach"
    );
}

#[test]
fn scatter_albedo_and_variable_emission_ramps_change_pixels() {
    let Some(gpu) = gpu() else { return };
    let base = render(&gpu, look());
    let mut albedo = look();
    albedo.shade_albedo = [1.0, 0.4, 8.0];
    let tinted = render(&gpu, albedo);
    assert_ne!(base, tinted, "scatter albedo changed nothing");
    assert!(
        mean(&tinted, 0) > mean(&base, 0) - 1.0,
        "the red albedo keeps red energy"
    );

    let mut ramp = look();
    ramp.emission_ramp_on = 1;
    ramp.emission_temperature_ramp[0] = [0.1, 0.2, 1.0, 0.0, 1.0];
    ramp.emission_temperature_count = 1;
    let cold = render(&gpu, ramp);
    ramp.emission_temperature_ramp[0] = [1.0, 0.3, 0.05, 0.0, 4.0];
    let hot = render(&gpu, ramp);
    assert_ne!(
        cold, hot,
        "the temperature ramp value and colour changed nothing"
    );
    assert!(
        mean(&hot, 0) > mean(&cold, 0) + 4.0,
        "the hot stop lifts red: {:.1} vs {:.1}",
        mean(&hot, 0),
        mean(&cold, 0)
    );
    let mut density = look();
    density.emission_ramp_on = 1;
    density.emission_density_ramp[0] = [1.0, 1.0, 1.0, 0.0, 0.1];
    density.emission_density_count = 1;
    let dim = render(&gpu, density);
    density.emission_density_ramp[0] = [1.0, 1.0, 1.0, 0.0, 2.0];
    let strong = render(&gpu, density);
    assert_ne!(dim, strong, "the density ramp value changed nothing");
    assert!(mean_brightness(&strong) > mean_brightness(&dim));
}

#[test]
fn each_new_aov_pass_renders_its_own_non_empty_frame() {
    let Some(gpu) = gpu() else { return };
    let mut frames = Vec::new();
    for pass in [
        openember_render::Pass::Emission,
        openember_render::Pass::MotionVector,
        openember_render::Pass::Normal,
        openember_render::Pass::Shadow,
        openember_render::Pass::Scattering,
    ] {
        let mut frame_look = LookSettings::fire();
        frame_look.background = 0;
        frame_look.ground_on = 0;
        frame_look.shade_on = 0;
        frame_look.pass = pass.id();
        let frame = render(&gpu, frame_look);
        let lit = frame
            .chunks(4)
            .filter(|px| px.len() == 4 && (px[0] | px[1] | px[2]) > 0)
            .count();
        assert!(lit > 0, "AOV {} is empty", pass.name());
        assert!(
            frame
                .chunks(4)
                .any(|px| px.len() == 4 && (px[0] > 0 || px[1] > 0 || px[2] > 0)),
            "AOV {} has no pixel data",
            pass.name()
        );
        frames.push((pass.name(), frame));
    }
    for left in 0..frames.len() {
        for right in left + 1..frames.len() {
            assert_ne!(
                frames[left].1, frames[right].1,
                "AOV {} and {} are identical",
                frames[left].0, frames[right].0
            );
        }
    }
}

#[test]
fn reinhard_tone_map_differs_from_linear_and_filmic() {
    let Some(gpu) = gpu() else { return };
    let mut linear = look();
    linear.tonemap = 0;
    let mut reinhard = look();
    reinhard.tonemap = 3;
    let mut aces = look();
    aces.tonemap = 1;
    let linear_frame = render(&gpu, linear);
    let reinhard_frame = render(&gpu, reinhard);
    let aces_frame = render(&gpu, aces);
    assert_ne!(linear_frame, reinhard_frame, "Reinhard equals linear");
    assert_ne!(aces_frame, reinhard_frame, "Reinhard equals ACES");
}
