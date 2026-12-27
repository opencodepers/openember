//! The AOV and render parity rows of 0.18.0 on the device: the Fuel tab and
//! pass, the Six Point pass, the two occlude rows, the Flames range, motion
//! blur and the motion vector blurs. Each case turns one row and compares the
//! pixels.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, SpriteInstance};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;
const N: u32 = 24;

fn grid() -> Grid {
    Grid {
        size: [N, N, N],
        cell_size: 0.06,
    }
}

struct Scene {
    volume: Volume,
    fuel: Vec<f32>,
}

/// A smoke sphere with a spatially varying velocity and an optional fuel
/// field. `temperature` scales the heat, `density` the smoke.
fn scene(temperature: f32, density: f32, fuel: f32) -> Scene {
    let grid = grid();
    let cells = grid.cell_count();
    let mut density_values = Vec::with_capacity(cells);
    let mut temperature_values = Vec::with_capacity(cells);
    let mut velocity_values = Vec::with_capacity(cells);
    let mut fuel_values = Vec::with_capacity(cells);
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
                density_values.push(inside * density);
                temperature_values.push(inside * temperature);
                let x_norm = x as f32 / nx as f32;
                velocity_values.push([inside * (0.2 + 8.0 * x_norm), inside * 0.5, 0.0]);
                fuel_values.push(inside * fuel);
            }
        }
    }
    Scene {
        volume: Volume {
            density: density_values,
            temperature: temperature_values,
            velocity: velocity_values.clone(),
        },
        fuel: fuel_values,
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

fn graded() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look
}

#[allow(clippy::too_many_arguments)]
fn shoot(
    gpu: &openember_gpu::HeadlessGpu,
    look: LookSettings,
    pass: Pass,
    scene: &Scene,
    sprites: &[SpriteInstance],
) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    renderer.set_pass(pass);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid(), &scene.volume)
        .expect("volume");
    renderer
        .set_fuel(&gpu.device, &gpu.queue, grid(), &scene.fuel)
        .expect("fuel");
    let pressure = vec![0.0; grid().cell_count()];
    renderer
        .set_aux(
            &gpu.device,
            &gpu.queue,
            grid(),
            &scene.volume.velocity,
            &pressure,
        )
        .expect("aux");
    renderer.set_sprites(&gpu.device, &gpu.queue, sprites);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("settings 0.18 target"),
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
        label: Some("settings 0.18 readback"),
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

fn differing(left: &[u8], right: &[u8]) -> usize {
    left.as_chunks::<4>()
        .0
        .iter()
        .zip(right.as_chunks::<4>().0.iter())
        .filter(|(a, b)| a != b)
        .count()
}

/// Camera eye and the direction from the volume centre towards it, the same
/// framing `VolumeRenderer::frame_camera` builds.
fn camera() -> (glam::Vec3, glam::Vec3) {
    let cell = 0.06;
    let extent = N as f32 * cell;
    let center = glam::Vec3::splat(0.5 * (N as f32 - 1.0) * cell);
    let offset = glam::Vec3::new(0.85, 0.55, 1.05) * extent;
    (center, offset.normalize())
}

