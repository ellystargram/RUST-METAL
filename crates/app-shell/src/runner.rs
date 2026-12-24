//! winit event-loop runner.

use std::sync::Arc;

use app_core::AppCore;
use app_render::{Renderer, RendererConfig, ScreenDescriptor};
use app_ui::{ShellChrome, draw_shell};
use tracing::{error, info};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::config::ShellConfig;
use crate::demo::route_actions;
use crate::error::ShellError;
use crate::host::{HostApp, HostFrame};
use crate::logging::init_logging;

fn discard_textures(mut delta: egui::TexturesDelta) {
    delta.set.clear();
    delta.free.clear();
}

/// Open a desktop window and run `app` until the user quits.
pub fn run_app(config: ShellConfig, mut app: impl HostApp + 'static) -> Result<(), ShellError> {
    config.validate()?;
    init_logging(&config.log_filter);

    let mut core = AppCore::new();
    app.on_start(&mut core)?;

    let event_loop = EventLoop::new().map_err(|err| ShellError::EventLoop(err.to_string()))?;
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);

    let mut runner = Runner {
        config,
        app,
        core,
        chrome: ShellChrome::foundation_default(),
        window: None,
        renderer: None,
        egui_ctx: egui::Context::default(),
        egui_state: None,
        error: None,
    };

    event_loop
        .run_app(&mut runner)
        .map_err(|err| ShellError::EventLoop(err.to_string()))?;

    if let Some(err) = runner.error {
        Err(err)
    } else {
        Ok(())
    }
}

struct Runner<A: HostApp> {
    config: ShellConfig,
    app: A,
    core: AppCore,
    chrome: ShellChrome,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    error: Option<ShellError>,
}

impl<A: HostApp> Runner<A> {
    fn fail(&mut self, event_loop: &ActiveEventLoop, err: ShellError) {
        error!(%err, "shell error");
        self.error = Some(err);
        event_loop.exit();
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let Some(egui_state) = self.egui_state.as_mut() else {
            return;
        };
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let raw_input = egui_state.take_egui_input(&window);
        let mut host_actions = Vec::new();
        let output = self.egui_ctx.run_ui(raw_input, |ui| {
            draw_shell(ui, &mut self.chrome, |ui| {
                let mut frame = HostFrame::new(&mut self.core, &mut host_actions);
                self.app.ui(ui, &mut frame);
            });
        });
        let mut chrome_actions = self.chrome.take_actions();
        chrome_actions.append(&mut host_actions);
        host_actions = chrome_actions;

        let egui::FullOutput {
            platform_output,
            textures_delta,
            shapes,
            pixels_per_point,
            ..
        } = output;

        egui_state.handle_platform_output(&window, platform_output);

        match route_actions(
            &mut self.chrome,
            &mut self.core,
            &mut self.app,
            host_actions,
        ) {
            Ok(true) => {
                discard_textures(textures_delta);
                event_loop.exit();
                return;
            }
            Ok(false) => {}
            Err(err) => {
                discard_textures(textures_delta);
                self.fail(event_loop, err);
                return;
            }
        }

        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        let size = window.inner_size();
        let screen = ScreenDescriptor {
            size_in_pixels: [size.width.max(1), size.height.max(1)],
            pixels_per_point,
        };

        let viewport = self.app.viewport_pass();
        if let Err(err) = renderer.render(&paint_jobs, &screen, &textures_delta, viewport) {
            discard_textures(textures_delta);
            self.fail(event_loop, err.into());
            return;
        }
        discard_textures(textures_delta);
    }
}

impl<A: HostApp> ApplicationHandler for Runner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.config.width),
                f64::from(self.config.height),
            ));

        let window = match event_loop.create_window(attrs) {
            Ok(window) => Arc::new(window),
            Err(err) => {
                self.fail(event_loop, ShellError::Window(err.to_string()));
                return;
            }
        };

        let renderer = match Renderer::new(
            window.clone(),
            &RendererConfig {
                vsync: self.config.vsync,
                ..RendererConfig::default()
            },
        ) {
            Ok(renderer) => renderer,
            Err(err) => {
                self.fail(event_loop, err.into());
                return;
            }
        };

        info!(
            adapter = renderer.adapter_name(),
            backend = renderer.backend_name(),
            "renderer ready"
        );
        self.chrome.status.detail = Some(format!(
            "{} · {}",
            renderer.backend_name(),
            renderer.adapter_name()
        ));

        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
            Some(renderer.device().limits().max_texture_dimension_2d as usize),
        );

        self.egui_state = Some(egui_state);
        self.renderer = Some(renderer);
        self.window = Some(window);
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.clone() else {
            return;
        };

        if let Some(egui_state) = self.egui_state.as_mut() {
            let response = egui_state.on_window_event(&window, &event);
            if response.repaint {
                window.request_redraw();
            }
            if response.consumed
                && !matches!(
                    event,
                    WindowEvent::CloseRequested
                        | WindowEvent::RedrawRequested
                        | WindowEvent::Resized(_)
                )
            {
                return;
            }
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
