//! Every pass writes different pixels for the same frame.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, VolumeRenderer};

const SIZE: u32 = 16;

fn frame(gpu: &openember_gpu::HeadlessGpu, pass: Pass) -> Vec<u8> {
    let grid = Grid {
        size: [SIZE, SIZE, SIZE],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let mut velocity = vec![[0.0f32; 3]; cells];
    let mut pressure = vec![0.0f32; cells];
    let nx = SIZE as usize;
    for z in 0..nx {
        for y in 0..nx {
            for x in 0..nx {
                let index = (z * nx + y) * nx + x;
                // A column of smoke that cools as it rises.
                let in_column = (4..12).contains(&x) && (4..12).contains(&z) && y >= 3;
                if in_column {
                    volume.density[index] = 0.4 + y as f32 * 0.05;
                    volume.temperature[index] = 3.0 - y as f32 * 0.1;
                    velocity[index] = [0.0, 1.0 + y as f32 * 0.1, 0.0];
                    pressure[index] = (x as f32 - 8.0) * 0.1;
                }
            }
        }
    }
    volume.velocity = velocity.clone();
    let mut look = LookSettings::fire();
    look.velocity_scale = 2.0;
    look.pressure_scale = 1.0;
    let settings = RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 1.0,
        smoke_sigma: 5.0,
        emission: 1.0,
        fire_threshold: 1.0,
        zoom: 1.0,
        detail: 0.5,
        solid: 0,
    };
    let mut renderer =
        VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
            .expect("renderer");
    renderer.set_look(look);
    renderer.set_pass(pass);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    renderer
        .set_aux(&gpu.device, &gpu.queue, grid, &velocity, &pressure)
        .expect("aux");
    let fuel: Vec<f32> = volume
        .density
        .iter()
        .map(|density| density * 0.8 + 0.05)
        .collect();
    renderer
        .set_fuel(&gpu.device, &gpu.queue, grid, &fuel)
        .expect("fuel");
    assert_eq!(renderer.pass(), pass);
    openember_render::render_to_buffer(&gpu.device, &gpu.queue, &mut renderer, 64, 64, &settings, 1)
        .expect("pixels")
}

/// The velocity pass reads the solver field: a column that rises in +y shows
/// green as its strongest channel, and only over the gas.
#[test]
fn the_velocity_pass_is_non_zero_and_points_where_the_gas_moves() {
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
    let velocity = frame(&gpu, Pass::Velocity);
    let density = frame(&gpu, Pass::Density);
    // The data passes sit on the look background, so a gas pixel is one the
    // smoke brightens above that background.
    let corner = &density.as_chunks::<4>().0[0];
    let floor = u32::from(corner[0]) + 24;
    let column: Vec<(&[u8; 4], &[u8; 4])> = velocity
        .as_chunks::<4>()
        .0
        .iter()
        .zip(density.as_chunks::<4>().0.iter())
        .filter(|(_, smoke)| u32::from(smoke[0]) > floor)
        .collect();
    assert!(
        column.len() > 64,
        "the smoke column must cover some pixels: {}",
        column.len()
    );
    let nonzero = column
        .iter()
        .filter(|(flow, _)| u32::from(flow[0]) + u32::from(flow[1]) + u32::from(flow[2]) > 30)
        .count();
    assert!(nonzero > column.len() / 2, "velocity is empty over the gas");
    let rising = column
        .iter()
        .filter(|(flow, _)| flow[1] > flow[0] && flow[1] > flow[2])
        .count();
    assert!(
        rising * 5 > column.len() * 4,
        "only {rising} of {} gas pixels point up",
        column.len()
    );
}

#[test]
fn each_pass_writes_its_own_pixels() {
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
    let frames: Vec<(Pass, Vec<u8>)> = Pass::ALL
        .into_iter()
        .map(|pass| (pass, frame(&gpu, pass)))
        .collect();

    // Beauty is opaque and not empty.
    let beauty = &frames[0].1;
    assert_eq!(beauty.len(), 64 * 64 * 4);
    assert!(beauty.iter().any(|&value| value > 0), "beauty is black");
    assert!(
        beauty
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255),
        "beauty must stay opaque"
    );

    // Matte and depth cut out the background.
    for (pass, pixels) in &frames {
        if pass.is_cutout() {
            assert!(
                pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] < 255),
                "{} has no transparent pixel",
                pass.name()
            );
        }
    }

    // No two passes agree on the whole frame.
    for (index, (name, left)) in frames.iter().enumerate() {
        for (other, right) in frames.iter().skip(index + 1) {
            assert_ne!(
                left,
                right,
                "{} and {} wrote the same pixels",
                name.name(),
                other.name()
            );
        }
    }
}

/// The four Render view dropdowns (Combined, Motion Vector, Six Point, Data)
/// each show a real, non-empty image of the same simulation, and no two agree.
/// The mapping mirrors `PassKind::view_pass`: Combined keeps the native pass,
/// the other kinds show Velocity, SixPoint and Density.
#[test]
fn the_four_dropdown_passes_render_non_empty_distinct_images() {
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
    let dropdowns = [
        ("Combined", Pass::Beauty),
        ("Motion Vector", Pass::Velocity),
        ("Six Point", Pass::SixPoint),
        ("Data", Pass::Density),
    ];
    let images: Vec<(&str, Vec<u8>)> = dropdowns
        .iter()
        .map(|(label, pass)| (*label, frame(&gpu, *pass)))
        .collect();
    for (label, pixels) in &images {
        assert_eq!(pixels.len(), 64 * 64 * 4, "{label} size");
        assert!(pixels.iter().any(|&value| value > 0), "{label} is empty");
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] == 255),
            "{label} has no opaque pixel"
        );
    }
    for (index, (label, left)) in images.iter().enumerate() {
        for (other, right) in images.iter().skip(index + 1) {
            assert_ne!(left, right, "{label} and {other} wrote the same image");
        }
    }
}
