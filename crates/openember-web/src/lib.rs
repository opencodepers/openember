//! Browser engine for OpenEmber.
//!
//! This crate is the bridge between the browser page and the real OpenEmber
//! code. It wraps the reference CPU solver in `openember-core` and the graph
//! compiler, emitter sampler and mask code in `openember-graph` behind a small
//! C ABI that a plain JavaScript loader calls. Every step, sample and
//! projection is the same Rust code the desktop CPU fallback runs.
//!
//! Two additions ride on that reference path: graph Force nodes set to volume
//! or both are applied to the fields every substep through
//! [`openember_graph::volume_forces::apply_volume_forces`] (a CPU port of the GPU solver's force
//! pass, called from the solver's substep hook), and the document timeline is
//! evaluated every frame for the keyed
//! volume parameters (`sim.buoyancy`, `sim.turbulence`, `sim.vorticity`,
//! `sim.gravity`, `sim.cooling`, `sim.dt` and the render exposure/emission keys
//! the page reads).
//!
//! The interface is deliberately free of `wasm-bindgen` and of any dependency
//! that is not already used by the solver crates, so the module builds for
//! `wasm32-unknown-unknown` with `cargo build --release -p openember-web`.
//!
//! Calls take a project JSON in the shared input buffer and return `0` on
//! success. On failure they return `1` and write a plain message that the page
//! reads with [`oe_message_ptr`] and [`oe_message_len`].

// The workspace warns on `unsafe_code`; this crate has no unsafe blocks. The
// only unsafe syntax is the `#[unsafe(no_mangle)]` attribute that edition 2024
// requires on every exported C ABI symbol.
#![allow(unsafe_code)]

use std::cell::{Cell, RefCell};

use openember_core::{
    CpuSolver, DomainConfig, DomainInjection, DomainRuntime, Grid, SimParams, Volume,
};
use openember_graph::sample::sprite_puffs_with_scene;
use openember_graph::{
    ColliderParams, CompiledForce, CompiledMask, EmitterSource, ExportParticlesParams, NodeKind,
    ParticleRender, ParticleStreamType, Project, Timeline, apply_masks, csv_for,
    emitter_fields_over, force_scale, json_for, rows_for_frame,
};

/// World edge length in metres, the same 2.16 m box the desktop app and the CLI
/// use at every resolution.
const WORLD_SIZE: f32 = 2.16;
/// Lowest grid resolution the browser wrapper accepts per axis.
const MIN_RES: u32 = 8;
/// Worst-case solver, solver-seed, volume, packed-buffer and WebGL texture
/// memory per cell, used to refuse a grid before any allocation. The CPU
/// solver and volume account for about 122 bytes a cell; the packed RGBA
/// fields and velocity buffers add 32 bytes and two WebGL 2 RGBA32F 3D
/// textures at 16 bytes each add 32, rounded up to 192 bytes a cell.
const BYTES_PER_CELL: u64 = 192;
/// Default device limits used until the page reports its real limits.
const DEFAULT_MAX_TEXTURE: u32 = 2048;
const DEFAULT_MEMORY_BYTES: u32 = 1_073_741_824;

#[derive(Clone, Copy)]
struct DeviceLimits {
    max_texture: u32,
    memory_bytes: u32,
}

thread_local! {
    static LIMITS: Cell<DeviceLimits> = const { Cell::new(DeviceLimits {
        max_texture: DEFAULT_MAX_TEXTURE,
        memory_bytes: DEFAULT_MEMORY_BYTES,
    }) };
}

/// Bytes a grid needs at the 192 bytes/cell accounting rule, before allocation.
fn grid_bytes(resolution: u32) -> u64 {
    let cells = (resolution as u64).saturating_mul(resolution as u64);
    let cells = cells.saturating_mul(resolution as u64);
    cells.saturating_mul(BYTES_PER_CELL)
}

fn current_limits() -> DeviceLimits {
    LIMITS.with(|limits| limits.get())
}

/// Which node kind a compiled source came from; the keyed rules differ.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EmitterKind {
    Emitter,
    Particle,
    Burst,
}

/// Base values of an Emitter, Particle Emitter or Burst node before timeline
/// keys. The compiled `EmitterSource` has already multiplied fuel by rate, so
/// the keyed rules (desktop `keyed_params::apply_emitter_keys`) need the raw
/// values.
#[derive(Clone)]
struct EmitterBase {
    kind: EmitterKind,
    fuel: f32,
    rate: f32,
    weight: f32,
    mesh_density: f32,
    heat: f32,
}

/// Everything one open project needs to step and to hand its fields to the
/// renderer.
struct Engine {
    project: Project,
    grid: Grid,
    /// Parameters compiled from the project, before timeline keys.
    base_sim: SimParams,
    /// Parameters used by the next step: `base_sim` with the frame's keys.
    sim: SimParams,
    emitters: Vec<EmitterSource>,
    emitter_bases: Vec<Option<EmitterBase>>,
    forces: Vec<CompiledForce>,
    /// Product of the force-channel masks, the same scale the GPU pass uses.
    force_scale: f32,
    colliders: Vec<ColliderParams>,
    masks: Vec<CompiledMask>,
    solids: Vec<Vec<f32>>,
    /// Runtime colliders and their solid masks from the last modulated frame,
    /// cached so an unchanged geometry is not voxelised again.
    modulated_colliders: Option<Vec<ColliderParams>>,
    modulated_solids: Vec<Vec<f32>>,
    timeline: Timeline,
    solver: CpuSolver,
    volume: Volume,
    frame: u32,
    /// Substeps in the last output frame.
    substeps: u32,
    /// Force passes that ran in the last output frame (substeps × active forces).
    force_calls: u32,
    /// Dynamic simulation domains of the Simulation node (v0.44.0 parity).
    domains: DomainRuntime,
    domain_configs: Vec<DomainConfig>,
    /// 0 composite, 1..=count one domain, 255 boxes (no volume).
    domain_view: u32,
    /// Runtime domain configurations from the last successful modulated step,
    /// kept so view-only rebuilds keep the modulated bounds until the next
    /// step or project update.
    runtime_domain_configs: Option<Vec<DomainConfig>>,
    /// Domains stepped in the last output frame.
    domain_steps: u32,
    /// Domain indices in the order they stepped, cheapest first.
    domain_order: Vec<u32>,
}

impl Engine {
    fn new(project: Project, resolution: u32) -> Result<Self, String> {
        let res = resolution.max(MIN_RES);
        let limits = current_limits();
        let needed = grid_bytes(res);
        if res > limits.max_texture {
            return Err(format!(
                "grid {res}³ needs {needed} bytes of solver and texture memory and exceeds the device max 3D texture size ({} cells per axis)",
                limits.max_texture
            ));
        }
        if needed > limits.memory_bytes as u64 {
            return Err(format!(
                "grid {res}³ needs {needed} bytes of solver and texture memory; device limit is {} bytes ({BYTES_PER_CELL} bytes/cell)",
                limits.memory_bytes
            ));
        }
        let compiled = project
            .document
            .compile()
            .map_err(|error| format!("compile: {error}"))?;
        let grid = Grid {
            size: [res; 3],
            cell_size: WORLD_SIZE / res as f32,
        };
        let solids = openember_graph::colliders::voxelise(grid, &compiled.colliders, None)
            .map_err(|error| format!("colliders: {error}"))?;
        let solver = CpuSolver::new(grid).map_err(|error| format!("solver: {error}"))?;
        let volume = empty(grid);
        let emitter_bases = emitter_bases(&project, &compiled.emitters);
        let domain_configs =
            domain_configs_in(&project.document.graph, compiled.params.turbulence_seed);
        Ok(Self {
            timeline: project.document.timeline.clone(),
            project,
            grid,
            base_sim: compiled.params,
            sim: compiled.params,
            emitters: compiled.emitters,
            emitter_bases,
            forces: compiled.forces,
            force_scale: force_scale(&compiled.masks),
            colliders: compiled.colliders,
            masks: compiled.masks,
            solids,
            modulated_colliders: None,
            modulated_solids: Vec::new(),
            solver,
            volume,
            frame: 0,
            substeps: 1,
            force_calls: 0,
            domains: DomainRuntime::new(),
            domain_configs,
            runtime_domain_configs: None,
            domain_view: 0,
            domain_steps: 0,
            domain_order: Vec::new(),
        })
    }

    /// Recompiles a changed project. The fields, the clock and the solver stay
    /// when the grid size is the same, so a slider change updates the running
    /// simulation without restarting it.
    fn update(&mut self, project: Project) -> Result<(), String> {
        let compiled = project
            .document
            .compile()
            .map_err(|error| format!("compile: {error}"))?;
        let solids = openember_graph::colliders::voxelise(self.grid, &compiled.colliders, None)
            .map_err(|error| format!("colliders: {error}"))?;
        self.timeline = project.document.timeline.clone();
        self.project = project;
        self.base_sim = compiled.params;
        self.sim = compiled.params;
        self.emitter_bases = emitter_bases(&self.project, &compiled.emitters);
        self.emitters = compiled.emitters;
        self.forces = compiled.forces;
        self.force_scale = force_scale(&compiled.masks);
        self.colliders = compiled.colliders;
        self.masks = compiled.masks;
        self.solids = solids;
        self.modulated_colliders = None;
        self.modulated_solids.clear();
        self.runtime_domain_configs = None;
        self.domain_configs =
            domain_configs_in(&self.project.document.graph, self.base_sim.turbulence_seed);
        if self.domain_view != 255 && self.domain_view as usize > self.domain_configs.len() {
            self.domain_view = 0;
        }
        Ok(())
    }

