//! Numinous GPU rendering.
//!
//! An adaptive `wgpu` context that picks whatever GPU the machine has (AMD,
//! NVIDIA, Intel, or Apple) across Vulkan, Metal, and DX12. The baseline API
//! renders offscreen without a window; the disabled `gpu-post` feature also
//! exercises direct window presentation for the Sensory Lift. Both can fall
//! back to a CPU adapter if no GPU is present. See `docs/ARCHITECTURE.md`.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub mod ablation;
#[cfg(feature = "gpu-post")]
mod post;
#[cfg(feature = "gpu-post")]
pub use post::{
    PostCapabilities, PostConfig, PostFrame, SensoryPostRenderer, SensorySurfaceFrame,
    SensorySurfaceRenderer,
};
mod sdf;
pub use sdf::{TorusSdfRenderer, TorusSdfUniforms, cpu_reference_frame, torus_sdf_uniforms};

/// Largest frame dimension accepted by the renderer.
pub const MAX_FRAME_DIMENSION: u32 = 4096;

const MAX_FRAME_BYTES: u64 = 64 * 1024 * 1024;
const WORKGROUP_SIZE: u32 = 8;

/// Stable diagnostic facts for the adapter selected by a renderer.
///
/// These values come from the graphics backend. They identify whether a
/// measurement used hardware, a software adapter, or a compatibility layer,
/// but they do not by themselves establish performance quality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuAdapterInfo {
    name: String,
    vendor: u32,
    device: u32,
    device_type: String,
    driver: String,
    driver_info: String,
    backend: String,
}

impl GpuAdapterInfo {
    fn from_wgpu(info: wgpu::AdapterInfo) -> Self {
        Self {
            name: info.name,
            vendor: info.vendor,
            device: info.device,
            device_type: format!("{:?}", info.device_type),
            driver: info.driver,
            driver_info: info.driver_info,
            backend: format!("{:?}", info.backend),
        }
    }

    /// Human-readable adapter name reported by the backend.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Backend-specific vendor identifier.
    #[must_use]
    pub const fn vendor(&self) -> u32 {
        self.vendor
    }

    /// Backend-specific device identifier.
    #[must_use]
    pub const fn device(&self) -> u32 {
        self.device
    }

    /// Reported device class, such as `IntegratedGpu`, `DiscreteGpu`, or `Cpu`.
    #[must_use]
    pub fn device_type(&self) -> &str {
        &self.device_type
    }

    /// Driver name reported by the backend.
    #[must_use]
    pub fn driver(&self) -> &str {
        &self.driver
    }

    /// Driver details reported by the backend.
    #[must_use]
    pub fn driver_info(&self) -> &str {
        &self.driver_info
    }

    /// Graphics backend in use, such as `Vulkan`, `Metal`, or `Dx12`.
    #[must_use]
    pub fn backend(&self) -> &str {
        &self.backend
    }
}

