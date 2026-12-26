//! The volume blend on the device: mix, add, and the clamp.

use openember_render::{Blend, BlendMode, BlendSettings};

/// 64 cells along x, so a row of the texture is exactly 256 bytes and needs no
/// padding to copy back.
const WIDTH: u32 = 64;

fn texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    values: &[f32],
) -> wgpu::Texture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut row = vec![0.0f32; WIDTH as usize];
    for (slot, value) in row.iter_mut().zip(values.iter()) {
        *slot = *value;
    }
    let bytes: Vec<u8> = row.iter().flat_map(|value| value.to_le_bytes()).collect();
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(WIDTH * 4),
            rows_per_image: Some(1),
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    texture
}

fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<f32> {
    let bytes = WIDTH as u64 * 4;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blend read back"),
        size: bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("blend copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(WIDTH * 4),
                rows_per_image: Some(1),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    let index = queue.submit(std::iter::once(encoder.finish()));
    let slice = buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .expect("poll");
    receiver.recv().expect("map result").expect("mapped range");
    let data = slice.get_mapped_range().expect("mapped range");
    let out: Vec<f32> = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|cell| f32::from_le_bytes(*cell))
        .collect();
    drop(data);
    buffer.unmap();
    out
}

#[test]
fn mix_and_add_blend_the_three_fields() {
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
    let (device, queue) = (&gpu.device, &gpu.queue);
    // Cell 0 overlaps and clamps on add, cell 1 is a plain mix, cell 2 is the
    // one density and none of the other.
    let a_density = [0.8, 0.4, 1.0];
    let b_density = [0.6, 0.2, 0.0];
    let a_temperature = [0.2, 0.0, 0.0];
    let b_temperature = [0.6, 0.0, 0.0];
    let a_age = [2.0, 0.0, 0.0];
    let b_age = [4.0, 0.0, 0.0];
    let (a_d, a_t, a_a) = (
        texture(device, queue, "a density", &a_density),
        texture(device, queue, "a temperature", &a_temperature),
        texture(device, queue, "a age", &a_age),
    );
    let (b_d, b_t, b_a) = (
        texture(device, queue, "b density", &b_density),
        texture(device, queue, "b temperature", &b_temperature),
        texture(device, queue, "b age", &b_age),
    );
    let blend = Blend::new(device);

    let run = |settings: BlendSettings| {
        let out = Blend::target(device, [WIDTH, 1, 1]);
        blend.run(
            device,
            queue,
            [WIDTH, 1, 1],
            (&a_d, &a_t, &a_a),
            (&b_d, &b_t, &b_a),
            (&out.0, &out.1, &out.2),
            settings,
        );
        let density = read(device, queue, &out.0);
        let temperature = read(device, queue, &out.1);
        let age = read(device, queue, &out.2);
        (density, temperature, age)
    };

    let settings = BlendSettings {
        on: true,
        mode: BlendMode::Mix,
        factor: 0.5,
        ..BlendSettings::default()
    };
    let (density, temperature, age) = run(settings);
    assert!(
        (density[0] - 0.7).abs() < 1.0e-4,
        "mix density {}",
        density[0]
    );
    assert!((density[1] - 0.3).abs() < 1.0e-4);
    // One density and none of the other, halfway, is half.
    assert!(
        (density[2] - 0.5).abs() < 1.0e-4,
        "mix of 1 and 0 {}",
        density[2]
    );
    assert!((temperature[0] - 0.4).abs() < 1.0e-4, "mix temperature");
    assert!((age[0] - 3.0).abs() < 1.0e-4, "mix age");

    let settings = BlendSettings {
        on: true,
        mode: BlendMode::Add,
        factor: 1.0,
        ..BlendSettings::default()
    };
    let (density, temperature, _) = run(settings);
    assert!(
        (density[0] - 1.0).abs() < 1.0e-4,
        "add clamps {}",
        density[0]
    );
    assert!((density[1] - 0.6).abs() < 1.0e-4, "add keeps under one");
    assert!((temperature[0] - 0.8).abs() < 1.0e-4, "add temperature");
}
