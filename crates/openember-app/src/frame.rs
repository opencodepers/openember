//! The frame build: input, one egui run, and the window frame that presents it.

use openember_ui::UiOutput;

use crate::app::{AppError, DrawOut, State};

impl State {
    pub(crate) fn raw_input(&mut self) -> egui::RawInput {
        if let (Some(winit), Some(window)) = (self.egui_winit.as_mut(), self.window.as_ref()) {
            return winit.take_egui_input(window);
        }
        // A headless shot can hold the pointer over a button, so its hover tip
        // is drawn in the picture.
        let events = match self.hover {
            Some(pos) => vec![egui::Event::PointerMoved(pos)],
            None => Vec::new(),
        };
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.size[0] as f32, self.size[1] as f32),
            )),
            events,
            max_texture_side: Some(8192),
            ..Default::default()
        }
    }

    pub(crate) fn run_frame(
        &mut self,
        raw_input: egui::RawInput,
    ) -> Result<(egui::FullOutput, UiOutput), AppError> {
        let ctx = self.egui_ctx.clone();
        let mut out = DrawOut::default();
        // A pointer press or a key press starts a gesture. The whole document
        // before the gesture is kept, so one slider drag is one undo step.
        let pressing = raw_input.events.iter().any(|event| match event {
            egui::Event::PointerButton { pressed, .. } => *pressed,
            egui::Event::Key { pressed, .. } => *pressed,
            _ => false,
        }) || self.egui_ctx.input(|input| input.pointer.any_down());
        if pressing {
            self.canvas.begin_gesture(&self.document);
        }
        let ui_started = std::time::Instant::now();
        let mut full = ctx.run_ui(raw_input, |ui| {
            out = self.draw_ui(ui);
        });
        let ui_ms = ui_started.elapsed().as_secs_f32() * 1000.0;
        self.last_ui_ms = ui_ms;
        self.timing.record_ui(ui_ms);
        let ui_output = UiOutput {
            viewport: out.ui_output.viewport,
            step: out.ui_output.step,
        };
        self.apply_draw(out)?;
        let active = ctx.input(|input| input.pointer.any_down() || !input.keys_down.is_empty());
        if self.canvas.finish_gesture(active, &self.document) {
            self.graph_dirty = true;
        }
        for (id, deltas) in &full.textures_delta.set {
            for delta in deltas {
                self.egui_renderer
                    .update_texture(&self.device, &self.queue, *id, delta);
            }
        }
        full.textures_delta.set.clear();
        Ok((full, ui_output))
    }

    pub(crate) fn request_redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    pub(crate) fn render(&mut self) -> Result<(), AppError> {
        let raw_input = self.raw_input();
        let (full, ui_output) = self.run_frame(raw_input)?;
        let egui::FullOutput {
            platform_output,
            textures_delta,
            shapes,
            ..
        } = full;
        if let (Some(winit), Some(window)) = (self.egui_winit.as_mut(), self.window.as_ref()) {
            winit.handle_platform_output(window, platform_output);
        }
        let pixels_per_point = self.egui_ctx.pixels_per_point();
        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        enum Next {
            Frame(wgpu::SurfaceTexture),
            Redraw,
            Fail,
        }
        let next = {
            let Some(gpu) = self.gpu.as_mut() else {
                return Ok(());
            };
            match gpu.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => Next::Frame(frame),
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    Next::Redraw
                }
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    let (width, height) = (gpu.config.width, gpu.config.height);
                    gpu.resize(width, height);
                    Next::Redraw
                }
                wgpu::CurrentSurfaceTexture::Validation => Next::Fail,
            }
        };
        let frame = match next {
            Next::Frame(frame) => frame,
            Next::Redraw => {
                self.request_redraw();
                return Ok(());
            }
            Next::Fail => {
                return Err(AppError::Surface("surface validation failed".to_string()));
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("openember frame"),
            });
        let (user_command_buffers, accumulating) =
            self.paint(&mut encoder, &view, &ui_output, &paint_jobs)?;
        self.queue.submit(
            user_command_buffers
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        self.queue.present(frame);
        for id in &textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        let frame_ms = self.timing.tick_frame();
        self.stats.finish_frame(frame_ms);
        let adjust = self.adaptive.update(frame_ms);
        if adjust != crate::stats::Adjust::Hold {
            self.apply_quality_notch();
        }
        if self.ui.playing || accumulating || self.seek_job.is_some() || self.is_interacting() {
            self.request_redraw();
        }
        Ok(())
    }
}
