//! Painting one frame: the 3D viewport first, then the egui shapes over it.

use openember_graph::{NodeId, NodeKind};
use openember_render::{RenderSettings, SAMPLE_BUDGET};
use openember_ui::{ScenePreset, UiOutput};

use crate::app::{AppError, RenderKey, State, ViewMode, needs_reset};

impl State {
    /// True when a floating egui window is open over the viewport. Viewport
    /// gizmos are appended after the egui paint jobs, so they must be hidden
    /// while one of these windows is up or they draw over its controls.
    pub(crate) fn floating_window_open(&self) -> bool {
        self.profiler_panel_open
            || self.render_settings_open
            || self.statistics_open
            || self.shortcuts.open
            || self.hotkeys.open
            || self.preferences_ui.open
            || self.palette.open.is_some()
            || self.queue_ui.open
            || self.project_manager.open
            || self.library.open
            || self.variations.open
            || self.export.open
            || self.start_state
    }

    /// Reads the solver volume and rebuilds the Preview tab's channel tiles
    /// when the Preview tab is up and the frame or grid changed.
    pub(crate) fn refresh_preview(&mut self) {
        if self.preview.tiles.is_some()
            && self.preview.frame == Some(self.ui.frame)
            && self.preview.resolution == Some(self.grid.size[0])
        {
            return;
        }
        let Ok(volume) = self.solver.read_volume() else {
            return;
        };
        let tiles = crate::preview_channels::ChannelTiles::from_volume(&volume, self.grid.size);
        if tiles.width == 0 {
            return;
        }
        let [density, temperature, velocity] = tiles.images();
        let options = egui::TextureOptions::NEAREST;
        let ctx = self.egui_ctx.clone();
        let set = |slot: &mut Option<egui::TextureHandle>, name: &str, image: egui::ColorImage| {
            match slot {
                Some(handle) => handle.set(image, options),
                None => *slot = Some(ctx.load_texture(name, image, options)),
            }
        };
        let preview = &mut self.preview;
        set(&mut preview.density_tex, "preview_density", density);
        set(
            &mut preview.temperature_tex,
            "preview_temperature",
            temperature,
        );
        set(&mut preview.velocity_tex, "preview_velocity", velocity);
        preview.tiles = Some(tiles);
        preview.frame = Some(self.ui.frame);
        preview.resolution = Some(self.grid.size[0]);
        // The new textures upload on the next egui frame, so ask for one.
        self.request_redraw();
    }

