//! The headless capture: a frame drawn into an offscreen texture, saved as pixels.

use crate::app::{AppError, State};

impl State {
    /// Draws `frames` full frames into an offscreen target so the Performance
    /// panel has a full capture, aggregate rows and 120-frame sparklines.
    pub(crate) fn warm_profiler(
        &mut self,
        width: u32,
        height: u32,
        frames: u32,
    ) -> Result<(), AppError> {
        let (width, height) = (width.max(1), height.max(1));
        self.size = [width, height];
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("profiler warm target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        for step in 0..frames {
            let mut input = self.raw_input();
            input.time = Some(step as f64);
            let (full, output) = self.run_frame(input)?;
            let jobs = self
                .egui_ctx
                .tessellate(full.shapes, self.egui_ctx.pixels_per_point());
            for id in &full.textures_delta.free {
                self.egui_renderer.free_texture(id);
            }
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("profiler warm frame"),
                });
            let (buffers, _) = self.paint(&mut encoder, &view, &output, &jobs)?;
            let index = self
                .queue
                .submit(buffers.into_iter().chain(std::iter::once(encoder.finish())));
            let _ = self.device.poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            });
        }
        Ok(())
    }

    /// Draws one frame into an offscreen texture and returns its RGBA8 pixels.
    /// No window and no surface are needed.
    pub(crate) fn capture(&mut self, width: u32, height: u32) -> Result<Vec<u8>, AppError> {
        let (width, height) = (width.max(1), height.max(1));
        self.size = [width, height];
        // Two frames so the panels lay out. The times step forward so the
        // egui window fade-in finishes and the saved window is opaque.
        for step in 0..2 {
            let mut input = self.raw_input();
            input.time = Some(step as f64);
            self.run_frame(input)?;
        }
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui shot target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let bytes_per_row = (width * 4).div_ceil(256) * 256;
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui shot readback"),
            size: bytes_per_row as u64 * height as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // One frame painted and waited on, so the stats chip in the saved frame
        // shows measured figures instead of zeros.
        let started = std::time::Instant::now();
        let mut warm_input = self.raw_input();
        warm_input.time = Some(2.0);
        let (warm_full, warm_out) = self.run_frame(warm_input)?;
        let warm_jobs = self
            .egui_ctx
            .tessellate(warm_full.shapes, self.egui_ctx.pixels_per_point());
        for id in &warm_full.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        let mut warm_encoder =
            self.device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("ui shot warm"),
                });
        let (warm_buffers, _) = self.paint(&mut warm_encoder, &view, &warm_out, &warm_jobs)?;
        let warm_index = self.queue.submit(
            warm_buffers
                .into_iter()
                .chain(std::iter::once(warm_encoder.finish())),
        );
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(warm_index),
            timeout: None,
        });
        self.stats
            .finish_frame(started.elapsed().as_secs_f32() * 1000.0);
        // The frame that is saved, with the chip reading those figures.
        let mut saved_input = self.raw_input();
        saved_input.time = Some(3.0);
        let (full, ui_output) = self.run_frame(saved_input)?;
        let egui::FullOutput {
            textures_delta,
            shapes,
            ..
        } = full;
        let pixels_per_point = self.egui_ctx.pixels_per_point();
        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ui shot"),
            });
        let (user_command_buffers, _) = self.paint(&mut encoder, &view, &ui_output, &paint_jobs)?;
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
        let index = self.queue.submit(
            user_command_buffers
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        let slice = readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| AppError::Surface(error.to_string()))?;
        receiver
            .recv()
            .map_err(|error| AppError::Surface(error.to_string()))?
            .map_err(|error| AppError::Surface(format!("{error:?}")))?;
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        {
            let mapped = slice
                .get_mapped_range()
                .map_err(|error| AppError::Surface(error.to_string()))?;
            for row in mapped.chunks_exact(bytes_per_row as usize) {
                rgba.extend_from_slice(&row[..(width * 4) as usize]);
            }
        }
        readback.unmap();
        for id in &textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        Ok(rgba)
    }
}
