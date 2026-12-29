//! Volume renderer for OpenEmber.
//!
//! The renderer uploads a [`Volume`] snapshot into two `r32float` 3D textures,
//! raymarches them with short and long shadow marches, blooms the fire, and
//! tone maps the result through an ACES fit. A snapshot can be rendered offscreen
//! to a PNG, so stills work on a machine without a window.

mod aux_fields;
mod blend;
mod blue_noise;
mod buffer;
mod hdr;
mod look;
mod look_math;
mod noise;
mod pass;
mod pressure;
mod sky_hdr;

pub use blend::{Blend, BlendMode, BlendSettings, blended};
pub use buffer::{render_frame_to_buffer, render_to_buffer};
pub mod sprites;
pub use look::{
    EMISSION_RAMP_MAX, LOOK_FLOATS, LOOK_FLOATS_V046, LOOK_FLOATS_V052, LookLight, LookSettings,
    LookVolumeLight, MAX_LIGHTS, MAX_VOLUME_LIGHTS, RAMP_POINTS, VolumeLook, blackbody_color,
    blackbody_ramp, bloom_weight, density_stops, direction_from_angles, ember_ramp, emission_at,
    emission_at_value, emission_stops, fire_ramp, kelvin_color, primary_steps, ramp_by_name,
    ramp_is_blackbody, sky_colour, smoke_ramp,
};
pub use noise::source_noise;
pub use pass::Pass;
pub use pressure::{divergence, pressure_scale};
pub use sky_hdr::{SkyHdrError, SkyRadiance, load_sky_hdr, load_sky_hdr_cached};
pub use sprites::{SpriteInstance, SpriteScale};

/// Samples a paused still accumulates before it stops.
pub const SAMPLE_BUDGET: u32 = 256;

use std::path::{Path, PathBuf};
use std::sync::mpsc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use openember_core::{Grid, Volume};
use thiserror::Error;

/// Format of the intermediate HDR target.
pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const BLUE_NOISE_SIZE: u32 = 32;
const FIELD_OF_VIEW_DEGREES: f32 = 42.0;
const NEAR_PLANE: f32 = 0.02;
const FAR_PLANE: f32 = 100.0;

/// A failure while building or using the renderer.
#[derive(Debug, Error)]
pub enum RenderError {
    /// The device was created without filtering for `r32float` textures.
    #[error("the device needs the FLOAT32_FILTERABLE feature for the volume textures")]
    MissingFilterable,
    /// A volume field does not match the grid.
    #[error("volume does not match grid: expected {expected} cells, found {found}")]
    DimensionMismatch { expected: usize, found: usize },
    /// A file could not be written.
    #[error("cannot write {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// PNG encoding failed.
    #[error("PNG encoding failed: {0}")]
    Png(#[from] png::EncodingError),
    /// The readback buffer could not be mapped.
    #[error("screenshot readback failed: {0}")]
    Readback(String),
}

/// Knobs for the look of one frame.
#[derive(Debug, Clone, Copy)]
pub struct RenderSettings {
    /// Exposure in stops, applied before the tone curve.
    pub exposure: f32,
    /// Input value that maps to white after the tone curve.
    pub white_point: f32,
    /// How much bloom is added back before tone mapping.
    pub bloom: f32,
    /// Luminance above which a pixel feeds the bloom.
    pub bloom_threshold: f32,
    /// Extinction per unit of density per metre.
    pub smoke_sigma: f32,
    /// Multiplier on the blackbody emission (0 turns fire off).
    pub emission: f32,
    /// Temperature at which emission starts.
    pub fire_threshold: f32,
    /// Camera distance multiplier (1.0 is the default framing).
    pub zoom: f32,
    /// Multiplier on the primary raymarch steps. The volume itself is sampled
    /// with a trilinear filter, so this only controls how finely it is walked.
    pub detail: f32,
    /// Analytic solid in the scene: 0 none, 1 candle, 2 chimney block.
    pub solid: u32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            white_point: 8.0,
            bloom: 0.25,
            bloom_threshold: 1.2,
            smoke_sigma: 5.0,
            emission: 0.0,
            fire_threshold: 1.2,
            zoom: 1.0,
            detail: 1.0,
            solid: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform {
    inverse_view_projection: [[f32; 4]; 4],
    camera_position: [f32; 4],
    grid_size: [f32; 4],
    bounds_min: [f32; 4],
    bounds_max: [f32; 4],
    light_direction: [f32; 4],
    settings: [f32; 4],
    misc: [f32; 4],
    quality: [f32; 4],
    look: [f32; 4],
    // The row where the ground runs level with the eye, 0 at the top of the
    // frame and 1 at the bottom, then the height of the frame in pixels.
    sky: [f32; 4],
    // Sample seed, frame width, frame height, animation time in seconds.
    jitter: [f32; 4],
}

/// The block the sprite pass reads: the frame camera, the ramp scale and the
/// falloff shape.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct SpriteUniform {
    view_projection: [[f32; 4]; 4],
    eye: [f32; 4],
    ramp: [f32; 4],
    shape: [f32; 4],
    bounds_min: [f32; 4],
    bounds_max: [f32; 4],
}

struct HdrTarget {
    _current: wgpu::Texture,
    current_view: wgpu::TextureView,
    _accum: wgpu::Texture,
    accum_view: wgpu::TextureView,
    _history: wgpu::Texture,
    _history_view: wgpu::TextureView,
    _shadow_raw: wgpu::Texture,
    shadow_raw_view: wgpu::TextureView,
    _shadow_temp: wgpu::Texture,
    shadow_temp_view: wgpu::TextureView,
    _shadow_final: wgpu::Texture,
    shadow_final_view: wgpu::TextureView,
    _half_a: wgpu::Texture,
    half_a_view: wgpu::TextureView,
    _half_b: wgpu::Texture,
    half_b_view: wgpu::TextureView,
    _quarter_a: wgpu::Texture,
    quarter_a_view: wgpu::TextureView,
    _quarter_b: wgpu::Texture,
    quarter_b_view: wgpu::TextureView,
    tonemap_bind_group: wgpu::BindGroup,
    extract_half_bind_group: wgpu::BindGroup,
    extract_quarter_bind_group: wgpu::BindGroup,
    bloom_half_h_bind_group: wgpu::BindGroup,
    bloom_half_v_bind_group: wgpu::BindGroup,
    bloom_quarter_h_bind_group: wgpu::BindGroup,
    bloom_quarter_v_bind_group: wgpu::BindGroup,
    accumulate_bind_group: wgpu::BindGroup,
    shadow_bind_group: wgpu::BindGroup,
    blur_h_bind_group: wgpu::BindGroup,
    blur_v_bind_group: wgpu::BindGroup,
    size: [u32; 2],
}

/// Draws a volume into any sRGB target.
pub struct VolumeRenderer {
    volume_pipeline: wgpu::RenderPipeline,
    tonemap_pipeline: wgpu::RenderPipeline,
    tonemap_layout: wgpu::BindGroupLayout,
    bloom_extract_pipeline: wgpu::RenderPipeline,
    bloom_blur_pipeline: wgpu::RenderPipeline,
    tonemap_params: wgpu::Buffer,
    look_buffer: wgpu::Buffer,
    bloom_params: wgpu::Buffer,
    bloom_axis: [wgpu::Buffer; 4],
    shadow_pipeline: wgpu::RenderPipeline,
    shadow_layout: wgpu::BindGroupLayout,
    blur_pipeline: wgpu::RenderPipeline,
    blur_layout: wgpu::BindGroupLayout,
    accumulate_pipeline: wgpu::RenderPipeline,
    accumulate_layout: wgpu::BindGroupLayout,
    accumulate_params: wgpu::Buffer,
    blur_x: wgpu::Buffer,
    blur_y: wgpu::Buffer,
    uniform: wgpu::Buffer,
    volume_layout: wgpu::BindGroupLayout,
    aux: aux_fields::AuxFields,
    volume_bind_group_dirty: bool,
    /// The Scene view switches: density scale, then unlit mode.
    view: [f32; 2],
    sampler: wgpu::Sampler,
    blue_noise_view: wgpu::TextureView,
    _blue_noise_texture: wgpu::Texture,
    _dummy_shadow: wgpu::Texture,
    shadow_view: wgpu::TextureView,
    volume_bind_group: wgpu::BindGroup,
    density: wgpu::Texture,
    temperature: wgpu::Texture,
    fuel: wgpu::Texture,
    fuel_size: [u32; 3],
    particle_pipeline: wgpu::RenderPipeline,
    particle_view: wgpu::TextureView,
    _particle_texture: wgpu::Texture,
    external_volume: Option<(wgpu::Texture, wgpu::Texture)>,
    /// The second volume a Blend node brings in.
    /// The second solver's fields, as views, so the caller keeps the textures.
    second_volume: Option<(wgpu::TextureView, wgpu::TextureView, wgpu::TextureView)>,
    /// The blend pass over the two volumes.
    blend_pass: blend::Blend,
    /// What the Blend node asks for.
    blend_settings: BlendSettings,
    /// The blended volume the beauty and shadow passes read when a blend is on.
    blended: Option<blend::Fields>,
    sprite_pipelines: [wgpu::RenderPipeline; 3],
    sprite_layout: wgpu::BindGroupLayout,
    sprite_params: wgpu::Buffer,
    sprite_bind_group: wgpu::BindGroup,
    sprite_quad: wgpu::Buffer,
    sprite_buffer: wgpu::Buffer,
    sprite_capacity: u32,
    sprite_count: u32,
    sprite_ranges: [(u32, u32); 3],
    grid: Grid,
    camera_position: Vec3,
    camera_target: Vec3,
    orbit_yaw: f32,
    orbit_pitch: f32,
    orbit_roll: f32,
    fov_degrees: f32,
    hdr: Option<HdrTarget>,
    /// Viewport render scale: 1.0 is full resolution, 0.5 and 0.25 trade
    /// sharpness for speed while the camera or timeline moves.
    render_scale: f32,
    samples: u32,
    time: f32,
    look: LookSettings,
    /// CPU submit time of each render pass group in the last render.
    pass_ms: openember_core::PassTimes,
}

impl VolumeRenderer {
    /// Builds the pipelines for an sRGB `target_format`.
    /// Sets the Scene view switches: a density scale of zero hides the field,
    /// and the unlit switch draws the volume with flat lighting, which skips
    /// the shadow taps.
    pub fn set_view(&mut self, density: f32, unlit: bool) {
        self.view = [
            if density.is_finite() {
                density.clamp(0.0, 1.0)
            } else {
                1.0
            },
            if unlit { 1.0 } else { 0.0 },
        ];
    }