#[test]
fn fuel_tab_and_pass_change_the_frame() {
    let Some(gpu) = gpu() else {
        return;
    };
    let fuel_scene = scene(0.0, 1.2, 1.8);
    let empty_fuel = scene(0.0, 1.2, 0.0);

    // The Fuel pass reads the live field: with no fuel it matches the empty
    // background, with fuel it is bright.
    let no_fuel = shoot(&gpu, graded(), Pass::Fuel, &empty_fuel, &[]);
    let with_fuel = shoot(&gpu, graded(), Pass::Fuel, &fuel_scene, &[]);
    let changed = differing(&no_fuel, &with_fuel);
    assert!(
        changed > 32,
        "the Fuel pass did not read the fuel field: {changed} pixels changed"
    );

    // The Fuel tab range changes the Fuel pass.
    let mut narrow = graded();
    narrow.fuel_range_max = 0.25;
    let narrow_pixels = shoot(&gpu, narrow, Pass::Fuel, &fuel_scene, &[]);
    assert!(
        differing(&with_fuel, &narrow_pixels) > 32,
        "the Fuel Range Max row did not change the Fuel pass"
    );
    let mut shifted = graded();
    shifted.fuel_range_min = 0.4;
    let shifted_pixels = shoot(&gpu, shifted, Pass::Fuel, &fuel_scene, &[]);
    assert!(
        differing(&with_fuel, &shifted_pixels) > 32,
        "the Fuel Range Min row did not change the Fuel pass"
    );

    // The Fuel tab drives the beauty pass: Render Fuel, Fuel Color, Fuel
    // Density Min Limit and Fuel Density Scale each change the frame.
    let off = shoot(&gpu, graded(), Pass::Beauty, &fuel_scene, &[]);
    let mut on_look = graded();
    on_look.render_fuel = 1;
    let on = shoot(&gpu, on_look, Pass::Beauty, &fuel_scene, &[]);
    assert!(
        differing(&off, &on) > 32,
        "Render Fuel did not change the beauty frame"
    );

    let mut blue = on_look;
    blue.fuel_color = [0.1, 0.35, 1.0];
    let blue_pixels = shoot(&gpu, blue, Pass::Beauty, &fuel_scene, &[]);
    assert!(
        differing(&on, &blue_pixels) > 32,
        "Fuel Color did not change the beauty frame"
    );

    let mut limited = on_look;
    limited.fuel_min_limit = 1.2;
    let limited_pixels = shoot(&gpu, limited, Pass::Beauty, &fuel_scene, &[]);
    assert!(
        differing(&on, &limited_pixels) > 32,
        "Fuel Density Min Limit did not change the beauty frame"
    );

    let mut scaled = on_look;
    scaled.fuel_density_scale = 3.0;
    let scaled_pixels = shoot(&gpu, scaled, Pass::Beauty, &fuel_scene, &[]);
    assert!(
        differing(&on, &scaled_pixels) > 32,
        "Fuel Density Scale did not change the beauty frame"
    );
}

#[test]
fn the_six_point_pass_is_a_real_shaded_pass() {
    let Some(gpu) = gpu() else {
        return;
    };
    let scene = scene(2.0, 1.6, 0.0);
    let six = shoot(&gpu, graded(), Pass::SixPoint, &scene, &[]);
    let beauty = shoot(&gpu, graded(), Pass::Beauty, &scene, &[]);
    let shaded = shoot(&gpu, graded(), Pass::Shaded, &scene, &[]);
    assert_eq!(Pass::SixPoint.label(), "Six Point");
    assert_eq!(Pass::SixPoint.id(), 9);
    assert!(
        differing(&six, &beauty) > 64,
        "the Six Point pass matched the beauty pass"
    );
    assert!(
        differing(&six, &shaded) > 64,
        "the Six Point pass matched the legacy Shaded pass"
    );
    let lit = six
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) > 20)
        .count();
    assert!(lit > 32, "the Six Point pass is black over the volume");
    let corner = &six[..4];
    assert_eq!(
        (corner[0], corner[1], corner[2], corner[3]),
        (0, 0, 0, 255),
        "the Six Point pass sits on a black opaque background"
    );
}

#[test]
fn particles_hide_the_volume_when_the_row_is_on() {
    let Some(gpu) = gpu() else {
        return;
    };
    let scene = scene(1.0, 1.6, 0.0);
    let (center, toward_eye) = camera();
    let sprite = SpriteInstance::new(
        (center + toward_eye * 1.0).to_array(),
        0.30,
        0.6,
        2.0,
        1.0,
        0.5,
    );
    let mut off_look = graded();
    off_look.particles_occlude_volume = 0;
    let off = shoot(&gpu, off_look, Pass::Beauty, &scene, &[sprite]);
    let mut on_look = off_look;
    on_look.particles_occlude_volume = 1;
    let on = shoot(&gpu, on_look, Pass::Beauty, &scene, &[sprite]);
    let changed = differing(&off, &on);
    assert!(
        changed > 64,
        "Particles Occlude Volume did not cut the volume behind the particle: {changed} pixels changed"
    );
}