/// A recoverable failure while preparing, executing, or reading a GPU frame.
#[derive(Debug)]
pub enum RenderError {
    /// The requested dimensions are zero or exceed the product frame budget.
    InvalidDimensions {
        /// Requested frame width.
        width: u32,
        /// Requested frame height.
        height: u32,
    },
    /// The supplied RGBA frame does not match its declared dimensions.
    InvalidInputLength {
        /// Required byte count for the declared dimensions.
        expected: usize,
        /// Supplied byte count.
        actual: usize,
    },
    /// The selected device cannot support this frame resource or dispatch.
    DeviceLimit(&'static str),
    /// Waiting for submitted work failed.
    Poll(wgpu::PollError),
    /// The asynchronous map callback could not report its result.
    MapCallbackDropped,
    /// WGPU reported that the readback buffer could not be mapped.
    Map(wgpu::BufferAsyncError),
    /// WGPU rejected access to a mapped readback range.
    MapRange(wgpu::MapRangeError),
    /// Host memory for the returned frame could not be reserved.
    HostAllocation,
    /// WGPU rejected or could not complete a frame operation.
    Device(wgpu::Error),
    /// Acquiring the next surface frame timed out.
    SurfaceTimeout,
    /// The surface is not currently visible enough to present a frame.
    SurfaceOccluded,
    /// The surface configuration no longer matches its window.
    SurfaceOutdated,
    /// The presentation surface was lost and must be recreated.
    SurfaceLost,
    /// WGPU rejected a surface frame acquisition.
    SurfaceValidation,
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDimensions { width, height } => {
                write!(
                    formatter,
                    "unsupported GPU frame dimensions {width}x{height}"
                )
            }
            Self::InvalidInputLength { expected, actual } => write!(
                formatter,
                "GPU frame requires {expected} RGBA bytes, received {actual}"
            ),
            Self::DeviceLimit(limit) => write!(formatter, "GPU frame exceeds {limit}"),
            Self::Poll(error) => write!(formatter, "GPU device poll failed: {error}"),
            Self::MapCallbackDropped => formatter.write_str("GPU map callback was dropped"),
            Self::Map(error) => write!(formatter, "GPU readback mapping failed: {error}"),
            Self::MapRange(error) => write!(formatter, "GPU readback range failed: {error}"),
            Self::HostAllocation => formatter.write_str("GPU frame host allocation failed"),
            Self::Device(error) => write!(formatter, "GPU frame operation failed: {error}"),
            Self::SurfaceTimeout => formatter.write_str("GPU surface acquisition timed out"),
            Self::SurfaceOccluded => formatter.write_str("GPU surface is occluded"),
            Self::SurfaceOutdated => formatter.write_str("GPU surface is outdated"),
            Self::SurfaceLost => formatter.write_str("GPU surface was lost"),
            Self::SurfaceValidation => {
                formatter.write_str("GPU surface acquisition failed validation")
            }
        }
    }
}

impl std::error::Error for RenderError {}

/// Whether dimensions fit the renderer's product-wide frame budget.
#[must_use]
pub fn frame_size_supported(width: usize, height: usize) -> bool {
    let Ok(width) = u32::try_from(width) else {
        return false;
    };
    let Ok(height) = u32::try_from(height) else {
        return false;
    };
    width > 0
        && height > 0
        && width <= MAX_FRAME_DIMENSION
        && height <= MAX_FRAME_DIMENSION
        && u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4))
            .is_some_and(|bytes| bytes <= MAX_FRAME_BYTES)
}

#[derive(Debug, Clone, Copy)]
struct FrameLayout {
    byte_len: u64,
    byte_len_usize: usize,
    workgroups_x: u32,
    workgroups_y: u32,
}

impl FrameLayout {
    fn validate(width: u32, height: u32, limits: &wgpu::Limits) -> Result<Self, RenderError> {
        if !frame_size_supported(width as usize, height as usize) {
            return Err(RenderError::InvalidDimensions { width, height });
        }
        let byte_len = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or(RenderError::InvalidDimensions { width, height })?;
        if byte_len > limits.max_storage_buffer_binding_size {
            return Err(RenderError::DeviceLimit(
                "maximum storage buffer binding size",
            ));
        }
        if byte_len > limits.max_buffer_size {
            return Err(RenderError::DeviceLimit("maximum buffer size"));
        }
        if limits.max_compute_workgroup_size_x < WORKGROUP_SIZE {
            return Err(RenderError::DeviceLimit("maximum compute workgroup width"));
        }
        if limits.max_compute_workgroup_size_y < WORKGROUP_SIZE {
            return Err(RenderError::DeviceLimit("maximum compute workgroup height"));
        }
        if limits.max_compute_invocations_per_workgroup < WORKGROUP_SIZE * WORKGROUP_SIZE {
            return Err(RenderError::DeviceLimit(
                "maximum compute invocations per workgroup",
            ));
        }
        let workgroups_x = width.div_ceil(WORKGROUP_SIZE);
        let workgroups_y = height.div_ceil(WORKGROUP_SIZE);
        if workgroups_x > limits.max_compute_workgroups_per_dimension
            || workgroups_y > limits.max_compute_workgroups_per_dimension
        {
            return Err(RenderError::DeviceLimit(
                "maximum compute workgroups per dimension",
            ));
        }
        let byte_len_usize = usize::try_from(byte_len)
            .map_err(|_| RenderError::InvalidDimensions { width, height })?;
        Ok(Self {
            byte_len,
            byte_len_usize,
            workgroups_x,
            workgroups_y,
        })
    }
}

