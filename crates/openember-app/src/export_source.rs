//! Renders a graph document frame by frame on a device, for the exporter.
//!
//! This is the same simulation the viewport runs: the document is compiled, the
//! emitters are injected, the masks and colliders are applied and the forces
//! run at every substep. The window is not needed, so a test or a script can
//! export a sequence.

use crate::export_util::{exposed, pass_for, resolution_grid, samples_for};
use openember_core::{Grid, GridPlan, SimParams, Volume};
use openember_gpu::{GpuSolver, HeadlessGpu};
use openember_graph::{
    CompiledForce, Document, EmitterSource, MaskGrid, Timeline, force_scale, mask_fields,
};
use openember_io::export::{
    Aov, AovImage, ExportFailure, ExportSettings, ExtraVolume, Format, Frame, FrameSource,
};
use openember_render::{
    LookSettings, Pass, RenderSettings, VolumeRenderer, pressure_scale, render_frame_to_buffer,
};

use crate::graph_scene::{self, GraphScene, SolidField};
use crate::pass_kind::PassKind;
use crate::subject_fit::{self, frame, subject_box};

/// How many frames the viewport runs before it shows a scene.
const SEED_FRAMES: u64 = graph_scene::SEED_FRAMES;

/// One extra grid of the node, stepping beside the main grid.
struct ExtraRun {
    /// The grid's name, from its role.
    name: String,
    /// Its grid, at its own resolution.
    grid: Grid,
    /// Its own solver.
    solver: GpuSolver,
    /// The main parameters with this grid's own step.
    params: SimParams,
    /// Its masks, sampled at its own resolution.
    masks: Vec<MaskGrid>,
    /// Its force scale, from the masks of that grid.
    force_scale: f32,
    /// Its colliders, voxelised at its own cell size.
    colliders: Vec<SolidField>,
}

/// A document that solves and renders on its own device.
pub struct SceneSource {
    gpu: HeadlessGpu,
    solver: GpuSolver,
    renderer: VolumeRenderer,
    grid: Grid,
    sim: SimParams,
    emitters: Vec<EmitterSource>,
    forces: Vec<CompiledForce>,
    mask_grids: Vec<MaskGrid>,
    force_scale: f32,
    colliders: Vec<SolidField>,
    particle_colliders: Vec<openember_graph::ColliderParams>,
    look: LookSettings,
    /// Field of view of the eye across the frame, from the Camera node.
    fov: f32,
    render: RenderSettings,
    /// The viewport knobs the keys write into.
    render_knobs: openember_ui::RenderKnobs,
    pass: Pass,
    /// The EmberGen output of the pass: what it shows and what it writes.
    pub(crate) kind: PassKind,
    samples: u32,
    width: u32,
    height: u32,
    /// Frames the solver has run, counted from the seeded state.
    frame: u32,
    /// Keys of the scene, evaluated at every exported frame.
    timeline: Timeline,
    /// The scene itself, so a keyed force can be recompiled per frame.
    document: Document,
    /// True when the camera should fit the subject instead of the volume.
    fit_subject: bool,
    /// True when the run writes EXR, so the linear radiance is read back too.
    wants_hdr: bool,
    /// True when the run writes one EXR with every pass as a layer.
    wants_layers: bool,
    /// The extra grids this run writes, each with its own solver. Empty unless
    /// the run writes VDB and the export view ticked a grid.
    extras: Vec<ExtraRun>,
    /// AOV images to render beside the beauty frame, in write order.
    aovs: Vec<Aov>,
}