    /// Sets the viewport render scale. `1.0` is full resolution; `0.5` and
    /// `0.25` render the volume pass and its accumulation at half or quarter
    /// width and height, then let the tonemap blit upscale to the full
    /// viewport. Values are clamped to 0.125..=1.0. Changing the scale rebuilds
    /// the HDR targets and starts a fresh accumulation.
    pub fn set_render_scale(&mut self, scale: f32) {
        self.render_scale = if scale.is_finite() {
            scale.clamp(0.125, 1.0)
        } else {
            1.0
        };
    }

    /// The current viewport render scale.
    pub fn render_scale(&self) -> f32 {
        self.render_scale
    }

    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_format: wgpu::TextureFormat,
    ) -> Result<Self, RenderError> {
        if !device
            .features()
            .contains(wgpu::Features::FLOAT32_FILTERABLE)
        {
            return Err(RenderError::MissingFilterable);
        }

        let volume_source = format!(
            "{}\n{}",
            include_str!("look.wgsl"),
            include_str!("raymarch.wgsl")
        );
        let volume_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("volume raymarch shader"),
            source: wgpu::ShaderSource::Wgsl(volume_source.into()),
        });
        let tonemap_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("volume tonemap shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("tonemap.wgsl").into()),
        });
        // The shadow pass reads the volume through the same processing nodes
        // as the raymarch, so a blurred or moved plume casts a matching shadow.
        let shadow_source = format!(
            "{}\n{}",
            include_str!("look.wgsl"),
            include_str!("shadow.wgsl")
        );
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ground shadow shader"),
            source: wgpu::ShaderSource::Wgsl(shadow_source.into()),
        });
        let accumulate_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("accumulate shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("accumulate.wgsl").into()),
        });
        let bloom_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("bloom.wgsl").into()),
        });

        let volume_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("volume bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Auxiliary fields for the data passes: velocity and pressure.
                // They are loaded with `textureLoad`, so no filtering.
                aux_entry(7),
                aux_entry(8),
                aux_entry(9),
                aux_entry(10),
                texture_entry(11, wgpu::TextureViewDimension::D2, true),
            ],
        });
        let volume_pipeline = make_pipeline(
            device,
            &volume_shader,
            &volume_layout,
            HDR_FORMAT,
            "volume pipeline",
        );

        let tonemap_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tonemap bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                uniform_entry(4),
            ],
        });
        let tonemap_pipeline = make_pipeline(
            device,
            &tonemap_shader,
            &tonemap_layout,
            target_format,
            "tonemap pipeline",
        );

        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow bind group layout"),
            entries: &[
                uniform_entry(0),
                texture_entry(1, wgpu::TextureViewDimension::D3, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                uniform_entry(3),
                texture_entry(4, wgpu::TextureViewDimension::D2, true),
            ],
        });
        let shadow_pipeline = make_pipeline_with(
            device,
            &shadow_shader,
            &shadow_layout,
            wgpu::TextureFormat::R16Float,
            "fs_shadow",
            "shadow pipeline",
        );
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow blur layout"),
            entries: &[
                uniform_entry(0),
                texture_entry(1, wgpu::TextureViewDimension::D2, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blur_pipeline = make_pipeline_with(
            device,
            &shadow_shader,
            &blur_layout,
            wgpu::TextureFormat::R16Float,
            "fs_blur",
            "shadow blur pipeline",
        );
        let accumulate_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("accumulate layout"),
            entries: &[
                texture_entry(0, wgpu::TextureViewDimension::D2, true),
                texture_entry(1, wgpu::TextureViewDimension::D2, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                uniform_entry(3),
            ],
        });
        let accumulate_pipeline = make_pipeline(
            device,
            &accumulate_shader,
            &accumulate_layout,
            HDR_FORMAT,
            "accumulate pipeline",
        );
        let bloom_extract_pipeline = make_pipeline_with(
            device,
            &bloom_shader,
            &blur_layout,
            HDR_FORMAT,
            "fs_extract",
            "bloom extract pipeline",
        );
        let bloom_blur_pipeline = make_pipeline_with(
            device,
            &bloom_shader,
            &blur_layout,
            HDR_FORMAT,
            "fs_blur",
            "bloom blur pipeline",
        );

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volume camera"),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("volume sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });

        let accumulate_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("accumulate params"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let blur_x = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("blur x"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let blur_y = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("blur y"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let look_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("look params"),
            size: (look::LOOK_FLOATS_V052 * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tonemap_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tonemap params"),
            size: 160,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bloom_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bloom params"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bloom_axis = std::array::from_fn(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(
                    [
                        "bloom half x",
                        "bloom half y",
                        "bloom quarter x",
                        "bloom quarter y",
                    ][index],
                ),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });

        let noise = blue_noise::generate(BLUE_NOISE_SIZE as usize);
        let blue_noise_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("blue noise"),
            size: wgpu::Extent3d {
                width: BLUE_NOISE_SIZE,
                height: BLUE_NOISE_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &blue_noise_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &noise,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(BLUE_NOISE_SIZE),
                rows_per_image: Some(BLUE_NOISE_SIZE),
            },
            wgpu::Extent3d {
                width: BLUE_NOISE_SIZE,
                height: BLUE_NOISE_SIZE,
                depth_or_array_layers: 1,
            },
        );
        let blue_noise_view =
            blue_noise_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let dummy = [1, 1, 1];
        let density = field_texture(device, "density", dummy);
        let temperature = field_texture(device, "temperature", dummy);
        let dummy_shadow = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dummy shadow"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = dummy_shadow.create_view(&wgpu::TextureViewDescriptor::default());
        let aux = aux_fields::AuxFields::new(device);
        let dummy_particle = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dummy particle depth"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let particle_view = dummy_particle.create_view(&wgpu::TextureViewDescriptor::default());
        let fuel = field_texture(device, "fuel", [1, 1, 1]);
        let volume_bind_group = make_volume_bind_group(
            device,
            &volume_layout,
            &uniform,
            &density,
            &temperature,
            &sampler,
            (&blue_noise_view, &shadow_view),
            &look_buffer,
            (&aux.velocity_view, &aux.pressure_view),
            &aux.age_view,
            &aux.fuel_view,
            &particle_view,
        );

        // The sprite pass: camera-facing quads for the particle emitters.
        let sprite_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sprite bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let sprite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sprite shader"),
            source: wgpu::ShaderSource::Wgsl(
                format!(
                    "{}\n{}",
                    include_str!("look.wgsl"),
                    include_str!("sprites.wgsl")
                )
                .into(),
            ),
        });
        let sprite_pipelines = [
            make_sprite_pipeline(device, &sprite_shader, &sprite_layout, 0),
            make_sprite_pipeline(device, &sprite_shader, &sprite_layout, 1),
            make_sprite_pipeline(device, &sprite_shader, &sprite_layout, 2),
        ];
        let particle_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("particle depth shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("sprites_depth.wgsl").into()),
        });
        let particle_pipeline = make_particle_pipeline(device, &particle_shader, &sprite_layout);
        let sprite_params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sprite params"),
            size: 160,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sprite_quad = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sprite quad"),
            size: 32,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(
            &sprite_quad,
            0,
            bytemuck::cast_slice(&[-1.0f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]),
        );
        let sprite_capacity = 4096;
        let sprite_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sprite instances"),
            size: (sprite_capacity as u64) * 32,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sprite_bind_group = make_sprite_bind_group(
            device,
            &sprite_layout,
            &sprite_params,
            &density,
            &sampler,
            &look_buffer,
        );

        Ok(Self {
            volume_pipeline,
            tonemap_pipeline,
            tonemap_layout,
            bloom_extract_pipeline,
            bloom_blur_pipeline,
            tonemap_params,
            look_buffer,
            bloom_params,
            bloom_axis,
            shadow_pipeline,
            shadow_layout,
            blur_pipeline,
            blur_layout,
            accumulate_pipeline,
            accumulate_layout,
            accumulate_params,
            blur_x,
            blur_y,
            uniform,
            volume_layout,
            aux,
            volume_bind_group_dirty: false,
            view: [1.0, 0.0],
            sampler,
            blue_noise_view,
            _blue_noise_texture: blue_noise_texture,
            _dummy_shadow: dummy_shadow,
            shadow_view,
            volume_bind_group,
            density,
            temperature,
            fuel,
            fuel_size: [1, 1, 1],
            particle_pipeline,
            particle_view,
            _particle_texture: dummy_particle,
            external_volume: None,
            second_volume: None,
            blend_pass: blend::Blend::new(device),
            blend_settings: BlendSettings::default(),
            blended: None,
            grid: Grid {
                size: [1, 1, 1],
                cell_size: 1.0,
            },
            camera_position: Vec3::new(3.0, 2.0, 4.0),
            camera_target: Vec3::new(0.5, 0.5, 0.5),
            orbit_yaw: 0.0,
            orbit_pitch: 0.0,
            orbit_roll: 0.0,
            fov_degrees: FIELD_OF_VIEW_DEGREES,
            sprite_pipelines,
            sprite_layout,
            sprite_params,
            sprite_bind_group,
            sprite_quad,
            sprite_buffer,
            sprite_capacity,
            sprite_count: 0,
            sprite_ranges: [(0, 0); 3],
            hdr: None,
            render_scale: 1.0,
            samples: 0,
            time: 0.0,
            look: LookSettings::legacy(),
            pass_ms: openember_core::PassTimes::default(),
        })
    }

    /// Sets the animation time in seconds used by time-varying detail noise.
    pub fn set_time(&mut self, seconds: f32) {
        self.time = if seconds.is_finite() { seconds } else { 0.0 };
    }

    /// Sets the sprites the particle emitters draw this frame.
    ///
    /// Each sprite carries the roundness and sharpness of its own emitter.
    /// An empty list draws nothing.
    pub fn set_sprites(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sprites: &[SpriteInstance],
    ) {
        let count = sprites.len().min(65_535);
        self.sprite_count = count as u32;
        if count == 0 {
            return;
        }
        if count as u32 > self.sprite_capacity {
            self.sprite_capacity = (count as u32).next_power_of_two();
            self.sprite_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sprite instances"),
                size: (self.sprite_capacity as u64) * 64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        // Sort back to front for the camera, then group by blend mode. The
        // three pipelines draw their own contiguous runs in one buffer.
        let eye = self.camera_position;
        let mut ordered: Vec<SpriteInstance> = sprites.iter().take(count).copied().collect();
        ordered.sort_by(|a, b| {
            let da = (a.position[0] - eye.x).powi(2)
                + (a.position[1] - eye.y).powi(2)
                + (a.position[2] - eye.z).powi(2);
            let db = (b.position[0] - eye.x).powi(2)
                + (b.position[1] - eye.y).powi(2)
                + (b.position[2] - eye.z).powi(2);
            db.total_cmp(&da)
        });
        let mut packed = Vec::with_capacity(count * 16);
        let mut ranges = [(0u32, 0u32); 3];
        let mut cursor = 0usize;
        for (mode, range) in ranges.iter_mut().enumerate() {
            let start = cursor;
            for sprite in ordered
                .iter()
                .filter(|sprite| (sprite.blend.round() as i32).clamp(0, 2) as usize == mode)
            {
                packed.extend_from_slice(&sprite.pack());
                cursor += 1;
            }
            *range = (start as u32, (cursor - start) as u32);
        }
        self.sprite_ranges = ranges;
        queue.write_buffer(&self.sprite_buffer, 0, bytemuck::cast_slice(&packed));
    }

    /// Drops every sprite; the next frame draws the volume alone.
    pub fn clear_sprites(&mut self) {
        self.sprite_count = 0;
        self.sprite_ranges = [(0, 0); 3];
    }

    /// Sets the graded look of the next frames. `LookSettings::legacy()` draws
    /// the old look, exactly as before.
    pub fn set_look(&mut self, look: LookSettings) {
        self.look = look;
    }

    /// The field of view of the eye across the frame, in degrees. A long lens
    /// gives a small angle, which flattens the view.
    pub fn set_fov_degrees(&mut self, degrees: f32) {
        self.fov_degrees = degrees.clamp(2.0, 150.0);
    }

    /// The field of view the next frame will use.
    pub fn fov_degrees(&self) -> f32 {
        self.fov_degrees
    }

    /// The look the next frame will draw.
    pub fn look(&self) -> LookSettings {
        self.look
    }

    /// Picks the render pass of the next frames. Beauty draws the old look.
    pub fn set_pass(&mut self, pass: Pass) {
        self.look.pass = pass.id();
    }

    /// The pass the next frame will draw.
    pub fn pass(&self) -> Pass {
        Pass::ALL
            .into_iter()
            .find(|pass| pass.id() == self.look.pass)
            .unwrap_or(Pass::Beauty)
    }

    /// Uploads the velocity and pressure fields the data passes read. Both
    /// slices must hold one value per grid cell, in x-major order.
    pub fn set_aux(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        grid: Grid,
        velocity: &[[f32; 3]],
        pressure: &[f32],
    ) -> Result<(), RenderError> {
        self.aux.upload(device, queue, grid, velocity, pressure)?;
        self.volume_bind_group_dirty = true;
        Ok(())
    }

    /// Uploads a fuel field for the Fuel tab and the Fuel pass. The grid size
    /// must match the volume set for this frame.
    pub fn set_fuel(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        grid: Grid,
        fuel: &[f32],
    ) -> Result<(), RenderError> {
        let cells = grid.cell_count();
        if fuel.len() != cells {
            return Err(RenderError::DimensionMismatch {
                expected: cells,
                found: fuel.len(),
            });
        }
        if grid.size != self.fuel_size {
            self.fuel = field_texture(device, "fuel", grid.size);
            self.fuel_size = grid.size;
        }
        upload_field(queue, &self.fuel, fuel, grid.size);
        self.aux.set_fuel(Some(&self.fuel));
        self.volume_bind_group_dirty = true;
        Ok(())
    }

    /// Points the beauty pass at a live fuel texture. The caller keeps the
    /// texture alive; the renderer holds a handle until it is cleared.
    pub fn set_fuel_gpu(&mut self, device: &wgpu::Device, texture: &wgpu::Texture) {
        self.aux.set_fuel(Some(texture));
        self.volume_bind_group_dirty = true;
        self.refresh_bind_group(device);
    }

    /// Drops the fuel texture; the Fuel tab and pass then read zero fuel.
    pub fn clear_fuel_gpu(&mut self, device: &wgpu::Device) {
        self.aux.set_fuel(None);
        self.volume_bind_group_dirty = true;
        self.refresh_bind_group(device);
    }

    /// Points the beauty pass at a live smoke age texture. The caller keeps
    /// the texture alive; the renderer holds a handle until it is cleared.
    pub fn set_age_gpu(&mut self, device: &wgpu::Device, texture: &wgpu::Texture) {
        self.aux.set_age(Some(texture));
        self.volume_bind_group_dirty = true;
        self.refresh_bind_group(device);
    }

    /// Drops the age texture; the ramp then reads zero for the age field.
    pub fn clear_age_gpu(&mut self, device: &wgpu::Device) {
        self.aux.set_age(None);
        self.volume_bind_group_dirty = true;
        self.refresh_bind_group(device);
    }

    /// Binds the second volume a Blend node brings in. The caller keeps the
    /// textures alive; the renderer holds handles until they are cleared.
    pub fn set_second_volume_gpu(
        &mut self,
        grid: Grid,
        density: &wgpu::Texture,
        temperature: &wgpu::Texture,
        age: &wgpu::Texture,
    ) {
        let view = |texture: &wgpu::Texture| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D3),
                ..Default::default()
            })
        };
        self.second_volume = Some((view(density), view(temperature), view(age)));
        self.grid = grid;
    }

    /// Drops the second volume and goes back to the plain smoke.
    pub fn clear_second_volume(&mut self) {
        self.second_volume = None;
        self.blended = None;
        self.volume_bind_group_dirty = true;
    }

    /// Sets what the Blend node asks for and runs the pass when it is on.
    pub fn set_blend(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        settings: BlendSettings,
    ) {
        self.blend_settings = settings;
        self.run_blend(device, queue);
        self.volume_bind_group_dirty = true;
        self.refresh_bind_group(device);
    }

    /// What the Blend node asks for.
    pub fn blend(&self) -> BlendSettings {
        self.blend_settings
    }

    /// Runs the blend of the two volumes into the blended textures, when it is
    /// on and both volumes are bound.
    fn run_blend(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.blended = None;
        if !self.blend_settings.on {
            return;
        }
        let (
            Some((a_density, a_temperature)),
            Some((b_density, b_temperature, b_age)),
            Some(a_age),
        ) = (
            &self.external_volume,
            &self.second_volume,
            self.aux.age_texture(),
        )
        else {
            return;
        };
        let size = self.grid.size;
        let target = blend::Blend::target(device, size);
        let view = |texture: &wgpu::Texture| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D3),
                ..Default::default()
            })
        };
        let a_views = (view(a_density), view(a_temperature), view(a_age));
        let out_views = (view(&target.0), view(&target.1), view(&target.2));
        self.blend_pass.run_views(
            device,
            queue,
            size,
            (&a_views.0, &a_views.1, &a_views.2),
            (b_density, b_temperature, b_age),
            (&out_views.0, &out_views.1, &out_views.2),
            self.blend_settings,
        );
        self.blended = Some(target);
    }

    /// Drops the auxiliary fields; the data passes then read zero.
    pub fn clear_aux(&mut self) {
        self.aux.clear();
        self.volume_bind_group_dirty = true;
    }

    /// Rebuilds the volume bind group from the fields it now points at.
    fn refresh_bind_group(&mut self, device: &wgpu::Device) {
        let overlays = (&self.blue_noise_view, &self.shadow_view);
        let aux = (&self.aux.velocity_view, &self.aux.pressure_view);
        // A blend that is on replaces the smoke with the blended volume, so
        // the beauty pass and the shadow pass read the same result.
        if let Some((density, temperature, age)) = self.blended.clone() {
            let field_view = |texture: &wgpu::Texture| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D3),
                    ..Default::default()
                })
            };
            let density_view = field_view(&density);
            let temperature_view = field_view(&temperature);
            let age_view = field_view(&age);
            self.volume_bind_group = make_volume_bind_group_views(
                device,
                &self.volume_layout,
                &self.uniform,
                &density_view,
                &temperature_view,
                &self.sampler,
                overlays,
                &self.look_buffer,
                aux,
                &age_view,
                &self.aux.fuel_view,
                &self.particle_view,
            );
            self.sprite_bind_group = make_sprite_bind_group_view(
                device,
                &self.sprite_layout,
                &self.sprite_params,
                &density_view,
                &self.sampler,
                &self.look_buffer,
            );
            self.volume_bind_group_dirty = false;
            return;
        }
        let (volume_group, sprite_density) = match &self.external_volume {
            Some((density, temperature)) => {
                let density_view = density.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D3),
                    ..Default::default()
                });
                let temperature_view = temperature.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D3),
                    ..Default::default()
                });
                (
                    make_volume_bind_group_views(
                        device,
                        &self.volume_layout,
                        &self.uniform,
                        &density_view,
                        &temperature_view,
                        &self.sampler,
                        overlays,
                        &self.look_buffer,
                        aux,
                        &self.aux.age_view,
                        &self.aux.fuel_view,
                        &self.particle_view,
                    ),
                    density_view,
                )
            }
            None => {
                let density_view = self.density.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D3),
                    ..Default::default()
                });
                (
                    make_volume_bind_group_views(
                        device,
                        &self.volume_layout,
                        &self.uniform,
                        &density_view,
                        &self.temperature.create_view(&wgpu::TextureViewDescriptor {
                            dimension: Some(wgpu::TextureViewDimension::D3),
                            ..Default::default()
                        }),
                        &self.sampler,
                        overlays,
                        &self.look_buffer,
                        aux,
                        &self.aux.age_view,
                        &self.aux.fuel_view,
                        &self.particle_view,
                    ),
                    density_view,
                )
            }
        };
        self.volume_bind_group = volume_group;
        self.sprite_bind_group = make_sprite_bind_group_view(
            device,
            &self.sprite_layout,
            &self.sprite_params,
            &sprite_density,
            &self.sampler,
            &self.look_buffer,
        );
        self.volume_bind_group_dirty = false;
    }

    /// Turns the camera around the volume. The app passes the user's view;
    /// zero yaw and pitch is the default framing.
    pub fn set_orbit(&mut self, yaw: f32, pitch: f32) {
        self.orbit_yaw = yaw;
        self.orbit_pitch = pitch.clamp(-1.2, 1.2);
    }

    /// Rolls the camera about its forward axis, in radians.
    pub fn set_orbit_roll(&mut self, roll: f32) {
        self.orbit_roll = if roll.is_finite() {
            roll.rem_euclid(std::f32::consts::TAU)
        } else {
            0.0
        };
    }

    /// Moves the point the camera looks at, in grid units. The app uses this
    /// for panning; the eye follows the target on the next render.
    pub fn set_camera_target(&mut self, target: [f32; 3]) {
        self.camera_target = Vec3::from_array(target);
    }

    /// The point the camera looks at, in grid units.
    pub fn camera_target(&self) -> [f32; 3] {
        self.camera_target.to_array()
    }

    /// Uploads one volume snapshot. The textures are reused when the grid is
    /// unchanged, so a live view can call this every frame.
    pub fn set_volume(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        grid: Grid,
        volume: &Volume,
    ) -> Result<(), RenderError> {
        let cells = grid.cell_count();
        for found in [
            volume.density.len(),
            volume.temperature.len(),
            volume.velocity.len(),
        ] {
            if found != cells {
                return Err(RenderError::DimensionMismatch {
                    expected: cells,
                    found,
                });
            }
        }
        // Switching back from a live GPU volume must rebuild the internal
        // textures: the GPU path binds the solver textures without replacing
        // them, so a same-size grid would otherwise keep the 1x1 initial pair.
        let was_external = self.external_volume.is_some();
        self.external_volume = None;
        self.volume_bind_group_dirty = true;
        if grid.size != self.grid.size || was_external {
            self.density = field_texture(device, "density", grid.size);
            self.temperature = field_texture(device, "temperature", grid.size);
            self.volume_bind_group = make_volume_bind_group(
                device,
                &self.volume_layout,
                &self.uniform,
                &self.density,
                &self.temperature,
                &self.sampler,
                (&self.blue_noise_view, &self.shadow_view),
                &self.look_buffer,
                (&self.aux.velocity_view, &self.aux.pressure_view),
                &self.aux.age_view,
                &self.aux.fuel_view,
                &self.particle_view,
            );
        }
        upload_field(queue, &self.density, &volume.density, grid.size);
        upload_field(queue, &self.temperature, &volume.temperature, grid.size);
        self.grid = grid;
        self.frame_camera(grid);
        Ok(())
    }

    /// Binds live 3D fields that already live on the device. The renderer
    /// uploads nothing; the caller keeps the textures alive.
    pub fn set_volume_gpu(
        &mut self,
        device: &wgpu::Device,
        grid: Grid,
        density: &wgpu::Texture,
        temperature: &wgpu::Texture,
    ) -> Result<(), RenderError> {
        let density_view = density.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        let temperature_view = temperature.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        self.volume_bind_group = make_volume_bind_group_views(
            device,
            &self.volume_layout,
            &self.uniform,
            &density_view,
            &temperature_view,
            &self.sampler,
            (&self.blue_noise_view, &self.shadow_view),
            &self.look_buffer,
            (&self.aux.velocity_view, &self.aux.pressure_view),
            &self.aux.age_view,
            &self.aux.fuel_view,
            &self.particle_view,
        );
        self.external_volume = Some((density.clone(), temperature.clone()));
        self.volume_bind_group_dirty = true;
        self.grid = grid;
        self.frame_camera(grid);
        Ok(())
    }

    fn frame_camera(&mut self, grid: Grid) {
        let cell = grid.cell_size;
        let [nx, ny, nz] = grid.size;
        let bounds_min = Vec3::splat(-0.5 * cell);
        let bounds_max = Vec3::new(
            (nx as f32 - 0.5) * cell,
            (ny as f32 - 0.5) * cell,
            (nz as f32 - 0.5) * cell,
        );
        let extent = (bounds_max - bounds_min).max_element();
        let center = (bounds_min + bounds_max) * 0.5;
        self.camera_target = center;
        self.camera_position = center + Vec3::new(0.85, 0.55, 1.05) * extent;
        self.camera_position.y = self.camera_position.y.max(bounds_min.y + 0.2 * extent);
    }

    /// Renders one frame into `target`. `viewport` is in physical pixels; when
    /// it is `None` the whole target is used. `reset` clears the history, and
    /// `paused` raises the step counts and keeps accumulating. Returns the
    /// number of accumulated samples.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        viewport: Option<[f32; 4]>,
        size: [u32; 2],
        aspect: f32,
        frame: u32,
        settings: &RenderSettings,
        reset: bool,
        paused: bool,
    ) -> u32 {
        self.pass_ms.reset();
        if size[0] == 0 || size[1] == 0 {
            return self.samples;
        }
        if viewport.is_some_and(|viewport| viewport[2] < 1.0 || viewport[3] < 1.0) {
            return self.samples;
        }
        if self.volume_bind_group_dirty {
            self.refresh_bind_group(device);
        }
        // A degraded viewport renders the HDR chain at a smaller size and lets
        // the tonemap blit upscale it to the full target. Scale 1.0 keeps the
        // exact full-resolution path.
        let hdr_size = scaled_size(size, self.render_scale);
        let scale_x = hdr_size[0] as f32 / size[0] as f32;
        let scale_y = hdr_size[1] as f32 / size[1] as f32;
        let viewport = viewport.map(|v| {
            [
                v[0] * scale_x,
                v[1] * scale_y,
                v[2] * scale_x,
                v[3] * scale_y,
            ]
        });
        self.ensure_hdr(device, queue, hdr_size);
        if reset {
            self.samples = 0;
        }
        let seed = self.samples;
        self.write_uniform(queue, aspect, frame, settings, paused, seed, hdr_size);
        let sample = self.samples.min(SAMPLE_BUDGET - 1) as f32;
        let params = [sample, 0.0, 0.0, 0.0];
        queue.write_buffer(&self.accumulate_params, 0, bytemuck::bytes_of(&params));
        let look = &self.look;
        let data_pass = look.pass != 0;
        let bloom_strength = if data_pass {
            0.0
        } else if look.enabled {
            look.bloom
        } else {
            settings.bloom
        };
        let tonemap = [
            settings.exposure,
            settings.white_point.max(0.1),
            bloom_strength.max(0.0),
            if look.enabled {
                look.tonemap as f32
            } else {
                0.0
            },
            look.gamma.max(0.1),
            look.dof_focus.max(0.0),
            if look.enabled && !data_pass {
                look.dof_strength.max(0.0)
            } else {
                0.0
            },
            look.quality as f32,
            look.pass as f32,
            look.contrast.max(0.0),
            f32::from(u8::from(look.curve_on > 0)),
            f32::from(u8::from(self.samples > 0)),
            look.curve[0][0],
            look.curve[0][1],
            look.curve[1][0],
            look.curve[1][1],
            look.curve[2][0],
            look.curve[2][1],
            look.curve[3][0],
            look.curve[3][1],
            if look.enabled { look.vibrance } else { 0.0 },
            if look.enabled { look.brightness } else { 1.0 },
            if look.enabled { look.saturation } else { 1.0 },
            if look.enabled {
                look.swizzle as f32
            } else {
                0.0
            },
            look.vignette_width,
            look.vignette_offset,
            look.vignette_roundness,
            if look.enabled {
                look.vignette_intensity
            } else {
                0.0
            },
            look.dithering,
            look.style as f32,
            look.pixel_size,
            look.quantize_levels,
            look.alpha_blend as f32,
            look.emissive_alpha as f32,
            f32::from(u8::from(look.invert_alpha > 0)),
            0.0,
            hdr_size[0] as f32,
            hdr_size[1] as f32,
            0.0,
            0.0,
        ];
        queue.write_buffer(&self.tonemap_params, 0, bytemuck::bytes_of(&tonemap));
        let threshold = if look.enabled {
            look.bloom_threshold
        } else {
            settings.bloom_threshold
        };
        let bloom = [threshold.max(0.0), 0.0, 0.0, 0.0];
        queue.write_buffer(&self.bloom_params, 0, bytemuck::bytes_of(&bloom));

        let Some(hdr) = self.hdr.as_ref() else {
            return self.samples;
        };
        let started = openember_core::now();

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("particle depth"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.particle_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 10000.0,
                            g: 10000.0,
                            b: 10000.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(viewport) = viewport {
                pass.set_viewport(viewport[0], viewport[1], viewport[2], viewport[3], 0.0, 1.0);
            }
            if self.sprite_count > 0 {
                pass.set_pipeline(&self.particle_pipeline);
                pass.set_bind_group(0, &self.sprite_bind_group, &[]);
                pass.set_vertex_buffer(0, self.sprite_quad.slice(..));
                pass.set_vertex_buffer(1, self.sprite_buffer.slice(..));
                pass.draw(0..4, 0..self.sprite_count);
            }
        }
        self.pass_ms.add(
            openember_core::ProfilePass::Particles,
            openember_core::elapsed_ms(started),
        );

        // The light pass reads this frame's particle depth, so a shadow-casting
        // puff darkens the ground and the smoke behind it.
        let started = openember_core::now();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ground shadow"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.shadow_raw_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &hdr.shadow_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        for (label, target, bind_group) in [
            (
                "shadow blur x",
                &hdr.shadow_temp_view,
                &hdr.blur_h_bind_group,
            ),
            (
                "shadow blur y",
                &hdr.shadow_final_view,
                &hdr.blur_v_bind_group,
            ),
        ] {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.blur_pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.pass_ms.add(
            openember_core::ProfilePass::SelfShadow,
            openember_core::elapsed_ms(started),
        );

        let started = openember_core::now();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("volume raymarch"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.current_view,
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
            if let Some(viewport) = viewport {
                pass.set_viewport(viewport[0], viewport[1], viewport[2], viewport[3], 0.0, 1.0);
            }
            pass.set_pipeline(&self.volume_pipeline);
            pass.set_bind_group(0, &self.volume_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.pass_ms.add(
            openember_core::ProfilePass::VolumeRaymarch,
            openember_core::elapsed_ms(started),
        );

        // The particle sprites, added over the volume so smoke in front of a
        // sprite dims it and bloom catches the bright ones.
        let started = openember_core::now();
        if self.sprite_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("particle sprites"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.current_view,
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
            if let Some(viewport) = viewport {
                pass.set_viewport(viewport[0], viewport[1], viewport[2], viewport[3], 0.0, 1.0);
            }
            if self.sprite_count > 0 {
                pass.set_bind_group(0, &self.sprite_bind_group, &[]);
                pass.set_vertex_buffer(0, self.sprite_quad.slice(..));
                pass.set_vertex_buffer(1, self.sprite_buffer.slice(..));
                for (mode, (start, length)) in self.sprite_ranges.iter().enumerate() {
                    if *length == 0 {
                        continue;
                    }
                    pass.set_pipeline(&self.sprite_pipelines[mode]);
                    pass.draw(0..4, *start..start + *length);
                }
            }
        }
        self.pass_ms.add(
            openember_core::ProfilePass::Particles,
            openember_core::elapsed_ms(started),
        );

        let started = openember_core::now();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("accumulate"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.accum_view,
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
            pass.set_pipeline(&self.accumulate_pipeline);
            pass.set_bind_group(0, &hdr.accumulate_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bloom extract half"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.half_a_view,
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
            pass.set_pipeline(&self.bloom_extract_pipeline);
            pass.set_bind_group(0, &hdr.extract_half_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bloom extract quarter"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &hdr.quarter_a_view,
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
            pass.set_pipeline(&self.bloom_extract_pipeline);
            pass.set_bind_group(0, &hdr.extract_quarter_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        for (label, target, bind_group) in [
            (
                "bloom half x",
                &hdr.half_b_view,
                &hdr.bloom_half_h_bind_group,
            ),
            (
                "bloom half y",
                &hdr.half_a_view,
                &hdr.bloom_half_v_bind_group,
            ),
            (
                "bloom quarter x",
                &hdr.quarter_b_view,
                &hdr.bloom_quarter_h_bind_group,
            ),
            (
                "bloom quarter y",
                &hdr.quarter_a_view,
                &hdr.bloom_quarter_v_bind_group,
            ),
        ] {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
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
            pass.set_pipeline(&self.bloom_blur_pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("volume tonemap"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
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
            pass.set_pipeline(&self.tonemap_pipeline);
            pass.set_bind_group(0, &hdr.tonemap_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &hdr._accum,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &hdr._history,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: hdr_size[0],
                height: hdr_size[1],
                depth_or_array_layers: 1,
            },
        );

        self.pass_ms.add(
            openember_core::ProfilePass::VolumeRaymarch,
            openember_core::elapsed_ms(started),
        );
        self.samples = (self.samples + 1).min(SAMPLE_BUDGET);
        self.samples
    }

    /// Samples in the current history.
    pub fn samples(&self) -> u32 {
        self.samples
    }

    /// CPU submit times of the last render, indexed by
    /// `openember_core::ProfilePass::index`: self-shadow, particles and the
    /// volume raymarch chain. These are command-encoding times, not GPU
    /// kernel durations.
    pub fn profile_times(&self) -> [f32; openember_core::ProfilePass::COUNT] {
        self.pass_ms.ms
    }

    /// The linear radiance of the last `render`, as RGBA `f32` rows from the
    /// top.
    ///
    /// This reads the half-float target the raymarch writes, before exposure,
    /// the tone curve and the dither. Nothing is clamped, so a flame keeps the
    /// values it reached.
    pub fn read_hdr(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<f32>, RenderError> {
        let (texture, size) = match self.hdr.as_ref() {
            Some(target) => (&target._current, target.size),
            None => return Err(RenderError::Readback("no frame yet".to_string())),
        };
        hdr::read_rgba16f(device, queue, texture, size[0], size[1])
    }

    fn ensure_hdr(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) {
        if self.hdr.as_ref().is_some_and(|target| target.size == size) {
            return;
        }
        let current = hdr_texture(device, size, "volume current");
        let accum = hdr_texture(device, size, "volume accum");
        let history = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volume history"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: HDR_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let current_view = current.create_view(&wgpu::TextureViewDescriptor::default());
        let accum_view = accum.create_view(&wgpu::TextureViewDescriptor::default());
        let history_view = history.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_raw = r16_texture(device, size, "shadow raw");
        let shadow_temp = r16_texture(device, size, "shadow temp");
        let shadow_final = r16_texture(device, size, "shadow final");
        let shadow_raw_view = shadow_raw.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_temp_view = shadow_temp.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_final_view = shadow_final.create_view(&wgpu::TextureViewDescriptor::default());
        let half_size = [size[0].div_ceil(2).max(1), size[1].div_ceil(2).max(1)];
        let quarter_size = [size[0].div_ceil(4).max(1), size[1].div_ceil(4).max(1)];
        let half_a = hdr_texture(device, half_size, "bloom half a");
        let half_b = hdr_texture(device, half_size, "bloom half b");
        let quarter_a = hdr_texture(device, quarter_size, "bloom quarter a");
        let quarter_b = hdr_texture(device, quarter_size, "bloom quarter b");
        let half_a_view = half_a.create_view(&wgpu::TextureViewDescriptor::default());
        let half_b_view = half_b.create_view(&wgpu::TextureViewDescriptor::default());
        let quarter_a_view = quarter_a.create_view(&wgpu::TextureViewDescriptor::default());
        let quarter_b_view = quarter_b.create_view(&wgpu::TextureViewDescriptor::default());

        let tonemap_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HDR bind group"),
            layout: &self.tonemap_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&accum_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&half_a_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&quarter_a_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: self.tonemap_params.as_entire_binding(),
                },
            ],
        });
        let extract_half_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_params,
            &accum_view,
            &self.sampler,
        );
        let extract_quarter_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_params,
            &accum_view,
            &self.sampler,
        );
        let bloom_half_h_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_axis[0],
            &half_a_view,
            &self.sampler,
        );
        let bloom_half_v_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_axis[1],
            &half_b_view,
            &self.sampler,
        );
        let bloom_quarter_h_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_axis[2],
            &quarter_a_view,
            &self.sampler,
        );
        let bloom_quarter_v_bind_group = bloom_bind_group(
            device,
            &self.blur_layout,
            &self.bloom_axis[3],
            &quarter_b_view,
            &self.sampler,
        );
        let accumulate_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("accumulate bind group"),
            layout: &self.accumulate_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&history_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&current_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.accumulate_params.as_entire_binding(),
                },
            ],
        });
        let density_view = self.density.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        let blur_h_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow blur x"),
            layout: &self.blur_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.blur_x.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_raw_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let blur_v_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow blur y"),
            layout: &self.blur_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.blur_y.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_temp_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });

        let axis_x = [1.0 / size[0] as f32, 0.0, 0.0, 0.0];
        let axis_y = [0.0, 1.0 / size[1] as f32, 0.0, 0.0];
        queue.write_buffer(&self.blur_x, 0, bytemuck::bytes_of(&axis_x));
        queue.write_buffer(&self.blur_y, 0, bytemuck::bytes_of(&axis_y));
        // The bloom radius row widens or tightens the blur step. One unit is
        // the shipped LOOK SPEC reach: about 12 to 24 full pixels at 1080p
        // across the half and quarter blur levels.
        let reach = self.look.bloom_radius.clamp(0.05, 4.0) * 1.5;
        let bloom_axes = [
            [reach / half_size[0] as f32, 0.0, 0.0, 0.0],
            [0.0, reach / half_size[1] as f32, 0.0, 0.0],
            [reach / quarter_size[0] as f32, 0.0, 0.0, 0.0],
            [0.0, reach / quarter_size[1] as f32, 0.0, 0.0],
        ];
        for (buffer, axis) in self.bloom_axis.iter().zip(bloom_axes) {
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(&axis));
        }

        self.shadow_view = shadow_final_view.clone();
        let particle_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("particle depth"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        self.particle_view = particle_texture.create_view(&wgpu::TextureViewDescriptor::default());
        self._particle_texture = particle_texture;
        // The shadow pass must sample the particle depth texture made just
        // above, not the dummy view from start-up.
        let shadow_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow bind group"),
            layout: &self.shadow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&density_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.look_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&self.particle_view),
                },
            ],
        });
        // A blend that is on replaces the smoke for this frame, and for the
        // shadow pass too, so both read the blended volume.
        if let Some((density, temperature, age)) = self.blended.clone() {
            let view = |texture: &wgpu::Texture| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D3),
                    ..Default::default()
                })
            };
            let (density_view, temperature_view, age_view) =
                (view(&density), view(&temperature), view(&age));
            self.volume_bind_group = make_volume_bind_group_views(
                device,
                &self.volume_layout,
                &self.uniform,
                &density_view,
                &temperature_view,
                &self.sampler,
                (&self.blue_noise_view, &self.shadow_view),
                &self.look_buffer,
                (&self.aux.velocity_view, &self.aux.pressure_view),
                &age_view,
                &self.aux.fuel_view,
                &self.particle_view,
            );
        } else {
            let (density, temperature) = match &self.external_volume {
                Some((density, temperature)) => (density, temperature),
                None => (&self.density, &self.temperature),
            };
            self.volume_bind_group = make_volume_bind_group(
                device,
                &self.volume_layout,
                &self.uniform,
                density,
                temperature,
                &self.sampler,
                (&self.blue_noise_view, &self.shadow_view),
                &self.look_buffer,
                (&self.aux.velocity_view, &self.aux.pressure_view),
                &self.aux.age_view,
                &self.aux.fuel_view,
                &self.particle_view,
            );
        }
        self.samples = 0;
        self.hdr = Some(HdrTarget {
            _current: current,
            current_view,
            _accum: accum,
            accum_view,
            _history: history,
            _history_view: history_view,
            _shadow_raw: shadow_raw,
            shadow_raw_view,
            _shadow_temp: shadow_temp,
            shadow_temp_view,
            _shadow_final: shadow_final,
            shadow_final_view,
            _half_a: half_a,
            half_a_view,
            _half_b: half_b,
            half_b_view,
            _quarter_a: quarter_a,
            quarter_a_view,
            _quarter_b: quarter_b,
            quarter_b_view,
            tonemap_bind_group,
            extract_half_bind_group,
            extract_quarter_bind_group,
            bloom_half_h_bind_group,
            bloom_half_v_bind_group,
            bloom_quarter_h_bind_group,
            bloom_quarter_v_bind_group,
            accumulate_bind_group,
            shadow_bind_group,
            blur_h_bind_group,
            blur_v_bind_group,
            size,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn write_uniform(
        &self,
        queue: &wgpu::Queue,
        aspect: f32,
        frame: u32,
        settings: &RenderSettings,
        paused: bool,
        seed: u32,
        size: [u32; 2],
    ) {
        let aspect = if aspect > 0.0 { aspect } else { 1.0 };
        let offset = (self.camera_position - self.camera_target) * settings.zoom.clamp(0.1, 10.0);
        let rotation =
            Mat4::from_rotation_y(self.orbit_yaw) * Mat4::from_rotation_x(self.orbit_pitch);
        let mut eye = self.camera_target + rotation.transform_vector3(offset);
        let mut target = self.camera_target;
        // A Camera: Look At aims the camera at the focus point.
        let [nx, ny, nz] = self.grid.size;
        let cell = self.grid.cell_size;
        if self.look.camera_look_on > 0 {
            let center = Vec3::new(
                (nx as f32 - 1.0) * 0.5 * cell,
                (ny as f32 - 1.0) * 0.5 * cell,
                (nz as f32 - 1.0) * 0.5 * cell,
            );
            let metres = Vec3::from_array(self.look.camera_look_at);
            let look_at = center + metres;
            if self.look.camera_look_space == 1 {
                let yaw = self.look.camera_look_yaw.to_radians();
                let pitch = self.look.camera_look_pitch.clamp(-89.0, 89.0).to_radians();
                let radius = self.look.camera_look_radius.max(0.05);
                let horizontal = pitch.cos() * radius;
                eye = look_at
                    + Vec3::new(
                        yaw.sin() * horizontal,
                        pitch.sin() * radius,
                        yaw.cos() * horizontal,
                    );
            } else if self.look.camera_look_position[0] != 0.0
                || self.look.camera_look_position[1] != 0.0
                || self.look.camera_look_position[2] != 0.0
            {
                eye = center + Vec3::from_array(self.look.camera_look_position);
            }
            if (look_at - eye).length_squared() > 1.0e-6 {
                target = look_at;
            }
        }
        let view = Mat4::from_rotation_z(self.orbit_roll) * Mat4::look_at_rh(eye, target, Vec3::Y);
        let fov = if self.look.camera_look_on > 0 && self.look.camera_look_fov > 0.0 {
            self.look.camera_look_fov
        } else {
            self.fov_degrees
        };
        let projection = Mat4::perspective_rh(
            fov.clamp(2.0, 150.0).to_radians(),
            aspect,
            NEAR_PLANE,
            FAR_PLANE,
        );
        let bounds_min = Vec3::splat(-0.5 * cell);
        let bounds_max = Vec3::new(
            (nx as f32 - 0.5) * cell,
            (ny as f32 - 0.5) * cell,
            (nz as f32 - 0.5) * cell,
        );
        let key = Vec3::new(
            self.look.key_direction[0],
            self.look.key_direction[1],
            self.look.key_direction[2],
        );
        let light = if key.length_squared() > 1.0e-6 {
            key.normalize()
        } else {
            Vec3::new(-0.45, 1.0, 0.35).normalize()
        };
        // The horizon sits at the height of the eye, so its row comes from a
        // level ray cast from the eye toward the target.
        let flat = Vec3::new(target.x - eye.x, 0.0, target.z - eye.z);
        let horizon_row = if flat.length_squared() > 1.0e-6 {
            let point = eye + flat.normalize() * 1000.0;
            let clip = projection * view * point.extend(1.0);
            if clip.w.abs() > 1.0e-6 {
                0.5 - 0.5 * (clip.y / clip.w)
            } else {
                0.5
            }
        } else {
            0.5
        };
        let horizon_row = if horizon_row.is_finite() {
            horizon_row
        } else {
            0.5
        };
        let uniform = CameraUniform {
            inverse_view_projection: (projection * view).inverse().to_cols_array_2d(),
            camera_position: [eye.x, eye.y, eye.z, 1.0],
            grid_size: [nx as f32, ny as f32, nz as f32, cell],
            bounds_min: [bounds_min.x, bounds_min.y, bounds_min.z, 0.0],
            bounds_max: [bounds_max.x, bounds_max.y, bounds_max.z, 0.0],
            light_direction: [light.x, light.y, light.z, 0.0],
            settings: [
                // The new look applies exposure in the tone pass instead.
                if self.look.enabled {
                    1.0
                } else {
                    settings.exposure
                },
                settings.smoke_sigma,
                settings.emission,
                settings.fire_threshold,
            ],
            misc: [
                frame as f32,
                self.look.ambient.max(0.0),
                self.look.key_intensity.max(0.0),
                seed as f32,
            ],
            quality: look::primary_steps(&self.look, settings.detail, paused),
            look: [
                settings.white_point.max(0.1),
                settings.bloom.max(0.0),
                settings.bloom_threshold.max(0.0),
                settings.solid as f32,
            ],
            sky: [
                horizon_row.clamp(-2.0, 3.0),
                size[1].max(1) as f32,
                // The Scene view: the density scale, then the unlit switch.
                self.view[0],
                self.view[1],
            ],
            jitter: [
                seed as f32,
                size[0].max(1) as f32,
                size[1].max(1) as f32,
                self.time,
            ],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniform));
        let sprites = SpriteUniform {
            view_projection: (projection * view).to_cols_array_2d(),
            eye: [eye.x, eye.y, eye.z, cell],
            // The volume's ramp scale, then the key light direction for lit sprites.
            ramp: [
                self.look.ramp_scale.max(1.0e-4),
                self.look.key_direction[0],
                self.look.key_direction[1],
                self.look.key_direction[2],
            ],
            shape: [
                0.0,
                0.0,
                nx.max(ny).max(nz) as f32,
                self.look.ramp_source as f32,
            ],
            bounds_min: [bounds_min.x, bounds_min.y, bounds_min.z, 0.0],
            bounds_max: [bounds_max.x, bounds_max.y, bounds_max.z, 0.0],
        };
        queue.write_buffer(&self.sprite_params, 0, bytemuck::bytes_of(&sprites));
        queue.write_buffer(
            &self.look_buffer,
            0,
            bytemuck::bytes_of(&self.look.pack_v052()),
        );
    }
}