    pub(crate) fn paint(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        ui_output: &UiOutput,
        paint_jobs: &[egui::ClippedPrimitive],
    ) -> Result<(Vec<wgpu::CommandBuffer>, bool), AppError> {
        if self.viewport_tab == crate::app::ViewportTab::Preview && self.mode == ViewMode::Viewport
        {
            self.refresh_preview();
        }
        // The colour nodes wired into the Render node colour this frame, so a
        // ramp edit shows without reloading the scene.
        let mut look = self.ui.look;
        crate::scene_map::apply(&self.document.graph, &mut look);
        if let Some(id) = crate::render_sync::render_node(&self.document)
            && let Some(openember_graph::NodeKind::Render(params)) =
                self.document.graph.node(id).map(|node| &node.kind)
        {
            let root = crate::mesh_root::root_for(self.document_path.as_deref());
            let hdr_slot = egui::Id::unique("sky_hdr_error_message");
            match crate::look_map::apply_sky_hdr(params, Some(&root), &mut look) {
                Ok(_) => {
                    // A fixed or cleared HDR path retires only its own error.
                    let previous = self.egui_ctx.data(|data| data.get_temp::<String>(hdr_slot));
                    if let Some(previous) = previous {
                        if self.menu.message.as_deref() == Some(previous.as_str()) {
                            self.menu.message = None;
                        }
                        self.egui_ctx
                            .data_mut(|data| data.remove_temp::<String>(hdr_slot));
                    }
                }
                Err(error) => {
                    // A missing or wrong-format HDR must not leave an old sky
                    // on or let old bands paint when the Scene ground is off.
                    look.sky_hdr_on = 0;
                    look.sky_top = [0.05, 0.09, 0.20];
                    look.sky_horizon = [0.42, 0.30, 0.32];
                    look.sky_bottom = [0.03, 0.03, 0.05];
                    look.sky_strength = 0.0;
                    let message = error.to_string();
                    let previous = self.egui_ctx.data(|data| data.get_temp::<String>(hdr_slot));
                    if previous.as_deref() != Some(message.as_str()) {
                        self.menu.message = Some(message.clone());
                        self.egui_ctx
                            .data_mut(|data| data.insert_temp(hdr_slot, message));
                    }
                }
            }
        }
        crate::colour_map::apply_document(&self.document.graph, &mut look);
        // Timeline camera keys win over the static Camera-node lens/placement.
        let timeline = self.document.timeline.clone();
        crate::keyed_params::apply_camera_keys(&timeline, self.ui.frame as u32, &mut look);
        self.ui.look = look;
        let pixels_per_point = self.egui_ctx.pixels_per_point();
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.size[0], self.size[1]],
            pixels_per_point,
        };
        let width = self.size[0] as f32;
        let height = self.size[1] as f32;
        let viewport = egui::Rect::from_min_max(
            egui::pos2(
                ui_output.viewport.min.x * pixels_per_point,
                ui_output.viewport.min.y * pixels_per_point,
            ),
            egui::pos2(
                ui_output.viewport.max.x * pixels_per_point,
                ui_output.viewport.max.y * pixels_per_point,
            ),
        )
        .intersect(egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(width, height),
        ));
        let draw_scene =
            self.mode == ViewMode::Viewport && viewport.width() >= 1.0 && viewport.height() >= 1.0;

        let points = egui::Rect::from_min_max(
            egui::pos2(
                viewport.min.x / pixels_per_point,
                viewport.min.y / pixels_per_point,
            ),
            egui::pos2(
                viewport.max.x / pixels_per_point,
                viewport.max.y / pixels_per_point,
            ),
        );
        if draw_scene {
            self.drag_colliders(points);
            self.view_controls(points);
            // A held pointer or wheel over the viewport (orbit, pan, zoom or a
            // gizmo drag) counts as interaction, so the renderer can use the
            // picked interactive resolution and return to full quality when
            // the motion stops.
            let pointer_busy = self.egui_ctx.input(|input| {
                let inside = input
                    .pointer
                    .hover_pos()
                    .or(input.pointer.interact_pos())
                    .is_some_and(|pos| points.contains(pos));
                let wheel = input.smooth_scroll_delta != egui::Vec2::ZERO;
                inside && (input.pointer.any_down() || wheel)
            });
            if pointer_busy {
                self.mark_interacting();
            }
        }
        // The Scene tab is the only tab with the view overlays; the render and
        // export tabs show the plain image.
        let view_options = if self.viewport_tab == crate::app::ViewportTab::Scene {
            self.library.settings.view
        } else {
            crate::scene_view::bare()
        };
        let mut jobs: Vec<egui::ClippedPrimitive> = paint_jobs.to_vec();
        let overlay_camera = self.overlay_camera(points);
        // Floating windows (Performance, Render Settings, palettes, dialogs)
        // paint before these appended jobs; keep the viewport gizmos from
        // drawing on top of their controls.
        if draw_scene && !self.floating_window_open() {
            let colliders = crate::collider_gizmo::shapes(&self.document.graph);
            let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
            jobs.extend(crate::collider_gizmo::jobs(
                &self.egui_ctx,
                &colliders,
                &overlay_camera,
                points,
                Some(&mesh_root),
            ));
            jobs.extend(crate::mask_gizmo::jobs(
                &self.egui_ctx,
                &self.document.graph,
                self.selected_node,
                crate::mask_gizmo::View {
                    camera: &overlay_camera,
                    rect: points,
                },
            ));
            let mask_volume = if view_options.masking {
                self.solver.read_volume().ok()
            } else {
                None
            };
            let (shapes, entities) = crate::scene_view::scene_lists(&self.document.graph);
            let grid_boxes = self.grid_boxes();
            let domain_boxes = if self.ui.domain_view == openember_ui::DomainView::Boxes {
                self.domain_boxes()
            } else {
                Vec::new()
            };
            let scene = crate::scene_view::Scene {
                grid: self.grid,
                shapes: &shapes,
                entities: &entities,
                volume: mask_volume.as_ref(),
                grids: &grid_boxes,
                domains: &domain_boxes,
            };
            jobs.extend(crate::scene_view::jobs(
                &self.egui_ctx,
                &view_options,
                &overlay_camera,
                points,
                &scene,
            ));
            if self.ui.look.rotation_gizmo > 0
                && self.viewport_tab == crate::app::ViewportTab::Scene
            {
                jobs.extend(crate::rotation_gizmo::jobs(
                    &self.egui_ctx,
                    self.grid,
                    &overlay_camera,
                    points,
                ));
            }
            jobs.extend(crate::force_gizmo::jobs(
                &self.egui_ctx,
                &self.document.graph,
                self.selected_node,
                &overlay_camera,
                points,
            ));
            jobs.extend(crate::mesh_gizmo::jobs(
                &self.egui_ctx,
                &self.document.graph,
                &overlay_camera,
                points,
            ));
        }

        let mut accumulated = self.renderer.samples();
        let mut render_wait_ms = 0.0f32;
        let mut render_passes = [0.0f32; openember_core::ProfilePass::COUNT];
        if draw_scene {
            let interacting = self.is_interacting();
            let choice = self.library.settings.preferences.interactive_scale;
            self.renderer
                .set_render_scale(if interacting { choice.scale() } else { 1.0 });
            self.renderer.set_orbit(self.ui.yaw, self.ui.pitch);
            self.renderer.set_orbit_roll(self.ui.roll);
            self.renderer.set_pass(self.pass);
            self.ui.look.pass = self.pass.id();
            if self.pass == openember_render::Pass::Beauty {
                if let Some(volume) = self.domain_volume.as_ref() {
                    // The domain runtime owns the composite, picked domain or
                    // empty box view: upload it through the CPU snapshot path.
                    self.renderer
                        .set_volume(&self.device, &self.queue, self.grid, volume)?;
                } else if let crate::solver::AppSolver::Gpu(solver) = &self.solver {
                    self.renderer.set_volume_gpu(
                        &self.device,
                        self.grid,
                        solver.density_texture(),
                        solver.temperature_texture(),
                    )?;
                } else {
                    // The CPU solver owns host fields: upload a snapshot each
                    // frame through the same path the domain runtime uses.
                    let volume = self
                        .solver
                        .read_volume()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    self.renderer
                        .set_volume(&self.device, &self.queue, self.grid, &volume)?;
                }
                if let Some(age) = self
                    .domain_age
                    .as_ref()
                    .filter(|_| self.domain_volume.is_some())
                {
                    self.renderer
                        .set_age(&self.device, &self.queue, self.grid, age)?;
                } else if let crate::solver::AppSolver::Gpu(solver) = &self.solver {
                    self.renderer
                        .set_age_gpu(&self.device, solver.age_texture());
                } else {
                    let age = self
                        .solver
                        .read_age()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    self.renderer
                        .set_age(&self.device, &self.queue, self.grid, &age)?;
                }
                if let crate::solver::AppSolver::Gpu(solver) = &self.solver {
                    self.renderer
                        .set_fuel_gpu(&self.device, solver.fuel_texture());
                } else {
                    let fuel = self
                        .solver
                        .read_fuel()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    self.renderer
                        .set_fuel(&self.device, &self.queue, self.grid, &fuel)?;
                }
                // A Blend node folds its second volume into the beauty pass
                // and the shadow pass at once.
                if let Some(crate::solver::AppSolver::Gpu(second)) = &self.second {
                    self.renderer.set_second_volume_gpu(
                        self.grid,
                        second.density_texture(),
                        second.temperature_texture(),
                        second.age_texture(),
                    );
                } else {
                    self.renderer.clear_second_volume();
                }
                if let Some(settings) = crate::blend_map::settings(&self.document.graph) {
                    self.renderer.set_blend(&self.device, &self.queue, settings);
                }
                // The particle emitters draw as camera-facing sprites over the
                // volume, coloured by the same ramp the volume reads.
                let show_particles = self.library.settings.view.particles;
                let cell = self.grid.cell_size;
                let bounds = [
                    cell * self.grid.size[0] as f32 * 0.5,
                    cell * self.grid.size[1] as f32 * 0.5,
                    cell * self.grid.size[2] as f32 * 0.5,
                ];
                let sprites = crate::sprite_map::sprites_with_bounds(
                    &self.document.graph,
                    self.ui.frame as f32 * self.ui.sim.dt,
                    show_particles,
                    Some(bounds),
                );
                self.particle_count = sprites.as_ref().map(|list| list.len()).unwrap_or(0);
                if let Some(list) = sprites {
                    self.renderer.set_sprites(&self.device, &self.queue, &list);
                } else {
                    self.renderer.clear_sprites();
                }
            } else {
                // A data pass needs the velocity and the pressure, which the
                // density and temperature textures do not carry. When the
                // domain runtime runs, use its composited/picked volume and
                // pressure so the pass matches the domain view; otherwise read
                // the single solver's fields back once.
                let (volume, pressure) = if let Some(volume) = self.domain_volume.as_ref() {
                    let pressure = self
                        .domain_pressure
                        .clone()
                        .unwrap_or_else(|| vec![0.0; self.grid.cell_count()]);
                    (volume.clone(), pressure)
                } else {
                    let volume = self
                        .solver
                        .read_volume()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    let pressure = self
                        .solver
                        .pressure()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    (volume, pressure)
                };
                self.renderer
                    .set_volume(&self.device, &self.queue, self.grid, &volume)?;
                let scale = openember_render::pressure_scale(&pressure);
                self.renderer.set_aux(
                    &self.device,
                    &self.queue,
                    self.grid,
                    &volume.velocity,
                    &pressure,
                )?;
                if let Some(age) = self
                    .domain_age
                    .as_ref()
                    .filter(|_| self.domain_volume.is_some())
                {
                    self.renderer
                        .set_age(&self.device, &self.queue, self.grid, age)?;
                } else if let crate::solver::AppSolver::Gpu(solver) = &self.solver {
                    self.renderer
                        .set_age_gpu(&self.device, solver.age_texture());
                } else {
                    let age = self
                        .solver
                        .read_age()
                        .map_err(|error| AppError::Simulation(error.to_string()))?;
                    self.renderer
                        .set_age(&self.device, &self.queue, self.grid, &age)?;
                }
                let fuel = self
                    .solver
                    .read_fuel()
                    .map_err(|error| AppError::Simulation(error.to_string()))?;
                self.renderer
                    .set_fuel(&self.device, &self.queue, self.grid, &fuel)?;
                self.ui.look.velocity_scale = 4.0;
                self.ui.look.pressure_scale = scale;
            }
            // A Camera node drives the lens: its angle sets the field of view and
            // its length sets how far back the eye stands, so a long lens is flat
            // and a wide lens shows depth.
            let scene = crate::scene_map::scene_of(&self.document.graph);
            let lens = scene.camera.clone().filter(|camera| camera.enabled);
            let key = RenderKey::new(&self.ui, self.grid).with_target(self.document.camera.target);
            let reset = needs_reset(self.last_key.as_ref(), &key);
            let paused = !self.ui.playing;
            let mut settings = RenderSettings {
                exposure: self.ui.render.exposure,
                white_point: self.ui.render.white_point,
                bloom: self.ui.render.bloom,
                bloom_threshold: self.ui.render.bloom_threshold,
                smoke_sigma: self.ui.render.smoke_sigma,
                emission: self.ui.render.emission,
                fire_threshold: self.ui.render.fire_threshold,
                zoom: self.effective_lens_zoom(),
                detail: self.ui.render.detail
                    * crate::stats::detail_scale(self.adaptive.notch())
                    * crate::scene_view::quality(&view_options).scale(),
                solid: match self.ui.preset {
                    ScenePreset::Candle => 1,
                    ScenePreset::Chimney => 2,
                    _ => 0,
                },
            };
            // Exposure comes from the tone curve first, then the camera, then
            // the Render node, so the node the scene was built with wins.
            if let Some(tone) = &scene.tone {
                settings.exposure = tone.exposure;
            } else if let Some(camera) = &lens {
                settings.exposure = camera.exposure;
            }
            let distance = crate::camera::distance(self.grid, self.ui.zoom);
            let mut look = self.ui.look;
            // A lower render quality keeps fewer lights, so the march does less.
            let lights = crate::scene_view::quality(&view_options).lights();
            for light in look.lights.iter_mut().skip(lights) {
                *light = openember_render::LookLight::OFF;
            }
            // The Scene view switches: the Simulation toggle and the unlit mode.
            self.renderer.set_view(
                crate::scene_view::density_scale(&view_options),
                view_options.unlit,
            );
            self.renderer.set_fov_degrees(self.effective_fov());
            let (focus, strength) = match &lens {
                Some(camera) => (
                    camera.focus_distance.max(0.1),
                    crate::camera::dof(
                        distance,
                        camera.focal_length,
                        2.0 / camera.aperture.max(0.7),
                    )
                    .1,
                ),
                None => crate::camera::dof(distance, self.ui.focal_length, self.ui.aperture),
            };
            look.dof_focus = focus;
            look.dof_strength = strength;
            self.document.camera = crate::camera::saved_camera(
                self.ui.yaw,
                self.ui.pitch,
                self.ui.zoom,
                self.ui.focal_length,
                self.ui.aperture,
                false,
                self.grid,
                self.document.camera.target,
            );
            // The panel may have changed a render row: keep the Render node of
            // the project in step, so the saved file holds what is on screen.
            crate::render_sync::store_into_document(&mut self.document, &look);
            crate::render_sync::store_render_resolution(
                &mut self.document,
                self.ui.render.render_resolution,
            );
            // Everything up to here is volume work: the uploads, the blend and
            // the sprite list. The render call below is timed on its own.
            let volume_started = std::time::Instant::now();
            self.renderer.set_look(look);
            self.renderer.set_camera_target(self.document.camera.target);
            let volume_ms = volume_started.elapsed().as_secs_f32() * 1000.0;
            let render_started = std::time::Instant::now();
            accumulated = self.renderer.render(
                &self.device,
                &self.queue,
                encoder,
                view,
                Some([
                    viewport.min.x,
                    viewport.min.y,
                    viewport.width(),
                    viewport.height(),
                ]),
                [self.size[0], self.size[1]],
                viewport.width() / viewport.height(),
                (self.ui.frame & u64::from(u32::MAX)) as u32,
                &settings,
                reset,
                paused,
            );
            // Wait for the render before the clock stops, so this row is the
            // render's own time and the rows add up to the frame.
            let _ = self.device.poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            });
            let render_ms = render_started.elapsed().as_secs_f32() * 1000.0;
            render_wait_ms = render_ms;
            render_passes = self.renderer.profile_times();
            self.stats
                .record(self.timing.mean_step_ms(), volume_ms, render_ms);
            self.ui.samples = accumulated;
            self.last_key = Some(key);
        } else {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("empty frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        let ui_submit_started = std::time::Instant::now();
        let user_command_buffers =
            self.egui_renderer
                .update_buffers(&self.device, &self.queue, encoder, &jobs, &screen);
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.egui_renderer
                .render(&mut pass.forget_lifetime(), &jobs, &screen);
        }
        let ui_submit_ms = ui_submit_started.elapsed().as_secs_f32() * 1000.0;
        let mut record = self.pending_profile.take().unwrap_or_else(|| {
            openember_core::FrameRecord::new(
                self.ui.frame,
                self.grid.size,
                self.solver.threads(),
                self.solver.profile_device(&self.adapter_name),
                self.solver.last_substeps(),
            )
        });
        for pass in [
            openember_core::ProfilePass::SelfShadow,
            openember_core::ProfilePass::Particles,
            openember_core::ProfilePass::VolumeRaymarch,
        ] {
            record.set(pass, render_passes[pass.index()]);
        }
        let ui_ms = self.last_ui_ms + ui_submit_ms;
        record.set(openember_core::ProfilePass::UiDraw, ui_ms);
        record.total_render_ms = render_wait_ms + ui_submit_ms;
        self.profiler.push_frame(record);

        Ok((
            user_command_buffers,
            draw_scene && accumulated < SAMPLE_BUDGET,
        ))
    }
}

