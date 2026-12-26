//! The look on the device: the legacy switch and bloom on a dark frame.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, RenderSettings};

#[test]
fn bloom_leaves_a_dark_frame_alone() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let grid = Grid {
        size: [16, 16, 16],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let settings = RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 1.0,
        bloom_threshold: 0.0,
        smoke_sigma: 5.0,
        emission: 0.0,
        fire_threshold: 1.2,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    };
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_bottom = [0.0; 3];
    look.background_top = [0.0; 3];
    // Nothing in this frame is bright, so the extraction must find nothing.
    look.bloom_threshold = 4.0;
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    assert_eq!(renderer.look(), look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");

    // Bloom on and off must give the same frame when nothing is bright.
    let without = render_once(&gpu, &mut renderer, &settings, 0.0);
    let with = render_once(&gpu, &mut renderer, &settings, 1.0);
    assert_eq!(without, with, "bloom changed a frame with no bright pixel");
    assert!(
        without.iter().any(|&value| value > 0),
        "the frame is not empty"
    );
}

fn render_once(
    gpu: &openember_gpu::HeadlessGpu,
    renderer: &mut openember_render::VolumeRenderer,
    settings: &RenderSettings,
    bloom: f32,
) -> Vec<u8> {
    let mut look = renderer.look();
    look.bloom = bloom;
    renderer.set_look(look);
    let (width, height) = (64u32, 36u32);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("black target"),
        size: wgpu::Extent3d {
            width,
            height,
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
    let bytes_per_row = (width * 4).div_ceil(256) * 256;
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("black readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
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
        [width, height],
        width as f32 / height as f32,
        1,
        settings,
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
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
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
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for row in mapped.chunks_exact(bytes_per_row as usize) {
        pixels.extend_from_slice(&row[..(width * 4) as usize]);
    }
    drop(mapped);
    readback.unmap();
    pixels
}

#[test]
fn the_sky_runs_from_the_top_colour_to_the_bottom_colour() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let grid = Grid {
        size: [16, 16, 16],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let settings = RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 4.0,
        smoke_sigma: 5.0,
        emission: 0.0,
        fire_threshold: 1.2,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    };
    // A sky with three unmistakable stops: red over white over dark blue.
    const TOP: [f32; 3] = [1.0, 0.05, 0.05];
    const HORIZON: [f32; 3] = [1.0, 1.0, 1.0];
    const BOTTOM: [f32; 3] = [0.02, 0.02, 0.8];
    let mut look = LookSettings::fire();
    look.background = 0;
    look.sky_top = TOP;
    look.sky_horizon = HORIZON;
    look.sky_bottom = BOTTOM;
    look.sky_strength = 1.0;
    look.sky_noise = 0.0;
    look.sky_stars = 0.0;
    look.ground_on = 0;
    look.bloom_threshold = 4.0;
    look.tonemap = 0;
    look.curve_on = 0;
    look.gamma = 2.2;
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    let pixels = render_once(&gpu, &mut renderer, &settings, 0.0);
    // `render_once` draws 64 by 36 pixels.
    let column = 32usize;
    let row = |y: usize| {
        let index = (y * 64 + column) * 4;
        [pixels[index], pixels[index + 1], pixels[index + 2]]
    };
    // The frame is darker than the stops after exposure, so compare the mix of
    // channels: each colour is scaled to its brightest channel first.
    let distance = |pixel: [u8; 3], stop: [f32; 3]| {
        let peak = f32::from(pixel[0].max(pixel[1]).max(pixel[2])).max(1.0);
        let stop_peak = stop[0].max(stop[1]).max(stop[2]).max(1.0e-4);
        let mut total = 0.0f32;
        for channel in 0..3 {
            let value = f32::from(pixel[channel]) / peak;
            let target = stop[channel] / stop_peak;
            let gap = value - target;
            total += gap * gap;
        }
        total
    };
    let top_sky = row(1);
    let bottom_sky = row(34);
    // The camera looks down at the volume, so the horizon sits near the top of
    // the frame: the top of the picture shows the horizon colour and the bottom
    // shows the bottom colour. The sky must never run the other way.
    assert!(
        distance(top_sky, HORIZON) < distance(top_sky, BOTTOM),
        "the top of the frame must sit nearer the horizon stop than the bottom stop, got {top_sky:?}"
    );
    assert!(
        distance(bottom_sky, BOTTOM) < distance(bottom_sky, HORIZON),
        "the bottom of the frame must sit nearer the bottom stop, got {bottom_sky:?}"
    );
    assert!(
        distance(bottom_sky, TOP) > distance(top_sky, TOP),
        "the top stop must be further from the bottom of the frame than from the top"
    );
}

#[test]
fn the_blackbody_fire_has_a_hot_core_above_one_before_tonemap() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let grid = Grid {
        size: [24, 24, 24],
        cell_size: 0.08,
    };
    let cells = grid.cell_count();
    let mut density = vec![0.0; cells];
    let mut temperature = vec![0.0; cells];
    let [nx, ny, nz] = grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let px = x as f32 / nx as f32 - 0.5;
                let py = y as f32 / ny as f32 - 0.5;
                let pz = z as f32 / nz as f32 - 0.5;
                let radius = (px * px + py * py + pz * pz).sqrt();
                let inside = (0.35 - radius).max(0.0) / 0.35;
                let index = ((z * ny + y) * nx + x) as usize;
                density[index] = 1.2 * inside;
                // A hot core: the middle of the sphere is hotter than its skin.
                temperature[index] = inside * (1.0 + inside * 0.8);
            }
        }
    }
    let volume = Volume {
        density,
        temperature,
        velocity: vec![[0.0; 3]; cells],
    };
    let settings = RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.25,
        bloom_threshold: 1.2,
        smoke_sigma: 5.0,
        emission: 1.0,
        fire_threshold: 0.9,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    };
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    // This test measures the blackbody fire's own emission before the tone
    // map. Turn the smoke self-shadow off so it cannot dim the hot core.
    let mut look = LookSettings::fire();
    look.self_shadow_steps = 0;
    renderer.set_look(look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    let (width, height) = (160u32, 90u32);
    let (_rgba8, radiance) = openember_render::render_frame_to_buffer(
        &gpu.device,
        &gpu.queue,
        &mut renderer,
        width,
        height,
        &settings,
        1,
        true,
    )
    .expect("frame");
    let radiance = radiance.expect("hdr readback");
    assert_eq!(radiance.len(), (width * height * 4) as usize);
    let mut luma: Vec<f32> = radiance
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| 0.2126 * pixel[0] + 0.7152 * pixel[1] + 0.0722 * pixel[2])
        .collect();
    luma.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let top = (luma.len() as f32 * 0.005).ceil() as usize;
    let hottest = luma[top - 1];
    assert!(
        hottest > 1.0,
        "the hottest 0.5% of pixels must be above 1.0 before tonemap, got {hottest}"
    );
}