impl SceneSource {
    /// Brings up a headless device and a solver for `document`.
    pub fn new(document: &Document, settings: &ExportSettings) -> Result<Self, String> {
        let mut document = document.clone();
        let compiled = crate::mesh_root::compile(&mut document, None)?;
        let grid = resolution_grid(compiled.resolution);
        let gpu = openember_gpu::headless().map_err(|error| error.to_string())?;
        let solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid)
            .map_err(|error| error.to_string())?;
        let renderer =
            VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
                .map_err(|error| error.to_string())?;
        let mut look = crate::look_map::look_from(&compiled.render);
        crate::scene_map::apply(&document.graph, &mut look);
        crate::colour_map::apply_document(&document.graph, &mut look);
        let fov = crate::scene_map::lens(&document.graph)
            .map(|camera| camera.fov_degrees())
            .unwrap_or(42.0);
        // The EmberGen output of the pass decides what it renders: a Motion
        // Vector pass marches the velocity, a Data pass the raw fields.
        let kind = crate::pass_kind::from_settings(&settings.pass_kinds, &settings.pass);
        let pass = match kind {
            PassKind::Combined => pass_for(&settings.pass),
            kind => kind.pass(),
        };
        look.pass = pass.id();
        look.quality = 1;
        let scene = crate::scene_map::scene_of(&document.graph);
        let exposure = match (&scene.tone, &scene.camera) {
            (Some(tone), _) => tone.exposure,
            (None, Some(camera)) => camera.exposure,
            _ => compiled.render.exposure,
        };
        let render = RenderSettings {
            exposure,
            white_point: 8.0,
            bloom: compiled.render.bloom_strength,
            bloom_threshold: compiled.render.bloom_threshold,
            smoke_sigma: 5.0,
            emission: compiled.render.emission_strength,
            fire_threshold: compiled.render.blackbody_ramp_position,
            zoom: 1.0,
            detail: 1.0,
            solid: 0,
        };
        let colliders = graph_scene::load_colliders(grid, &compiled.colliders, None)?;
        let samples = samples_for(&settings.quality);
        // Each ticked extra grid gets a solver of its own, at its own
        // resolution, with its mask and colliders built for that grid.
        let extras = if settings.format == Format::Vdb && !settings.extra_grids.is_empty() {
            let specs = document
                .graph
                .simulation()
                .and_then(|node| match &node.kind {
                    openember_graph::NodeKind::Simulation(params) => Some(params.grids.specs()),
                    _ => None,
                })
                .unwrap_or_default();
            let plan = GridPlan::build(grid, &specs);
            let mut extras = Vec::new();
            for (spec, extra_grid) in &plan.extra {
                let name = spec.role.slug().to_string();
                if !settings.extra_grids.iter().any(|asked| asked == &name) {
                    continue;
                }
                let solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), *extra_grid)
                    .map_err(|error| error.to_string())?;
                let masks = mask_fields(*extra_grid, &compiled.masks);
                let mut params = compiled.params;
                params.dt = compiled.params.dt * spec.divisor as f32;
                extras.push(ExtraRun {
                    name,
                    grid: *extra_grid,
                    solver,
                    params,
                    force_scale: force_scale(&compiled.masks),
                    masks,
                    colliders: graph_scene::load_colliders(*extra_grid, &compiled.colliders, None)?,
                });
            }
            extras
        } else {
            Vec::new()
        };
        Ok(Self {
            gpu,
            solver,
            renderer,
            grid,
            sim: compiled.params,
            emitters: compiled.emitters,
            forces: compiled.forces,
            mask_grids: mask_fields(grid, &compiled.masks),
            force_scale: force_scale(&compiled.masks),
            colliders,
            particle_colliders: compiled.colliders.clone(),
            look,
            fov,
            render,
            render_knobs: openember_ui::RenderKnobs {
                render_resolution: 256,
                exposure: compiled.render.exposure,
                white_point: 8.0,
                bloom: compiled.render.bloom_strength,
                bloom_threshold: compiled.render.bloom_threshold,
                smoke_sigma: 5.0,
                emission: compiled.render.emission_strength,
                fire_threshold: compiled.render.blackbody_ramp_position,
                detail: 1.0,
                iso_threshold: compiled.render.iso_threshold,
            },
            pass,
            kind,
            samples,
            width: settings.width.max(1),
            height: settings.height.max(1),
            frame: 0,
            timeline: document.timeline.clone(),
            document: document.clone(),
            fit_subject: settings.fit_subject,
            wants_hdr: matches!(settings.format, Format::Exr | Format::ExrLayers),
            wants_layers: settings.format == Format::ExrLayers,
            extras,
            aovs: {
                let selected = settings.resolved_aovs();
                if selected.is_empty() && settings.format == Format::ExrLayers {
                    Aov::ALL[..10].to_vec()
                } else {
                    selected
                }
            },
        })
    }

    /// Centre of the first emitter shape at the current frame, for tests.
    #[cfg(test)]
    pub(crate) fn emitter_position(&self, index: usize) -> Option<[f32; 3]> {
        self.emitters
            .get(index)
            .map(|emitter| emitter.shape.position)
    }

    /// Runs the frames up to `index`, including the seed the viewport uses.
    fn advance(&mut self, index: u32) -> Result<(), ExportFailure> {
        let grid = self.grid;
        let sim = self.sim;
        if self.frame == 0 && index > 0 {
            let scene = GraphScene {
                emitters: &self.emitters,
                timeline: &self.timeline,
                forces: &self.forces,
                masks: &self.mask_grids,
                force_scale: self.force_scale,
                colliders: &self.colliders,
            };
            graph_scene::seed(&mut self.solver, grid, &scene, &sim, SEED_FRAMES)
                .map_err(ExportFailure::Frames)?;
            for extra in &mut self.extras {
                let masks = std::mem::take(&mut extra.masks);
                let scene = GraphScene {
                    emitters: &self.emitters,
                    timeline: &self.timeline,
                    forces: &self.forces,
                    masks: &masks,
                    force_scale: extra.force_scale,
                    colliders: &extra.colliders,
                };
                graph_scene::seed(
                    &mut extra.solver,
                    extra.grid,
                    &scene,
                    &extra.params,
                    SEED_FRAMES,
                )
                .map_err(ExportFailure::Frames)?;
                extra.masks = masks;
            }
            self.frame = SEED_FRAMES as u32;
        }
        while self.frame <= index {
            let time = self.frame as f32 * self.sim.dt;
            let scene = GraphScene {
                emitters: &self.emitters,
                timeline: &self.timeline,
                forces: &self.forces,
                masks: &self.mask_grids,
                force_scale: self.force_scale,
                colliders: &self.colliders,
            };
            graph_scene::step(
                &mut self.solver,
                grid,
                &scene,
                &sim,
                time,
                self.frame as f32,
            )
            .map_err(ExportFailure::Frames)?;
            // Each extra grid runs its own step after the main grid, as the
            // viewport does.
            for extra in &mut self.extras {
                let masks = std::mem::take(&mut extra.masks);
                let scene = GraphScene {
                    emitters: &self.emitters,
                    timeline: &self.timeline,
                    forces: &self.forces,
                    masks: &masks,
                    force_scale: extra.force_scale,
                    colliders: &extra.colliders,
                };
                let extra_time = self.frame as f32 * extra.params.dt;
                graph_scene::step(
                    &mut extra.solver,
                    extra.grid,
                    &scene,
                    &extra.params,
                    extra_time,
                    self.frame as f32,
                )
                .map_err(ExportFailure::Frames)?;
                extra.masks = masks;
            }
            self.frame += 1;
        }
        Ok(())
    }

    /// Reads the fields back, sets the pass and renders one frame.
    fn render(&mut self) -> Result<Frame, ExportFailure> {
        let volume: Volume = self
            .solver
            .read_volume()
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        let fit = if self.fit_subject {
            let aspect = self.width as f32 / self.height.max(1) as f32;
            subject_box(&volume, self.grid)
                .map(|(centre, half)| frame(centre, half, subject_fit::extent(self.grid), aspect))
        } else {
            None
        };
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        let fuel = self
            .solver
            .read_fuel()
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        self.renderer.set_look(self.look);
        self.renderer.set_fov_degrees(self.fov);
        self.renderer.set_pass(self.pass);
        // A multi-layer run renders every pass from the CPU volume, so the
        // beauty pass uses the same upload and the camera stays put.
        if self.pass == Pass::Beauty && !self.wants_layers {
            self.renderer
                .set_volume_gpu(
                    device,
                    self.grid,
                    self.solver.density_texture(),
                    self.solver.temperature_texture(),
                )
                .map_err(|error| ExportFailure::Frames(error.to_string()))?;
            self.renderer.set_age_gpu(device, self.solver.age_texture());
            self.renderer
                .set_fuel_gpu(device, self.solver.fuel_texture());
        } else {
            self.renderer
                .set_volume(device, queue, self.grid, &volume)
                .map_err(|error| ExportFailure::Frames(error.to_string()))?;
            self.renderer.set_age_gpu(device, self.solver.age_texture());
            self.renderer
                .set_fuel(device, queue, self.grid, &fuel)
                .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        }
        // The pressure pass shows the solver's pressure, not a divergence
        // proxy: the projection leaves it in the fine level after every step.
        let pressure = self
            .solver
            .pressure()
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        self.renderer
            .set_aux(device, queue, self.grid, &volume.velocity, &pressure)
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        self.look.pressure_scale = pressure_scale(&pressure);
        self.look.velocity_scale = 4.0;
        // The volume upload resets the camera, so the fit comes after it.
        let (target, zoom) = match fit {
            Some(fit) => (Some(fit.target), fit.zoom),
            None => (None, 1.0),
        };
        if let Some(target) = target {
            self.renderer.set_camera_target(target);
        }
        self.render.zoom = zoom;
        // Particle sprites go into the render pass with the same emission,
        // forces, colliders and look as the viewport.
        if self.pass == Pass::Beauty {
            let half = [
                self.grid.cell_size * self.grid.size[0] as f32 * 0.5,
                self.grid.cell_size * self.grid.size[1] as f32 * 0.5,
                self.grid.cell_size * self.grid.size[2] as f32 * 0.5,
            ];
            let time = self.frame.saturating_sub(1) as f32 * self.sim.dt;
            if let Some(list) = crate::sprite_map::sprites_of(
                &self.emitters,
                &self.forces,
                &self.particle_colliders,
                Some(half),
                time,
                true,
            ) {
                self.renderer.set_sprites(device, queue, &list);
            } else {
                self.renderer.clear_sprites();
            }
        } else {
            self.renderer.clear_sprites();
        }
        let (rgba8, radiance) = render_frame_to_buffer(
            device,
            queue,
            &mut self.renderer,
            self.width,
            self.height,
            &self.render,
            self.samples,
            self.wants_hdr,
        )
        .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        // An EXR keeps the light the scene arrived with, scaled by the exposure
        // the viewport shows, with no white point and no curve.
        let rgba32 = radiance.map(|values| exposed(values, self.render.exposure));
        let layers = if self.wants_layers {
            Some(self.render_layers(&volume, target, zoom, rgba32.clone())?)
        } else {
            None
        };
        let mut extras = Vec::with_capacity(self.extras.len());
        for extra in &mut self.extras {
            let volume = extra
                .solver
                .read_volume()
                .map_err(|error| ExportFailure::Frames(error.to_string()))?;
            extras.push(ExtraVolume {
                name: extra.name.clone(),
                grid: extra.grid,
                volume,
            });
        }
        let aovs = if self.aovs.is_empty() {
            Vec::new()
        } else {
            self.render_aovs(&volume, target, zoom)?
        };
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgba32,
            rgba8,
            layers,
            volume: Some(volume),
            fuel: Some(fuel),
            grid: Some(self.grid),
            extras,
            aovs,
        })
    }
}