/// Renders one still from a host volume. Same renderer path as the live app.
#[allow(clippy::too_many_arguments)]
pub fn render_screenshot(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    grid: Grid,
    volume: &Volume,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
    path: &Path,
) -> Result<(), RenderError> {
    render_screenshot_with(
        device,
        queue,
        width,
        height,
        settings,
        samples,
        path,
        |renderer| renderer.set_volume(device, queue, grid, volume),
    )
}

/// Renders one still from device-side fields, through the same
/// `set_volume_gpu` and `render` calls as the app's live view.
#[allow(clippy::too_many_arguments)]
pub fn render_screenshot_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    grid: Grid,
    density: &wgpu::Texture,
    temperature: &wgpu::Texture,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
    path: &Path,
) -> Result<(), RenderError> {
    render_screenshot_with(
        device,
        queue,
        width,
        height,
        settings,
        samples,
        path,
        |renderer| renderer.set_volume_gpu(device, grid, density, temperature),
    )
}

#[allow(clippy::too_many_arguments)]
fn render_screenshot_with<F>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
    path: &Path,
    setup: F,
) -> Result<(), RenderError>
where
    F: FnOnce(&mut VolumeRenderer) -> Result<(), RenderError>,
{
    let mut renderer = VolumeRenderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb)?;
    setup(&mut renderer)?;

    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screenshot target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

    let bytes_per_row = (width * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("screenshot readback"),
        size: bytes_per_row as u64 * height as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    for index in 0..samples.max(1) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("screenshot sample"),
        });
        renderer.render(
            device,
            queue,
            &mut encoder,
            &target_view,
            None,
            [width, height],
            width as f32 / height as f32,
            1,
            settings,
            index == 0,
            true,
        );
        queue.submit(Some(encoder.finish()));
    }
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("screenshot copy"),
    });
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
    let index = queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    let (sender, receiver) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .map_err(|error| RenderError::Readback(error.to_string()))?;
    receiver
        .recv()
        .map_err(|error| RenderError::Readback(error.to_string()))?
        .map_err(|error| RenderError::Readback(format!("{error:?}")))?;

    let view = slice
        .get_mapped_range()
        .map_err(|error| RenderError::Readback(error.to_string()))?;
    let mut rgb = Vec::with_capacity((width * height) as usize * 3);
    for row in view.chunks_exact(bytes_per_row as usize) {
        for pixel in row[..(width * 4) as usize].as_chunks::<4>().0 {
            rgb.extend_from_slice(&pixel[..3]);
        }
    }
    drop(view);
    readback.unmap();

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| RenderError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let file = std::fs::File::create(path).map_err(|source| RenderError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let writer = std::io::BufWriter::new(file);
    let mut png = png::Encoder::new(writer, width, height);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.set_compression(png::Compression::High);
    let mut writer = png.write_header()?;
    writer.write_image_data(&rgb)?;
    Ok(())
}

