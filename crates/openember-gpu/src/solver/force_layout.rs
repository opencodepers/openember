//! The uniform, the bind group layout and the bind groups of the force pass.
//!
//! Kept apart from `force.rs` so each file stays short. Nothing here decides
//! what a force does; it only builds the plumbing.

use bytemuck::{Pod, Zeroable};

use super::force::ForceSpec;
use super::{ScalarBuffers, VelocityBuffers};

/// The byte layout that matches the WGSL `Uniforms` struct.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct ForceUniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
    kind: u32,
    mask: u32,
    octaves: u32,
    pull: f32,
    strength: f32,
    scale: f32,
    speed: f32,
    radius: f32,
    centre: [f32; 4],
    axis: [f32; 4],
    seed: u32,
    time: f32,
    dt: f32,
    cell: f32,
    size: [f32; 4],
    falloff_mode: u32,
    region_kind: u32,
    vorticles: u32,
    spin: f32,
    length: f32,
    swirl: f32,
    vorticle_size: f32,
    falloff_shape: u32,
    region_centre: [f32; 4],
    region_size: [f32; 4],
    region_axis: [f32; 4],
    slab_start: u32,
    slab_depth: u32,
    pad3: u32,
    pad4: u32,
}

impl ForceUniforms {
    /// Fills the uniform for one force at one substep.
    pub(crate) fn new(size: [u32; 3], spec: &ForceSpec, dt: f32, cell: f32) -> Self {
        Self {
            nx: size[0],
            ny: size[1],
            nz: size[2],
            pad: 0,
            kind: spec.kind,
            mask: spec.mask,
            octaves: spec.octaves.clamp(1, 4),
            pull: spec.pull,
            strength: spec.strength,
            scale: spec.scale,
            speed: spec.speed,
            radius: spec.radius,
            centre: spec.centre,
            axis: spec.axis,
            seed: spec.seed,
            time: spec.time,
            dt,
            cell,
            size: spec.size,
            falloff_mode: spec.falloff_mode,
            region_kind: spec.region_kind,
            vorticles: spec.vorticles,
            spin: spec.spin,
            length: spec.length,
            swirl: spec.swirl,
            vorticle_size: spec.vorticle_size,
            falloff_shape: spec.falloff_shape,
            region_centre: spec.region_centre,
            region_size: spec.region_size,
            region_axis: spec.region_axis,
            slab_start: 0,
            slab_depth: 0,
            pad3: 0,
            pad4: 0,
        }
    }
}

/// Forces one command buffer can run.
pub(crate) const MAX_FORCES: usize = 8;

/// Everything the force dispatches need.
pub(crate) struct ForceParts {
    pub(crate) pipeline: wgpu::ComputePipeline,
    pub(crate) uniforms: Vec<wgpu::Buffer>,
    pub(crate) uniform_groups: Vec<wgpu::BindGroup>,
    pub(crate) groups: [wgpu::BindGroup; 2],
}

/// Builds the shader, the pipeline, the uniform slots and the groups.
pub(crate) fn build(
    device: &wgpu::Device,
    velocity: &VelocityBuffers,
    scalars: &ScalarBuffers,
    density_view: &wgpu::TextureView,
    temperature_view: &wgpu::TextureView,
    uniform_layout: &wgpu::BindGroupLayout,
) -> ForceParts {
    let joined = format!(
        "{}\n{}",
        include_str!("noise.wgsl"),
        include_str!("force.wgsl")
    );
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("force pass"),
        source: wgpu::ShaderSource::Wgsl(joined.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("force layout"),
        entries: &[
            storage(12),
            storage(13),
            storage(14),
            storage(15),
            storage(16),
            texture(34),
            texture(35),
        ],
    });
    let pipeline = super::pipeline(device, &shader, uniform_layout, &layout, "apply_force");
    let uniforms: Vec<wgpu::Buffer> = (0..MAX_FORCES)
        .map(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("force uniform {index}")),
                size: std::mem::size_of::<ForceUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
        .collect();
    let uniform_groups = uniforms
        .iter()
        .map(|buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("force uniform group"),
                layout: uniform_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            })
        })
        .collect();
    let groups = [(); 2].map(|()| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("force group"),
            layout: &layout,
            entries: &[
                entry(12, &velocity.x),
                entry(13, &velocity.y),
                entry(14, &velocity.z),
                entry(15, &scalars.density),
                entry(16, &scalars.temperature),
                wgpu::BindGroupEntry {
                    binding: 34,
                    resource: wgpu::BindingResource::TextureView(density_view),
                },
                wgpu::BindGroupEntry {
                    binding: 35,
                    resource: wgpu::BindingResource::TextureView(temperature_view),
                },
            ],
        })
    });
    ForceParts {
        pipeline,
        uniforms,
        uniform_groups,
        groups,
    }
}

fn storage(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: false },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D3,
            multisampled: false,
        },
        count: None,
    }
}

fn entry(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}