fn copy_mapped_bytes(mapped: &[u8], byte_len: usize) -> Result<Vec<u8>, RenderError> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(byte_len)
        .map_err(|_| RenderError::HostAllocation)?;
    bytes.extend_from_slice(mapped);
    Ok(bytes)
}

fn validate_map_completion(
    poll: Result<wgpu::PollStatus, wgpu::PollError>,
    completion: Result<Result<(), wgpu::BufferAsyncError>, std::sync::mpsc::RecvError>,
) -> Result<(), RenderError> {
    poll.map_err(RenderError::Poll)?;
    completion
        .map_err(|_| RenderError::MapCallbackDropped)?
        .map_err(RenderError::Map)
}

fn capture_device_errors<T>(
    device: &wgpu::Device,
    operation: impl FnOnce() -> Result<T, RenderError>,
) -> Result<T, RenderError> {
    let out_of_memory = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let result = operation();
    let validation_error = pollster::block_on(validation.pop());
    let internal_error = pollster::block_on(internal.pop());
    let out_of_memory_error = pollster::block_on(out_of_memory.pop());
    let captured = validation_error.or(internal_error).or(out_of_memory_error);
    match captured {
        Some(error) => Err(RenderError::Device(error)),
        None => result,
    }
}

fn ensure_frame_buffers(
    device: &wgpu::Device,
    cache: &mut Option<(u32, u32, wgpu::Buffer, wgpu::Buffer)>,
    width: u32,
    height: u32,
    layout: FrameLayout,
    storage_label: &'static str,
    readback_label: &'static str,
) -> Result<(), RenderError> {
    let recreate = !matches!(cache, Some((w, h, _, _)) if *w == width && *h == height);
    if recreate {
        let storage = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(storage_label),
            size: layout.byte_len,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(readback_label),
            size: layout.byte_len,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *cache = Some((width, height, storage, read));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn submit_compute_readback(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    bind_group: &wgpu::BindGroup,
    storage_buf: &wgpu::Buffer,
    read_buf: &wgpu::Buffer,
    layout: FrameLayout,
    label: &'static str,
) -> Result<Vec<u8>, RenderError> {
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some(label),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.dispatch_workgroups(layout.workgroups_x, layout.workgroups_y, 1);
    }
    encoder.copy_buffer_to_buffer(storage_buf, 0, read_buf, 0, layout.byte_len);
    queue.submit(Some(encoder.finish()));

    let slice = read_buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let map_result = match device.poll(wgpu::PollType::wait_indefinitely()) {
        Ok(poll) => validate_map_completion(Ok(poll), rx.recv()),
        Err(error) => Err(RenderError::Poll(error)),
    };
    if let Err(error) = map_result {
        read_buf.unmap();
        return Err(error);
    }

    let bytes = match slice.get_mapped_range() {
        Ok(mapped) => copy_mapped_bytes(&mapped, layout.byte_len_usize),
        Err(error) => Err(RenderError::MapRange(error)),
    };
    read_buf.unmap();
    bytes
}

/// A ready-to-use GPU device and queue, chosen adaptively for this machine.
pub struct GpuContext {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: GpuAdapterInfo,
    #[cfg(feature = "gpu-post")]
    timestamp_queries: bool,
    #[cfg(feature = "gpu-post")]
    rgba16_float_features: wgpu::TextureFormatFeatures,
}

/// Uniform parameters for the fractal shader. Layout matches `mandelbrot.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    width: u32,
    height: u32,
    max_iter: u32,
    mode: u32,
    center_x: f32,
    center_y: f32,
    scale: f32,
    _pad1: f32,
    c_x: f32,
    c_y: f32,
    _pad2: f32,
    _pad3: f32,
}

