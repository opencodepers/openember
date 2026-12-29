//! Builds the volume for the stills from a graph preset.

use openember_core::{Grid, Volume};
use openember_gpu::{FieldSource, ForceSpec, GpuSolver, headless};
use openember_graph::{
    CompiledForce, ForceKind, emitter_fields, force_scale, presets::graph_preset,
};

pub(crate) const CELLS: u32 = 96;
pub(crate) const DOMAIN: f32 = 2.16;

/// One rendered frame before the look is applied.
pub(crate) struct Raw {
    pub hdr: Vec<[f32; 3]>,
    pub depth: Vec<f32>,
    pub world: Vec<Option<[f32; 3]>>,
}

fn kind_code(kind: ForceKind) -> u32 {
    match kind {
        ForceKind::Turbulence => 0,
        ForceKind::Wind => 1,
        ForceKind::Vortex => 2,
        ForceKind::Drag => 3,
        ForceKind::Line => 4,
        ForceKind::Toroidal => 5,
        ForceKind::Point => 6,
        ForceKind::VectorField => 7,
        ForceKind::Vorticles => 8,
    }
}

fn spec(force: &CompiledForce, time: f32, scale: f32) -> ForceSpec {
    ForceSpec {
        kind: kind_code(force.kind),
        mask: force.mask.bits(),
        octaves: force.octaves.clamp(1, 4),
        pull: force.pull,
        size: [force.size[0], force.size[1], force.size[2], force.falloff],
        strength: force.strength * scale,
        scale: force.scale,
        speed: force.speed,
        radius: force.radius,
        centre: [force.centre[0], force.centre[1], force.centre[2], 0.0],
        axis: [force.axis[0], force.axis[1], force.axis[2], 0.0],
        seed: force.seed,
        time,
        dt: 0.0,
        cell: 0.0,
        falloff_mode: force.falloff_mode.code(),
        falloff_shape: force.falloff_shape.code(),
        region_kind: force.region.kind,
        vorticles: force.vorticles,
        spin: force.spin,
        length: force.length,
        swirl: force.swirl,
        vorticle_size: force.vorticle_size,
        region_centre: [
            force.region.centre[0],
            force.region.centre[1],
            force.region.centre[2],
            0.0,
        ],
        region_size: [
            force.region.size[0],
            force.region.size[1],
            force.region.size[2],
            force.region.softness,
        ],
        region_axis: [
            force.region.axis[0],
            force.region.axis[1],
            force.region.axis[2],
            0.0,
        ],
    }
}

/// Runs a graph preset on the device and reads the volume back.
pub(crate) fn build_volume(name: &str, frames: u64) -> Result<Volume, String> {
    let grid = Grid {
        size: [CELLS; 3],
        cell_size: DOMAIN / CELLS as f32,
    };
    let gpu = headless().map_err(|error| error.to_string())?;
    let mut solver =
        GpuSolver::new(gpu.device, gpu.queue, grid).map_err(|error| error.to_string())?;
    let document = graph_preset(name).ok_or_else(|| format!("no preset {name}"))?;
    let compiled = document.compile().map_err(|error| error.to_string())?;
    let scale = force_scale(&compiled.masks);
    for frame in 0..frames {
        let time = frame as f32 * compiled.params.dt;
        let fields = emitter_fields(grid, &compiled.emitters, time);
        let source = FieldSource {
            min: fields.min,
            size: fields.size,
            density: &fields.density,
            temperature: &fields.temperature,
            velocity: &fields.velocity,
            weight: &fields.weight,
        };
        solver
            .inject_fields(&source)
            .map_err(|error| error.to_string())?;
        let specs: Vec<ForceSpec> = compiled
            .forces
            .iter()
            .map(|force| spec(force, time, scale))
            .collect();
        solver
            .step_with_forces(&compiled.params, &specs)
            .map_err(|error| error.to_string())?;
    }
    solver.read_volume().map_err(|error| error.to_string())
}

/// Trilinear sample of one field at a world point.
pub(crate) fn sample(field: &[f32], point: [f32; 3]) -> f32 {
    let half = CELLS as f32 * 0.5;
    let local = [
        point[0] / (DOMAIN / CELLS as f32) + half - 0.5,
        point[1] / (DOMAIN / CELLS as f32) + half - 0.5,
        point[2] / (DOMAIN / CELLS as f32) + half - 0.5,
    ];
    if local.iter().any(|&v| v < 0.0 || v >= CELLS as f32 - 1.0) {
        return 0.0;
    }
    let base: [usize; 3] = [
        local[0].floor() as usize,
        local[1].floor() as usize,
        local[2].floor() as usize,
    ];
    let t = [
        local[0] - base[0] as f32,
        local[1] - base[1] as f32,
        local[2] - base[2] as f32,
    ];
    let at = |x: usize, y: usize, z: usize| field[x + CELLS as usize * (y + CELLS as usize * z)];
    let mut value = 0.0;
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                let weight = (if dx == 1 { t[0] } else { 1.0 - t[0] })
                    * (if dy == 1 { t[1] } else { 1.0 - t[1] })
                    * (if dz == 1 { t[2] } else { 1.0 - t[2] });
                value += at(base[0] + dx, base[1] + dy, base[2] + dz) * weight;
            }
        }
    }
    value
}