#[test]
fn the_volume_hides_particles_when_the_row_is_on() {
    let Some(gpu) = gpu() else {
        return;
    };
    // Thin smoke in front of the particle: the density march reaches the
    // particle with partial transmittance, so the row changes its brightness.
    let scene = scene(0.0, 0.08, 0.0);
    let (center, toward_eye) = camera();
    let sprite = SpriteInstance::new(
        (center - toward_eye * 0.1).to_array(),
        0.16,
        0.6,
        12.0,
        1.0,
        0.4,
    );
    let mut off_look = graded();
    off_look.volume_occlude_particles = 0;
    let off = shoot(&gpu, off_look, Pass::Beauty, &scene, &[sprite]);
    let mut on_look = off_look;
    on_look.volume_occlude_particles = 1;
    let on = shoot(&gpu, on_look, Pass::Beauty, &scene, &[sprite]);
    let changed = differing(&off, &on);
    assert!(
        changed > 32,
        "Volume Occlude Particles did not dim the particle behind the smoke: {changed} pixels changed"
    );
}

#[test]
fn flames_range_rows_change_the_flames() {
    let Some(gpu) = gpu() else {
        return;
    };
    let scene = scene(4.0, 1.6, 0.0);
    let base = shoot(&gpu, graded(), Pass::Beauty, &scene, &[]);
    let mut minimum = graded();
    minimum.flames_range_min = 0.4;
    let minimum_pixels = shoot(&gpu, minimum, Pass::Beauty, &scene, &[]);
    assert!(
        differing(&base, &minimum_pixels) > 32,
        "Flames Range Min did not change the flames"
    );
    let mut base_look = graded();
    base_look.flames_range_min = 0.2;
    base_look.flames_range_max = 0.9;
    let base_band = shoot(&gpu, base_look, Pass::Beauty, &scene, &[]);
    let mut narrow = base_look;
    narrow.flames_range_max = 0.35;
    let narrow_pixels = shoot(&gpu, narrow, Pass::Beauty, &scene, &[]);
    assert!(
        differing(&base_band, &narrow_pixels) > 32,
        "Flames Range Max did not change the flames"
    );
}

#[test]
fn motion_vector_blur_rows_change_the_velocity_pass() {
    let Some(gpu) = gpu() else {
        return;
    };
    let scene = scene(1.0, 1.6, 0.0);
    let mut base_look = graded();
    base_look.velocity_scale = 4.0;
    let base = shoot(&gpu, base_look, Pass::Velocity, &scene, &[]);
    let mut outer_look = base_look;
    outer_look.mv_outer_blur = 4.0;
    let outer = shoot(&gpu, outer_look, Pass::Velocity, &scene, &[]);
    assert!(
        differing(&base, &outer) > 32,
        "MV Outer Blur did not change the velocity pass"
    );
    let mut inner_look = base_look;
    inner_look.mv_inner_blur = 4.0;
    let inner = shoot(&gpu, inner_look, Pass::Velocity, &scene, &[]);
    assert!(
        differing(&base, &inner) > 32,
        "MV Inner Blur did not change the velocity pass"
    );
}

#[test]
fn motion_blur_changes_the_beauty_frame() {
    let Some(gpu) = gpu() else {
        return;
    };
    let scene = scene(1.5, 1.6, 0.0);
    let base = graded();
    let sharp = shoot(&gpu, base, Pass::Beauty, &scene, &[]);
    let mut blurred_look = base;
    blurred_look.motion_blur = 1.5;
    let blurred = shoot(&gpu, blurred_look, Pass::Beauty, &scene, &[]);
    let changed = differing(&sharp, &blurred);
    assert!(
        changed > 32,
        "Motion Blur did not change the viewport frame: {changed} pixels changed"
    );
}