impl State {
    /// The effective field of view of the viewport, in degrees: a keyed camera
    /// FOV wins, then a Camera node lens, then the renderer default.
    pub(crate) fn effective_fov(&self) -> f32 {
        let lens = crate::scene_map::scene_of(&self.document.graph)
            .camera
            .filter(|camera| camera.enabled);
        self.document
            .timeline
            .value("camera.fov", self.ui.frame as f32)
            .or_else(|| lens.map(|camera| camera.fov_degrees()))
            .unwrap_or(openember_render::DEFAULT_FOV_DEGREES)
    }

    /// The zoom the renderer applies, including the lens distance scale.
    pub(crate) fn effective_lens_zoom(&self) -> f32 {
        let scale = crate::scene_map::scene_of(&self.document.graph)
            .camera
            .filter(|camera| camera.enabled)
            .map(|camera| camera.distance_scale())
            .unwrap_or(1.0);
        self.ui.zoom * scale
    }

    /// The effective viewport camera for the overlays: same FOV, lens zoom and
    /// roll the renderer applies to the volume.
    pub(crate) fn overlay_camera(&self, rect: egui::Rect) -> openember_render::ViewCamera {
        crate::collider_gizmo::effective_camera(
            self.grid,
            self.ui.yaw,
            self.ui.pitch,
            self.ui.roll,
            self.effective_lens_zoom(),
            self.effective_fov(),
            self.document.camera.target,
            &self.ui.look,
            rect,
        )
    }

