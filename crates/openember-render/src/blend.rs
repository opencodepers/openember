//! The volume blend: two volumes in, one out.
//!
//! The blend runs on the device as a compute pass over the grid. Each cell of
//! the first volume is blended with the same cell of the second one, over the
//! density, the temperature and the age. The result goes into three textures
//! the renderer binds as if they were the smoke.

/// How the two volumes are combined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    /// A moves towards B with the factor.
    #[default]
    Mix,
    /// B is added on top of A, held at one.
    Add,
    /// A moves towards the larger of the two with the factor.
    Max,
    /// A moves towards A times B with the factor.
    Multiply,
}

impl BlendMode {
    /// Every mode, in menu order.
    pub const ALL: [BlendMode; 4] = [
        BlendMode::Mix,
        BlendMode::Add,
        BlendMode::Max,
        BlendMode::Multiply,
    ];

    /// The code the shader reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Mix => 0,
            Self::Add => 1,
            Self::Max => 2,
            Self::Multiply => 3,
        }
    }

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Mix => "Mix",
            Self::Add => "Add",
            Self::Max => "Max",
            Self::Multiply => "Multiply",
        }
    }

    /// The mode for a code, Mix when the code is unknown.
    pub fn from_code(code: u32) -> Self {
        match code {
            1 => Self::Add,
            2 => Self::Max,
            3 => Self::Multiply,
            _ => Self::Mix,
        }
    }
}

/// What the Blend node asks the renderer to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendSettings {
    /// True when a Blend node is wired and switched on.
    pub on: bool,
    /// How the two volumes are combined.
    pub mode: BlendMode,
    /// How far the blend moves towards the second volume, 0 to 1.
    pub factor: f32,
    /// True blends the smoke density; off keeps the first volume.
    pub smoke: bool,
    /// True blends the temperature; off keeps the first volume.
    pub temperature: bool,
    /// True blends the age field; off keeps the first volume.
    pub age: bool,
}

impl Default for BlendSettings {
    fn default() -> Self {
        Self {
            on: false,
            mode: BlendMode::Mix,
            factor: 0.5,
            smoke: true,
            temperature: true,
            age: true,
        }
    }
}

/// The blend of one cell, the same arithmetic the shader runs.
///
/// Add holds density and temperature at one, so a test can show the clamp.
pub fn blended(mode: BlendMode, a: f32, b: f32, factor: f32) -> f32 {
    let f = factor.clamp(0.0, 1.0);
    match mode {
        BlendMode::Mix => a + (b - a) * f,
        BlendMode::Add => (a + b * f).min(1.0),
        BlendMode::Max => a + (a.max(b) - a) * f,
        BlendMode::Multiply => a + (a * b - a) * f,
    }
}

/// The three fields the blend reads and writes: density, temperature and age.
pub type Fields = (wgpu::Texture, wgpu::Texture, wgpu::Texture);

/// The compute pass. Build it once and run it whenever the volumes change.
pub struct Blend {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
}

impl Blend {
    /// Builds the pipeline on the device.
    pub fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blend shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blend.wgsl").into()),
        });
        let storage = wgpu::BindingType::StorageTexture {
            access: wgpu::StorageTextureAccess::WriteOnly,
            format: wgpu::TextureFormat::R32Float,
            view_dimension: wgpu::TextureViewDimension::D3,
        };
        let field = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D3,
            multisampled: false,
        };
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        for binding in 1..7 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: field,
                count: None,
            });
        }
        for binding in 7..10 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: storage,
                count: None,
            });
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blend layout"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("blend pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("blend pipeline"),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("blend params"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            layout,
            params,
        }
    }

    /// Makes the three textures the blend writes into.
    pub fn target(device: &wgpu::Device, size: [u32; 3]) -> Fields {
        (
            blend_texture(device, "blend density", size, 0.0),
            blend_texture(device, "blend temperature", size, 0.0),
            blend_texture(device, "blend age", size, 0.0),
        )
    }

    /// Runs the blend of `a` and `b` into `out`. All three must be one cell per
    /// grid cell and the same size.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: [u32; 3],
        a: (&wgpu::Texture, &wgpu::Texture, &wgpu::Texture),
        b: (&wgpu::Texture, &wgpu::Texture, &wgpu::Texture),
        out: (&wgpu::Texture, &wgpu::Texture, &wgpu::Texture),
        settings: BlendSettings,
    ) {
        let view = |texture: &wgpu::Texture| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D3),
                ..Default::default()
            })
        };
        let a = (view(a.0), view(a.1), view(a.2));
        let b = (view(b.0), view(b.1), view(b.2));
        let out = (view(out.0), view(out.1), view(out.2));
        self.run_views(
            device,
            queue,
            size,
            (&a.0, &a.1, &a.2),
            (&b.0, &b.1, &b.2),
            (&out.0, &out.1, &out.2),
            settings,
        );
    }

    /// The same pass over views, for a caller that keeps its own textures.
    #[allow(clippy::too_many_arguments)]
    pub fn run_views(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: [u32; 3],
        a: (&wgpu::TextureView, &wgpu::TextureView, &wgpu::TextureView),
        b: (&wgpu::TextureView, &wgpu::TextureView, &wgpu::TextureView),
        out: (&wgpu::TextureView, &wgpu::TextureView, &wgpu::TextureView),
        settings: BlendSettings,
    ) {
        let mut words = [0u8; 48];
        words[0..4].copy_from_slice(&settings.mode.code().to_le_bytes());
        words[4..8].copy_from_slice(&settings.factor.clamp(0.0, 1.0).to_le_bytes());
        words[8..12].copy_from_slice(&u32::from(settings.smoke).to_le_bytes());
        words[12..16].copy_from_slice(&u32::from(settings.temperature).to_le_bytes());
        words[16..20].copy_from_slice(&u32::from(settings.age).to_le_bytes());
        for (index, axis) in size.iter().enumerate() {
            let at = 32 + index * 4;
            words[at..at + 4].copy_from_slice(&axis.to_le_bytes());
        }
        queue.write_buffer(&self.params, 0, &words);
        let (a_density, a_temperature, a_age) = a;
        let (b_density, b_temperature, b_age) = b;
        let (out_density, out_temperature, out_age) = out;
        let entries = [
            (0, self.params.as_entire_binding()),
            (1, wgpu::BindingResource::TextureView(a_density)),
            (2, wgpu::BindingResource::TextureView(a_temperature)),
            (3, wgpu::BindingResource::TextureView(a_age)),
            (4, wgpu::BindingResource::TextureView(b_density)),
            (5, wgpu::BindingResource::TextureView(b_temperature)),
            (6, wgpu::BindingResource::TextureView(b_age)),
            (7, wgpu::BindingResource::TextureView(out_density)),
            (8, wgpu::BindingResource::TextureView(out_temperature)),
            (9, wgpu::BindingResource::TextureView(out_age)),
        ];
        let group_entries: Vec<wgpu::BindGroupEntry> = entries
            .into_iter()
            .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blend bind group"),
            layout: &self.layout,
            entries: &group_entries,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("blend"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("blend pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            let groups = |axis: u32| axis.div_ceil(4);
            pass.dispatch_workgroups(groups(size[0]), groups(size[1]), groups(size[2]));
        }
        queue.submit(std::iter::once(encoder.finish()));
    }
}

/// A single channel texture the blend reads or writes.
fn blend_texture(device: &wgpu::Device, label: &str, size: [u32; 3], fill: f32) -> wgpu::Texture {
    let _ = fill;
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: size[2].max(1),
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::STORAGE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}