    /// Samples every particle emitter at `time` seconds with the core's CPU
    /// puff flight (`openember_graph::sample::sprite_puffs_with_scene`).
    /// Returns flat records of 11 f32 values per sprite:
    /// `[x, y, z, radius, opacity, blend, roundness, sharpness, r, g, b]`.
    /// The same forces, colliders and masks shape the flight as on desktop.
    fn sprites(&self, time: f32) -> Vec<f32> {
        // Sprite flight reads the same runtime copy as the solver step:
        // generic modulator writes to emitters, forces and colliders apply at
        // the frame for this time without mutating the stored project.
        let fps = self.project.document.timeline.fps.max(1) as f32;
        let frame = (time * fps).round().max(0.0) as u32;
        let runtime = runtime_compiled(&self.project, frame).ok().flatten();
        let emitters = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.emitters.as_slice())
            .unwrap_or(self.emitters.as_slice());
        let forces = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.forces.as_slice())
            .unwrap_or(self.forces.as_slice());
        let colliders = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.colliders.as_slice())
            .unwrap_or(self.colliders.as_slice());
        let mut out = Vec::new();
        for emitter in emitters {
            let Some(params) = emitter.particles.as_ref() else {
                continue;
            };
            if !params.render_particles
                || params.brightness <= 0.0
                || (!params.continuous_emission && !params.burst_emission)
                || params.opacity <= 0.0
            {
                continue;
            }
            let mut local_forces: Vec<CompiledForce> = forces.to_vec();
            for force in &emitter.forces {
                if !local_forces.iter().any(|f| f.node == force.node) {
                    local_forces.push(force.clone());
                }
            }
            for puff in sprite_puffs_with_scene(
                params,
                time,
                &emitter.samples,
                &local_forces,
                colliders,
                None,
                &emitter.masks,
            ) {
                let (radius, roundness, sharpness) = match params.render {
                    ParticleRender::Point => {
                        (puff.radius * params.size_scale.max(0.0) * 0.35, 0.1, 1.0)
                    }
                    ParticleRender::Sprite => (
                        puff.radius * params.size_scale.max(0.0),
                        params.roundness,
                        params.sharpness,
                    ),
                };
                out.extend_from_slice(&[
                    puff.at[0],
                    puff.at[1],
                    puff.at[2],
                    radius,
                    puff.opacity,
                    puff.blend.code(),
                    roundness,
                    sharpness,
                    puff.colour[0] * params.brightness,
                    puff.colour[1] * params.brightness,
                    puff.colour[2] * params.brightness,
                ]);
            }
        }
        out
    }

    /// Decodes an OpenVDB file with a scene unit scale and up axis and
    /// resamples its density, temperature and velocity into the live grid.
    /// The same shared reader the desktop import uses validates the transform
    /// and rejects non-finite values or a non-finite/non-positive world voxel
    /// size before any field is replaced.
    #[cfg(test)]
    fn import_vdb(
        &mut self,
        bytes: &[u8],
        transform: openember_io::VdbTransform,
    ) -> Result<serde_json::Value, String> {
        self.import_vdb_into(bytes, transform, 0)
    }

    /// Imports one OpenVDB file into the domain that owns it. `seed_domain`
    /// is 0-based (0 seeds the first domain, 1 the second). A single-domain,
    /// composite-view project keeps the legacy path that replaces the live
    /// volume.
    fn import_vdb_into(
        &mut self,
        bytes: &[u8],
        transform: openember_io::VdbTransform,
        seed_domain: u32,
    ) -> Result<serde_json::Value, String> {
        transform
            .validate()
            .map_err(|error| format!("vdb import: {error}"))?;
        let configs = self
            .runtime_domain_configs
            .clone()
            .unwrap_or_else(|| self.domain_configs.clone());
        let domain_active = domains_active_for(&configs, self.domain_view);
        let domain_count = configs.len().max(1);
        let index = seed_domain as usize;
        if index >= domain_count {
            return Err(format!(
                "vdb import: seed domain {index} is out of range: the project has {domain_count} domain(s); 0 seeds the first domain"
            ));
        }
        let target_grid = if domain_active {
            self.domains
                .prepare(&configs, self.sim.turbulence_seed)
                .map_err(|error| format!("vdb import: domains: {error}"))?;
            self.domains
                .domain_grid(index)
                .ok_or_else(|| format!("vdb import: seed domain {index} has no solver"))?
        } else {
            self.grid
        };
        let decoded = openember_io::decode_vdb_with_transform(bytes, transform)
            .map_err(|error| format!("vdb import: {error}"))?;
        let source = decoded.grid;
        if !source.cell_size.is_finite() || source.cell_size <= 0.0 {
            return Err(format!(
                "vdb import: scaled voxel size {} must be finite and positive at unit scale {}",
                source.cell_size, transform.unit_scale
            ));
        }
        let dst = target_grid;
        let [snx, sny, snz] = source.size;
        if snx == 0 || sny == 0 || snz == 0 {
            return Err("vdb import: the decoded grid has a zero extent".to_string());
        }
        let [dnx, dny, dnz] = dst.size;
        // World-space nearest sample into the live box, centered: the same
        // default resample rule the desktop VDB Import uses.
        let mut map: Vec<Option<usize>> = Vec::with_capacity(dst.cell_count());
        for z in 0..dnz {
            let wz = (z as f32 + 0.5 - dnz as f32 * 0.5) * dst.cell_size;
            let sz = (wz / source.cell_size + snz as f32 * 0.5 - 0.5).round() as i32;
            for y in 0..dny {
                let wy = (y as f32 + 0.5 - dny as f32 * 0.5) * dst.cell_size;
                let sy = (wy / source.cell_size + sny as f32 * 0.5 - 0.5).round() as i32;
                for x in 0..dnx {
                    let wx = (x as f32 + 0.5 - dnx as f32 * 0.5) * dst.cell_size;
                    let sx = (wx / source.cell_size + snx as f32 * 0.5 - 0.5).round() as i32;
                    if sx < 0
                        || sx >= snx as i32
                        || sy < 0
                        || sy >= sny as i32
                        || sz < 0
                        || sz >= snz as i32
                    {
                        map.push(None);
                    } else {
                        map.push(Some(
                            sx as usize + snx as usize * (sy as usize + sny as usize * sz as usize),
                        ));
                    }
                }
            }
        }
        let sample_scalar = |values: &[f32]| -> Vec<f32> {
            map.iter()
                .map(|index| index.map(|i| values[i]).unwrap_or(0.0))
                .collect()
        };
        let sample_velocity = |values: &[[f32; 3]]| -> Vec<[f32; 3]> {
            map.iter()
                .map(|index| index.map(|i| values[i]).unwrap_or([0.0; 3]))
                .collect()
        };
        let density = sample_scalar(&decoded.volume.density);
        let temperature = sample_scalar(&decoded.volume.temperature);
        let velocity = sample_velocity(&decoded.volume.velocity);
        let scalar_stats = |values: &[f32]| {
            let min = values.iter().copied().fold(f32::INFINITY, f32::min);
            let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let sum: f32 = values.iter().sum();
            serde_json::json!({
                "min": if min.is_finite() { min } else { 0.0 },
                "max": if max.is_finite() { max } else { 0.0 },
                "sum": sum,
            })
        };
        let max_speed = velocity
            .iter()
            .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
            .fold(0.0f32, f32::max);
        let density_stats = scalar_stats(&density);
        let temperature_stats = scalar_stats(&temperature);
        if domain_active {
            self.domains
                .seed_domain(
                    &configs,
                    self.sim.turbulence_seed,
                    index,
                    &density,
                    &temperature,
                    &velocity,
                )
                .map_err(|error| format!("vdb import: domains: {error}"))?;
            self.apply_domain_view_with(&configs);
        } else {
            self.volume = Volume {
                density,
                temperature,
                velocity,
            };
        }
        let mut names = vec![decoded.density.name.clone()];
        if let Some(info) = &decoded.temperature {
            names.push(info.name.clone());
        }
        if let Some(info) = &decoded.fuel {
            names.push(info.name.clone());
        }
        if let Some(info) = &decoded.age {
            names.push(info.name.clone());
        }
        if let Some(info) = &decoded.velocity {
            names.push(info.name.clone());
        }
        for name in &decoded.other_grids {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        Ok(serde_json::json!({
            "unit_scale": transform.unit_scale,
            "up_axis": transform.up_axis.name(),
            "source": {
                "size": source.size,
                "cell_size": source.cell_size,
            },
            "grid": {
                "size": dst.size,
                "cell_size": dst.cell_size,
            },
            "grids": names,
            "density": density_stats,
            "temperature": temperature_stats,
            "max_speed": max_speed,
            "has_fuel": decoded.fuel_values.is_some(),
            "has_age": decoded.age_values.is_some(),
            "domain": seed_domain,
            "domain_name": configs.get(index).map(|config| config.name.clone()).unwrap_or_default(),
            "seeded_domain": domain_active,
        }))
    }

    /// Parses an OBJ mesh in the input buffer and seeds the domain that owns
    /// it (0-based `seed_domain`) with surface samples. The mesh is centred on
    /// its bounds, scaled by `scale` and moved by `offset` in metres, exactly
    /// like the desktop OBJ surface sampler. Returns a JSON summary.
    #[allow(clippy::too_many_arguments)]
    fn import_mesh(
        &mut self,
        bytes: &[u8],
        seed_domain: u32,
        samples: u32,
        scale: f32,
        offset: [f32; 3],
        rotation: [f32; 3],
        density_value: f32,
        temperature_value: f32,
        seed: u32,
    ) -> Result<serde_json::Value, String> {
        let configs = self
            .runtime_domain_configs
            .clone()
            .unwrap_or_else(|| self.domain_configs.clone());
        let domain_active = domains_active_for(&configs, self.domain_view);
        let domain_count = configs.len().max(1);
        let index = seed_domain as usize;
        if index >= domain_count {
            return Err(format!(
                "mesh import: seed domain {index} is out of range: the project has {domain_count} domain(s); 0 seeds the first domain"
            ));
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(format!(
                "mesh import: scale {scale} must be finite and positive"
            ));
        }
        if offset.iter().any(|value| !value.is_finite()) {
            return Err("mesh import: offset must be finite".to_string());
        }
        if rotation.iter().any(|value| !value.is_finite()) {
            return Err("mesh import: rotation must be finite".to_string());
        }
        if !density_value.is_finite() || !temperature_value.is_finite() {
            return Err("mesh import: density and temperature must be finite".to_string());
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "mesh import: the file is not UTF-8 OBJ text".to_string())?;
        let triangles = openember_mesh::parse_named(text, "browser import")
            .map_err(|error| format!("mesh import: {error}"))?;
        if triangles.is_empty() {
            return Err("mesh import: the OBJ file has no faces".to_string());
        }
        let surface = openember_mesh::Surface::new(triangles);
        let triangle_count = surface.triangle_count();
        let points = surface.sample_surface(
            samples.clamp(1, 200_000),
            u64::from(seed),
            offset,
            scale,
            rotation,
        );
        if points.is_empty() {
            return Err("mesh import: the OBJ file has no surface area to sample".to_string());
        }
        let target_grid = if domain_active {
            self.domains
                .prepare(&configs, self.sim.turbulence_seed)
                .map_err(|error| format!("mesh import: domains: {error}"))?;
            self.domains
                .domain_grid(index)
                .ok_or_else(|| format!("mesh import: seed domain {index} has no solver"))?
        } else {
            self.grid
        };
        let [nx, ny, nz] = target_grid.size;
        let cell = target_grid.cell_size;
        let mut volume = empty(target_grid);
        let mut seeded = vec![false; target_grid.cell_count()];
        let mut hits = 0usize;
        for point in &points {
            let x = (point[0] / cell + nx as f32 * 0.5).floor() as i32;
            let y = (point[1] / cell + ny as f32 * 0.5).floor() as i32;
            let z = (point[2] / cell + nz as f32 * 0.5).floor() as i32;
            if x < 0 || y < 0 || z < 0 || x >= nx as i32 || y >= ny as i32 || z >= nz as i32 {
                continue;
            }
            let at = x as usize + nx as usize * (y as usize + ny as usize * z as usize);
            volume.density[at] = volume.density[at].max(density_value);
            volume.temperature[at] = volume.temperature[at].max(temperature_value);
            seeded[at] = true;
            hits += 1;
        }
        let cells_seeded = seeded.iter().filter(|flag| **flag).count();
        if hits == 0 || cells_seeded == 0 {
            return Err(
                "mesh import: every mesh sample falls outside the grid; check offset and scale"
                    .to_string(),
            );
        }
        let density_sum: f32 = volume.density.iter().sum();
        let density_max = volume.density.iter().copied().fold(0.0f32, f32::max);
        if domain_active {
            self.domains
                .seed_domain(
                    &configs,
                    self.sim.turbulence_seed,
                    index,
                    &volume.density,
                    &volume.temperature,
                    &volume.velocity,
                )
                .map_err(|error| format!("mesh import: domains: {error}"))?;
            self.apply_domain_view_with(&configs);
        } else {
            self.volume = volume;
        }
        Ok(serde_json::json!({
            "triangles": triangle_count,
            "samples": points.len(),
            "hits": hits,
            "cells_seeded": cells_seeded,
            "density_sum": density_sum,
            "density_max": density_max,
            "grid": {
                "size": target_grid.size,
                "cell_size": target_grid.cell_size,
            },
            "domain": seed_domain,
            "domain_name": configs.get(index).map(|config| config.name.clone()).unwrap_or_default(),
            "seeded_domain": domain_active,
        }))
    }

    /// Clears the fields and starts again at frame 0 with the same project.
    fn reset(&mut self) -> Result<(), String> {
        let solver = CpuSolver::new(self.grid).map_err(|error| format!("solver: {error}"))?;
        self.solver = solver;
        self.volume = empty(self.grid);
        self.frame = 0;
        self.substeps = 1;
        self.force_calls = 0;
        self.domains.reset();
        self.domain_steps = 0;
        self.domain_order.clear();
        self.modulated_colliders = None;
        self.modulated_solids.clear();
        self.runtime_domain_configs = None;
        Ok(())
    }

    /// One output frame: evaluate the timeline keys for the volume solver,
    /// sample the emitters, apply masks, inject, clear collider cells and step
    /// the solver. The solver calls back inside each substep to apply the
    /// volume-mode Force nodes after advection, the same place as the GPU
    /// force pass. This is the same order as the CLI's `CpuRunner::step`, plus
    /// that CPU force pass.
    fn step_once(&mut self) -> Result<(), String> {
        let frame = self.frame;
        let time = frame as f32 * self.base_sim.dt;
        // A generic oscillator or modulator target can name any numeric
        // parameter of any node. When one exists, compile a copy of the graph
        // with this frame's writes applied, the same runtime-copy rule the
        // desktop stepping uses, so the changed parameter reaches the solver
        // on every step without changing the stored project.
        let runtime = runtime_compiled(&self.project, frame)?;
        // Runtime colliders can change geometry (`radius`, `size`, `position`,
        // ...). Voxelise only when the runtime collider list actually differs
        // from the stored one, and cache the last modulated geometry so steady
        // frames reuse its solid masks.
        let runtime_changed_colliders = runtime
            .as_ref()
            .is_some_and(|(_, compiled)| compiled.colliders != self.colliders);
        if runtime_changed_colliders {
            let colliders = &runtime.as_ref().expect("runtime checked").1.colliders;
            if self.modulated_colliders.as_deref() != Some(colliders.as_slice()) {
                let masks = openember_graph::colliders::voxelise(self.grid, colliders, None)
                    .map_err(|error| format!("colliders: {error}"))?;
                self.modulated_colliders = Some(colliders.clone());
                self.modulated_solids = masks;
            }
        }
        let runtime_configs = runtime
            .as_ref()
            .map(|(graph, compiled)| domain_configs_in(graph, compiled.params.turbulence_seed));
        self.sim = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.params)
            .unwrap_or(self.base_sim);
        apply_sim_keys(&self.timeline, frame as f32, &mut self.sim);
        // Emitter keys use the desktop inspector paths (`emitter.fuel`,
        // `emitter.rate`, `emitter.temperature`, `emitter.weight`); Particle
        // Emitters use `particle.*` and Bursts use `burst.*`. Only clone the
        // sources when one of those keys exists, so unkeyed scenes keep the
        // compiled list untouched.
        let base_emitters: &[EmitterSource] = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.emitters.as_slice())
            .unwrap_or(self.emitters.as_slice());
        let runtime_bases = runtime
            .as_ref()
            .map(|(graph, compiled)| emitter_bases_in(graph, &compiled.emitters));
        let emitter_keyed = self.timeline.keys.iter().any(|key| {
            key.path.starts_with("emitter.")
                || key.path.starts_with("particle.")
                || key.path.starts_with("burst.")
        });
        let mut keyed_emitters;
        let sources: &[EmitterSource] = if emitter_keyed {
            keyed_emitters = base_emitters.to_vec();
            let bases = runtime_bases
                .as_deref()
                .unwrap_or(self.emitter_bases.as_slice());
            apply_emitter_keys(&self.timeline, frame as f32, &mut keyed_emitters, bases);
            &keyed_emitters
        } else {
            base_emitters
        };
        let mut fields = emitter_fields_over(
            self.grid,
            sources,
            &self.timeline,
            frame as f32,
            self.sim.substeps,
            time,
        );
        let masks: &[CompiledMask] = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.masks.as_slice())
            .unwrap_or(self.masks.as_slice());
        // Mirror the desktop/GPU inject order: fuel takes the unmasked
        // emitter density target, so flame_curl and flame_tear have fuel to
        // burn in the browser CPU reference solver too.
        let fuel_target = fields.density.clone();
        apply_masks(&mut fields, self.grid, masks);
        let domains_run = match runtime_configs.as_deref() {
            Some(configs) => domains_active_for(configs, self.domain_view),
            None => self.domains_active(),
        };
        let [nx, ny, nz] = self.grid.size;
        if !fields.size.contains(&0) {
            for z in 0..fields.size[2] {
                for y in 0..fields.size[1] {
                    for x in 0..fields.size[0] {
                        let cx = fields.min[0] + x;
                        let cy = fields.min[1] + y;
                        let cz = fields.min[2] + z;
                        if cx >= nx || cy >= ny || cz >= nz {
                            continue;
                        }
                        let source = x as usize
                            + fields.size[0] as usize
                                * (y as usize + fields.size[1] as usize * z as usize);
                        let index = (cx + nx * (cy + ny * cz)) as usize;
                        let w = fields.weight[source].clamp(0.0, 1.0);
                        self.volume.density[index] +=
                            (fields.density[source] - self.volume.density[index]) * w;
                        {
                            let fuel = self.solver.fuel_mut();
                            fuel[index] += (fuel_target[source] - fuel[index]) * w;
                        }
                        if w > 0.0 && fields.density[source] > 0.0 {
                            self.solver.age_mut()[index] = 0.0;
                        }
                        self.volume.temperature[index] +=
                            (fields.temperature[source] - self.volume.temperature[index]) * w;
                        for axis in 0..3 {
                            self.volume.velocity[index][axis] += (fields.velocity[source][axis]
                                - self.volume.velocity[index][axis])
                                * w;
                        }
                    }
                }
            }
        }
        // Only build the domain injection packet when the domain runtime runs;
        // the single-grid path never reads it, so it stays allocation-free.
        let domain_injection = if domains_run {
            Some(DomainInjection {
                grid: self.grid,
                min: fields.min,
                size: fields.size,
                density: fields.density,
                fuel: fuel_target,
                temperature: fields.temperature,
                velocity: fields.velocity,
                weight: fields.weight,
            })
        } else {
            None
        };
        let solids: &[Vec<f32>] = if runtime_changed_colliders {
            &self.modulated_solids
        } else {
            &self.solids
        };
        for solid in solids {
            for (index, value) in solid.iter().enumerate() {
                if *value > 0.5 {
                    self.volume.density[index] = 0.0;
                    self.volume.temperature[index] = 0.0;
                    self.volume.velocity[index] = [0.0; 3];
                }
            }
        }
        // The GPU solver runs its force pass once per substep after advection.
        // The CPU solver's hook runs in that same place and hands us the
        // substep dt; the force noise time stays the frame time, as on the GPU.
        let forces: &[CompiledForce] = runtime
            .as_ref()
            .map(|(_, compiled)| compiled.forces.as_slice())
            .unwrap_or(self.forces.as_slice());
        let force_scale = if runtime.is_some() {
            openember_graph::force_scale(masks)
        } else {
            self.force_scale
        };
        let cell = self.grid.cell_size;
        let size = [nx as usize, ny as usize, nz as usize];
        let mut force_steps = 0u32;
        let substeps = self
            .solver
            .step_with_substep_hook(&mut self.volume, &self.sim, |vol, dt| {
                if openember_graph::volume_forces::apply_volume_forces(
                    vol,
                    forces,
                    force_scale,
                    time,
                    dt,
                    cell,
                    size,
                ) > 0
                {
                    force_steps += 1;
                }
            })
            .map_err(|error| format!("step: {error}"))?;
        self.force_calls = force_steps;
        self.substeps = substeps;
        if let Some(configs) = runtime_configs.as_deref() {
            if domains_active_for(configs, self.domain_view) {
                self.step_domains_with(configs, domain_injection.as_ref())?;
                self.runtime_domain_configs = Some(configs.to_vec());
            } else {
                self.runtime_domain_configs = None;
            }
        } else if self.domains_active() {
            self.runtime_domain_configs = None;
            let configs = self.domain_configs.clone();
            self.step_domains_with(&configs, domain_injection.as_ref())?;
        } else {
            self.runtime_domain_configs = None;
        }
        self.frame += 1;
        Ok(())
    }

    /// True when the desktop domain runtime runs instead of the single grid:
    /// more than one domain, a renamed first domain, or a view other than the
    /// composite.
    fn domains_active(&self) -> bool {
        domains_active_for(&self.domain_configs, self.domain_view)
    }

    /// Pressure field for the packed velocity alpha channel: the domain
    /// composite or picked domain pressure when the domain runtime is active,
    /// otherwise the single solver's last projection pressure. The Boxes view
    /// packs zero.
    fn packed_pressure(&self) -> Vec<f32> {
        if !self.domains_active() {
            return self.solver.pressure().to_vec();
        }
        let cells = self.grid.cell_count();
        let configs = self
            .runtime_domain_configs
            .as_deref()
            .unwrap_or(&self.domain_configs);
        match self.domain_view {
            0 => self
                .domains
                .composite_pressure(configs, self.grid, self.sim.turbulence_seed),
            255 => vec![0.0; cells],
            view => self
                .domains
                .composite_one_pressure(
                    configs,
                    view as usize - 1,
                    self.grid,
                    self.sim.turbulence_seed,
                )
                .unwrap_or_else(|| vec![0.0; cells]),
        }
    }

    /// Steps with the frame's configurations (runtime graph when modulation is
    /// active, otherwise the stored graph's configurations), injecting the
    /// frame's emitter fields into each domain at its bounds.
    fn step_domains_with(
        &mut self,
        configs: &[DomainConfig],
        injection: Option<&DomainInjection>,
    ) -> Result<(), String> {
        let stats = self
            .domains
            .step_with_injection(configs, &self.sim, self.grid, injection)
            .map_err(|error| format!("domains: {error}"))?;
        self.domain_steps = stats.stepped as u32;
        self.domain_order = stats.order.iter().map(|index| *index as u32).collect();
        self.apply_domain_view_with(configs);
        Ok(())
    }

    /// Rebuilds `self.volume` from the runtime's current fields for the picked
    /// view, without stepping.
    fn apply_domain_view(&mut self) {
        let configs = self
            .runtime_domain_configs
            .clone()
            .unwrap_or_else(|| self.domain_configs.clone());
        self.apply_domain_view_with(&configs);
    }

    fn apply_domain_view_with(&mut self, configs: &[DomainConfig]) {
        if !domains_active_for(configs, self.domain_view) {
            return;
        }
        let seed = self.sim.turbulence_seed;
        self.volume = match self.domain_view {
            0 => self.domains.composite(configs, self.grid, seed),
            255 => empty(self.grid),
            view => self
                .domains
                .composite_one(configs, view as usize - 1, self.grid, seed)
                .unwrap_or_else(|| empty(self.grid)),
        };
    }

    /// Picks the view: 0 composite, 1..=count one domain, 255 boxes.
    fn set_domain_view(&mut self, view: u32) -> Result<(), String> {
        let count = self.domain_configs.len() as u32;
        if view != 255 && view > count {
            return Err(format!(
                "domain view {view} is out of range: 0 is the composite, 1..={count} one domain, 255 the boxes"
            ));
        }
        self.domain_view = view;
        self.apply_domain_view();
        Ok(())
    }
}

