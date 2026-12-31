//! Stepping the solver, seeking, and applying keyframes to the live values.

use std::time::{Duration, Instant};

use openember_core::Solver;

use crate::app::{AppError, State};
use crate::graph_scene;
use crate::preset_source;

/// Time one frame may spend on solver steps during a timeline scrub. The rest
/// of the frame goes to the egui pass and the viewport, so the window keeps
/// painting while a scrub solves towards its target frame.
pub(crate) const SEEK_FRAME_BUDGET: Duration = Duration::from_millis(12);

/// How long the viewport stays in interactive quality after the last camera
/// or timeline input, so a short pause between two drag motions does not
/// flicker back to full resolution.
pub(crate) const INTERACTION_HOLD: Duration = Duration::from_millis(180);

/// One scrub that is being solved over several frames.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeekJob {
    /// The frame the scrub must end on.
    pub target: u32,
    /// When the scrub was asked for, used for `last_seek`.
    pub started: Instant,
    /// True while the scene still has to restart from the seed frame because
    /// the target lies behind the current frame.
    pub needs_reset: bool,
    /// True after the keys of the starting frame have been written, which the
    /// synchronous seek did once before its step loop.
    pub keys_applied: bool,
    /// Solver steps taken by this scrub so far.
    pub steps: u32,
}

impl SeekJob {
    /// Schedules a scrub from `frame` to `target`.
    pub(crate) fn new(target: u32, frame: u64, now: Instant) -> Self {
        Self {
            target,
            started: now,
            needs_reset: crate::timeline_seek::forward_steps(frame, target).is_none(),
            keys_applied: false,
            steps: 0,
        }
    }

    /// True on the first frame, when the starting keys still have to be written.
    pub(crate) fn needs_keys(&self) -> bool {
        !self.keys_applied
    }
}

/// True when another solver step fits in this frame's scrub budget. The first
/// step of a frame always runs, so a slow step cannot stall a scrub for ever.
pub(crate) fn steps_fit_in_frame(elapsed_ms: f32, steps_this_frame: u32, budget_ms: f32) -> bool {
    steps_this_frame == 0 || elapsed_ms < budget_ms
}

impl State {
    /// Records camera or timeline input so the viewport can use its
    /// interactive render resolution for a short time.
    pub(crate) fn mark_interacting(&mut self) {
        self.interaction_until = Some(Instant::now() + INTERACTION_HOLD);
    }

    /// True while a scrub is in flight or an interaction is still warm.
    pub(crate) fn is_interacting(&self) -> bool {
        self.seek_job.is_some()
            || self
                .interaction_until
                .is_some_and(|until| Instant::now() < until)
    }

    /// Stops a scrub that is in flight without changing the current frame.
    pub(crate) fn cancel_seek(&mut self) {
        if self.seek_job.take().is_some() {
            self.timeline_ui.scrubbing = None;
        }
    }
}

