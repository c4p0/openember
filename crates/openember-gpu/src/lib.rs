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
    features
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
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))?;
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

        Ok(Self {
            surface,
            adapter_info,
            device,
            queue,
            config,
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