/// Writes the keyed simulation parameters into the live `SimParams` for one
/// frame. Paths match the desktop inspector (`sim.buoyancy`, `sim.turbulence`,
/// `sim.vorticity`, `sim.gravity[0..2]`, `sim.dt`, `sim.cooling`); a path with
/// no key leaves the compiled value alone.
fn apply_sim_keys(timeline: &Timeline, frame: f32, sim: &mut SimParams) {
    if let Some(value) = timeline.value("sim.buoyancy", frame) {
        sim.buoyancy = value;
    }
    if let Some(value) = timeline.value("sim.vorticity", frame) {
        sim.vorticity = value;
    }
    for (axis, path) in ["sim.gravity[0]", "sim.gravity[1]", "sim.gravity[2]"]
        .iter()
        .enumerate()
    {
        if let Some(value) = timeline.value(path, frame) {
            sim.gravity[axis] = value;
        }
    }
    if let Some(value) = timeline.value("sim.dt", frame) {
        sim.dt = value;
    }
    if let Some(value) = timeline.value("sim.cooling", frame) {
        sim.cooling = value;
    }
    if let Some(value) = timeline.value("sim.turbulence", frame) {
        sim.turbulence = value;
    }
}

/// Compiles the runtime copy of the project graph for one frame when it has
/// generic oscillator or modulator writes. Returns None for a plain scene.
fn runtime_compiled(
    project: &Project,
    frame: u32,
) -> Result<Option<(openember_graph::Graph, openember_graph::CompiledGraph)>, String> {
    if !openember_graph::has_generic_modulation(&project.document.graph) {
        return Ok(None);
    }
    let mut graph = project.document.graph.clone();
    // Generic modulator seconds use the project's timeline simulation rate,
    // the same rate the timeline keys and the web inspector value use, not a
    // fixed 60 fps.
    let fps = project.document.timeline.fps.max(1) as f32;
    openember_graph::apply_modulation(&mut graph, frame as f32, fps);
    let compiled = openember_graph::compile(&graph).map_err(|error| format!("compile: {error}"))?;
    Ok(Some((graph, compiled)))
}

/// Runtime configurations of the Simulation node's domains, built from the
/// given graph (stored or runtime copy).
fn domain_configs_in(graph: &openember_graph::Graph, fallback_seed: u32) -> Vec<DomainConfig> {
    graph
        .domains()
        .iter()
        .map(|domain| domain.config(fallback_seed))
        .collect()
}

/// True when the domain runtime runs for these configurations and view.
fn domains_active_for(configs: &[DomainConfig], view: u32) -> bool {
    configs.len() > 1 || configs.first().is_some_and(|config| config.name != "Main") || view != 0
}

/// Raw node values for each compiled source: Emitter, Particle Emitter, or
/// Burst. Other sources get None.
fn emitter_bases(project: &Project, emitters: &[EmitterSource]) -> Vec<Option<EmitterBase>> {
    emitter_bases_in(&project.document.graph, emitters)
}

fn emitter_bases_in(
    graph: &openember_graph::Graph,
    emitters: &[EmitterSource],
) -> Vec<Option<EmitterBase>> {
    emitters
        .iter()
        .map(|source| {
            let node = graph.node(source.node)?;
            match &node.kind {
                NodeKind::Emitter(params) => Some(EmitterBase {
                    kind: EmitterKind::Emitter,
                    fuel: params.fuel,
                    rate: params.rate,
                    weight: params.weight,
                    mesh_density: params.shape.mesh.density,
                    heat: params.temperature,
                }),
                NodeKind::ParticleEmitter(params) => Some(EmitterBase {
                    kind: EmitterKind::Particle,
                    fuel: params.fuel,
                    rate: params.rate,
                    weight: params.weight,
                    mesh_density: params.shape.mesh.density,
                    heat: params.heat,
                }),
                NodeKind::Burst(params) => Some(EmitterBase {
                    kind: EmitterKind::Burst,
                    fuel: params.fuel,
                    rate: 1.0,
                    weight: source.weight,
                    mesh_density: 0.0,
                    heat: params.heat,
                }),
                _ => None,
            }
        })
        .collect()
}

/// Writes keyed Emitter, Particle Emitter and Burst parameters onto a frame's
/// copy of the compiled emitters, with the same paths and rules as the desktop
/// inspector.
///
/// Emitter (`emitter.fuel`, `emitter.rate`, `emitter.temperature`,
/// `emitter.weight`): fuel and rate multiply, rate also scales the mesh sample
/// density, temperature overrides the compiled heat and weight is clamped to
/// 0..1.
///
/// Particle Emitter (`particle.fuel`, `particle.rate`, `particle.heat`,
/// `particle.weight`): the values go into the cloned `ParticleParams` and the
/// source mirrors fuel and heat. As on the desktop, the particle rate (puffs
/// per second) does not scale fuel.
///
/// Burst (`burst.fuel`, `burst.heat`, `burst.weight`): fuel and heat override
/// the compiled burst and the source mirrors them; weight is clamped to 0..1.
///
/// A path with no key leaves the compiled value alone.
fn apply_emitter_keys(
    timeline: &Timeline,
    frame: f32,
    emitters: &mut [EmitterSource],
    bases: &[Option<EmitterBase>],
) {
    for (source, base) in emitters.iter_mut().zip(bases) {
        let Some(base) = base else {
            continue;
        };
        match base.kind {
            EmitterKind::Emitter => {
                let fuel = timeline.value("emitter.fuel", frame).unwrap_or(base.fuel);
                let rate = timeline.value("emitter.rate", frame).unwrap_or(base.rate);
                source.fuel = fuel * rate;
                if let Some(temperature) = timeline.value("emitter.temperature", frame) {
                    source.temperature = temperature;
                }
                source.weight = timeline
                    .value("emitter.weight", frame)
                    .unwrap_or(base.weight)
                    .clamp(0.0, 1.0);
                source.sample_density = base.mesh_density * rate;
            }
            EmitterKind::Particle => {
                let fuel = timeline.value("particle.fuel", frame).unwrap_or(base.fuel);
                let rate = timeline.value("particle.rate", frame).unwrap_or(base.rate);
                let heat = timeline.value("particle.heat", frame).unwrap_or(base.heat);
                let weight = timeline
                    .value("particle.weight", frame)
                    .unwrap_or(base.weight)
                    .clamp(0.0, 1.0);
                source.fuel = fuel;
                source.temperature = heat;
                source.weight = weight;
                source.sample_density = base.mesh_density;
                if let Some(params) = source.particles.as_mut() {
                    params.fuel = fuel;
                    params.heat = heat;
                    params.rate = rate;
                    params.weight = weight;
                }
            }
            EmitterKind::Burst => {
                let fuel = timeline.value("burst.fuel", frame).unwrap_or(base.fuel);
                let heat = timeline.value("burst.heat", frame).unwrap_or(base.heat);
                let weight = timeline
                    .value("burst.weight", frame)
                    .unwrap_or(base.weight)
                    .clamp(0.0, 1.0);
                source.fuel = fuel;
                source.temperature = heat;
                source.weight = weight;
                if let Some(burst) = source.burst.as_mut() {
                    burst.fuel = fuel;
                    burst.heat = heat;
                }
            }
        }
    }
}

fn empty(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

#[derive(Default)]
struct Shared {
    engine: Option<Engine>,
    input: Vec<u8>,
    output: Vec<u8>,
    message: Vec<u8>,
    packed_fields: Vec<f32>,
    packed_velocity: Vec<f32>,
    /// Peak absolute pressure packed into the velocity alpha channel; the
    /// pressure AOV divides by this, the same rule as desktop `pressure_scale`.
    packed_pressure_scale: f32,
    sprites: Vec<f32>,
    /// OpenVDB bytes of the last `oe_export_vdb` call.
    vdb: Vec<u8>,
}

thread_local! {
    static SHARED: RefCell<Shared> = RefCell::new(Shared::default());
}

fn set_message(text: &str) {
    SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        shared.message.clear();
        shared.message.extend_from_slice(text.as_bytes());
    });
}

fn finish(result: Result<(), String>) -> i32 {
    match result {
        Ok(()) => {
            set_message("");
            0
        }
        Err(error) => {
            set_message(&error);
            1
        }
    }
}

fn input_bytes(len: u32) -> Result<Vec<u8>, String> {
    SHARED.with(|shared| {
        let shared = shared.borrow();
        let len = len as usize;
        if len > shared.input.len() {
            return Err(format!(
                "input length {len} is larger than the buffer ({})",
                shared.input.len()
            ));
        }
        Ok(shared.input[..len].to_vec())
    })
}

fn input_text(len: u32) -> Result<String, String> {
    SHARED.with(|shared| {
        let shared = shared.borrow();
        let len = len as usize;
        if len > shared.input.len() {
            return Err(format!(
                "input length {len} is larger than the buffer ({})",
                shared.input.len()
            ));
        }
        std::str::from_utf8(&shared.input[..len])
            .map(str::to_owned)
            .map_err(|error| format!("input is not UTF-8: {error}"))
    })
}

fn parse_project(text: &str) -> Result<Project, String> {
    Project::parse_json(text).map_err(|error| format!("project: {error}"))
}

/// Reserves `len` bytes in the shared input buffer and returns the address.
/// The page writes the project JSON there, then calls a function with `len`.
///
/// # Safety
///
/// The returned pointer is valid until the next call that resizes the input
/// buffer. The caller must not write more than `len` bytes.
#[unsafe(no_mangle)]
pub extern "C" fn oe_input_ptr(len: u32) -> u32 {
    SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        shared.input.resize(len as usize, 0);
        shared.input.as_mut_ptr() as usize as u32
    })
}

/// Creates a new empty project with the built-in plume and stores its JSON in
/// the output buffer, ready to pass to [`oe_load_project`]. The input buffer
/// holds the project name.
#[unsafe(no_mangle)]
pub extern "C" fn oe_new_project(len: u32, _resolution: u32) -> i32 {
    let name = match input_text(len) {
        Ok(name) => name,
        Err(error) => return finish(Err(error)),
    };
    let name = if name.trim().is_empty() {
        "untitled".to_string()
    } else {
        name
    };
    let project = Project::new_empty(&name);
    match project.to_json() {
        Ok(json) => {
            SHARED.with(|shared| {
                shared.borrow_mut().output = json.into_bytes();
            });
            finish(Ok(()))
        }
        Err(error) => finish(Err(format!("project: {error}"))),
    }
}

/// Sets the device limits the page reports: the WebGL max 3D texture size
/// and the memory ceiling for grid allocation. A zero value keeps the default.
#[unsafe(no_mangle)]
pub extern "C" fn oe_set_limits(max_texture: u32, memory_bytes: u32) -> i32 {
    let old = current_limits();
    LIMITS.with(|limits| {
        limits.set(DeviceLimits {
            max_texture: if max_texture == 0 {
                old.max_texture
            } else {
                max_texture
            },
            memory_bytes: if memory_bytes == 0 {
                old.memory_bytes
            } else {
                memory_bytes
            },
        })
    });
    0
}

/// Bytes a grid needs at the 192 bytes/cell accounting rule.
#[unsafe(no_mangle)]
pub extern "C" fn oe_grid_bytes(resolution: u32) -> u32 {
    grid_bytes(resolution).min(u32::MAX as u64) as u32
}

/// Memory ceiling in bytes currently set for grid allocation.
#[unsafe(no_mangle)]
pub extern "C" fn oe_memory_limit() -> u32 {
    current_limits().memory_bytes
}

/// Max 3D texture size in cells per axis currently set.
#[unsafe(no_mangle)]
pub extern "C" fn oe_max_texture_limit() -> u32 {
    current_limits().max_texture
}

/// Parses a project from the input buffer and starts a fresh run at
/// `resolution` cells per axis.
#[unsafe(no_mangle)]
pub extern "C" fn oe_load_project(len: u32, resolution: u32) -> i32 {
    let result = (|| {
        let text = input_text(len)?;
        let project = parse_project(&text)?;
        let engine = Engine::new(project, resolution)?;
        SHARED.with(|shared| shared.borrow_mut().engine = Some(engine));
        Ok(())
    })();
    finish(result)
}

/// Parses a changed project from the input buffer and keeps the running fields
/// and solver when the grid size does not change.
#[unsafe(no_mangle)]
pub extern "C" fn oe_update_project(len: u32) -> i32 {
    let result = (|| {
        let text = input_text(len)?;
        let project = parse_project(&text)?;
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            let shared = &mut *shared;
            let Some(engine) = shared.engine.as_mut() else {
                return Err("no project is loaded".to_string());
            };
            engine.update(project)
        })
    })();
    finish(result)
}

/// Rebuilds the solver at a new resolution with the current project and clears
/// the fields.
#[unsafe(no_mangle)]
pub extern "C" fn oe_set_resolution(resolution: u32) -> i32 {
    let result = SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let Some(engine) = shared.engine.as_ref() else {
            return Err("no project is loaded".to_string());
        };
        let project = engine.project.clone();
        let rebuilt = Engine::new(project, resolution)?;
        shared.engine = Some(rebuilt);
        Ok(())
    });
    finish(result)
}

/// Clears the fields and restarts at frame 0.
#[unsafe(no_mangle)]
pub extern "C" fn oe_reset() -> i32 {
    let result = SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        match shared.engine.as_mut() {
            Some(engine) => engine.reset(),
            None => Err("no project is loaded".to_string()),
        }
    });
    finish(result)
}

/// Advances the simulation by `frames` output frames.
#[unsafe(no_mangle)]
pub extern "C" fn oe_step(frames: u32) -> i32 {
    let result = SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let Some(engine) = shared.engine.as_mut() else {
            return Err("no project is loaded".to_string());
        };
        for _ in 0..frames {
            engine.step_once()?;
        }
        Ok(())
    });
    finish(result)
}

/// Parses the project in the input buffer with the real project reader and
/// writes the canonical `.ember` JSON to the output buffer.
#[unsafe(no_mangle)]
pub extern "C" fn oe_normalize_project(len: u32) -> i32 {
    let result = (|| {
        let text = input_text(len)?;
        let project = parse_project(&text)?;
        let json = project
            .to_json()
            .map_err(|error| format!("project: {error}"))?;
        SHARED.with(|shared| {
            shared.borrow_mut().output = json.into_bytes();
        });
        Ok(())
    })();
    finish(result)
}

/// Evaluates a timeline path (read from the input buffer, e.g.
/// `sim.buoyancy`) at `frame`, returning NaN when the path has no keys.
#[unsafe(no_mangle)]
pub extern "C" fn oe_timeline_value(len: u32, frame: f32) -> f32 {
    SHARED.with(|shared| {
        let shared = shared.borrow();
        let Ok(path) = input_text_borrowed(&shared, len) else {
            return f32::NAN;
        };
        let Some(engine) = shared.engine.as_ref() else {
            return f32::NAN;
        };
        engine.timeline.value(&path, frame).unwrap_or(f32::NAN)
    })
}

/// Number of Force nodes linked to the Simulation node that act on the smoke
/// volume (`volume` or `both` mode).
#[unsafe(no_mangle)]
pub extern "C" fn oe_volume_force_count() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine
            .forces
            .iter()
            .filter(|force| force.mode.hits_volume())
            .count() as u32,
        None => 0,
    })
}

fn input_text_borrowed(shared: &Shared, len: u32) -> Result<String, String> {
    let len = len as usize;
    if len > shared.input.len() {
        return Err(format!(
            "input length {len} is larger than the buffer ({})",
            shared.input.len()
        ));
    }
    std::str::from_utf8(&shared.input[..len])
        .map(str::to_owned)
        .map_err(|error| format!("input is not UTF-8: {error}"))
}

/// Samples every particle emitter of the loaded project at `time` seconds
/// with the core's CPU puff flight. Returns the sprite count; each sprite is
/// 11 f32 values at [`oe_sprites_ptr`] (see `Engine::sprites`).
#[unsafe(no_mangle)]
pub extern "C" fn oe_sprites(time: f32) -> u32 {
    SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let list = match shared.engine.as_ref() {
            Some(engine) => engine.sprites(time),
            None => Vec::new(),
        };
        let count = (list.len() / 11) as u32;
        shared.sprites = list;
        count
    })
}

/// Address of the sprite buffer filled by [`oe_sprites`], as a float index.
#[unsafe(no_mangle)]
pub extern "C" fn oe_sprites_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().sprites.as_ptr() as usize as u32)
}

/// Number of f32 values in the sprite buffer (11 per sprite).
#[unsafe(no_mangle)]
pub extern "C" fn oe_sprites_len() -> u32 {
    SHARED.with(|shared| shared.borrow().sprites.len() as u32)
}

/// Address of the output buffer written by [`oe_new_project`] and
/// [`oe_normalize_project`].
#[unsafe(no_mangle)]
pub extern "C" fn oe_output_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().output.as_ptr() as usize as u32)
}

/// Byte length of the output buffer.
#[unsafe(no_mangle)]
pub extern "C" fn oe_output_len() -> u32 {
    SHARED.with(|shared| shared.borrow().output.len() as u32)
}

