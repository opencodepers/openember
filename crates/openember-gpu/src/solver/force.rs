//! One force as the app sends it, and the pass that applies it.
//!
//! The pass is additive: [`GpuSolver::step_with_forces`] mirrors
//! [`GpuSolver::step_device`] and adds one dispatch per force per substep
//! before the substep runs. An empty force list gives the same numbers as
//! `step_device`. The plumbing lives in `force_layout.rs`.

use bytemuck::{Pod, Zeroable};

use super::force_layout::ForceParts;
use super::{ScalarBuffers, VelocityBuffers};

/// One force for one frame.
///
/// `kind` is 0 turbulence, 1 wind, 2 vortex and 3 drag. `mask` uses
/// bit 1 density, bit 2 temperature, bit 4 velocity x, bit 8 velocity y and
/// bit 16 velocity z. `dt` and `cell` are filled in by the solver.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct ForceSpec {
    /// 0 turbulence, 1 wind, 2 vortex, 3 drag, 4 line, 5 toroidal, 6 point,
    /// 7 vector field, 8 vorticles.
    pub kind: u32,
    /// Channel bits, see the type doc.
    pub mask: u32,
    /// Noise octaves, 1 to 4.
    pub octaves: u32,
    /// Vortex pull: -1 inwards, 0 none, +1 outwards.
    pub pull: f32,
    /// Strength: metres per second squared for wind and directional.
    pub strength: f32,
    /// Noise scale in metres.
    pub scale: f32,
    /// Noise animation speed.
    pub speed: f32,
    /// Falloff radius in metres.
    pub radius: f32,
    /// Centre in metres; `w` is unused.
    pub centre: [f32; 4],
    /// Wind direction or vortex axis; `w` is unused.
    pub axis: [f32; 4],
    /// Noise seed.
    pub seed: u32,
    /// Seconds since the run started.
    pub time: f32,
    /// Substeps per frame; filled by the solver.
    pub dt: f32,
    /// Cell size in metres; filled by the solver.
    pub cell: f32,
    /// Box size in metres; `w` is the falloff, 0 sharp to 1 faded.
    pub size: [f32; 4],
    /// How the force fades with distance: 0 linear, 1 smooth, 2 inverse square.
    pub falloff_mode: u32,
    /// Shape of the falloff region: 0 box, 1 sphere, 2 cylinder.
    pub falloff_shape: u32,
    /// Region the force is cut to: 0 none, 1 box, 2 sphere.
    pub region_kind: u32,
    /// Number of vorticles.
    pub vorticles: u32,
    /// Spin of a vorticle, -1 to +1.
    pub spin: f32,
    /// Half length of a line force, in metres.
    pub length: f32,
    /// Swirl of a toroidal force, 0 to 1.
    pub swirl: f32,
    /// Radius of one vorticle, in metres.
    pub vorticle_size: f32,
    /// Centre of the region in metres; `w` is unused.
    pub region_centre: [f32; 4],
    /// Size of the region in metres; `w` is the soft edge in metres.
    pub region_size: [f32; 4],
    /// Axis of a cylinder region; `w` is unused.
    pub region_axis: [f32; 4],
}

impl Default for ForceSpec {
    fn default() -> Self {
        Self {
            kind: 0,
            mask: 0,
            octaves: 1,
            pull: 0.0,
            strength: 0.0,
            scale: 1.0,
            speed: 1.0,
            radius: 1.0,
            centre: [0.0; 4],
            axis: [0.0, 1.0, 0.0, 0.0],
            seed: 0,
            time: 0.0,
            dt: 0.0,
            cell: 0.0,
            // A roomy box, so a spec built with `..Default::default()` acts
            // on the whole grid unless the caller sets a smaller one.
            size: [4.0, 4.0, 4.0, 1.0],
            falloff_mode: 1,
            falloff_shape: 0,
            region_kind: 0,
            vorticles: 0,
            spin: 0.0,
            length: 1.0,
            swirl: 0.0,
            vorticle_size: 0.2,
            region_centre: [0.0; 4],
            region_size: [0.0; 4],
            region_axis: [0.0; 4],
        }
    }
}

/// The force pipeline, its uniform slots and its two storage groups.
pub(crate) struct ForcePass {
    pub(crate) parts: ForceParts,
}

impl ForcePass {
    /// Builds the pipeline once per solver.
    pub(crate) fn new(
        device: &wgpu::Device,
        velocity: &VelocityBuffers,
        scalars: &ScalarBuffers,
        density_view: &wgpu::TextureView,
        temperature_view: &wgpu::TextureView,
        uniform_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            parts: super::force_layout::build(
                device,
                velocity,
                scalars,
                density_view,
                temperature_view,
                uniform_layout,
            ),
        }
    }
}