fn make_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::RenderPipeline {
    make_pipeline_with(device, shader, layout, format, "fs_main", label)
}

fn make_pipeline_with(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    fragment_entry: &str,
    label: &str,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment_entry),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn bloom_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    params: &wgpu::Buffer,
    texture: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bloom bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(texture),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

// A 3D field read with `textureLoad`, so it does not need filtering.
fn aux_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D3,
            multisampled: false,
        },
        count: None,
    }
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture_entry(
    binding: u32,
    dimension: wgpu::TextureViewDimension,
    filterable: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable },
            view_dimension: dimension,
            multisampled: false,
        },
        count: None,
    }
}

/// The size of the HDR viewport targets at `scale`, never below one pixel.
/// A scale of one returns `size` unchanged.
fn scaled_size(size: [u32; 2], scale: f32) -> [u32; 2] {
    if size[0] == 0 || size[1] == 0 {
        return size;
    }
    let scale = if scale.is_finite() {
        scale.clamp(0.125, 1.0)
    } else {
        1.0
    };
    if scale >= 1.0 {
        return size;
    }
    [
        ((size[0] as f32 * scale).round() as u32).max(1),
        ((size[1] as f32 * scale).round() as u32).max(1),
    ]
}

fn hdr_texture(device: &wgpu::Device, size: [u32; 2], label: &str) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: HDR_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn r16_texture(device: &wgpu::Device, size: [u32; 2], label: &str) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn field_texture(device: &wgpu::Device, label: &str, size: [u32; 3]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn upload_field(queue: &wgpu::Queue, texture: &wgpu::Texture, data: &[f32], size: [u32; 3]) {
    let [nx, ny, nz] = size;
    let row_bytes = nx as usize * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let mut bytes = vec![0u8; padded * ny as usize * nz as usize];
    for z in 0..nz as usize {
        for y in 0..ny as usize {
            let source = (z * ny as usize + y) * nx as usize;
            let target = (z * ny as usize + y) * padded;
            for x in 0..nx as usize {
                bytes[target + x * 4..target + x * 4 + 4]
                    .copy_from_slice(&data[source + x].to_le_bytes());
            }
        }
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(padded as u32),
            rows_per_image: Some(ny),
        },
        wgpu::Extent3d {
            width: nx,
            height: ny,
            depth_or_array_layers: nz,
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn make_volume_bind_group_views(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    density: &wgpu::TextureView,
    temperature: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    overlays: (&wgpu::TextureView, &wgpu::TextureView),
    look: &wgpu::Buffer,
    aux: (&wgpu::TextureView, &wgpu::TextureView),
    age: &wgpu::TextureView,
    fuel: &wgpu::TextureView,
    particle: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("GPU volume bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(density),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(temperature),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(overlays.0),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(overlays.1),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: look.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::TextureView(aux.0),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: wgpu::BindingResource::TextureView(aux.1),
            },
            wgpu::BindGroupEntry {
                binding: 9,
                resource: wgpu::BindingResource::TextureView(age),
            },
            wgpu::BindGroupEntry {
                binding: 10,
                resource: wgpu::BindingResource::TextureView(fuel),
            },
            wgpu::BindGroupEntry {
                binding: 11,
                resource: wgpu::BindingResource::TextureView(particle),
            },
        ],
    })
}