/// Writes the particle stream of the loaded project at `frame` into the
/// output buffer: format 0 is JSON, 1 is CSV; `full` 0 is points (position,
/// size and life), 1 adds velocity. The same rows the desktop `export
/// particles` command and the Export: Particles node write.
#[unsafe(no_mangle)]
pub extern "C" fn oe_particles_export(frame: u32, format: u32, full: u32) -> i32 {
    oe_particles_export_spawn(frame, format, full, 0)
}

/// Particle stream export with the spawn-frame option, used by the web
/// multi-frame range exporter. Parameters are the same as
/// [`oe_particles_export`] plus `spawn_per_frame`; the spawn range stays at the
/// desktop default 0..=60.
#[unsafe(no_mangle)]
pub extern "C" fn oe_particles_export_spawn(
    frame: u32,
    format: u32,
    full: u32,
    spawn_per_frame: u32,
) -> i32 {
    oe_particles_export_range(frame, format, full, spawn_per_frame, 0, 60)
}

/// Particle stream export with the Export: Particles node spawn range, used by
/// the web range, folder and ZIP exporters. Rows match the desktop
/// `rows_for_frame` (`spawn_range` filters Burst spawn frames the same way).
#[unsafe(no_mangle)]
pub extern "C" fn oe_particles_export_range(
    frame: u32,
    format: u32,
    full: u32,
    spawn_per_frame: u32,
    spawn_low: u32,
    spawn_high: u32,
) -> i32 {
    SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let Some(engine) = shared.engine.as_ref() else {
            return 1;
        };
        let params = ExportParticlesParams {
            stream_type: if full != 0 {
                ParticleStreamType::Full
            } else {
                ParticleStreamType::Points
            },
            spawn_per_frame: spawn_per_frame != 0,
            spawn_range: [spawn_low, spawn_high],
            ..ExportParticlesParams::default()
        };
        let rows = rows_for_frame(&engine.project.document.graph, &params, frame);
        let text = if format == 1 {
            csv_for(&rows, params.stream_type)
        } else {
            json_for(&rows, params.stream_type)
        };
        shared.output.clear();
        shared.output.extend_from_slice(text.as_bytes());
        0
    })
}

/// Encodes the live volume as an OpenVDB file (density, temperature and
/// velocity grids, no compression) into the VDB buffer. The page copies it
/// out with `oe_vdb_ptr` and `oe_vdb_len`.
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_vdb() -> i32 {
    export_vdb_with(1.0, 0)
}

/// Encodes the live volume as an OpenVDB file with a scene unit scale
/// (`unit_scale` metres per VDB unit) and up axis (`up_axis_z` 1 for Z up).
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_vdb_transform(unit_scale: f32, up_axis_z: u32) -> i32 {
    export_vdb_with(unit_scale, up_axis_z)
}

fn vdb_transform(unit_scale: f32, up_axis_z: u32) -> openember_io::VdbTransform {
    openember_io::VdbTransform {
        unit_scale,
        up_axis: if up_axis_z != 0 {
            openember_io::VdbUpAxis::Z
        } else {
            openember_io::VdbUpAxis::Y
        },
    }
}

fn export_vdb_with(unit_scale: f32, up_axis_z: u32) -> i32 {
    let result = SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let Some(engine) = shared.engine.as_ref() else {
            return Err("there is no loaded project to export".to_string());
        };
        let transform = vdb_transform(unit_scale, up_axis_z);
        // The browser build uses the compact density + temperature layout:
        // OpenVDB-rs reads the system clock for its file UUID, which traps on
        // wasm32-unknown-unknown. The host test build uses the same encoder so
        // the transform path is covered by cargo test.
        let bytes = openember_io::encode_vdb_compact_with_transform(
            &engine.grid,
            &engine.volume.density,
            &engine.volume.temperature,
            0.0,
            transform,
        )
        .map_err(|error| format!("vdb export: {error}"))?;
        shared.vdb = bytes;
        Ok(())
    });
    finish(result)
}

/// Decodes OpenVDB bytes from the shared input buffer and replaces the live
/// volume with the resampled fields, applying the same unit scale (`metres per
/// VDB unit`) and up axis (`up_axis_z` 1 for Z up) as the export. Writes a JSON
/// summary (transform, source grid, grids, density/temperature/velocity
/// stats) to the output buffer. Rejects a non-finite or non-positive unit scale
/// and any scaled voxel size that is not finite and positive.
#[unsafe(no_mangle)]
pub extern "C" fn oe_import_vdb(
    len: u32,
    unit_scale: f32,
    up_axis_z: u32,
    seed_domain: u32,
) -> i32 {
    let result = (|| -> Result<(), String> {
        let bytes = input_bytes(len)?;
        let transform = vdb_transform(unit_scale, up_axis_z);
        let info = SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            let Some(engine) = shared.engine.as_mut() else {
                return Err("there is no loaded project to import into".to_string());
            };
            engine.import_vdb_into(&bytes, transform, seed_domain)
        })?;
        SHARED.with(|shared| {
            shared.borrow_mut().output = info.to_string().into_bytes();
        });
        Ok(())
    })();
    finish(result)
}

/// Parses OBJ text from the shared input buffer and seeds the owning domain
/// (`seed_domain`, 0-based) with surface samples. `samples` is clamped to
/// 1..=200000, `scale` is a positive multiplier, `offset` is in metres from
/// the box centre, `density` and `temperature` are the per-cell values and
/// `seed` makes the surface sampling deterministic. Writes a JSON summary to
/// the output buffer.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn oe_import_mesh(
    len: u32,
    seed_domain: u32,
    samples: u32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    offset_z: f32,
    density: f32,
    temperature: f32,
    seed: u32,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
) -> i32 {
    let result = (|| -> Result<(), String> {
        let bytes = input_bytes(len)?;
        let info = SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            let Some(engine) = shared.engine.as_mut() else {
                return Err("there is no loaded project to import into".to_string());
            };
            engine.import_mesh(
                &bytes,
                seed_domain,
                samples,
                scale,
                [offset_x, offset_y, offset_z],
                [rotation_x, rotation_y, rotation_z],
                density,
                temperature,
                seed,
            )
        })?;
        SHARED.with(|shared| {
            shared.borrow_mut().output = info.to_string().into_bytes();
        });
        Ok(())
    })();
    finish(result)
}

/// Encodes the live volume as an OpenVDB file with selected grids and
/// compression. `field_bits`: 1 density, 2 temperature, 4 fuel, 8 velocity,
/// 16 age.
/// `compression`: 0 none, 1 zip, 2 blosc. It calls the same shared encoder as
/// the desktop VDB writer.
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_vdb_fields(
    unit_scale: f32,
    up_axis_z: u32,
    field_bits: u32,
    compression: u32,
) -> i32 {
    let result = SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let Some(engine) = shared.engine.as_ref() else {
            return Err("there is no loaded project to export".to_string());
        };
        let mut fields = Vec::new();
        if field_bits & 1 != 0 {
            fields.push(openember_io::VdbField::Density);
        }
        if field_bits & 2 != 0 {
            fields.push(openember_io::VdbField::Temperature);
        }
        if field_bits & 4 != 0 {
            fields.push(openember_io::VdbField::Fuel);
        }
        if field_bits & 8 != 0 {
            fields.push(openember_io::VdbField::Velocity);
        }
        if field_bits & 16 != 0 {
            fields.push(openember_io::VdbField::Age);
        }
        if fields.is_empty() {
            return Err("select at least one VDB grid".to_string());
        }
        let compression = match compression {
            0 => openember_io::VdbCompression::None,
            1 => openember_io::VdbCompression::Zip,
            2 => openember_io::VdbCompression::Blosc,
            other => return Err(format!("unknown VDB compression code {other}")),
        };
        let transform = openember_io::VdbTransform {
            unit_scale,
            up_axis: if up_axis_z != 0 {
                openember_io::VdbUpAxis::Z
            } else {
                openember_io::VdbUpAxis::Y
            },
        };
        let fuel = engine.solver.fuel();
        let age = engine.solver.age();
        let data = openember_io::VdbFieldData {
            fields: &fields,
            density: &engine.volume.density,
            temperature: &engine.volume.temperature,
            fuel,
            age,
            velocity: &engine.volume.velocity,
        };
        let bytes = openember_io::encode_vdb_with_fields_transform(
            &engine.grid,
            &data,
            0.0,
            compression,
            transform,
        )
        .map_err(|error| format!("vdb export: {error}"))?;
        shared.vdb = bytes;
        Ok(())
    });
    finish(result)
}

/// Address of the OpenVDB bytes written by `oe_export_vdb`.
#[unsafe(no_mangle)]
pub extern "C" fn oe_vdb_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().vdb.as_ptr() as usize as u32)
}

/// Byte length of the OpenVDB bytes written by `oe_export_vdb`.
#[unsafe(no_mangle)]
pub extern "C" fn oe_vdb_len() -> u32 {
    SHARED.with(|shared| shared.borrow().vdb.len() as u32)
}

/// Version string of this WASM bridge, for the build envelope.
static BRIDGE_VERSION: &str = concat!("openember-web ", env!("CARGO_PKG_VERSION"));

/// Writes one frame file name from the shared exporter's pattern tokens.
/// The input buffer holds JSON `{pattern, name, frame, ext}`; the output
/// buffer holds the file name.
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_frame_name(len: u32) -> i32 {
    let result = (|| -> Result<(), String> {
        let text = input_text(len)?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("request: {error}"))?;
        let string = |key: &str| -> Result<String, String> {
            value
                .get(key)
                .and_then(|item| item.as_str())
                .map(str::to_string)
                .ok_or_else(|| format!("request needs a string {key}"))
        };
        let frame = value
            .get("frame")
            .and_then(|item| item.as_u64())
            .ok_or_else(|| "request needs an integer frame".to_string())?
            as u32;
        let name = openember_io::export::naming::file_name(
            &string("pattern")?,
            &string("name")?,
            frame,
            &string("ext")?,
        );
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            shared.output.clear();
            shared.output.extend_from_slice(name.as_bytes());
        });
        Ok(())
    })();
    finish(result)
}

/// Encodes one sequence frame with the shared exporter encoders. `format` 0 is
/// PNG with 8-bit RGBA bytes in the input buffer; `format` 1 is EXR with
/// linear RGBA f32 little-endian values, at `bit_depth` 16 (half float) or 32.
/// The output buffer holds the file bytes.
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_sequence_frame(
    width: u32,
    height: u32,
    format: u32,
    bit_depth: u32,
    len: u32,
) -> i32 {
    let result = (|| -> Result<(), String> {
        if width == 0 || height == 0 {
            return Err("sequence frame needs nonzero width and height".to_string());
        }
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| "sequence frame dimensions overflow".to_string())?;
        let bytes = input_bytes(len)?;
        let encoded = match format {
            0 => {
                let expected = pixels
                    .checked_mul(4)
                    .ok_or_else(|| "sequence frame dimensions overflow".to_string())?;
                if bytes.len() != expected {
                    return Err(format!(
                        "PNG needs {expected} RGBA bytes for {width} x {height}, got {}",
                        bytes.len()
                    ));
                }
                openember_io::encode_rgba_png(width, height, &bytes)
                    .map_err(|error| format!("png: {error}"))?
            }
            1 => {
                if bit_depth != 16 && bit_depth != 32 {
                    return Err("EXR bit depth must be 16 or 32".to_string());
                }
                let expected = pixels
                    .checked_mul(16)
                    .ok_or_else(|| "EXR dimensions overflow".to_string())?;
                if bytes.len() != expected {
                    return Err(format!(
                        "EXR needs {expected} f32 RGBA bytes for {width} x {height}, got {}",
                        bytes.len()
                    ));
                }
                let values: Vec<f32> = bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|chunk| f32::from_le_bytes(*chunk))
                    .collect();
                if bit_depth == 16 {
                    openember_io::export::exr::encode_half(width, height, &values)
                        .map_err(|error| format!("exr: {error}"))?
                } else {
                    openember_io::export::exr::encode(width, height, &values)
                        .map_err(|error| format!("exr: {error}"))?
                }
            }
            other => return Err(format!("unknown sequence format {other}")),
        };
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            shared.output.clear();
            shared.output.extend_from_slice(&encoded);
        });
        Ok(())
    })();
    finish(result)
}

/// Builds the sequence manifest JSON with the shared exporter's `Manifest`.
/// The input buffer holds JSON with the settings fields (`name`, `start`,
/// `end`, `step`, `width`, `height`, `format`, `pattern`, `bit_depth`),
/// `cancelled`, `resumed` and `files` (the manifest file entries).
#[unsafe(no_mangle)]
pub extern "C" fn oe_export_sequence_manifest(len: u32) -> i32 {
    let result = (|| -> Result<(), String> {
        let text = input_text(len)?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("request: {error}"))?;
        let integer = |key: &str| -> Result<u32, String> {
            value
                .get(key)
                .and_then(|item| item.as_u64())
                .map(|number| number as u32)
                .ok_or_else(|| format!("request needs an integer {key}"))
        };
        let name = value
            .get("name")
            .and_then(|item| item.as_str())
            .unwrap_or("openember")
            .to_string();
        let pattern = value
            .get("pattern")
            .and_then(|item| item.as_str())
            .unwrap_or(openember_io::export::naming::DEFAULT_PATTERN)
            .to_string();
        let format = match integer("format")? {
            0 => openember_io::export::Format::Png,
            1 => openember_io::export::Format::Exr,
            other => return Err(format!("unknown sequence format {other}")),
        };
        let files_value = value
            .get("files")
            .cloned()
            .ok_or_else(|| "request needs files".to_string())?;
        let files: Vec<openember_io::export::manifest::ManifestFile> =
            serde_json::from_value(files_value).map_err(|error| format!("files: {error}"))?;
        let pass = value
            .get("pass")
            .and_then(|item| item.as_str())
            .unwrap_or("beauty")
            .to_string();
        let settings = openember_io::export::ExportSettings {
            name,
            pattern,
            pass,
            start: integer("start")?,
            end: integer("end")?,
            step: integer("step")?,
            width: integer("width")?,
            height: integer("height")?,
            fps: integer("fps").unwrap_or(60).max(1),
            format,
            bit_depth: integer("bit_depth")?,
            ..openember_io::export::ExportSettings::default()
        };
        let identity = value
            .get("identity")
            .and_then(|item| item.as_str())
            .unwrap_or("")
            .to_string();
        let cancelled = value
            .get("cancelled")
            .and_then(|item| item.as_bool())
            .unwrap_or(false);
        let resumed = value
            .get("resumed")
            .and_then(|item| item.as_u64())
            .unwrap_or(0) as u32;
        let mut manifest =
            openember_io::export::manifest::Manifest::new(&settings, &files, cancelled, false);
        manifest.resumed = resumed;
        manifest.source_identity = identity;
        let text = serde_json::to_string_pretty(&manifest)
            .map_err(|error| format!("manifest: {error}"))?;
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            shared.output.clear();
            shared.output.extend_from_slice(text.as_bytes());
        });
        Ok(())
    })();
    finish(result)
}

/// Builds the particle export manifest JSON with the shared type in
/// `openember_io::export::particle`. The input buffer holds JSON with the
/// settings fields (`name`, `format`, `stream`, `start`, `end`, `step`,
/// `one_file_per_frame`, `spawn_per_frame`, `source_identity`), `cancelled`,
/// `resumed` and `files` (`path`, `frame`, `bytes`, `checksum`).
#[unsafe(no_mangle)]
pub extern "C" fn oe_particle_manifest(len: u32) -> i32 {
    let result = (|| -> Result<(), String> {
        let text = input_text(len)?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("request: {error}"))?;
        let string = |key: &str| -> String {
            value
                .get(key)
                .and_then(|item| item.as_str())
                .unwrap_or("")
                .to_string()
        };
        let integer = |key: &str| -> Result<u32, String> {
            value
                .get(key)
                .and_then(|item| item.as_u64())
                .map(|number| number as u32)
                .ok_or_else(|| format!("request needs an integer {key}"))
        };
        let flag = |key: &str| -> bool {
            value
                .get(key)
                .and_then(|item| item.as_bool())
                .unwrap_or(false)
        };
        let settings = openember_io::export::particle::ParticleSettings {
            name: string("name"),
            format: string("format"),
            stream: string("stream"),
            start: integer("start")?,
            end: integer("end")?,
            step: integer("step")?.max(1),
            one_file_per_frame: flag("one_file_per_frame"),
            spawn_per_frame: flag("spawn_per_frame"),
            source_identity: string("source_identity"),
        };
        let mut files = Vec::new();
        if let Some(items) = value.get("files").and_then(|item| item.as_array()) {
            for item in items {
                files.push(openember_io::export::particle::ParticleManifestFile {
                    path: item
                        .get("path")
                        .and_then(|part| part.as_str())
                        .unwrap_or("")
                        .to_string(),
                    frame: item
                        .get("frame")
                        .and_then(|part| part.as_u64())
                        .map(|frame| frame as u32),
                    bytes: item
                        .get("bytes")
                        .and_then(|part| part.as_u64())
                        .unwrap_or(0),
                    checksum: item
                        .get("checksum")
                        .and_then(|part| part.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
        let cancelled = flag("cancelled");
        let resumed = value
            .get("resumed")
            .and_then(|item| item.as_u64())
            .unwrap_or(0) as u32;
        let manifest = openember_io::export::particle::ParticleManifest::new(
            &settings, files, cancelled, resumed,
        );
        let text = openember_io::export::particle::to_json(&manifest)
            .map_err(|error| format!("particle manifest: {error}"))?;
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            shared.output.clear();
            shared.output.extend_from_slice(text.as_bytes());
        });
        Ok(())
    })();
    finish(result)
}

/// Address of the bridge version string, as UTF-8 bytes.
#[unsafe(no_mangle)]
pub extern "C" fn oe_bridge_version_ptr() -> u32 {
    BRIDGE_VERSION.as_ptr() as usize as u32
}

/// Byte length of the bridge version string.
#[unsafe(no_mangle)]
pub extern "C" fn oe_bridge_version_len() -> u32 {
    BRIDGE_VERSION.len() as u32
}

/// Address of the last error message, as UTF-8 bytes.
#[unsafe(no_mangle)]
pub extern "C" fn oe_message_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().message.as_ptr() as usize as u32)
}