    /// Drags a collider on the ground plane at its own height.
    pub(crate) fn drag_colliders(&mut self, rect: egui::Rect) {
        let ctx = self.egui_ctx.clone();
        let slot = egui::Id::unique("collider_drag");
        let (pointer, pressed, down, released, delta) = ctx.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.primary_pressed(),
                input.pointer.primary_down(),
                input.pointer.primary_released(),
                input.pointer.delta(),
            )
        });
        let colliders = crate::collider_gizmo::shapes(&self.document.graph);
        let camera = self.overlay_camera(rect);
        if pressed
            && let Some(at) = pointer
            && rect.contains(at)
            && let Some((node, handle)) = crate::collider_gizmo::grab(&colliders, &camera, rect, at)
        {
            ctx.data_mut(|data| data.insert_temp(slot, (node, handle)));
        }
        if released {
            ctx.data_mut(|data| {
                data.remove_temp::<(NodeId, crate::collider_gizmo::ColliderHandle)>(slot)
            });
            return;
        }
        if !down || delta == egui::Vec2::ZERO {
            return;
        }
        let Some((grabbed, handle)) =
            ctx.data(|data| data.get_temp::<(NodeId, crate::collider_gizmo::ColliderHandle)>(slot))
        else {
            return;
        };
        let Some(at) = pointer else { return };
        let Some((_, params)) = colliders.iter().find(|(node, _)| *node == grabbed) else {
            return;
        };
        match handle {
            crate::collider_gizmo::ColliderHandle::Move => {
                let Some(world) = crate::collider_gizmo::drag_delta(
                    &camera,
                    rect,
                    at - delta,
                    at,
                    params.position[1],
                ) else {
                    return;
                };
                if let Some(node) = self.document.graph.node_mut(grabbed)
                    && let NodeKind::Collider(collider) | NodeKind::CylinderCollider(collider) =
                        &mut node.kind
                {
                    collider.position[0] += world.x;
                    collider.position[2] += world.y;
                }
            }
            crate::collider_gizmo::ColliderHandle::Axis(axis) => {
                let Some((_, origin)) = crate::collider_gizmo::handles(params)
                    .into_iter()
                    .find(|(each, _)| *each == handle)
                else {
                    return;
                };
                let direction = match axis {
                    0 => egui::Vec2::new(1.0, 0.0),
                    1 => egui::Vec2::new(0.0, 1.0),
                    _ => egui::Vec2::new(0.0, 0.0),
                };
                let world_axis =
                    glam::Vec3::new(direction.x, direction.y, if axis == 2 { 1.0 } else { 0.0 });
                let Some(moved) = crate::collider_gizmo::drag_axis(
                    &camera,
                    rect,
                    at - delta,
                    at,
                    origin,
                    world_axis,
                ) else {
                    return;
                };
                if let Some(node) = self.document.graph.node_mut(grabbed)
                    && let NodeKind::Collider(collider) | NodeKind::CylinderCollider(collider) =
                        &mut node.kind
                {
                    crate::collider_gizmo::resize(collider, axis, moved);
                }
            }
        }
        self.refresh_colliders();
    }

    /// Voxelises the document's colliders again after an edit or a keyed value.
    pub(crate) fn refresh_colliders(&mut self) {
        let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
        let Ok(compiled) =
            openember_graph::compile_with_root(&self.document.graph, Some(&mesh_root))
        else {
            return;
        };
        if let Ok(fields) =
            crate::graph_scene::load_colliders(self.grid, &compiled.colliders, Some(&mesh_root))
        {
            self.graph_colliders = fields;
        }
        // The second solver's colliders follow the same edit.
        self.refresh_second_physics();
    }
}