impl State {
    pub(crate) fn step_once(&mut self) -> Result<(), AppError> {
        let started = std::time::Instant::now();
        if self.graph_emitters.is_empty() {
            preset_source::inject(
                &mut self.solver,
                self.ui.preset,
                self.ui.frame,
                self.grid,
                &self.ui.sim,
            );
            self.solver
                .step_device(&self.ui.sim)
                .map_err(|err| AppError::Simulation(err.to_string()))?;
        } else {
            let time = self.ui.elapsed as f32;
            // With two Simulation nodes each solver keeps only its own emitters.
            let split = crate::second_solver::second_simulation(&self.document.graph)
                .and_then(|_| crate::second_solver::first_simulation(&self.document.graph));
            // A generic oscillator or modulator target can name any numeric
            // parameter of any node. When one exists, solve a copy of the graph
            // with this step's writes applied and compile it, so the changed
            // parameter reaches the solver every step. Scenes without generic
            // modulation keep the exact v0.39.0 path below.
            let runtime =
                if openember_graph::has_generic_modulation(&self.document.graph) {
                    let at = self.ui.frame as f32;
                    // Generic modulator seconds use the project's timeline
                    // simulation rate, not a fixed 60 fps.
                    let fps = self.document.timeline.fps.max(1) as f32;
                    // A pinned Node Details row wins over modulation: collect the
                    // targets it covers and write their document values back over
                    // the modulation copy before it is compiled.
                    let pinned: Vec<openember_graph::ParamTarget> =
                        openember_graph::generic_writes(&self.document.graph, at, fps)
                            .into_iter()
                            .filter(|write| {
                                crate::node_details::label_for_path(&write.target.param)
                                    .is_some_and(|label| {
                                        crate::node_details::state(&self.row_overrides, label)
                                            == crate::node_details::Override::Pinned
                                    })
                            })
                            .map(|write| write.target)
                            .collect();
                    let mut graph = self.document.graph.clone();
                    openember_graph::apply_modulation(&mut graph, at, fps);
                    for target in pinned {
                        let Some(value) = self.document.graph.node(target.node).and_then(|node| {
                            openember_graph::read_param(&node.kind, &target.param)
                        }) else {
                            continue;
                        };
                        if let Some(node) = graph.node_mut(target.node) {
                            openember_graph::write_param(&mut node.kind, &target.param, value);
                        }
                    }
                    openember_graph::compile(&graph).ok()
                } else {
                    None
                };
            if let Some(compiled) = runtime {
                let mut sim = compiled.params;
                let timeline = self.document.timeline.clone();
                let mut tracker = std::mem::take(&mut self.tracker);
                tracker.set_states(&self.row_overrides);
                crate::keyed_params::apply_tracked(
                    &timeline,
                    self.ui.frame as u32,
                    &mut tracker,
                    &mut sim,
                    &mut self.ui.render,
                    &mut self.ui.look,
                );
                self.tracker = tracker;
                let scene = graph_scene::GraphScene {
                    emitters: &compiled.emitters,
                    timeline: &self.document.timeline,
                    forces: &compiled.forces,
                    masks: &self.graph_mask_grids,
                    force_scale: self.graph_force_scale,
                    colliders: &self.graph_colliders,
                };
                graph_scene::step(
                    &mut self.solver,
                    self.grid,
                    &scene,
                    &sim,
                    time,
                    self.ui.frame as f32,
                )
                .map_err(AppError::Simulation)?;
            } else {
                let mine: Vec<openember_graph::EmitterSource> = match split {
                    Some(sim) => crate::second_solver::emitters_for(
                        &self.document.graph,
                        sim,
                        &self.graph_emitters,
                    ),
                    None => self.graph_emitters.clone(),
                };
                let scene = graph_scene::GraphScene {
                    emitters: &mine,
                    timeline: &self.document.timeline,
                    forces: &self.graph_forces,
                    masks: &self.graph_mask_grids,
                    force_scale: self.graph_force_scale,
                    colliders: &self.graph_colliders,
                };
                graph_scene::step(
                    &mut self.solver,
                    self.grid,
                    &scene,
                    &self.ui.sim,
                    time,
                    self.ui.frame as f32,
                )
                .map_err(AppError::Simulation)?;
            }
        }
        // The extra grids of the Simulation node step after the main grid, each
        // with its own cell size and time step.
        self.step_grids(self.ui.elapsed as f32, self.ui.frame as f32)
            .map_err(AppError::Simulation)?;
        // Dynamic simulation domains step after the main grid, cheapest first,
        // and their composite or picked domain feeds the viewport.
        self.step_domains()?;
        // A second Simulation node runs on its own solver, one frame behind the
        // same clock: it is stepped after the first so both read the same time.
        self.step_second()?;
        self.ui.substeps = self.solver.last_substeps();
        self.ui.frame += 1;
        // Imported VDB sequences follow the timeline frame by frame and are
        // composed into the live fields for the frame just reached.
        self.upload_volume_import()?;
        if self.ui.auto_orbit {
            self.ui.yaw = crate::camera::orbit_yaw(self.ui.frame);
        }
        self.ui.elapsed += self.ui.sim.dt as f64;
        // The sim work is submitted here, so wait for it before the clock stops.
        // Without this the sim showed as zero and its time fell into the render.
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        let step_ms = started.elapsed().as_secs_f32() * 1000.0;
        self.timing.record_step(step_ms);
        let mut record = openember_core::FrameRecord::new(
            self.ui.frame,
            self.grid.size,
            openember_core::Solver::threads(&self.solver),
            self.adapter_name.clone(),
            self.solver.last_substeps(),
        );
        let times = self.solver.profile_times();
        for pass in openember_core::ProfilePass::ALL {
            record.set(pass, times[pass.index()]);
        }
        record.total_sim_ms = step_ms;
        self.pending_profile = Some(record);
        Ok(())
    }