/// Byte length of the last error message.
#[unsafe(no_mangle)]
pub extern "C" fn oe_message_len() -> u32 {
    SHARED.with(|shared| shared.borrow().message.len() as u32)
}

/// Cells per axis of the current grid, or 0 before a project loads.
#[unsafe(no_mangle)]
pub extern "C" fn oe_res() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.grid.size[0],
        None => 0,
    })
}

/// Total cells in the current grid.
#[unsafe(no_mangle)]
pub extern "C" fn oe_cells() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.grid.cell_count() as u32,
        None => 0,
    })
}

/// Output frames stepped since the last reset.
#[unsafe(no_mangle)]
pub extern "C" fn oe_frame() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.frame,
        None => 0,
    })
}

/// Substeps the solver chose from the CFL limit on the last step.
#[unsafe(no_mangle)]
pub extern "C" fn oe_last_substeps() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.substeps,
        None => 0,
    })
}

/// Number of Force-node passes that ran in the last output frame: one per
/// active volume force per substep.
#[unsafe(no_mangle)]
pub extern "C" fn oe_force_calls() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.force_calls,
        None => 0,
    })
}

/// Number of simulation domains on the first Simulation node (1 for an old
/// project without a domain list).
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_count() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.domain_configs.len() as u32,
        None => 0,
    })
}

/// Picks the domain view: 0 the composite, 1..=count one domain, 255 boxes.
/// Returns 0 on success and writes a message on an out-of-range view.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_set_view(view: u32) -> i32 {
    let result = SHARED.with(|shared| match shared.borrow_mut().engine.as_mut() {
        Some(engine) => engine.set_domain_view(view),
        None => Err("no project is loaded".to_owned()),
    });
    finish(result)
}

/// The picked domain view.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_view() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.domain_view,
        None => 0,
    })
}

/// Domains stepped in the last output frame.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domains_stepped() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.domain_steps,
        None => 0,
    })
}

/// Number of indices in the last step order, at [`oe_domain_order_ptr`].
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_order_len() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.domain_order.len() as u32,
        None => 0,
    })
}

/// Address of the last step order as `u32` indices, cheapest first.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_order_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.domain_order.as_ptr() as usize as u32,
        None => 0,
    })
}

/// Cells per axis of one domain's solver grid, 0 when the domain is not
/// built yet.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_resolution(index: u32) -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine
            .domains
            .domain_grid(index as usize)
            .map(|grid| grid.size[0])
            .unwrap_or(0),
        None => 0,
    })
}

/// Sum of one domain's density field, 0 when the domain is not built yet.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_density_sum(index: u32) -> f32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine
            .domains
            .domain_volume(index as usize)
            .map(|volume| volume.density.iter().sum())
            .unwrap_or(0.0),
        None => 0.0,
    })
}

/// Largest density in one domain, 0 when the domain is not built yet.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_density_max(index: u32) -> f32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine
            .domains
            .domain_volume(index as usize)
            .map(|volume| volume.density.iter().copied().fold(0.0f32, f32::max))
            .unwrap_or(0.0),
        None => 0.0,
    })
}

/// Sum of one domain's temperature field, 0 when not built yet.
#[unsafe(no_mangle)]
pub extern "C" fn oe_domain_temperature_sum(index: u32) -> f32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine
            .domains
            .domain_volume(index as usize)
            .map(|volume| volume.temperature.iter().sum())
            .unwrap_or(0.0),
        None => 0.0,
    })
}

/// Address of the smoke density field, one `f32` per cell.
#[unsafe(no_mangle)]
pub extern "C" fn oe_density_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.volume.density.as_ptr() as usize as u32,
        None => 0,
    })
}

/// Address of the temperature field, one `f32` per cell.
#[unsafe(no_mangle)]
pub extern "C" fn oe_temperature_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.volume.temperature.as_ptr() as usize as u32,
        None => 0,
    })
}

/// Address of the velocity field, three `f32` per cell (x, y, z).
#[unsafe(no_mangle)]
pub extern "C" fn oe_velocity_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.volume.velocity.as_ptr() as usize as u32,
        None => 0,
    })
}

/// Address of the solver's fuel field, one `f32` per cell.
#[unsafe(no_mangle)]
pub extern "C" fn oe_fuel_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.solver.fuel().as_ptr() as usize as u32,
        None => 0,
    })
}

/// Address of the solver's smoke age field in seconds, one `f32` per cell.
#[unsafe(no_mangle)]
pub extern "C" fn oe_age_ptr() -> u32 {
    SHARED.with(|shared| match shared.borrow().engine.as_ref() {
        Some(engine) => engine.solver.age().as_ptr() as usize as u32,
        None => 0,
    })
}

/// Packs density, temperature, fuel and smoke age into one RGBA buffer,
/// velocity into a second RGBA buffer and the last projection's pressure into
/// the velocity alpha channel, ready for `texSubImage3D`. The page no longer copies the
/// fields in JavaScript. Returns 0 on success.
#[unsafe(no_mangle)]
pub extern "C" fn oe_pack() -> i32 {
    SHARED.with(|shared| {
        let mut shared = shared.borrow_mut();
        let cells = match shared.engine.as_ref() {
            Some(engine) => engine.volume.density.len(),
            None => return 1,
        };
        let mut fields = std::mem::take(&mut shared.packed_fields);
        let mut velocity = std::mem::take(&mut shared.packed_velocity);
        fields.clear();
        fields.resize(cells * 4, 0.0);
        velocity.clear();
        velocity.resize(cells * 4, 0.0);
        let mut pressure_peak = 0.0f32;
        if let Some(engine) = shared.engine.as_ref() {
            let fuel = engine.solver.fuel();
            let age = engine.solver.age();
            let domains = engine.domains_active();
            let domain_pressure = if domains {
                Some(engine.packed_pressure())
            } else {
                None
            };
            let pressure = engine.solver.pressure();
            for i in 0..cells {
                fields[i * 4] = engine.volume.density[i];
                fields[i * 4 + 1] = engine.volume.temperature[i];
                // A domain composite carries density, temperature and velocity;
                // the single-grid path also packs the solver's fuel. Pressure
                // comes from the domain composite/picked domain, or the single
                // solver's last projection.
                fields[i * 4 + 2] = if domains {
                    0.0
                } else {
                    fuel.get(i).copied().unwrap_or(0.0)
                };
                fields[i * 4 + 3] = age.get(i).copied().unwrap_or(0.0);
                let v = engine.volume.velocity[i];
                velocity[i * 4] = v[0];
                velocity[i * 4 + 1] = v[1];
                velocity[i * 4 + 2] = v[2];
                let p = match &domain_pressure {
                    Some(values) => values.get(i).copied().unwrap_or(0.0),
                    None => pressure.get(i).copied().unwrap_or(0.0),
                };
                velocity[i * 4 + 3] = p;
                pressure_peak = pressure_peak.max(p.abs());
            }
        }
        shared.packed_fields = fields;
        shared.packed_velocity = velocity;
        shared.packed_pressure_scale = pressure_peak.max(1.0e-4);
        0
    })
}

/// Address of the packed RGBA fields buffer written by [`oe_pack`], four
/// `f32` per cell: density, temperature, fuel, smoke age.
#[unsafe(no_mangle)]
pub extern "C" fn oe_packed_fields_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().packed_fields.as_ptr() as usize as u32)
}

/// Address of the packed RGBA velocity buffer written by [`oe_pack`], four
/// `f32` per cell: vx, vy, vz, pressure (last projection solve).
#[unsafe(no_mangle)]
pub extern "C" fn oe_packed_velocity_ptr() -> u32 {
    SHARED.with(|shared| shared.borrow().packed_velocity.as_ptr() as usize as u32)
}