#[allow(clippy::too_many_arguments)]
fn make_volume_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    density: &wgpu::Texture,
    temperature: &wgpu::Texture,
    sampler: &wgpu::Sampler,
    // (blue noise, blurred ground shadow)
    overlays: (&wgpu::TextureView, &wgpu::TextureView),
    look: &wgpu::Buffer,
    aux: (&wgpu::TextureView, &wgpu::TextureView),
    age: &wgpu::TextureView,
    fuel: &wgpu::TextureView,
    particle: &wgpu::TextureView,
) -> wgpu::BindGroup {
    let density_view = density.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D3),
        ..Default::default()
    });
    let temperature_view = temperature.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D3),
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("volume bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&density_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&temperature_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(overlays.0),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(overlays.1),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: look.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::TextureView(aux.0),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: wgpu::BindingResource::TextureView(aux.1),
            },
            wgpu::BindGroupEntry {
                binding: 9,
                resource: wgpu::BindingResource::TextureView(age),
            },
            wgpu::BindGroupEntry {
                binding: 10,
                resource: wgpu::BindingResource::TextureView(fuel),
            },
            wgpu::BindGroupEntry {
                binding: 11,
                resource: wgpu::BindingResource::TextureView(particle),
            },
        ],
    })
}

/// The layout of one sprite instance: position and radius, then life and
/// brightness.
fn sprite_vertex_layout() -> [Option<wgpu::VertexBufferLayout<'static>>; 2] {
    const QUAD: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];
    const INSTANCE: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4
    ];
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: 8,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &QUAD,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: 64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &INSTANCE,
        }),
    ]
}