    /// Gives every mesh import the scene time of the current frame and
    /// recompiles when a sequence is animated, so playback drives the solver
    /// and the colliders as well as the viewport. Returns true when rebuilt.
    pub(crate) fn sync_mesh_playback(&mut self) -> bool {
        let fps = self.document.timeline.fps;
        let time = self.ui.frame as f32 / if fps > 0 { fps as f32 } else { 24.0 };
        let ids: Vec<openember_graph::NodeId> = self
            .document
            .graph
            .nodes()
            .iter()
            .map(|node| node.id)
            .collect();
        let mut animated = false;
        for id in ids {
            let Some(node) = self.document.graph.node_mut(id) else {
                continue;
            };
            let flow = match &mut node.kind {
                openember_graph::NodeKind::MeshImport(params) => Some(&mut params.flow),
                openember_graph::NodeKind::Import(params) => Some(&mut params.flow),
                _ => None,
            };
            if let Some(flow) = flow {
                flow.runtime_time = Some(time);
                animated |= flow.animated();
            }
        }
        if !animated {
            return false;
        }
        if let Ok(compiled) =
            crate::mesh_root::compile(&mut self.document, self.document_path.as_deref())
        {
            self.graph_emitters = compiled.emitters;
            self.graph_forces = compiled.forces;
            let mesh_root = crate::mesh_root::root_for(self.document_path.as_deref());
            if let Ok(fields) =
                crate::graph_scene::load_colliders(self.grid, &compiled.colliders, Some(&mesh_root))
            {
                self.graph_colliders = fields;
            }
            self.refresh_second_physics();
            return true;
        }
        false
    }