/// Peak absolute pressure of the last [`oe_pack`], at least `1.0e-4`; the
/// pressure AOV divides by it like desktop `pressure_scale`.
#[unsafe(no_mangle)]
pub extern "C" fn oe_pressure_scale() -> f32 {
    SHARED.with(|shared| shared.borrow().packed_pressure_scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_input(text: &str) -> u32 {
        let ptr = oe_input_ptr(text.len() as u32);
        // The test runs on the host: write through the address the buffer
        // returned. The buffer is a `Vec<u8>` inside `SHARED`.
        SHARED.with(|shared| shared.borrow_mut().input.copy_from_slice(text.as_bytes()));
        ptr
    }

    fn output_text() -> String {
        SHARED.with(|shared| String::from_utf8(shared.borrow().output.clone()).expect("utf-8"))
    }

    fn message_text() -> String {
        SHARED.with(|shared| String::from_utf8(shared.borrow().message.clone()).expect("utf-8"))
    }

    #[test]
    fn a_new_project_loads_steps_and_fills_the_fields() {
        put_input("web-test");
        assert_eq!(oe_new_project(8, 16), 0);
        let json = output_text();
        assert!(json.contains("\"format\": \"ember-project\""));
        put_input(&json);
        assert_eq!(
            oe_load_project(json.len() as u32, 16),
            0,
            "{}",
            message_text()
        );
        assert_eq!(oe_res(), 16);
        assert_eq!(oe_cells(), 4096);
        for _ in 0..12 {
            assert_eq!(oe_step(1), 0, "{}", message_text());
        }
        assert_eq!(oe_frame(), 12);
        let sums = SHARED.with(|shared| {
            let shared = shared.borrow();
            let engine = shared.engine.as_ref().expect("engine");
            let density: f32 = engine.volume.density.iter().sum();
            let temperature: f32 = engine.volume.temperature.iter().sum();
            let fuel: f32 = engine.solver.fuel().iter().sum();
            (density, temperature, fuel)
        });
        assert!(sums.0 > 0.0, "density sum was {}", sums.0);
        assert!(sums.1 > 0.0, "temperature sum was {}", sums.1);
        assert!(
            sums.2 > 0.0,
            "fuel sum was {}: browser step must inject fuel",
            sums.2
        );
        assert!(oe_density_ptr() != 0);
        assert!(oe_last_substeps() >= 1);
    }

    #[test]
    fn pressure_field_is_packed_into_the_velocity_alpha_channel() {
        put_input("pressure-test");
        assert_eq!(oe_new_project(8, 16), 0);
        let json = output_text();
        put_input(&json);
        assert_eq!(
            oe_load_project(json.len() as u32, 16),
            0,
            "{}",
            message_text()
        );
        for _ in 0..12 {
            assert_eq!(oe_step(1), 0, "{}", message_text());
        }
        assert_eq!(oe_pack(), 0);
        let (scale, peak, alpha_peak) = SHARED.with(|shared| {
            let shared = shared.borrow();
            let engine = shared.engine.as_ref().expect("engine");
            let pressure_peak = engine
                .solver
                .pressure()
                .iter()
                .fold(0.0f32, |peak, value| peak.max(value.abs()));
            let alpha_peak = shared
                .packed_velocity
                .iter()
                .skip(3)
                .step_by(4)
                .fold(0.0f32, |peak, value| peak.max(value.abs()));
            (shared.packed_pressure_scale, pressure_peak, alpha_peak)
        });
        assert!(scale >= 1.0e-4, "pressure scale was {scale}");
        assert!((scale - peak.max(1.0e-4)).abs() < 1.0e-6);
        assert!(
            (scale - alpha_peak).abs() < 1.0e-5,
            "alpha peak {alpha_peak}"
        );
        assert!(
            peak > 0.0,
            "default emitter scene must solve a pressure field"
        );
        assert_eq!(oe_pressure_scale(), scale);
    }

    #[test]
    fn an_update_keeps_the_run_and_a_reset_clears_it() {
        put_input("web-update");
        assert_eq!(oe_new_project(10, 0), 0);
        let json = output_text();
        put_input(&json);
        assert_eq!(
            oe_load_project(json.len() as u32, 12),
            0,
            "{}",
            message_text()
        );
        assert_eq!(oe_step(6), 0, "{}", message_text());
        assert_eq!(oe_frame(), 6);
        // Change the project name only: the fields and frame must survive.
        let edited = json.replacen("\"name\": \"web-update\"", "\"name\": \"renamed\"", 1);
        assert_ne!(edited, json);
        put_input(&edited);
        assert_eq!(
            oe_update_project(edited.len() as u32),
            0,
            "{}",
            message_text()
        );
        assert_eq!(oe_frame(), 6);
        let density: f32 = SHARED.with(|shared| {
            let shared = shared.borrow();
            shared
                .engine
                .as_ref()
                .expect("engine")
                .volume
                .density
                .iter()
                .sum()
        });
        assert!(density > 0.0);
        assert_eq!(oe_reset(), 0);
        assert_eq!(oe_frame(), 0);
        let cleared: f32 = SHARED.with(|shared| {
            let shared = shared.borrow();
            shared
                .engine
                .as_ref()
                .expect("engine")
                .volume
                .density
                .iter()
                .sum()
        });
        assert_eq!(cleared, 0.0);
        assert_eq!(oe_set_resolution(14), 0, "{}", message_text());
        assert_eq!(oe_res(), 14);
        assert_eq!(oe_frame(), 0);
    }

    #[test]
    fn generic_modulation_reaches_the_live_engine_each_step_without_mutating_the_project() {
        use openember_graph::params::{ModulatorParams, WaveShape};
        use openember_graph::{
            Document, EmitterParams, ForceParams, Graph, NodeKind, OscillatorParams, ParamTarget,
            Pin, PinKind, PinRef, Project, read_param,
        };
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .unwrap();
        let force = graph
            .add_node(NodeKind::Force(ForceParams {
                strength: 0.0,
                ..ForceParams::default()
            }))
            .unwrap();
        let emitter = graph
            .add_node(NodeKind::Emitter(EmitterParams {
                fuel: 0.0,
                rate: 1.0,
                temperature: 1.0,
                ..EmitterParams::default()
            }))
            .unwrap();
        graph
            .add_link(
                PinRef::new(force, Pin::output(PinKind::Force)),
                PinRef::new(sim, Pin::input(PinKind::Force)),
            )
            .unwrap();
        graph
            .add_link(
                PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .unwrap();
        graph
            .add_node(NodeKind::Oscillator(
                OscillatorParams::new(WaveShape::Constant, 1.0, 3.0)
                    .driving(ParamTarget::new(force, "strength")),
            ))
            .unwrap();
        graph
            .add_node(NodeKind::Modulator(ModulatorParams {
                target_param: Some(ParamTarget::new(emitter, "fuel")),
                ..ModulatorParams::constant(2.0)
            }))
            .unwrap();
        let project = Project::new(Document::new("mod-live", graph));
        let runtime = runtime_compiled(&project, 0)
            .expect("compile")
            .expect("generic modulation");
        assert!(
            (runtime.1.emitters[0].fuel - 2.0).abs() < 1.0e-5,
            "runtime fuel {}",
            runtime.1.emitters[0].fuel
        );
        assert!(
            (runtime.1.forces[0].strength - 3.0).abs() < 1.0e-5,
            "runtime strength {}",
            runtime.1.forces[0].strength
        );
        let mut engine = Engine::new(project.clone(), 8).expect("engine");
        for _ in 0..8 {
            engine.step_once().expect("step");
        }
        let density: f32 = engine.volume.density.iter().sum();
        assert!(
            density > 0.0,
            "modulated fuel injected no density: {density}"
        );
        // Inspect the project owned by the engine, not the caller's clone.
        let stored_emitter = engine.project.document.graph.node(emitter).unwrap();
        assert!(
            (read_param(&stored_emitter.kind, "fuel").unwrap() - 0.0).abs() < 1.0e-6,
            "stored emitter fuel was changed"
        );
        let stored_force = engine.project.document.graph.node(force).unwrap();
        assert!(
            (read_param(&stored_force.kind, "strength").unwrap() - 0.0).abs() < 1.0e-6,
            "stored force strength was changed"
        );
    }

    #[test]
    fn runtime_collider_geometry_changes_the_live_solid_clear() {
        use openember_graph::params::{ColliderParams, ModulatorParams};
        use openember_graph::{
            ColliderKind, Document, Graph, NodeKind, ParamTarget, Pin, PinKind, PinRef, Project,
            SimulationParams,
        };
        let build = |radius: f32| {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(SimulationParams::default()))
                .unwrap();
            let collider = graph
                .add_node(NodeKind::Collider(ColliderParams {
                    kind: ColliderKind::Sphere,
                    radius: 0.2,
                    ..ColliderParams::default()
                }))
                .unwrap();
            graph
                .add_link(
                    PinRef::new(collider, Pin::output(PinKind::Collider)),
                    PinRef::new(sim, Pin::input(PinKind::Collider)),
                )
                .unwrap();
            graph
                .add_node(NodeKind::Modulator(ModulatorParams {
                    target_param: Some(ParamTarget::new(collider, "radius")),
                    ..ModulatorParams::constant(radius)
                }))
                .unwrap();
            Project::new(Document::new("collider-mod", graph))
        };
        let stored = build(0.2);
        let modulated = build(0.8);
        let mut base = Engine::new(stored, 16).expect("engine");
        let mut live = Engine::new(modulated, 16).expect("engine");
        assert!(
            live.modulated_colliders.is_none(),
            "no runtime geometry before the first step"
        );
        // Fill every cell so the solid clear removes visible smoke.
        base.volume.density.fill(1.0);
        live.volume.density.fill(1.0);
        live.step_once().expect("step");
        base.step_once().expect("step");
        let runtime = live
            .modulated_colliders
            .as_ref()
            .expect("runtime collider cached");
        assert!((runtime[0].radius - 0.8).abs() < 1.0e-6, "runtime radius");
        let solid_cells = |masks: &[Vec<f32>]| -> usize {
            masks
                .iter()
                .map(|mask| mask.iter().filter(|value| **value > 0.5).count())
                .sum()
        };
        let small = solid_cells(&base.solids);
        let large = solid_cells(&live.modulated_solids);
        assert!(
            large > small,
            "modulated sphere clears more cells: {large} vs {small}"
        );
        let base_density: f32 = base.volume.density.iter().sum();
        let live_density: f32 = live.volume.density.iter().sum();
        println!(
            "collider radius 0.2/0.8 solid cells {small}/{large}, density sum {base_density}/{live_density}"
        );
        assert!(
            live_density < base_density,
            "runtime solid clear removes density: {live_density} vs {base_density}"
        );
        // The stored project and its stored solids stay untouched.
        let stored_collider = live
            .project
            .document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Collider(params) => Some(params.radius),
                _ => None,
            })
            .expect("collider");
        assert!((stored_collider - 0.2).abs() < 1.0e-6);
        // A second identical frame reuses the cached masks.
        let cached_ptr = live.modulated_solids.as_ptr();
        live.step_once().expect("second step");
        assert_eq!(live.modulated_solids.as_ptr(), cached_ptr);
    }

    #[test]
    fn runtime_domain_configs_reach_the_live_domain_step() {
        use openember_graph::params::ModulatorParams;
        use openember_graph::{
            Document, DomainBlend, Graph, NodeKind, ParamTarget, Project, SimDomain,
            SimulationParams,
        };
        let build = |step_scale: f32| {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(SimulationParams::default()))
                .unwrap();
            if let Some(node) = graph.node_mut(sim)
                && let NodeKind::Simulation(params) = &mut node.kind
            {
                let mut embers = SimDomain::main(10, 1, None).with_name("Embers");
                embers.blend = DomainBlend::Add;
                params.domains = vec![SimDomain::main(16, 1, None), embers];
            }
            graph
                .add_node(NodeKind::Modulator(ModulatorParams {
                    target_param: Some(ParamTarget::new(sim, "domains.0.step_scale")),
                    ..ModulatorParams::constant(step_scale)
                }))
                .unwrap();
            Project::new(Document::new("domain-mod", graph))
        };
        let fast = build(1.0);
        let slow = build(0.05);
        let mut fast_engine = Engine::new(fast, 16).expect("engine");
        let mut slow_engine = Engine::new(slow, 16).expect("engine");
        assert_eq!(fast_engine.domain_configs[0].step_scale, 1.0);
        assert_eq!(slow_engine.domain_configs[0].step_scale, 1.0);
        fast_engine.step_once().expect("step");
        slow_engine.step_once().expect("step");
        assert_eq!(fast_engine.domain_steps, 2);
        assert_eq!(slow_engine.domain_steps, 2);
        let sum = |engine: &Engine| -> f32 { engine.volume.density.iter().sum() };
        let fast_density = sum(&fast_engine);
        let slow_density = sum(&slow_engine);
        println!(
            "domain step_scale 1.0/0.05 density sum {fast_density}/{slow_density} (stored step_scale 1.0)"
        );
        assert!(
            (fast_density - slow_density).abs() > 1.0e-4,
            "runtime step_scale changes the domain step: {fast_density} vs {slow_density}"
        );
        // The stored engine project keeps its original domain configuration.
        let stored = fast_engine
            .project
            .document
            .graph
            .domains()
            .first()
            .expect("stored domain")
            .step_scale;
        assert!((stored - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn runtime_domain_configs_survive_a_view_switch() {
        use openember_graph::params::ModulatorParams;
        use openember_graph::{
            Document, DomainBlend, Graph, NodeKind, ParamTarget, Project, SimDomain,
            SimulationParams,
        };
        let build = |bound: f32| {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(SimulationParams::default()))
                .unwrap();
            if let Some(node) = graph.node_mut(sim)
                && let NodeKind::Simulation(params) = &mut node.kind
            {
                let mut embers = SimDomain::main(10, 1, None).with_name("Embers");
                embers.blend = DomainBlend::Add;
                params.domains = vec![SimDomain::main(16, 1, None), embers];
            }
            graph
                .add_node(NodeKind::Modulator(ModulatorParams {
                    target_param: Some(ParamTarget::new(sim, "domains.0.bounds_max.0")),
                    ..ModulatorParams::constant(bound)
                }))
                .unwrap();
            Project::new(Document::new("domain-bounds-mod", graph))
        };
        let mut live = Engine::new(build(0.5), 16).expect("engine");
        let mut base = Engine::new(build(1.0), 16).expect("engine");
        live.step_once().expect("step");
        base.step_once().expect("step");
        let sum = |engine: &Engine| -> f32 { engine.volume.density.iter().sum() };
        let before = sum(&live);
        let baseline = sum(&base);
        live.set_domain_view(1).expect("view 1");
        live.set_domain_view(0).expect("view 0");
        let after = sum(&live);
        println!(
            "runtime domain bounds view 0/1/0 density sum {before}/{after} vs stored-bounds {baseline}"
        );
        assert!(
            (before - after).abs() < 1.0e-5,
            "view switch changed runtime bounds: {before} vs {after}"
        );
        assert!(
            (before - baseline).abs() > 1.0e-4,
            "runtime bounds matched stored bounds: {before} vs {baseline}"
        );
        let stored = live
            .project
            .document
            .graph
            .domains()
            .first()
            .expect("stored domain")
            .bounds_max[0];
        assert!((stored - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn generic_modulation_uses_the_timeline_simulation_rate() {
        let mut graph = openember_graph::Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .unwrap();
        let emitter = graph
            .add_node(NodeKind::Emitter(openember_graph::params::EmitterParams {
                fuel: 0.25,
                rate: 1.0,
                ..openember_graph::params::EmitterParams::default()
            }))
            .unwrap();
        graph
            .add_link(
                openember_graph::PinRef::new(
                    emitter,
                    openember_graph::Pin::output(openember_graph::PinKind::Emitter),
                ),
                openember_graph::PinRef::new(
                    sim,
                    openember_graph::Pin::input(openember_graph::PinKind::Emitter),
                ),
            )
            .unwrap();
        graph
            .add_node(NodeKind::Oscillator(
                openember_graph::params::OscillatorParams::new(
                    openember_graph::params::WaveShape::Sine,
                    1.0,
                    2.0,
                )
                .driving(openember_graph::ParamTarget::new(emitter, "fuel")),
            ))
            .unwrap();
        let mut project = Project::new(openember_graph::Document::new("rate", graph));
        let fuel_at = |project: &Project, frame: u32| {
            runtime_compiled(project, frame)
                .expect("compile")
                .expect("generic modulation")
                .1
                .emitters[0]
                .fuel
        };
        project.document.timeline.fps = 60;
        let at_60 = fuel_at(&project, 5);
        project.document.timeline.fps = 30;
        let at_30 = fuel_at(&project, 5);
        assert!((at_60 - 1.0).abs() < 1.0e-5, "60 fps fuel {at_60}");
        assert!(
            (at_30 - 3.0_f32.sqrt()).abs() < 1.0e-5,
            "30 fps fuel {at_30}"
        );
        println!("timeline fps 60 fuel {at_60}; timeline fps 30 fuel {at_30}");
    }

    #[test]
    fn timeline_keys_write_the_live_sim_params() {
        let mut timeline = Timeline::default();
        timeline.set_key("sim.buoyancy", 0, 0.5);
        timeline.set_key("sim.buoyancy", 10, 2.5);
        timeline.set_key("sim.turbulence", 0, 1.0);
        timeline.set_key("sim.gravity[1]", 0, -3.0);
        let mut sim = SimParams::default();
        apply_sim_keys(&timeline, 0.0, &mut sim);
        assert!((sim.buoyancy - 0.5).abs() < 1.0e-6);
        assert!((sim.turbulence - 1.0).abs() < 1.0e-6);
        assert!((sim.gravity[1] + 3.0).abs() < 1.0e-6);
        apply_sim_keys(&timeline, 5.0, &mut sim);
        assert!(
            (sim.buoyancy - 1.5).abs() < 1.0e-6,
            "buoyancy {}",
            sim.buoyancy
        );
        // A path with no key leaves the compiled value alone.
        let mut untouched = SimParams::default();
        apply_sim_keys(&timeline, 5.0, &mut untouched);
        assert!((untouched.vorticity - SimParams::default().vorticity).abs() < 1.0e-6);
    }

    fn keyed_engine(keys: &[(&str, u32, f32)]) -> Engine {
        let mut project = Project::new_empty("keys");
        for (path, frame, value) in keys {
            project.document.timeline.set_key(path, *frame, *value);
        }
        Engine::new(project, 12).expect("engine")
    }

    fn density_sum(engine: &Engine) -> f32 {
        engine.volume.density.iter().sum()
    }

    #[test]
    fn emitter_keys_write_fuel_rate_temperature_and_weight() {
        let base = keyed_engine(&[]);
        let bases = base.emitter_bases.clone();
        let mut emitters = base.emitters.clone();
        let params = bases
            .iter()
            .find_map(|base| base.as_ref())
            .expect("plume has an Emitter");
        let mut timeline = Timeline::default();
        timeline.set_key("emitter.fuel", 0, 0.0);
        timeline.set_key("emitter.fuel", 10, 2.0);
        timeline.set_key("emitter.rate", 0, 0.0);
        timeline.set_key("emitter.rate", 10, 1.0);
        timeline.set_key("emitter.temperature", 0, 5.0);
        timeline.set_key("emitter.weight", 0, 3.0);
        apply_emitter_keys(&timeline, 5.0, &mut emitters, &bases);
        let source = emitters
            .iter()
            .zip(&bases)
            .find_map(|(source, base)| base.as_ref().map(|_| source))
            .expect("keyed emitter");
        assert!((source.fuel - 0.5).abs() < 1.0e-5, "fuel {}", source.fuel);
        assert!((source.temperature - 5.0).abs() < 1.0e-5);
        assert!((source.weight - 1.0).abs() < 1.0e-5);
        assert!((source.sample_density - params.mesh_density * 0.5).abs() < 1.0e-5);
        // A path with no key leaves the compiled value alone.
        let plain = keyed_engine(&[]);
        let mut untouched = plain.emitters.clone();
        let empty_timeline = Timeline::default();
        apply_emitter_keys(&empty_timeline, 5.0, &mut untouched, &plain.emitter_bases);
        for (a, b) in untouched.iter().zip(&plain.emitters) {
            assert!((a.fuel - b.fuel).abs() < 1.0e-6);
            assert!((a.weight - b.weight).abs() < 1.0e-6);
        }
    }

    fn particle_and_burst_engine(with_burst: bool, keys: &[(&str, u32, f32)]) -> Engine {
        let document = openember_graph::presets::graph_preset("sparks").expect("sparks preset");
        let mut project = Project::new(document);
        if with_burst {
            let sim = project.document.graph.simulation().expect("simulation").id;
            let burst = project
                .document
                .graph
                .add_node(NodeKind::Burst(openember_graph::BurstParams {
                    fuel: 1.0,
                    heat: 2.0,
                    ..openember_graph::BurstParams::default()
                }))
                .expect("burst node");
            project
                .document
                .graph
                .add_link(
                    openember_graph::PinRef::new(
                        burst,
                        openember_graph::Pin::output(openember_graph::PinKind::Emitter),
                    ),
                    openember_graph::Graph::sim_emitter_input(sim),
                )
                .expect("burst link");
        }
        for (path, frame, value) in keys {
            project.document.timeline.set_key(path, *frame, *value);
        }
        Engine::new(project, 12).expect("engine")
    }

    fn temp_sum(engine: &Engine) -> f32 {
        engine.volume.temperature.iter().sum()
    }

    #[test]
    fn particle_and_burst_keys_write_their_fields() {
        let base = particle_and_burst_engine(true, &[]);
        let mut emitters = base.emitters.clone();
        let particle_index = emitters
            .iter()
            .position(|source| source.particles.is_some())
            .expect("particle emitter");
        let burst_index = emitters
            .iter()
            .position(|source| source.burst.is_some())
            .expect("burst");
        let mut timeline = Timeline::default();
        timeline.set_key("particle.fuel", 0, 2.0);
        timeline.set_key("particle.rate", 0, 1.5);
        timeline.set_key("particle.heat", 0, 3.0);
        timeline.set_key("particle.weight", 0, 2.0);
        timeline.set_key("burst.fuel", 0, 0.5);
        timeline.set_key("burst.heat", 0, 4.0);
        timeline.set_key("burst.weight", 0, -1.0);
        apply_emitter_keys(&timeline, 0.0, &mut emitters, &base.emitter_bases);
        let particles = &emitters[particle_index];
        let params = particles.particles.as_ref().expect("particle params");
        assert!(
            (particles.fuel - 2.0).abs() < 1.0e-6,
            "fuel {}",
            particles.fuel
        );
        assert!((params.fuel - 2.0).abs() < 1.0e-6);
        assert!((params.rate - 1.5).abs() < 1.0e-6, "rate {}", params.rate);
        assert!((params.heat - 3.0).abs() < 1.0e-6);
        assert!((params.weight - 1.0).abs() < 1.0e-6);
        assert!((particles.temperature - 3.0).abs() < 1.0e-6);
        assert!((particles.weight - 1.0).abs() < 1.0e-6);
        let burst = &emitters[burst_index];
        let bparams = burst.burst.as_ref().expect("burst params");
        assert!((burst.fuel - 0.5).abs() < 1.0e-6);
        assert!((burst.temperature - 4.0).abs() < 1.0e-6);
        assert!((burst.weight - 0.0).abs() < 1.0e-6);
        assert!((bparams.fuel - 0.5).abs() < 1.0e-6);
        assert!((bparams.heat - 4.0).abs() < 1.0e-6);
        // No keys: every value stays as compiled.
        let plain = particle_and_burst_engine(true, &[]);
        let mut untouched = plain.emitters.clone();
        apply_emitter_keys(
            &Timeline::default(),
            0.0,
            &mut untouched,
            &plain.emitter_bases,
        );
        for (a, b) in untouched.iter().zip(&plain.emitters) {
            assert!((a.fuel - b.fuel).abs() < 1.0e-6);
            assert!((a.temperature - b.temperature).abs() < 1.0e-6);
            assert!((a.weight - b.weight).abs() < 1.0e-6);
        }
    }

    #[test]
    fn particle_and_burst_keys_change_the_injected_fields() {
        // Particle Emitter alone: fuel, rate, heat and weight keys act on the puffs.
        let mut puffs = particle_and_burst_engine(false, &[]);
        puffs.step_once().expect("step");
        let puff_density = density_sum(&puffs);
        let puff_heat = temp_sum(&puffs);
        assert!(puff_density > 0.0, "puffs inject {puff_density}");
        assert!(puff_heat > 0.0, "puffs heat {puff_heat}");

        let mut puff_nofuel = particle_and_burst_engine(false, &[("particle.fuel", 0, 0.0)]);
        puff_nofuel.step_once().expect("step");
        assert_eq!(
            density_sum(&puff_nofuel),
            0.0,
            "particle.fuel 0 stops the puffs"
        );

        let mut puff_noweight = particle_and_burst_engine(false, &[("particle.weight", 0, 0.0)]);
        puff_noweight.step_once().expect("step");
        assert_eq!(
            density_sum(&puff_noweight),
            0.0,
            "particle.weight 0 drops the source"
        );

        let mut puff_noheat = particle_and_burst_engine(false, &[("particle.heat", 0, 0.0)]);
        puff_noheat.step_once().expect("step");
        assert!(
            temp_sum(&puff_noheat) < puff_heat * 0.05,
            "particle.heat 0 removes the puff heat: {} vs {puff_heat}",
            temp_sum(&puff_noheat)
        );

        // Burst alone: the particle puffs are turned off first.
        let quiet_puffs: &[(&str, u32, f32)] =
            &[("particle.fuel", 0, 0.0), ("particle.heat", 0, 0.0)];
        let mut burst = particle_and_burst_engine(true, quiet_puffs);
        burst.step_once().expect("step");
        let burst_density = density_sum(&burst);
        let burst_heat = temp_sum(&burst);
        assert!(burst_density > 0.0, "burst injects {burst_density}");
        assert!(burst_heat > 0.0, "burst heat {burst_heat}");

        let mut burst_nofuel = particle_and_burst_engine(
            true,
            &[
                ("particle.fuel", 0, 0.0),
                ("particle.heat", 0, 0.0),
                ("burst.fuel", 0, 0.0),
            ],
        );
        burst_nofuel.step_once().expect("step");
        assert_eq!(
            density_sum(&burst_nofuel),
            0.0,
            "burst.fuel 0 stops the burst"
        );

        let mut burst_noweight = particle_and_burst_engine(
            true,
            &[
                ("particle.fuel", 0, 0.0),
                ("particle.heat", 0, 0.0),
                ("burst.weight", 0, 0.0),
            ],
        );
        burst_noweight.step_once().expect("step");
        assert_eq!(
            density_sum(&burst_noweight),
            0.0,
            "burst.weight 0 drops the burst"
        );

        let mut burst_noheat = particle_and_burst_engine(
            true,
            &[
                ("particle.fuel", 0, 0.0),
                ("particle.heat", 0, 0.0),
                ("burst.heat", 0, 0.0),
            ],
        );
        burst_noheat.step_once().expect("step");
        assert!(
            temp_sum(&burst_noheat) < burst_heat * 0.05,
            "burst.heat 0 removes the burst heat: {} vs {burst_heat}",
            temp_sum(&burst_noheat)
        );
    }

    #[test]
    fn emitter_and_shape_keys_change_the_injected_fields() {
        let mut base = keyed_engine(&[]);
        for _ in 0..3 {
            base.step_once().expect("step");
        }
        let plain_density = density_sum(&base);
        assert!(plain_density > 0.0, "plume injects {plain_density}");

        let mut no_fuel = keyed_engine(&[("emitter.fuel", 0, 0.0)]);
        for _ in 0..3 {
            no_fuel.step_once().expect("step");
        }
        assert_eq!(
            density_sum(&no_fuel),
            0.0,
            "emitter.fuel 0 stops the source"
        );

        let mut no_density = keyed_engine(&[("shape.density", 0, 0.0)]);
        for _ in 0..3 {
            no_density.step_once().expect("step");
        }
        assert_eq!(
            density_sum(&no_density),
            0.0,
            "shape.density 0 stops the source"
        );

        let mut moved = keyed_engine(&[("shape.position.0", 0, 0.9)]);
        for _ in 0..3 {
            moved.step_once().expect("step");
        }
        let moved_density = density_sum(&moved);
        assert!(
            (moved_density - plain_density).abs() > 1.0e-4,
            "moved shape density {moved_density} vs {plain_density}"
        );
    }

    #[test]
    fn a_broken_project_is_reported_and_leaves_the_run_alone() {
        put_input("web-bad");
        assert_eq!(oe_new_project(7, 0), 0);
        let json = output_text();
        put_input(&json);
        assert_eq!(
            oe_load_project(json.len() as u32, 10),
            0,
            "{}",
            message_text()
        );
        assert_eq!(oe_step(2), 0, "{}", message_text());
        put_input("{ not json");
        assert_eq!(oe_update_project(10), 1);
        assert!(!message_text().is_empty());
        assert_eq!(oe_frame(), 2);
        assert_eq!(oe_normalize_project(10), 1);
        // Unknown fields are ignored by the project reader; canonical output
        // drops them.
        let extra = json.replacen(
            "\"format\": \"ember-project\",",
            "\"format\": \"ember-project\",\n  \"web\": {\"look\": {\"exposure\": 1.0}},",
            1,
        );
        put_input(&extra);
        assert_eq!(
            oe_normalize_project(extra.len() as u32),
            0,
            "{}",
            message_text()
        );
        let canonical = output_text();
        assert!(!canonical.contains("\"web\""));
        assert!(canonical.contains("\"format\": \"ember-project\""));
    }

    #[test]
    fn dynamic_domains_step_cheapest_first_and_the_view_switches() {
        use openember_graph::{Document, DomainBlend, Project, SimDomain, SimulationParams};
        let mut graph = openember_graph::Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        if let Some(node) = graph.node_mut(sim)
            && let NodeKind::Simulation(params) = &mut node.kind
        {
            let mut embers = SimDomain::main(10, 1, None).with_name("Embers");
            embers.blend = DomainBlend::Add;
            params.domains = vec![SimDomain::main(16, 1, None), embers];
        }
        let project = Project::new(Document::new("domains", graph));
        let mut engine = Engine::new(project, 16).expect("engine");
        assert_eq!(engine.domain_configs.len(), 2);
        engine.step_once().expect("step");
        assert_eq!(engine.domain_steps, 2);
        assert_eq!(engine.domain_order, vec![1, 0], "10^3 steps before 16^3");
        let sum = |engine: &Engine| -> f32 { engine.volume.density.iter().sum() };
        let composite = sum(&engine);
        assert!(composite > 0.0, "the composite has density {composite}");
        engine.set_domain_view(1).expect("first domain");
        let main = sum(&engine);
        engine.set_domain_view(2).expect("second domain");
        let embers = sum(&engine);
        engine.set_domain_view(255).expect("boxes");
        assert_eq!(sum(&engine), 0.0, "the box view draws no volume");
        assert!(main > 0.0 && embers > 0.0, "main {main} embers {embers}");
        assert!(
            composite > main,
            "the composite adds Embers: {composite} vs {main}"
        );
        let peak = |values: &[f32]| values.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        engine.set_domain_view(0).expect("composite");
        let composite_pressure = engine.packed_pressure();
        engine.set_domain_view(1).expect("first domain");
        let main_pressure = engine.packed_pressure();
        engine.set_domain_view(2).expect("second domain");
        let embers_pressure = engine.packed_pressure();
        engine.set_domain_view(255).expect("boxes");
        assert_eq!(
            peak(&engine.packed_pressure()),
            0.0,
            "boxes pressure is zero"
        );
        assert!(
            peak(&composite_pressure) > 0.0,
            "composite pressure peak was {}",
            peak(&composite_pressure)
        );
        assert!(
            peak(&main_pressure) > 0.0,
            "main pressure peak was {}",
            peak(&main_pressure)
        );
        assert!(
            peak(&embers_pressure) > 0.0,
            "embers pressure peak was {}",
            peak(&embers_pressure)
        );
        assert_ne!(main_pressure, embers_pressure);
        println!(
            "packed pressure peaks: composite {:.6} main {:.6} embers {:.6}",
            peak(&composite_pressure),
            peak(&main_pressure),
            peak(&embers_pressure)
        );
        assert!(engine.set_domain_view(3).is_err(), "out of range");
        engine.set_domain_view(0).expect("composite");
        engine.step_once().expect("step again");
        assert_eq!(engine.domain_steps, 2);
    }
    #[test]
    fn grids_above_64_run_and_over_limit_grids_refuse_before_allocating() {
        let project = Project::new_empty("limits");
        // Default limits allow 72³ (above the old 64³ cap) and allocate it.
        let engine = Engine::new(project.clone(), 72).expect("72³ within limits");
        assert_eq!(engine.grid.size, [72; 3]);
        assert_eq!(oe_grid_bytes(72), 373_248 * 192);
        // 256³ needs 3,221,225,472 bytes; the default 1 GiB ceiling refuses it.
        let err = Engine::new(project.clone(), 256)
            .err()
            .expect("256³ refused");
        assert!(err.contains("grid 256³ needs 3221225472 bytes"), "{err}");
        assert!(err.contains("device limit is 1073741824 bytes"), "{err}");
        assert!(err.contains("192 bytes/cell"), "{err}");
        // A smaller limit refuses a grid that would otherwise fit, before allocation.
        oe_set_limits(DEFAULT_MAX_TEXTURE, 1_000_000);
        let err = Engine::new(project.clone(), 72)
            .err()
            .expect("72³ over 1 MB");
        assert!(err.contains("needs 71663616 bytes"), "{err}");
        assert!(err.contains("device limit is 1000000 bytes"), "{err}");
        // Texture size limit is enforced too.
        oe_set_limits(64, 1_073_741_824);
        let err = Engine::new(project, 72).err().expect("72³ over 64 texture");
        assert!(
            err.contains("needs 71663616 bytes")
                && err.contains("max 3D texture size (64 cells per axis)"),
            "{err}"
        );
        assert_eq!(oe_set_limits(DEFAULT_MAX_TEXTURE, DEFAULT_MEMORY_BYTES), 0);
    }
    #[test]
    fn sprite_flight_reads_live_modulated_emitter_values() {
        use openember_graph::params::{ModulatorParams, ParticleParams, ParticleRender};
        use openember_graph::{
            Document, EmitterParams, Graph, NodeKind, ParamTarget, Pin, PinKind, PinRef, Project,
        };
        fn project(particle_size: f32, modulate: bool) -> Project {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(Default::default()))
                .unwrap();
            let particles = graph
                .add_node(NodeKind::ParticleEmitter(ParticleParams {
                    render: ParticleRender::Sprite,
                    render_particles: true,
                    continuous_emission: true,
                    rate: 4.0,
                    life: 1.0,
                    size: particle_size,
                    size_scale: 1.0,
                    size_min: 0.0,
                    size_max: particle_size,
                    size_over_life: [1.0; 4],
                    brightness: 1.0,
                    opacity: 1.0,
                    velocity: [0.0, 0.0, 0.0],
                    velocity_rate: 0.0,
                    gravity: 0.0,
                    spread: 0.0,
                    ..ParticleParams::default()
                }))
                .unwrap();
            graph
                .add_link(
                    PinRef::new(particles, Pin::output(PinKind::Emitter)),
                    PinRef::new(sim, Pin::input(PinKind::Emitter)),
                )
                .unwrap();
            if modulate {
                graph
                    .add_node(NodeKind::Modulator(ModulatorParams {
                        target_param: Some(ParamTarget::new(particles, "size_max")),
                        ..ModulatorParams::constant(4.0)
                    }))
                    .unwrap();
            }
            Project::new(Document::new("sprite-live", graph))
        }
        let base = Engine::new(project(0.1, false), 8).expect("base engine");
        let live = Engine::new(project(0.1, true), 8).expect("live engine");
        let base_sprites = base.sprites(0.25);
        let live_sprites = live.sprites(0.25);
        assert_eq!(base_sprites.len() % 11, 0);
        assert!(base_sprites.len() >= 11, "expected at least one sprite");
        assert!(
            live_sprites[3] > base_sprites[3] * 2.0,
            "live radius {} vs stored {}",
            live_sprites[3],
            base_sprites[3]
        );
        assert!(
            (live.emitters[0].particles.as_ref().unwrap().size_max - 0.1).abs() < 1.0e-6,
            "stored project must not be mutated"
        );
        let _ = EmitterParams::default();
    }

    #[test]
    fn sprite_flight_reads_live_modulated_force_strength() {
        use openember_graph::params::{
            ForceKind, ForceMode, ForceParams, ModulatorParams, ParticleParams, ParticleRender,
        };
        use openember_graph::{
            Document, Graph, NodeKind, ParamTarget, Pin, PinKind, PinRef, Project,
        };
        fn project(strength: f32, modulate: bool) -> Project {
            let mut graph = Graph::default();
            let sim = graph
                .add_node(NodeKind::Simulation(Default::default()))
                .unwrap();
            let particles = graph
                .add_node(NodeKind::ParticleEmitter(ParticleParams {
                    render: ParticleRender::Sprite,
                    render_particles: true,
                    continuous_emission: true,
                    rate: 4.0,
                    life: 1.0,
                    size: 0.08,
                    size_scale: 1.0,
                    size_min: 0.08,
                    size_max: 0.08,
                    size_over_life: [1.0; 4],
                    brightness: 1.0,
                    opacity: 1.0,
                    velocity: [0.0, 0.0, 0.0],
                    velocity_rate: 0.0,
                    gravity: 0.0,
                    spread: 0.0,
                    ..ParticleParams::default()
                }))
                .unwrap();
            let force = graph
                .add_node(NodeKind::Force(ForceParams {
                    kind: ForceKind::Wind,
                    mode: ForceMode::Particles,
                    strength,
                    direction: [1.0, 0.0, 0.0],
                    position: [0.0, 0.0, 0.0],
                    size: [4.0, 4.0, 4.0],
                    falloff: 0.0,
                    ..ForceParams::default()
                }))
                .unwrap();
            graph
                .add_link(
                    PinRef::new(particles, Pin::output(PinKind::Emitter)),
                    PinRef::new(sim, Pin::input(PinKind::Emitter)),
                )
                .unwrap();
            graph
                .add_link(
                    PinRef::new(force, Pin::output(PinKind::Force)),
                    PinRef::new(sim, Pin::input(PinKind::Force)),
                )
                .unwrap();
            if modulate {
                graph
                    .add_node(NodeKind::Modulator(ModulatorParams {
                        target_param: Some(ParamTarget::new(force, "strength")),
                        ..ModulatorParams::constant(8.0)
                    }))
                    .unwrap();
            }
            Project::new(Document::new("sprite-force-live", graph))
        }
        let sum_x =
            |sprites: &[f32]| -> f32 { (0..sprites.len()).step_by(11).map(|i| sprites[i]).sum() };
        let base = Engine::new(project(0.05, false), 8).expect("base engine");
        let live = Engine::new(project(0.05, true), 8).expect("live engine");
        let base_sprites = base.sprites(0.25);
        let live_sprites = live.sprites(0.25);
        assert_eq!(base_sprites.len() % 11, 0);
        assert_eq!(base_sprites.len(), live_sprites.len());
        assert!(base_sprites.len() >= 11, "expected at least one sprite");
        let base_x = sum_x(&base_sprites);
        let live_x = sum_x(&live_sprites);
        eprintln!(
            "sprite force probe: base_x_sum={base_x:.6} live_x_sum={live_x:.6} stored_strength={:.6} runtime_strength={:.6}",
            live.forces[0].strength,
            runtime_compiled(&live.project, (0.25_f32 * 60.0).round() as u32)
                .ok()
                .flatten()
                .expect("runtime compile")
                .1
                .forces[0]
                .strength,
        );
        assert!(
            live_x > base_x * 2.0 + 1.0e-3,
            "live x sum {live_x} vs stored {base_x}"
        );
        assert!(
            (live.forces[0].strength - 0.05).abs() < 1.0e-6,
            "stored force strength must not be mutated"
        );
    }

    #[test]
    fn vdb_export_fields_and_compression_use_the_shared_encoder() {
        let grid = openember_core::Grid {
            size: [16, 16, 16],
            cell_size: 0.1,
        };
        let n = grid.cell_count();
        let density: Vec<f32> = (0..n).map(|i| (i as f32 * 0.125).sin().abs()).collect();
        let temperature: Vec<f32> = (0..n)
            .map(|i| (i as f32 * 0.25).cos().abs() * 2.0)
            .collect();
        let fuel: Vec<f32> = (0..n).map(|i| (i as f32 * 0.5).sin().abs() * 0.4).collect();
        let velocity: Vec<[f32; 3]> = (0..n)
            .map(|i| {
                [
                    (i % 7) as f32 * 0.1,
                    (i % 5) as f32 * 0.2,
                    (i % 3) as f32 * 0.3,
                ]
            })
            .collect();
        let fields = [
            openember_io::VdbField::Density,
            openember_io::VdbField::Temperature,
            openember_io::VdbField::Fuel,
            openember_io::VdbField::Velocity,
        ];
        let data = openember_io::VdbFieldData {
            fields: &fields,
            density: &density,
            temperature: &temperature,
            fuel: &fuel,
            age: &[],
            velocity: &velocity,
        };
        let mut sizes = Vec::new();
        for compression in [
            openember_io::VdbCompression::None,
            openember_io::VdbCompression::Zip,
            openember_io::VdbCompression::Blosc,
        ] {
            let bytes = openember_io::encode_vdb_with_fields_transform(
                &grid,
                &data,
                0.0,
                compression,
                openember_io::VdbTransform::default(),
            )
            .expect("encode");
            let decoded = openember_io::decode_vdb(&bytes).expect("decode");
            assert_eq!(decoded.volume.density.len(), n, "{} density", compression);
            assert_eq!(decoded.volume.velocity.len(), n, "{} velocity", compression);
            assert_eq!(
                decoded.fuel_values.as_ref().map(Vec::len),
                Some(n),
                "{} fuel",
                compression
            );
            let max_v = decoded
                .volume
                .velocity
                .iter()
                .flat_map(|v| v.iter())
                .fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(max_v > 0.0, "{} velocity survived", compression);
            sizes.push(bytes.len());
            println!(
                "VDB_FIELDS compression={} bytes={}",
                compression,
                bytes.len()
            );
        }
        assert_eq!(sizes.len(), 3);
    }

    #[test]
    fn vdb_added_grid_cost_measurement() {
        use std::time::Instant;
        let grid = openember_core::Grid {
            size: [32, 32, 32],
            cell_size: 0.05,
        };
        let n = grid.cell_count();
        let density: Vec<f32> = (0..n).map(|i| ((i % 97) as f32 / 97.0) * 1.5).collect();
        let temperature: Vec<f32> = (0..n).map(|i| ((i % 53) as f32 / 53.0) * 3.0).collect();
        let fuel: Vec<f32> = (0..n).map(|i| ((i % 31) as f32 / 31.0) * 0.8).collect();
        let velocity: Vec<[f32; 3]> = (0..n)
            .map(|i| {
                [
                    ((i % 17) as f32 / 17.0 - 0.5) * 2.0,
                    ((i % 19) as f32 / 19.0 - 0.5) * 2.0,
                    ((i % 23) as f32 / 23.0 - 0.5) * 2.0,
                ]
            })
            .collect();
        let base_fields = [
            openember_io::VdbField::Density,
            openember_io::VdbField::Temperature,
        ];
        let vel_fields = [
            openember_io::VdbField::Density,
            openember_io::VdbField::Temperature,
            openember_io::VdbField::Velocity,
        ];
        let full_fields = [
            openember_io::VdbField::Density,
            openember_io::VdbField::Temperature,
            openember_io::VdbField::Fuel,
            openember_io::VdbField::Velocity,
        ];
        let modes: [(
            &str,
            &[openember_io::VdbField],
            &[f32],
            openember_io::VdbCompression,
        ); 4] = [
            (
                "density+temperature none",
                &base_fields,
                &[],
                openember_io::VdbCompression::None,
            ),
            (
                "density+temperature+velocity none",
                &vel_fields,
                &[],
                openember_io::VdbCompression::None,
            ),
            (
                "density+temperature+fuel+velocity none",
                &full_fields,
                &fuel,
                openember_io::VdbCompression::None,
            ),
            (
                "density+temperature+fuel+velocity blosc",
                &full_fields,
                &fuel,
                openember_io::VdbCompression::Blosc,
            ),
        ];
        let mut times: Vec<Vec<f64>> = vec![Vec::new(); modes.len()];
        let mut bytes: Vec<usize> = vec![0; modes.len()];
        for frame in 0..13usize {
            for offset in 0..modes.len() {
                let index = (frame + offset) % modes.len();
                let (_, fields, fuel_slice, compression) = &modes[index];
                let data = openember_io::VdbFieldData {
                    fields,
                    density: &density,
                    temperature: &temperature,
                    fuel: fuel_slice,
                    age: &[],
                    velocity: &velocity,
                };
                let started = Instant::now();
                let out = openember_io::encode_vdb_with_fields_transform(
                    &grid,
                    &data,
                    0.0,
                    *compression,
                    openember_io::VdbTransform::default(),
                )
                .expect("encode");
                times[index].push(started.elapsed().as_secs_f64() * 1000.0);
                bytes[index] = out.len();
            }
        }
        for (index, (name, _, _, _)) in modes.iter().enumerate() {
            let mut sorted = times[index].clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let median = sorted[sorted.len() / 2];
            println!(
                "ITEM4_COST mode={name:?} bytes={} median_ms={median:.3} min_ms={:.3} max_ms={:.3}",
                bytes[index],
                sorted[0],
                sorted[sorted.len() - 1]
            );
        }
        assert!(bytes[0] > 0);
    }

    #[test]
    fn vdb_export_honours_the_scene_unit_scale_and_up_axis() {
        let project = Project::new_empty("vdb-transform");
        let engine = Engine::new(project, 16).expect("16^3");
        let grid = engine.grid;
        let density: Vec<f32> = (0..grid.cell_count())
            .map(|index| index as f32 * 0.25 + 1.0)
            .collect();
        let temperature: Vec<f32> = (0..grid.cell_count()).map(|index| index as f32).collect();
        let default = openember_io::encode_vdb_compact_with_transform(
            &grid,
            &density,
            &temperature,
            0.0,
            openember_io::VdbTransform::default(),
        )
        .expect("default");
        let scaled = openember_io::encode_vdb_compact_with_transform(
            &grid,
            &density,
            &temperature,
            0.0,
            openember_io::VdbTransform {
                unit_scale: 0.01,
                up_axis: openember_io::VdbUpAxis::Z,
            },
        )
        .expect("scaled");
        let raw = openember_io::decode_vdb(&default).expect("raw density");
        let raw_grid = raw.grid;
        let back = openember_io::decode_vdb_with_transform(
            &scaled,
            openember_io::VdbTransform {
                unit_scale: 0.01,
                up_axis: openember_io::VdbUpAxis::Z,
            },
        )
        .expect("scaled density");
        assert_eq!(back.grid.size, raw_grid.size);
        assert!((back.grid.cell_size - raw_grid.cell_size).abs() < 1.0e-6);
        let diff = back
            .volume
            .density
            .iter()
            .zip(raw.volume.density.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(diff < 1.0e-5, "decoded density differs by {diff}");
    }

    #[test]
    fn vdb_import_applies_the_scene_unit_scale_and_up_axis_in_the_browser() {
        let project = Project::new_empty("vdb-import-transform");
        let mut engine = Engine::new(project, 16).expect("16^3");
        let grid = engine.grid;
        let density: Vec<f32> = (0..grid.cell_count())
            .map(|index| index as f32 * 0.25 + 1.0)
            .collect();
        let temperature: Vec<f32> = (0..grid.cell_count()).map(|index| index as f32).collect();
        let transform = openember_io::VdbTransform {
            unit_scale: 0.01,
            up_axis: openember_io::VdbUpAxis::Z,
        };
        let bytes = openember_io::encode_vdb_compact_with_transform(
            &grid,
            &density,
            &temperature,
            0.0,
            transform,
        )
        .expect("scaled cm Z-up file");
        let info = engine
            .import_vdb(&bytes, transform)
            .expect("browser import");
        let got_scale = info["unit_scale"].as_f64().expect("unit scale");
        assert!((got_scale - 0.01).abs() < 1.0e-6, "unit scale {got_scale}");
        assert_eq!(info["up_axis"], "z");
        assert_eq!(info["grid"]["size"], serde_json::json!([16, 16, 16]));
        let source_cell = info["source"]["cell_size"].as_f64().expect("source cell");
        let world_cell = grid.cell_size as f64;
        assert!(
            (source_cell - world_cell).abs() < 1.0e-3,
            "source cell {source_cell} should map to world cell {world_cell}"
        );
        let imported_max = engine.volume.density.iter().copied().fold(0.0f32, f32::max);
        let want_max = density.iter().copied().fold(0.0f32, f32::max);
        assert!(
            (imported_max - want_max).abs() < 1.0e-4,
            "imported density max {imported_max} vs {want_max}"
        );
        // A swapped Z-up file round-trips back to the original Y-up values
        // once the same transform is applied on import.
        for (index, (&got, &want)) in engine
            .volume
            .temperature
            .iter()
            .zip(temperature.iter())
            .enumerate()
        {
            assert!(
                (got - want).abs() < 1.0e-4,
                "temperature cell {index}: {got} vs {want}"
            );
        }
        for (bad, label) in [
            (f32::NAN, "NaN"),
            (f32::INFINITY, "infinity"),
            (0.0, "zero"),
            (-0.01, "negative"),
            (3.0e38, "overflow"),
        ] {
            let bad_transform = openember_io::VdbTransform {
                unit_scale: bad,
                up_axis: openember_io::VdbUpAxis::Y,
            };
            let error = engine
                .import_vdb(&bytes, bad_transform)
                .expect_err(&format!("{label} unit scale must be rejected"));
            assert!(
                error.contains("vdb import"),
                "{label}: unexpected error {error}"
            );
        }
        let error = engine
            .import_vdb(b"not an OpenVDB file", transform)
            .expect_err("garbage must be rejected");
        assert!(error.contains("vdb import"), "unexpected error {error}");
    }

    #[test]
    fn imports_seed_the_owning_domain_and_seed_domain_round_trips() {
        use openember_graph::params::{MeshImportParams, VdbImportParams};
        use openember_graph::{Document, DomainBlend, Graph, Project, SimDomain, SimulationParams};
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("sim");
        if let Some(node) = graph.node_mut(sim)
            && let NodeKind::Simulation(params) = &mut node.kind
        {
            let mut embers = SimDomain::main(8, 1, None).with_name("Embers");
            embers.blend = DomainBlend::Add;
            params.domains = vec![SimDomain::main(16, 1, None), embers];
        }
        let vdb_node = graph
            .add_node(NodeKind::VdbImport(VdbImportParams {
                seed_domain: 1,
                ..VdbImportParams::default()
            }))
            .expect("vdb node");
        let mesh_node = graph
            .add_node(NodeKind::MeshImport(MeshImportParams {
                seed_domain: 1,
                ..MeshImportParams::default()
            }))
            .expect("mesh node");
        let project = Project::new(Document::new("import-domains", graph));
        let saved = project.to_json().expect("save project");
        let reopened = parse_project(&saved).expect("reopen project");
        let saved_vdb = reopened
            .document
            .graph
            .node(vdb_node)
            .and_then(|node| match &node.kind {
                NodeKind::VdbImport(params) => Some(params.seed_domain),
                _ => None,
            });
        let saved_mesh =
            reopened
                .document
                .graph
                .node(mesh_node)
                .and_then(|node| match &node.kind {
                    NodeKind::MeshImport(params) => Some(params.seed_domain),
                    _ => None,
                });
        assert_eq!(
            saved_vdb,
            Some(1),
            "VDB Import seed_domain saved and reloaded"
        );
        assert_eq!(
            saved_mesh,
            Some(1),
            "Mesh Import seed_domain saved and reloaded"
        );
        let mut engine = Engine::new(reopened, 16).expect("engine");
        engine.step_once().expect("step");
        let domain_sum = |engine: &Engine, index: usize| -> f32 {
            engine
                .domains
                .domain_volume(index)
                .map(|volume| volume.density.iter().sum())
                .unwrap_or(0.0)
        };
        let before_main = domain_sum(&engine, 0);
        let _before_embers = domain_sum(&engine, 1);
        let source_grid = Grid {
            size: [16, 16, 16],
            cell_size: 2.16 / 16.0,
        };
        let density = vec![0.5f32; source_grid.cell_count()];
        let temperature = vec![1.0f32; source_grid.cell_count()];
        let transform = openember_io::VdbTransform {
            unit_scale: 1.0,
            up_axis: openember_io::VdbUpAxis::Y,
        };
        let bytes = openember_io::encode_vdb_compact_with_transform(
            &source_grid,
            &density,
            &temperature,
            0.0,
            transform,
        )
        .expect("encoded VDB");
        let info = engine
            .import_vdb_into(&bytes, transform, 1)
            .expect("import into second domain");
        assert_eq!(info["domain"], 1);
        assert_eq!(info["domain_name"], "Embers");
        assert_eq!(info["seeded_domain"], true);
        assert_eq!(info["grid"]["size"], serde_json::json!([8, 8, 8]));
        let after_main = domain_sum(&engine, 0);
        let after_embers = domain_sum(&engine, 1);
        assert!(
            (after_main - before_main).abs() < 1.0e-6,
            "first domain must not change: {before_main} -> {after_main}"
        );
        assert!(
            (after_embers - 0.5 * 8.0 * 8.0 * 8.0).abs() < 0.01,
            "second domain holds the imported density: {after_embers}"
        );
        let error = engine
            .import_vdb_into(&bytes, transform, 2)
            .expect_err("out of range domain");
        assert!(error.contains("seed domain 2 is out of range"), "{error}");
        let obj = "v -0.5 -0.5 0\nv 0.5 -0.5 0\nv 0.5 0.5 0\nv -0.5 0.5 0\nf 1 2 3\nf 1 3 4\n";
        let before_main = domain_sum(&engine, 0);
        let mesh = engine
            .import_mesh(
                obj.as_bytes(),
                1,
                2000,
                1.0,
                [0.0; 3],
                [0.0; 3],
                0.6,
                0.0,
                1,
            )
            .expect("mesh seed");
        assert_eq!(mesh["domain"], 1);
        assert_eq!(mesh["triangles"], 2);
        let cells_seeded = mesh["cells_seeded"].as_u64().expect("cells");
        assert!(cells_seeded > 0);
        let after_main = domain_sum(&engine, 0);
        let after_embers = domain_sum(&engine, 1);
        assert!(
            (after_main - before_main).abs() < 1.0e-6,
            "mesh import into the second domain leaves the first alone"
        );
        // The mesh replaced the earlier VDB seed (sum 256.0) with one
        // 0.6-density seed per sampled cell; untouched cells are zero.
        assert!(
            (after_embers - 0.6 * cells_seeded as f32).abs() < 0.01,
            "second domain holds the sampled mesh density: {after_embers} for {cells_seeded} cells"
        );
        assert!(
            after_embers < 0.6 * 8.0 * 8.0 * 8.0,
            "mesh seed must differ from the full VDB seed: {after_embers}"
        );
        let embers = engine.domains.domain_volume(1).expect("embers volume");
        let zero_cells = embers.density.iter().filter(|&&v| v == 0.0).count();
        assert_eq!(
            zero_cells,
            8 * 8 * 8 - cells_seeded as usize,
            "untouched cells stay zero"
        );
        let error = engine
            .import_mesh(
                b"not an OBJ file",
                1,
                100,
                1.0,
                [0.0; 3],
                [0.0; 3],
                0.6,
                0.0,
                1,
            )
            .expect_err("bad mesh");
        assert!(error.contains("mesh import"), "{error}");
    }

    #[test]
    fn multi_domain_emitter_fuel_lands_in_the_emitter_domain() {
        use openember_graph::{
            Document, DomainBlend, EmitterParams, Graph, NodeKind, Pin, PinKind, PinRef, Project,
            SimDomain, SimulationParams,
        };
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .unwrap();
        if let Some(node) = graph.node_mut(sim)
            && let NodeKind::Simulation(params) = &mut node.kind
        {
            let mut left = SimDomain::main(16, 1, None).with_name("Left");
            left.bounds_min = [0.0, 0.0, 0.0];
            left.bounds_max = [0.5, 1.0, 1.0];
            left.blend = DomainBlend::Replace;
            let mut right = SimDomain::main(16, 1, None).with_name("Right");
            right.bounds_min = [0.5, 0.0, 0.0];
            right.bounds_max = [1.0, 1.0, 1.0];
            right.blend = DomainBlend::Add;
            params.domains = vec![left, right];
        }
        let shape = openember_graph::ShapeParams {
            kind: openember_graph::ShapeKind::Sphere,
            radius: 0.12,
            position: [0.54, 0.0, 0.0],
            ..Default::default()
        };
        let emitter = graph
            .add_node(NodeKind::Emitter(EmitterParams {
                fuel: 3.0,
                rate: 1.0,
                temperature: 2.0,
                velocity: [0.0, 1.0, 0.0],
                velocity_rate: 1.0,
                shape,
                ..EmitterParams::default()
            }))
            .unwrap();
        graph
            .add_link(
                PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .unwrap();
        let project = Project::new(Document::new("domain-fuel", graph));
        let mut engine = Engine::new(project, 16).expect("engine");
        engine.step_once().expect("step");
        let left: f32 = engine
            .domains
            .domain_fuel(0)
            .expect("left domain")
            .iter()
            .sum();
        let right: f32 = engine
            .domains
            .domain_fuel(1)
            .expect("right domain")
            .iter()
            .sum();
        println!("domain fuel left/right {left}/{right}");
        assert!(right > 0.0, "fuel reaches the right domain: {right}");
        assert_eq!(
            left, 0.0,
            "the left domain receives no emitter fuel: {left}"
        );
    }

    #[test]
    fn particle_export_spawn_range_matches_the_desktop_rows_for_frame() {
        use openember_graph::{BurstParams, Document, Graph, NodeKind, Project, SimulationParams};
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("simulation");
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 4,
                burst_time: 0.1,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let project = Project::new(Document::new("particle-range", graph));
        let json = serde_json::to_string(&project).expect("project json");
        put_input(&json);
        assert_eq!(
            oe_load_project(json.len() as u32, 8),
            0,
            "{}",
            message_text()
        );
        // The burst spawns on frame 6 (0.1 s * 60 fps). Desktop rows_for_frame
        // drops it when spawn_range excludes 6 and keeps it when it includes 6.
        let desktop = |low: u32, high: u32| {
            let params = ExportParticlesParams {
                spawn_per_frame: true,
                spawn_range: [low, high],
                stream_type: ParticleStreamType::Full,
                ..ExportParticlesParams::default()
            };
            json_for(
                &rows_for_frame(&project.document.graph, &params, 6),
                params.stream_type,
            )
        };
        let excluded_desktop = desktop(0, 5);
        let included_desktop = desktop(6, 6);
        assert_eq!(excluded_desktop, "[]");
        assert!(included_desktop.contains("\"spawn_frame\":6"));
        assert_eq!(oe_particles_export_range(6, 0, 1, 1, 0, 5), 0);
        assert_eq!(output_text(), excluded_desktop);
        assert_eq!(oe_particles_export_range(6, 0, 1, 1, 6, 6), 0);
        assert_eq!(output_text(), included_desktop);
        // The old entry point keeps the desktop default spawn range 0..=60.
        assert_eq!(oe_particles_export_spawn(6, 0, 1, 1), 0);
        assert_eq!(output_text(), included_desktop);
    }
}