/// Which escape-time fractal the shader computes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fractal {
    /// The Mandelbrot set: z starts at zero, c is the pixel.
    Mandelbrot,
    /// A Julia set: z starts at the pixel, c is this constant.
    Julia {
        /// The real part of the constant c.
        cx: f32,
        /// The imaginary part of the constant c.
        cy: f32,
    },
}

impl GpuContext {
    /// Create a context, adapting to whatever adapter this machine offers.
    ///
    /// Tries primary graphics backends before initializing secondary drivers.
    /// Each search can fall back to a CPU adapter.
    ///
    /// # Errors
    /// Returns an error if no compatible adapter or device can be acquired.
    pub fn new() -> Result<Self, String> {
        let instance = Self::primary_instance();
        let adapter = Self::request_adapter(&instance, None).or_else(|primary_error| {
            // Only initialize the secondary driver when no primary adapter is
            // available. Initializing every backend exposed an OpenGL driver
            // teardown crash in a Windows probe.
            let secondary = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::SECONDARY,
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            });
            Self::request_adapter(&secondary, None).map_err(|secondary_error| {
                format!("primary adapters: {primary_error}; secondary adapters: {secondary_error}")
            })
        })?;
        Self::from_adapter(adapter)
    }

    fn primary_instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        })
    }

    fn request_adapter(
        instance: &wgpu::Instance,
        compatible_surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<wgpu::Adapter, String> {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .or_else(|_| {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface,
                force_fallback_adapter: true,
                apply_limit_buckets: false,
            }))
        })
        .map_err(|error| format!("no compatible GPU or CPU adapter available: {error:?}"))
    }

    fn from_adapter(adapter: wgpu::Adapter) -> Result<Self, String> {
        let info = adapter.get_info();
        #[cfg(feature = "gpu-post")]
        let timestamp_queries = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        #[cfg(feature = "gpu-post")]
        let required_features = if timestamp_queries {
            wgpu::Features::TIMESTAMP_QUERY
        } else {
            wgpu::Features::empty()
        };
        #[cfg(not(feature = "gpu-post"))]
        let required_features = wgpu::Features::empty();
        #[cfg(feature = "gpu-post")]
        let rgba16_float_features =
            adapter.get_texture_format_features(wgpu::TextureFormat::Rgba16Float);
        let descriptor = wgpu::DeviceDescriptor {
            required_features,
            ..wgpu::DeviceDescriptor::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor))
            .map_err(|e| format!("failed to acquire device: {e:?}"))?;

        Ok(Self {
            device,
            queue,
            adapter_info: GpuAdapterInfo::from_wgpu(info),
            #[cfg(feature = "gpu-post")]
            timestamp_queries,
            #[cfg(feature = "gpu-post")]
            rgba16_float_features,
        })
    }

    /// The human-readable name of the chosen adapter (for example the GPU model).
    #[must_use]
    pub fn adapter_name(&self) -> &str {
        self.adapter_info.name()
    }

    /// The graphics backend in use (for example `Vulkan`, `Metal`, or `Dx12`).
    #[must_use]
    pub fn backend(&self) -> &str {
        self.adapter_info.backend()
    }

    /// Diagnostic identity of the selected adapter and driver.
    #[must_use]
    pub const fn adapter_info(&self) -> &GpuAdapterInfo {
        &self.adapter_info
    }

    /// Render the Mandelbrot set to an RGBA byte buffer (`width * height * 4`).
    ///
    /// One-shot convenience over [`FractalRenderer`]; use the renderer directly
    /// for real-time frames.
    pub fn render_mandelbrot(
        self,
        width: u32,
        height: u32,
        center_x: f32,
        center_y: f32,
        scale: f32,
        max_iter: u32,
    ) -> Result<Vec<u8>, RenderError> {
        let mut renderer = FractalRenderer::from_context(self);
        renderer.render(
            width,
            height,
            center_x,
            center_y,
            scale,
            max_iter,
            Fractal::Mandelbrot,
        )
    }
}