    /// Writes every keyed value into the live values for the current frame.
    pub(crate) fn apply_keys(&mut self) {
        self.sync_mesh_playback();
        let timeline = self.document.timeline.clone();
        // The override state of a row decides what the timeline may write.
        self.tracker.set_states(&self.row_overrides);
        let mut tracker = std::mem::take(&mut self.tracker);
        crate::keyed_params::apply_tracked(
            &timeline,
            self.ui.frame as u32,
            &mut tracker,
            &mut self.ui.sim,
            &mut self.ui.render,
            &mut self.ui.look,
        );
        self.tracker = tracker;
        crate::keyed_params::apply_camera_keys(&timeline, self.ui.frame as u32, &mut self.ui.look);
        self.apply_collider_keys(&timeline);
        if crate::keyed_params::apply_force_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
        ) {
            self.refresh_forces();
        }
        // A modulator writes its value into the compiled copies, so the
        // document keeps the typed value and nothing drifts.
        crate::modulate::apply_with_states(
            &self.document.graph,
            self.ui.frame as f32,
            &mut self.graph_forces,
            &mut self.graph_emitters,
            &self.row_overrides,
        );
        // Shape keys reach the solver through the compiled emitters, which read
        // the timeline again at every substep.
        openember_graph::shape_keys::apply(
            &mut self.document.graph,
            &timeline,
            self.ui.frame as f32,
        );
        // Particle keys write the node before the compiled copies are updated.
        crate::keyed_params::apply_particle_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
        );
        // Fuel, rate and temperature keys write the compiled emitters, so the
        // source changes without rebuilding the scene.
        crate::keyed_params::apply_emitter_keys(
            &timeline,
            self.ui.frame as u32,
            &self.document.graph,
            &mut self.graph_emitters,
            &self.row_overrides,
        );
        // The blur radius and a light's strength are node values, so the key
        // writes the node and every reader sees the value of this frame.
        crate::keyed_params::apply_graph_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
            &self.row_overrides,
        );
        // A routed MIDI channel writes its value last, so a drum hit is not
        // overwritten by a key on the same frame.
        let fps = self.document.timeline.fps;
        if crate::midi_route::apply(
            &mut self.document,
            self.ui.frame as u32,
            fps,
            &mut self.ui.sim,
            &mut self.graph_emitters,
        ) {
            self.refresh_forces();
        }
    }

    /// Recompiles the forces so a keyed force reaches the solver.
    fn refresh_forces(&mut self) {
        if let Ok(compiled) =
            crate::mesh_root::compile(&mut self.document, self.document_path.as_deref())
        {
            self.graph_forces = compiled.forces;
        }
        // The second Simulation node keeps its own force list, so a keyed force
        // wired to it reaches that solver and not the first one.
        self.refresh_second_physics();
    }

    /// Writes keyed collider values into the document and re-voxelises when any
    /// collider path has a key.
    fn apply_collider_keys(&mut self, timeline: &openember_graph::Timeline) {
        let at = self.ui.frame as f32;
        let mut touched = false;
        let ids: Vec<_> = crate::collider_gizmo::shapes(&self.document.graph)
            .into_iter()
            .map(|(node, _)| node)
            .collect();
        for id in ids {
            let Some(node) = self.document.graph.node_mut(id) else {
                continue;
            };
            let openember_graph::NodeKind::Collider(collider) = &mut node.kind else {
                continue;
            };
            for (path, _) in crate::keyed_params::COLLIDER {
                if let Some(value) = timeline.value(path, at)
                    && let Some(field) = crate::keyed_params::collider_field(collider, path)
                {
                    *field = value;
                    touched = true;
                }
            }
        }
        if touched {
            self.refresh_colliders();
        }
    }

    /// Moves to a frame, solving forward or from zero.
    ///
    /// A windowed app schedules an incremental scrub: [`State::advance_seek`]
    /// takes solver steps in the following frames within a short budget, so
    /// the window keeps painting and the simulation keeps stepping while the
    /// timeline is dragged. A headless capture has no frames to spread over,
    /// so it solves the scramble to the end at once, as before.
    pub(crate) fn seek(&mut self, target: u32) {
        let target = self.document.timeline.clamp(target as f32);
        self.ui.playing = false;
        if self.window.is_none() {
            self.seek_job = None;
            self.timeline_ui.scrubbing = Some(target);
            let started = Instant::now();
            let result = match crate::timeline_seek::forward_steps(self.ui.frame, target) {
                Some(_) => self.step_to(target),
                None => self.reset_scene().and_then(|()| self.step_to(target)),
            };
            self.finish_seek(target, started);
            if let Err(error) = result {
                self.menu.message = Some(error.to_string());
            }
            return;
        }
        self.timeline_ui.scrubbing = Some(target);
        self.seek_job = Some(SeekJob::new(target, self.ui.frame, Instant::now()));
        self.mark_interacting();
        self.request_redraw();
    }

    /// Writes the end-of-scrub timing and clears the scrubbing marker.
    fn finish_seek(&mut self, target: u32, started: Instant) {
        let seconds = started.elapsed().as_secs_f32();
        self.timeline_ui.scrubbing = None;
        self.timeline_ui.last_seek = (seconds > 1.0).then_some(seconds);
        if seconds > 1.0 {
            eprintln!("openember: scrub to frame {target} took {seconds:.2}s");
        }
    }

    /// Advances a pending scrub by up to `budget` of solver work. Returns true
    /// when more frames are needed. The final frame and solver state are the
    /// same as the blocking `step_to` path, because the same `step_once` calls
    /// run in the same order; only the pauses between them differ.
    pub(crate) fn advance_seek(&mut self, budget: Duration) -> bool {
        let Some(mut job) = self.seek_job.take() else {
            return false;
        };
        job.keys_applied = true;
        let frame_started = Instant::now();
        let budget_ms = budget.as_secs_f32() * 1000.0;
        let mut result = Ok(());
        if job.needs_reset {
            job.needs_reset = false;
            if let Err(error) = self.reset_scene() {
                result = Err(error);
            }
        }
        if result.is_ok() {
            let mut steps_this_frame = 0u32;
            while self.ui.frame < u64::from(job.target) {
                let elapsed_ms = frame_started.elapsed().as_secs_f32() * 1000.0;
                if !steps_fit_in_frame(elapsed_ms, steps_this_frame, budget_ms) {
                    break;
                }
                match self.step_once() {
                    Ok(()) => {
                        job.steps += 1;
                        steps_this_frame += 1;
                    }
                    Err(error) => {
                        result = Err(error);
                        break;
                    }
                }
                if frame_started.elapsed() >= budget {
                    break;
                }
            }
        }
        match result {
            Err(error) => {
                self.finish_seek(job.target, job.started);
                self.menu.message = Some(error.to_string());
                false
            }
            Ok(()) if self.ui.frame >= u64::from(job.target) => {
                self.finish_seek(job.target, job.started);
                false
            }
            Ok(()) => {
                self.seek_job = Some(job);
                self.mark_interacting();
                true
            }
        }
    }

    pub(crate) fn step_to(&mut self, target: u32) -> Result<(), AppError> {
        while self.ui.frame < u64::from(target) {
            self.step_once()?;
        }
        Ok(())
    }

    /// Rebuilds the scene from the document, so a backwards scrub starts at 0.
    pub(crate) fn reset_scene(&mut self) -> Result<(), AppError> {
        self.sync_mesh_playback();
        self.apply_graph().map_err(AppError::Simulation)?;
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.upload_volume_import()?;
        Ok(())
    }
}

