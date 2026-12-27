//! Particle lighting and sprite shadows on the device: the lighting switch,
//! the Sprite shadows switch and the shadow strength row change the rendered
//! pixels, and turning them off stops the effect.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, SpriteInstance};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

fn grid() -> Grid {
    Grid {
        size: [16, 16, 16],
        cell_size: 0.06,
    }
}

fn empty_volume() -> Volume {
    let cells = grid().cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

fn settings() -> RenderSettings {
    RenderSettings {
        exposure: 1.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 4.0,
        smoke_sigma: 5.0,
        emission: 1.0,
        fire_threshold: 0.6,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    }
}

fn look() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look.bloom = 0.0;
    look.ground_on = 1;
    look.ground_height = -0.45;
    look.ground_color = [0.55, 0.55, 0.55];
    look.ground_shadows = 1;
    look.shade_on = 0;
    look
}

fn shoot(gpu: &openember_gpu::HeadlessGpu, sprites: &[SpriteInstance]) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look());
    renderer.set_pass(Pass::Beauty);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid(), &empty_volume())
        .expect("volume");
    renderer.set_sprites(&gpu.device, &gpu.queue, sprites);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle switch target"),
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
        label: Some("particle switch readback"),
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
        &settings(),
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

fn total(pixels: &[u8]) -> u64 {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| u64::from(pixel[0]) + u64::from(pixel[1]) + u64::from(pixel[2]))
        .sum()
}

fn sprite(lit: bool, shadows: bool) -> SpriteInstance {
    sprite_with_strength(lit, shadows, 1.0)
}

fn sprite_with_strength(lit: bool, shadows: bool, strength: f32) -> SpriteInstance {
    SpriteInstance::new([0.0, 0.0, 0.0], 0.8, 0.5, 2.0, 1.0, 0.8)
        .with_colour([1.0, 0.8, 0.5], 1.0)
        .with_blend(1.0)
        .with_lighting(lit)
        .with_shadows(shadows)
        .with_shadow_strength(strength)
}

#[test]
fn lighting_switch_changes_the_sprite_render() {
    let Some(gpu) = gpu() else {
        return;
    };
    let unlit = shoot(&gpu, &[sprite(false, false)]);
    let lit = shoot(&gpu, &[sprite(true, false)]);
    assert_ne!(
        total(&unlit),
        total(&lit),
        "the Lighting switch must change the rendered sprite"
    );
}

#[test]
fn sprite_shadows_switch_changes_the_light_pass() {
    let Some(gpu) = gpu() else {
        return;
    };
    let free = shoot(&gpu, &[sprite(false, false)]);
    let casting = shoot(&gpu, &[sprite(false, true)]);
    assert_ne!(
        total(&free),
        total(&casting),
        "the Sprite shadows switch must change the rendered light pass"
    );
    assert!(
        total(&casting) <= total(&free),
        "a casting puff can only take light away from the scene"
    );
}

#[test]
fn shadow_strength_row_changes_the_sprite_shadow() {
    let Some(gpu) = gpu() else {
        return;
    };
    let free = shoot(&gpu, &[sprite(false, false)]);
    let weak = shoot(&gpu, &[sprite_with_strength(false, true, 0.2)]);
    let strong = shoot(&gpu, &[sprite_with_strength(false, true, 1.0)]);
    assert_ne!(
        total(&weak),
        total(&strong),
        "the shadow strength row must change the rendered light pass"
    );
    assert!(
        total(&strong) <= total(&weak) && total(&weak) <= total(&free),
        "a stronger sprite shadow can only take more light away"
    );
}

#[test]
fn lighting_and_sprite_shadows_together_change_the_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let plain = shoot(&gpu, &[sprite(false, false)]);
    let lit_shadowed = shoot(&gpu, &[sprite(true, true)]);
    assert_ne!(
        total(&plain),
        total(&lit_shadowed),
        "lighting and sprite shadows together must change the rendered pixels"
    );
}
