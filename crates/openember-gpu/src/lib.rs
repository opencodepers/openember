//! GPU device, window surface and Eulerian solver for OpenEmber.
//!
//! This crate owns the instance, surface, adapter, device and queue. It also
//! owns the WGSL compute passes that mirror the CPU reference solver.

use std::sync::Arc;

use thiserror::Error;
use winit::window::Window;

mod solver;

pub use solver::{ColliderField, FieldSource, ForceSpec, GpuSolver, MaskField};

/// A failure while bringing up the GPU.
#[derive(Debug, Error)]
pub enum GpuError {
    /// The window surface could not be created.
    #[error("cannot create a window surface: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),
    /// No adapter can present to this surface.
    #[error("no GPU adapter that can present to the window was found: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),
    /// The device request failed.
    #[error("cannot request a GPU device: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
    /// The surface reports no usable format or alpha mode.
    #[error("the window surface reports no supported format or alpha mode")]
    UnsupportedSurface,
    /// No adapter was found, with or without the fallback flag.
    #[error("no GPU adapter was found; install a Vulkan or Metal driver")]
    NoAdapter,
    /// A grid or parameter that the solver cannot use.
    #[error(transparent)]
    Sim(#[from] openember_core::SimError),
    /// The shader or a pipeline did not pass device validation.
    #[error("GPU shader validation failed: {0}")]
    Shader(String),
    /// A readback or device wait failed.
    #[error("GPU readback failed: {0}")]
    Readback(String),
    /// One field buffer would exceed the device buffer limit.
    #[error("the grid needs {size} bytes per field, above the device limit of {limit}")]
    BufferTooLarge { size: u64, limit: u64 },
    /// The grid is wider than the device's 3D texture along an axis.
    #[error("the grid is {axis} cells along an axis, above the device texture limit of {limit}")]
    TextureTooLarge { axis: u32, limit: u32 },
}

/// A device and queue with no window, for tests and batch work.
pub struct HeadlessGpu {
    /// The logical GPU device.
    pub device: wgpu::Device,
    /// The queue that submits command buffers.
    pub queue: wgpu::Queue,
    /// Name, backend and driver of the chosen adapter.
    pub adapter_info: wgpu::AdapterInfo,
}

/// Test-only helpers. Not used by the app.
pub mod test_support {
    use std::sync::Once;

    static ONCE: Once = Once::new();

    /// The software Vulkan driver used when none is configured.
    const LAVAPIPE_ICD: [&str; 3] = [
        "/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json",
        "/usr/share/vulkan/icd.d/lvp_icd.x86_64.json",
        "/usr/share/vulkan/icd.d/lvp_icd.json",
    ];

    /// A place the Vulkan loader lives outside the system search path.
    const LOADER_DIR: &str = "/tmp/vkroot/usr/lib/x86_64-linux-gnu";

    fn lavapipe() -> Option<&'static str> {
        LAVAPIPE_ICD
            .into_iter()
            .find(|path| std::path::Path::new(path).exists())
    }

    /// True when the Vulkan loader is on the default search path.
    fn loader_on_default_path() -> bool {
        ["/usr/lib/x86_64-linux-gnu", "/usr/lib64", "/usr/lib"]
            .into_iter()
            .any(|dir| std::path::Path::new(dir).join("libvulkan.so.1").exists())
    }

    /// True when the GPU tests may run: `OPENEMBER_GPU_TESTS=1` is set.
    ///
    /// A hosted Windows or macOS runner has no Vulkan adapter, so a test that
    /// asks for one fails there. Such a test is opt-in: it runs on a machine
    /// with a GPU, and the CI job that has a software adapter sets the
    /// variable.
    pub fn gpu_tests_enabled() -> bool {
        std::env::var("OPENEMBER_GPU_TESTS").is_ok_and(|value| value == "1")
    }

    /// True when the caller must return early: no `OPENEMBER_GPU_TESTS=1`.
    ///
    /// Prints the one line a skipped test leaves in the log, so a run of the
    /// suite says which tests were left out and why.
    pub fn skip_without_gpu() -> bool {
        if gpu_tests_enabled() {
            return false;
        }
        eprintln!("openember: GPU test skipped, set OPENEMBER_GPU_TESTS=1 to run it");
        true
    }