/// The sprite pipeline: additive blending over the volume, no depth buffer, and
/// a triangle strip quad.
fn make_sprite_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    mode: usize,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("sprite pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let additive = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let translucent = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let translucent_additive = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let blend = match mode {
        0 => translucent,
        2 => translucent_additive,
        _ => additive,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sprite pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &sprite_vertex_layout(),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: HDR_FORMAT,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// The particle depth pipeline: minimum depth and maximum coverage over the
/// particle quads, written to the Rgba16Float mask the volume march reads.
fn make_particle_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("particle depth pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let mask = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Min,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        },
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("particle depth pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &sprite_vertex_layout(),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba16Float,
                blend: Some(mask),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// The sprite bind group: the frame camera, the density for the occlusion
/// march, the sampler and the look block for the ramp colour.
fn make_sprite_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    params: &wgpu::Buffer,
    density: &wgpu::Texture,
    sampler: &wgpu::Sampler,
    look: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let view = density.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D3),
        ..Default::default()
    });
    make_sprite_bind_group_view(device, layout, params, &view, sampler, look)
}

/// The sprite bind group from a density view the caller already holds.
fn make_sprite_bind_group_view(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    params: &wgpu::Buffer,
    density: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    look: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let params_entry = wgpu::BindGroupEntry {
        binding: 0,
        resource: params.as_entire_binding(),
    };
    let density_entry = wgpu::BindGroupEntry {
        binding: 1,
        resource: wgpu::BindingResource::TextureView(density),
    };
    let sampler_entry = wgpu::BindGroupEntry {
        binding: 2,
        resource: wgpu::BindingResource::Sampler(sampler),
    };
    let look_entry = wgpu::BindGroupEntry {
        binding: 6,
        resource: look.as_entire_binding(),
    };
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sprite bind group"),
        layout,
        entries: &[params_entry, density_entry, sampler_entry, look_entry],
    })
}

#[cfg(test)]
mod scale_tests {
    use super::scaled_size;

    #[test]
    fn a_full_scale_keeps_the_exact_size() {
        assert_eq!(scaled_size([1600, 1200], 1.0), [1600, 1200]);
        assert_eq!(scaled_size([1600, 1200], 2.0), [1600, 1200]);
    }

    #[test]
    fn half_and_quarter_scale_round_to_whole_pixels() {
        assert_eq!(scaled_size([1600, 1200], 0.5), [800, 600]);
        assert_eq!(scaled_size([1600, 1200], 0.25), [400, 300]);
        assert_eq!(scaled_size([1001, 777], 0.5), [501, 389]);
    }

    #[test]
    fn a_tiny_viewport_keeps_one_pixel() {
        assert_eq!(scaled_size([1, 1], 0.25), [1, 1]);
        assert_eq!(scaled_size([0, 10], 0.5), [0, 10]);
    }

    #[test]
    fn a_bad_scale_falls_back_to_full() {
        assert_eq!(scaled_size([1600, 1200], f32::NAN), [1600, 1200]);
        assert_eq!(scaled_size([1600, 1200], 0.01), [200, 150]);
    }
}