#[cfg(test)]
mod seek_tests {
    use super::*;

    /// Runs the same budget rule as `advance_seek` on a fake clock and a fake
    /// solver, one call per window frame, and returns the frame after each.
    fn scrub_in_frames(
        start: u64,
        target: u32,
        step_cost_ms: f32,
        budget_ms: f32,
    ) -> (Vec<u64>, u32) {
        let mut frame = start;
        let mut frames = Vec::new();
        let mut steps = 0u32;
        let mut needs_reset = SeekJob::new(target, start, Instant::now()).needs_reset;
        loop {
            if needs_reset {
                frame = 0;
                needs_reset = false;
            }
            let mut in_frame = 0u32;
            while frame < u64::from(target) {
                let elapsed = in_frame as f32 * step_cost_ms;
                if !steps_fit_in_frame(elapsed, in_frame, budget_ms) {
                    break;
                }
                frame += 1;
                steps += 1;
                in_frame += 1;
                if in_frame as f32 * step_cost_ms >= budget_ms {
                    break;
                }
            }
            frames.push(frame);
            if frame >= u64::from(target) || frames.len() > 64 {
                break;
            }
        }
        (frames, steps)
    }

    #[test]
    fn a_long_scrub_takes_a_bounded_number_of_steps_per_frame() {
        let (frames, steps) = scrub_in_frames(0, 8, 5.0, 12.0);
        // Three steps of 5 ms fit in 12 ms: 0 -> 3 -> 6 -> 8.
        assert_eq!(frames, vec![3, 6, 8]);
        assert_eq!(steps, 8);
    }

    #[test]
    fn a_scrub_ends_on_exactly_the_target_frame() {
        for target in [0u32, 1, 5, 17, 40] {
            let (frames, steps) = scrub_in_frames(0, target, 3.0, 10.0);
            assert_eq!(*frames.last().unwrap(), u64::from(target));
            assert_eq!(steps, target);
        }
    }

    #[test]
    fn a_scrub_always_takes_at_least_one_step_a_frame() {
        // A step slower than the whole budget still moves one frame per frame.
        let (frames, steps) = scrub_in_frames(0, 4, 50.0, 12.0);
        assert_eq!(frames, vec![1, 2, 3, 4]);
        assert_eq!(steps, 4);
    }

    #[test]
    fn a_backward_target_restarts_from_the_seed_frame() {
        let now = Instant::now();
        assert!(SeekJob::new(4, 10, now).needs_reset);
        assert!(!SeekJob::new(10, 10, now).needs_reset);
        assert!(!SeekJob::new(25, 10, now).needs_reset);
        let (frames, steps) = scrub_in_frames(10, 4, 2.0, 100.0);
        assert_eq!(frames.last().copied(), Some(4));
        assert_eq!(steps, 4);
    }

    #[test]
    fn a_new_target_replaces_the_pending_one() {
        let now = Instant::now();
        let mut job = SeekJob::new(20, 5, now);
        assert!(!job.keys_applied);
        job.keys_applied = true;
        assert!(!job.needs_keys());
        // A retarget behind the current frame asks for a reset again.
        let second = SeekJob::new(3, 12, now);
        assert!(second.needs_reset);
        assert!(second.needs_keys());
        assert_eq!(second.target, 3);
    }
}