/// A persistent escape-time fractal renderer: the pipeline is built once, and
/// buffers are reused across frames (reallocated only when the size changes),
/// so it is fast enough to drive a window in real time.
pub struct FractalRenderer {
    context: GpuContext,
    pipeline: wgpu::ComputePipeline,
    palette: wgpu::Buffer,
    /// Cached output and readback buffers with their pixel size.
    buffers: Option<(u32, u32, wgpu::Buffer, wgpu::Buffer)>,
}

impl FractalRenderer {
    /// Create a renderer on an adaptive context.
    ///
    /// # Errors
    /// Returns an error string if no adapter at all can be acquired.
    pub fn new() -> Result<Self, String> {
        Ok(Self::from_context(GpuContext::new()?))
    }

    /// Build the persistent pipeline on an existing context.
    #[must_use]
    pub fn from_context(context: GpuContext) -> Self {
        let module = context
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("fractal"),
                source: wgpu::ShaderSource::Wgsl(include_str!("mandelbrot.wgsl").into()),
            });
        let pipeline = context
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("fractal"),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            });
        let palette = context
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("mandelbrot-palette"),
                contents: bytemuck::cast_slice(&numinous_core::fractal::MANDELBROT_PALETTE),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        Self {
            context,
            pipeline,
            palette,
            buffers: None,
        }
    }

    /// The adapter this renderer runs on.
    #[must_use]
    pub fn adapter_name(&self) -> &str {
        self.context.adapter_name()
    }

    /// Render one frame to an RGBA byte buffer (`width * height * 4`).
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        width: u32,
        height: u32,
        center_x: f32,
        center_y: f32,
        scale: f32,
        max_iter: u32,
        fractal: Fractal,
    ) -> Result<Vec<u8>, RenderError> {
        let (mode, c_x, c_y) = match fractal {
            Fractal::Mandelbrot => (0, 0.0, 0.0),
            Fractal::Julia { cx, cy } => (1, cx, cy),
        };
        if !center_x.is_finite()
            || !center_y.is_finite()
            || !scale.is_finite()
            || scale <= 0.0
            || !c_x.is_finite()
            || !c_y.is_finite()
        {
            return Err(RenderError::DeviceLimit("finite fractal parameters"));
        }
        let params = Params {
            width,
            height,
            max_iter,
            mode,
            center_x,
            center_y,
            scale,
            _pad1: 0.0,
            c_x,
            c_y,
            _pad2: 0.0,
            _pad3: 0.0,
        };
        let device = self.context.device.clone();
        let layout = FrameLayout::validate(width, height, &device.limits())?;
        capture_device_errors(&device, || self.render_frame(&device, layout, params))
    }

    fn render_frame(
        &mut self,
        device: &wgpu::Device,
        layout: FrameLayout,
        params: Params,
    ) -> Result<Vec<u8>, RenderError> {
        ensure_frame_buffers(
            device,
            &mut self.buffers,
            params.width,
            params.height,
            layout,
            "fractal-output",
            "fractal-readback",
        )?;
        let Some((_, _, storage_buf, read_buf)) = &self.buffers else {
            return Err(RenderError::HostAllocation);
        };

        let param_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fractal-params"),
            contents: bytemuck::bytes_of(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fractal-bind"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: param_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: storage_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.palette.as_entire_binding(),
                },
            ],
        });
        submit_compute_readback(
            device,
            &self.context.queue,
            &self.pipeline,
            &bind_group,
            storage_buf,
            read_buf,
            layout,
            "fractal",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FrameLayout, RenderError, copy_mapped_bytes, frame_size_supported, validate_map_completion,
    };

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn mandelbrot_gpu_and_cpu_share_the_smooth_color_field() {
        use numinous_core::{Raster, Room};
        let mut renderer = super::FractalRenderer::new().expect("graphics adapter");
        eprintln!(
            "adapter: {} ({})",
            renderer.adapter_name(),
            renderer.context.backend()
        );
        let (width, height) = (160, 120);
        let gpu = renderer
            .render(
                width,
                height,
                -0.5,
                0.0,
                2.25,
                160,
                super::Fractal::Mandelbrot,
            )
            .expect("GPU frame");
        let mut cpu = Raster::new(width as usize, height as usize);
        numinous_core::rooms::mandelbrot::Mandelbrot::new().render(&mut cpu, 0.0);
        let cpu = cpu.to_rgba();
        let mut differences: Vec<u8> = gpu
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| chunk.as_slice())
            .zip(cpu.as_chunks::<4>().0.iter().map(|chunk| chunk.as_slice()))
            .map(|(a, b)| {
                a[..3]
                    .iter()
                    .zip(&b[..3])
                    .map(|(&x, &y)| x.abs_diff(y))
                    .max()
                    .unwrap()
            })
            .collect();
        differences.sort_unstable();
        // f32 and f64 orbits diverge at the intricate boundary. Away from it,
        // the independently computed field must retain the same presentation.
        assert!(differences[differences.len() * 99 / 100] <= 3);
        let colors: std::collections::HashSet<_> = gpu
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| chunk.as_slice())
            .collect();
        assert!(colors.len() > 300);
        let center = (height as usize / 2 * width as usize + width as usize / 2) * 4;
        assert_eq!(&gpu[center..center + 4], &[10, 11, 15, 255]);
    }

    #[test]
    fn frame_layout_enforces_product_and_device_limits() {
        let limits = wgpu::Limits::default();
        let largest = FrameLayout::validate(4096, 4096, &limits).expect("largest frame");
        assert_eq!(largest.byte_len, 64 * 1024 * 1024);
        assert!(frame_size_supported(4096, 4096));
        assert!(!frame_size_supported(4097, 1));
        assert!(!frame_size_supported(0, 1));
        assert!(matches!(
            FrameLayout::validate(u32::MAX, u32::MAX, &limits),
            Err(RenderError::InvalidDimensions { .. })
        ));

        let mut small_binding = limits.clone();
        small_binding.max_storage_buffer_binding_size = 3;
        assert!(matches!(
            FrameLayout::validate(1, 1, &small_binding),
            Err(RenderError::DeviceLimit(_))
        ));

        let mut small_dispatch = limits;
        small_dispatch.max_compute_workgroups_per_dimension = 1;
        assert!(matches!(
            FrameLayout::validate(9, 1, &small_dispatch),
            Err(RenderError::DeviceLimit(_))
        ));

        for limits in [
            wgpu::Limits {
                max_compute_workgroup_size_x: 7,
                ..wgpu::Limits::default()
            },
            wgpu::Limits {
                max_compute_workgroup_size_y: 7,
                ..wgpu::Limits::default()
            },
            wgpu::Limits {
                max_compute_invocations_per_workgroup: 63,
                ..wgpu::Limits::default()
            },
        ] {
            assert!(matches!(
                FrameLayout::validate(1, 1, &limits),
                Err(RenderError::DeviceLimit(_))
            ));
        }
    }

    #[test]
    fn failed_map_completion_is_returned_before_mapped_access() {
        let (_, disconnected) = std::sync::mpsc::channel::<Result<(), wgpu::BufferAsyncError>>();
        assert!(matches!(
            validate_map_completion(Ok(wgpu::PollStatus::QueueEmpty), disconnected.recv()),
            Err(RenderError::MapCallbackDropped)
        ));
        assert!(matches!(
            validate_map_completion(
                Ok(wgpu::PollStatus::QueueEmpty),
                Ok(Err(wgpu::BufferAsyncError))
            ),
            Err(RenderError::Map(_))
        ));
        assert!(matches!(
            validate_map_completion(Err(wgpu::PollError::Timeout), Ok(Ok(()))),
            Err(RenderError::Poll(_))
        ));
        assert!(matches!(
            copy_mapped_bytes(&[], usize::MAX),
            Err(RenderError::HostAllocation)
        ));
    }
}