#[test]
fn a_default_look_keeps_the_0_18_rows_at_the_old_values() {
    let look = LookSettings::default();
    let pack = look.pack();
    assert_eq!(pack[328], 0.0, "render fuel starts off");
    assert_eq!(pack[329], 0.0, "fuel min limit starts at zero");
    assert_eq!(pack[330], 1.0, "fuel density scale starts at one");
    assert_eq!(pack[331], 0.0, "motion blur starts off");
    assert_eq!(pack[332], 0.0, "fuel range min starts at zero");
    assert_eq!(pack[333], 1.0, "fuel range max starts at one");
    assert_eq!(&pack[336..339], &[1.0, 0.55, 0.15], "fuel colour");
}

#[test]
fn the_solver_fuel_field_feeds_the_fuel_texture_and_pass() {
    let Some(gpu) = gpu() else {
        return;
    };
    let grid = grid();
    let cells = grid.cell_count();
    let scene = scene(0.0, 1.2, 1.8);
    let mut solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    solver.upload_fuel(&scene.fuel).expect("upload fuel");
    let read = solver.read_fuel().expect("read fuel");
    assert_eq!(read.len(), cells);
    let worst = read
        .iter()
        .zip(&scene.fuel)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        worst < 1.0e-4,
        "the solver main-grid fuel field did not keep the uploaded values: {worst}"
    );

    let mut with_fuel = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    with_fuel.set_look(graded());
    with_fuel.set_pass(Pass::Fuel);
    with_fuel
        .set_volume(&gpu.device, &gpu.queue, grid, &scene.volume)
        .expect("volume");
    with_fuel.set_fuel_gpu(&gpu.device, solver.fuel_texture());
    let lit = openember_render::render_to_buffer(
        &gpu.device,
        &gpu.queue,
        &mut with_fuel,
        WIDTH,
        HEIGHT,
        &settings(),
        1,
    )
    .expect("pixels");

    let mut without = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    without.set_look(graded());
    without.set_pass(Pass::Fuel);
    without
        .set_volume(&gpu.device, &gpu.queue, grid, &scene.volume)
        .expect("volume");
    let dark = openember_render::render_to_buffer(
        &gpu.device,
        &gpu.queue,
        &mut without,
        WIDTH,
        HEIGHT,
        &settings(),
        1,
    )
    .expect("pixels");
    assert!(
        differing(&lit, &dark) > 32,
        "the solver fuel texture did not reach the Fuel pass"
    );
}

/// v0.43.0 render parity rows reach the pixels: the density ramp, the scatter
/// colour and the anisotropy each change the same frame, and their defaults
/// keep the old image.
#[test]
fn density_ramp_scatter_colour_and_anisotropy_change_the_frame() {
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
    let scene = scene(1.5, 1.0, 0.5);
    let base = shoot(&gpu, graded(), Pass::Beauty, &scene, &[]);
    // White scatter, zero anisotropy and no ramps pack as the default look.
    let mut same = graded();
    same.scatter_color = [1.0, 1.0, 1.0];
    same.scatter_anisotropy = 0.0;
    same.density_ramp_on = 0;
    let again = shoot(&gpu, same, Pass::Beauty, &scene, &[]);
    assert_eq!(base, again, "the default rows must not move a pixel");

    let mut ramp = graded();
    ramp.density_ramp_on = 1;
    ramp.density_ramp = [
        [0.9, 0.1, 0.1, 0.0],
        [0.1, 0.9, 0.2, 0.35],
        [0.1, 0.2, 0.9, 0.70],
        [1.0, 1.0, 1.0, 1.0],
    ];
    let lit = shoot(&gpu, ramp, Pass::Beauty, &scene, &[]);
    assert!(
        differing(&base, &lit) > 32,
        "the density ramp did not reach the pixels"
    );

    let mut tint = graded();
    tint.scatter_color = [0.1, 0.5, 1.0];
    let lit = shoot(&gpu, tint, Pass::Beauty, &scene, &[]);
    assert!(
        differing(&base, &lit) > 32,
        "the scatter colour did not reach the pixels"
    );

    let mut phase = graded();
    phase.scatter_anisotropy = 0.7;
    let lit = shoot(&gpu, phase, Pass::Beauty, &scene, &[]);
    assert!(
        differing(&base, &lit) > 32,
        "the anisotropy did not reach the pixels"
    );
}