    /// Makes the GPU tests use a real adapter.
    ///
    /// When no driver is configured and a software Vulkan driver is installed,
    /// the test binary is started once more with `VK_ICD_FILENAMES` set (and
    /// the loader directory on `LD_LIBRARY_PATH` when the loader lives outside
    /// the default search path). The loader reads those variables only at
    /// start-up, which is why this re-runs rather than patching the current
    /// process environment. Prints one line when no adapter can be found.
    ///
    /// Safe to call from every test: it runs once.
    pub fn ensure_adapter() {
        if !gpu_tests_enabled() {
            return;
        }
        ONCE.call_once(|| {
            if std::env::var_os("VK_ICD_FILENAMES").is_some() {
                return;
            }
            let Some(icd) = lavapipe() else {
                eprintln!("openember: GPU tests skipped, no Vulkan adapter found");
                return;
            };
            if std::env::var_os("OPENEMBER_TEST_REEXEC").is_some() {
                eprintln!("openember: GPU tests skipped, no Vulkan adapter found");
                return;
            }
            eprintln!("openember: GPU tests use the lavapipe driver at {icd}");
            let mut command =
                std::process::Command::new(std::env::current_exe().expect("test binary"));
            command
                .args(std::env::args().skip(1))
                .env("VK_ICD_FILENAMES", icd)
                .env("OPENEMBER_TEST_REEXEC", "1");
            if !loader_on_default_path() && std::path::Path::new(LOADER_DIR).exists() {
                let paths = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
                let joined = if paths.is_empty() {
                    LOADER_DIR.to_string()
                } else {
                    format!("{LOADER_DIR}:{paths}")
                };
                command.env("LD_LIBRARY_PATH", joined);
            }
            let status = command.status();
            let code = status.ok().and_then(|status| status.code()).unwrap_or(1);
            std::process::exit(code);
        });
    }
}

/// Creates a headless device. It prefers a high-performance adapter and tries
/// a fallback adapter when the first request fails. A software Vulkan device
/// such as lavapipe is accepted.
pub fn headless() -> Result<HeadlessGpu, GpuError> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        flags: wgpu::InstanceFlags::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::default(),
        display: None,
    });

    let mut options = wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    };
    let adapter = match pollster::block_on(instance.request_adapter(&options)) {
        Ok(adapter) => adapter,
        Err(_) => {
            options.force_fallback_adapter = true;
            match pollster::block_on(instance.request_adapter(&options)) {
                Ok(adapter) => adapter,
                Err(_) => return Err(GpuError::NoAdapter),
            }
        }
    };

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("openember headless device"),
        required_features: render_features(&adapter),
        required_limits: wgpu::Limits::default(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))?;
    let adapter_info = adapter.get_info();

    Ok(HeadlessGpu {
        device,
        queue,
        adapter_info,
    })
}

/// Features the volume renderer needs when the adapter supports them.
fn render_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    let mut features = wgpu::Features::empty();
    if adapter
        .features()
        .contains(wgpu::Features::FLOAT32_FILTERABLE)
    {
        features |= wgpu::Features::FLOAT32_FILTERABLE;
    }
    // The v0.51.0 benchmark times a viewport frame with GPU timestamps when
    // the adapter supports them. Other callers ignore the extra feature.
    if adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
        features |= wgpu::Features::TIMESTAMP_QUERY;
    }
    if adapter
        .features()
        .contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
    {
        features |= wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    }
    features
}

/// True when an adapter is a software rasteriser on the CPU.
pub fn adapter_is_software(info: &wgpu::AdapterInfo) -> bool {
    if info.device_type == wgpu::DeviceType::Cpu {
        return true;
    }
    let name = info.name.to_ascii_lowercase();
    ["llvmpipe", "lavapipe", "swiftshader", "software", "warp"]
        .iter()
        .any(|word| name.contains(word))
}

/// Everything the app needs to draw and present frames.
pub struct Gpu {
    /// The window surface.
    pub surface: wgpu::Surface<'static>,
    /// Name, backend and driver of the chosen adapter.
    pub adapter_info: wgpu::AdapterInfo,
    /// The logical GPU device.
    pub device: wgpu::Device,
    /// The queue that submits command buffers.
    pub queue: wgpu::Queue,
    /// Current surface configuration.
    pub config: wgpu::SurfaceConfiguration,
    /// True when the adapter is a software rasteriser (CPU) rather than a
    /// hardware GPU.
    pub software: bool,
}

impl Gpu {
    /// Picks an adapter for `window`, requests a device with default limits and
    /// configures the surface for presentation.
    pub fn new(window: Arc<Window>) -> Result<Self, GpuError> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(),
            display: None,
        });
        let surface = instance.create_surface(window)?;
        let options = |fallback: bool| wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: fallback,
            apply_limit_buckets: false,
        };
        // Ask for a hardware adapter first. When the machine has none that can
        // present to the window, retry with the software fallback (lavapipe,
        // SwiftShader, WARP) so the window still opens and renders.
        let adapter = match pollster::block_on(instance.request_adapter(&options(false))) {
            Ok(adapter) => adapter,
            Err(_) => pollster::block_on(instance.request_adapter(&options(true)))
                .map_err(GpuError::Adapter)?,
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("openember device"),
                required_features: render_features(&adapter),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            }))?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or(GpuError::UnsupportedSurface)?;
        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or(GpuError::UnsupportedSurface)?;
        let present_mode = if capabilities
            .present_modes
            .contains(&wgpu::PresentMode::Fifo)
        {
            wgpu::PresentMode::Fifo
        } else {
            capabilities
                .present_modes
                .first()
                .copied()
                .ok_or(GpuError::UnsupportedSurface)?
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode,
            view_formats: Vec::new(),
            color_space: wgpu::SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let adapter_info = adapter.get_info();
        let software = adapter_is_software(&adapter_info);

        Ok(Self {
            surface,
            adapter_info,
            device,
            queue,
            config,
            software,
        })
    }

    /// Changes the surface size. A zero axis is ignored.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }
}
