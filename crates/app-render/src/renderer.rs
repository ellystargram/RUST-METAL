//! Surface renderer: clear pass, optional viewport pass, egui overlay.

use std::sync::Arc;

use egui::ClippedPrimitive;
use egui_wgpu::{Renderer as EguiRenderer, RendererOptions, ScreenDescriptor};
use tracing::{info, warn};
use wgpu::{
    Color, CommandEncoderDescriptor, DeviceDescriptor, ExperimentalFeatures, Features,
    InstanceDescriptor, Limits, LoadOp, MemoryHints, Operations, Queue, RenderPassColorAttachment,
    RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface, SurfaceConfiguration,
    TextureUsages, Trace,
};
use winit::window::Window;

use crate::backend::{clamp_surface_size, native_backends, preferred_present_mode};
use crate::error::RenderError;
use crate::viewport::{ViewportFrame, ViewportPass, clamp_viewport_rect, full_surface_rect};

/// Creation options for [`Renderer`].
#[derive(Clone, Debug)]
pub struct RendererConfig {
    /// Prefer vsync (FIFO) when the surface supports it.
    pub vsync: bool,
    /// Clear color used before the viewport and egui passes.
    pub clear_color: Color,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            vsync: true,
            clear_color: Color {
                r: 0.08,
                g: 0.09,
                b: 0.11,
                a: 1.0,
            },
        }
    }
}

/// GPU handles exposed to host viewport passes.
pub struct RenderContext<'a> {
    /// Logical device.
    pub device: &'a wgpu::Device,
    /// Submission queue.
    pub queue: &'a Queue,
    /// Current surface size.
    pub width: u32,
    /// Current surface height.
    pub height: u32,
    /// Swapchain format.
    pub format: wgpu::TextureFormat,
}

/// Owns wgpu device/surface state and the egui overlay renderer.
pub struct Renderer {
    surface: Surface<'static>,
    device: wgpu::Device,
    queue: Queue,
    config: SurfaceConfiguration,
    egui_renderer: EguiRenderer,
    clear_color: Color,
    adapter_name: String,
    backend_name: String,
    _window: Arc<Window>,
}

impl Renderer {
    /// Create a renderer for `window`, blocking on adapter and device requests.
    pub fn new(window: Arc<Window>, options: &RendererConfig) -> Result<Self, RenderError> {
        pollster::block_on(Self::new_async(window, options))
    }

    async fn new_async(window: Arc<Window>, options: &RendererConfig) -> Result<Self, RenderError> {
        let mut descriptor = InstanceDescriptor::new_without_display_handle();
        descriptor.backends = native_backends();
        let instance = wgpu::Instance::new(descriptor);

        let surface = instance
            .create_surface(window.clone())
            .map_err(|err| RenderError::Surface(err.to_string()))?;

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|err| RenderError::Adapter(err.to_string()))?;

        let info = adapter.get_info();
        info!(adapter = %info.name, backend = ?info.backend, "selected GPU adapter");

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("rust-metal-device"),
                required_features: Features::empty(),
                required_limits: Limits::default(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: MemoryHints::Performance,
                trace: Trace::Off,
            })
            .await
            .map_err(|err| RenderError::Device(err.to_string()))?;

        let size = window.inner_size();
        let (width, height) = clamp_surface_size(size.width, size.height);
        let mut config = surface
            .get_default_config(&adapter, width, height)
            .ok_or_else(|| {
                RenderError::Surface("surface is not supported by the adapter".into())
            })?;
        let caps = surface.get_capabilities(&adapter);
        config.present_mode = preferred_present_mode(&caps.present_modes, options.vsync);
        if let Ok(format) = egui_wgpu::preferred_framebuffer_format(&caps.formats) {
            config.format = format;
        } else {
            config.format = config.format.remove_srgb_suffix();
        }
        config.usage = TextureUsages::RENDER_ATTACHMENT;
        surface.configure(&device, &config);

        let egui_renderer = EguiRenderer::new(&device, config.format, RendererOptions::default());

        Ok(Self {
            surface,
            device,
            queue,
            config,
            egui_renderer,
            clear_color: options.clear_color,
            adapter_name: info.name,
            backend_name: format!("{:?}", info.backend),
            _window: window,
        })
    }

    /// Adapter name reported by wgpu.
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Backend name reported by wgpu.
    pub fn backend_name(&self) -> &str {
        &self.backend_name
    }

    /// Current surface size.
    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Swapchain format.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// Borrow the logical device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Borrow the queue.
    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    /// Resize and reconfigure the swapchain.
    pub fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = clamp_surface_size(width, height);
        if width == self.config.width && height == self.config.height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    /// Mutable access to the egui wgpu renderer (texture uploads).
    pub fn egui_renderer_mut(&mut self) -> &mut EguiRenderer {
        &mut self.egui_renderer
    }

    /// Render one frame: clear, optional host viewport, then egui overlay.
    ///
    /// `viewport_rect` is a physical `[x, y, width, height]` rectangle. When
    /// `viewport` is `None` the host pass is skipped (launcher / `ViewportMode::None`).
    /// Offscreen backdrop blur is deferred and is not part of this path.
    pub fn render(
        &mut self,
        paint_jobs: &[ClippedPrimitive],
        screen: &ScreenDescriptor,
        textures_delta: &egui::TexturesDelta,
        viewport: Option<&mut dyn ViewportPass>,
        viewport_rect: Option<[u32; 4]>,
    ) -> Result<(), RenderError> {
        if self.config.width == 0 || self.config.height == 0 {
            return Err(RenderError::ZeroSizedSurface);
        }

        for (id, deltas) in &textures_delta.set {
            for delta in deltas {
                self.egui_renderer
                    .update_texture(&self.device, &self.queue, *id, delta);
            }
        }

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                self.surface.configure(&self.device, &self.config);
                frame
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::Surface("surface validation error".into()));
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("rust-metal-frame"),
            });

        {
            let _clear = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("rust-metal-clear"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(self.clear_color),
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        if let Some(pass) = viewport {
            pass.prepare(&self.device, &self.queue);
            let rect = clamp_viewport_rect(
                viewport_rect
                    .unwrap_or_else(|| full_surface_rect(self.config.width, self.config.height)),
                self.config.width,
                self.config.height,
            );
            let frame_info = ViewportFrame {
                device: &self.device,
                queue: &self.queue,
                view: &view,
                format: self.config.format,
                width: self.config.width,
                height: self.config.height,
                viewport_rect: rect,
            };
            if rect[2] > 0 && rect[3] > 0 {
                pass.paint(&mut encoder, &frame_info);
            }
        }

        let user_buffers = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            paint_jobs,
            screen,
        );

        {
            let pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("rust-metal-egui"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.egui_renderer
                .render(&mut pass.forget_lifetime(), paint_jobs, screen);
        }

        let mut commands = user_buffers;
        commands.push(encoder.finish());
        self.queue.submit(commands);
        self.queue.present(frame);

        for id in &textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        Ok(())
    }

    /// Reconfigure after a lost or outdated surface.
    pub fn reconfigure(&mut self) {
        warn!("reconfiguring wgpu surface");
        self.surface.configure(&self.device, &self.config);
    }
}

impl Renderer {
    /// Snapshot of GPU handles for host prepare steps.
    pub fn context(&self) -> RenderContext<'_> {
        RenderContext {
            device: &self.device,
            queue: &self.queue,
            width: self.config.width,
            height: self.config.height,
            format: self.config.format,
        }
    }
}
