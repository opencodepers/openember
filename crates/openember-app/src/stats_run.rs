//! Headless frame timings: run a few frames and print the figures.
//!
//! It runs the same frame the window runs, without a window or a display, and
//! prints one line a table can be collected from.

use crate::app::{Parts, ShotView, State};

/// Pixels of the frames the timing run draws.
const SIZE: [u32; 2] = [640, 360];

/// Reads `--stats <frames>`. None when the arguments do not ask for a run.
pub fn parse(args: &[String]) -> Option<u32> {
    let at = args.iter().position(|arg| arg == "--stats")?;
    args.get(at + 1)?.trim().parse().ok()
}

/// Runs `frames` frames and prints the measured figures.
pub fn run(frames: u32) -> Result<(), String> {
    let gpu = openember_gpu::headless().map_err(|error| error.to_string())?;
    let software_adapter = openember_gpu::adapter_is_software(&gpu.adapter_info);
    let forced_cpu = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    let cpu_mode = software_adapter || forced_cpu;
    let cpu_notice = crate::startup::cpu_notice_for(software_adapter, forced_cpu);
    let parts = Parts {
        device: gpu.device,
        queue: gpu.queue,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        size: SIZE,
        adapter_name: gpu.adapter_info.name,
        cpu_mode,
        cpu_notice,
        frame: None,
    };
    let mut state = State::new_headless(parts, ShotView::Viewport).map_err(|e| e.to_string())?;
    let target = state.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("stats target"),
        size: wgpu::Extent3d {
            width: SIZE[0],
            height: SIZE[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: state.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    // Enough frames that the first, unsampled one does not set the figures.
    for _ in 0..frames.max(1) {
        let started = std::time::Instant::now();
        let input = state.raw_input();
        let (full, ui_output) = state.run_frame(input).map_err(|e| e.to_string())?;
        let pixels_per_point = state.egui_ctx.pixels_per_point();
        let jobs = state.egui_ctx.tessellate(full.shapes, pixels_per_point);
        let mut encoder = state
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("stats frame"),
            });
        let (buffers, _) = state
            .paint(&mut encoder, &view, &ui_output, &jobs)
            .map_err(|e| e.to_string())?;
        let index = state
            .queue
            .submit(buffers.into_iter().chain(std::iter::once(encoder.finish())));
        state
            .device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| error.to_string())?;
        state
            .stats
            .finish_frame(started.elapsed().as_secs_f32() * 1000.0);
    }
    let cells = state.grid.cell_count() as u64;
    let lines = state
        .stats
        .lines(state.grid.size[0], state.particle_count, cells * 4 * 6, "");
    println!("openember: stats {}", lines.join(" | "));
    println!("openember: {}", state.timing_line());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stats_flag_is_read() {
        let args: Vec<String> = ["--stats", "5"]
            .iter()
            .map(|value| value.to_string())
            .collect();
        assert_eq!(parse(&args), Some(5));
        assert_eq!(parse(&[]), None);
    }
}