/// The renderer pass of one AOV.
fn aov_pass(aov: Aov) -> Pass {
    match aov {
        Aov::Beauty => Pass::Beauty,
        Aov::Emission => Pass::Emission,
        Aov::Density => Pass::Density,
        Aov::Temperature => Pass::Temperature,
        Aov::Velocity => Pass::Velocity,
        Aov::MotionVector => Pass::MotionVector,
        Aov::Depth => Pass::Depth,
        Aov::Normal => Pass::Normal,
        Aov::Shadow => Pass::Shadow,
        Aov::Scattering => Pass::Scattering,
        Aov::Fuel => Pass::Fuel,
        Aov::Pressure => Pass::Pressure,
        Aov::SixPoint => Pass::SixPoint,
    }
}

impl SceneSource {
    /// Renders every layer of the pass kind at the frame size, one layer each.
    ///
    /// The beauty layer comes from the frame itself; the others come from the
    /// same solver fields the pass views read, through the same march. A Motion
    /// Vector pass writes velocity only and a Data pass the raw fields.
    fn render_layers(
        &mut self,
        volume: &Volume,
        target: Option<[f32; 3]>,
        zoom: f32,
        beauty: Option<Vec<f32>>,
    ) -> Result<Vec<openember_io::export::exr::Layer>, ExportFailure> {
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        let mut passes: Vec<(&'static str, Pass)> = self
            .kind
            .layer_passes()
            .iter()
            .map(|(name, pass)| (*name, *pass))
            .collect();
        for aov in &self.aovs {
            let name = aov.layer_name();
            if !passes.iter().any(|(existing, _)| *existing == name) {
                passes.push((name, aov_pass(*aov)));
            }
        }
        let mut layers = Vec::with_capacity(passes.len());
        // The beauty layer is the linear radiance of the frame just rendered.
        if passes.iter().any(|(_, pass)| *pass == Pass::Beauty) {
            let mut beauty_layer =
                openember_io::export::exr::Layer::new("beauty", self.width, self.height);
            if let Some(values) = beauty {
                beauty_layer.rgba = values;
            }
            layers.push(beauty_layer);
        }
        self.renderer
            .set_volume(device, queue, self.grid, volume)
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        for (name, pass) in passes {
            if pass == Pass::Beauty {
                continue;
            }
            self.look.pass = pass.id();
            self.renderer.set_look(self.look);
            self.renderer.set_pass(pass);
            if let Some(target) = target {
                self.renderer.set_camera_target(target);
            }
            self.render.zoom = zoom;
            let (_display, radiance) = render_frame_to_buffer(
                device,
                queue,
                &mut self.renderer,
                self.width,
                self.height,
                &self.render,
                self.samples,
                true,
            )
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
            let mut layer = openember_io::export::exr::Layer::new(name, self.width, self.height);
            if let Some(values) = radiance {
                layer.rgba = values;
            }
            layers.push(layer);
        }
        // Leave the renderer on the pass the run asked for.
        self.look.pass = self.pass.id();
        self.renderer.set_look(self.look);
        self.renderer.set_fov_degrees(self.fov);
        self.renderer.set_pass(self.pass);
        Ok(layers)
    }
}

impl SceneSource {
    /// Renders each requested AOV from the CPU volume, through the same march
    /// and camera as the beauty frame, and leaves the renderer on the run pass.
    fn render_aovs(
        &mut self,
        volume: &Volume,
        target: Option<[f32; 3]>,
        zoom: f32,
    ) -> Result<Vec<AovImage>, ExportFailure> {
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        self.renderer
            .set_volume(device, queue, self.grid, volume)
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        self.renderer.set_age_gpu(device, self.solver.age_texture());
        let fuel = self
            .solver
            .read_fuel()
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        self.renderer
            .set_fuel(device, queue, self.grid, &fuel)
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
        let mut out = Vec::with_capacity(self.aovs.len());
        for aov in &self.aovs {
            let pass = aov_pass(*aov);
            self.look.pass = pass.id();
            self.renderer.set_look(self.look);
            self.renderer.set_pass(pass);
            if let Some(target) = target {
                self.renderer.set_camera_target(target);
            }
            self.render.zoom = zoom;
            let (rgba8, _) = render_frame_to_buffer(
                device,
                queue,
                &mut self.renderer,
                self.width,
                self.height,
                &self.render,
                self.samples,
                false,
            )
            .map_err(|error| ExportFailure::Frames(error.to_string()))?;
            out.push(AovImage {
                name: aov.name().to_string(),
                width: self.width,
                height: self.height,
                rgba8,
            });
        }
        self.look.pass = self.pass.id();
        self.renderer.set_look(self.look);
        self.renderer.set_fov_degrees(self.fov);
        self.renderer.set_pass(self.pass);
        if let Some(target) = target {
            self.renderer.set_camera_target(target);
        }
        self.render.zoom = zoom;
        Ok(out)
    }
}

impl FrameSource for SceneSource {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        // A keyed parameter is evaluated at the frame being exported.
        crate::keyed_params::apply(
            &self.timeline,
            index,
            &mut self.sim,
            &mut self.render_knobs,
            &mut self.look,
        );
        crate::keyed_params::apply_render_settings(&self.timeline, index, &mut self.render);
        crate::keyed_params::apply_camera_keys(&self.timeline, index, &mut self.look);
        if let Some(fov) = self.timeline.value("camera.fov", index as f32) {
            self.fov = fov;
        }
        let particle_moved = crate::keyed_params::apply_particle_keys(
            &self.timeline,
            index,
            &mut self.document.graph,
        );
        let force_moved =
            crate::keyed_params::apply_force_keys(&self.timeline, index, &mut self.document.graph);
        let shape_moved = openember_graph::shape_keys::apply(
            &mut self.document.graph,
            &self.timeline,
            index as f32,
        );
        if (force_moved || shape_moved || particle_moved)
            && let Ok(compiled) = crate::mesh_root::compile(&mut self.document, None)
        {
            self.forces = compiled.forces;
            self.emitters = compiled.emitters;
            self.particle_colliders = compiled.colliders;
        }
        self.advance(index)?;
        self.render()
    }
}

#[cfg(test)]
#[path = "export_source_tests.rs"]
mod tests;
