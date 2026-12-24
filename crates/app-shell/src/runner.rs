//! winit event-loop runner.

use std::sync::Arc;

use app_core::AppCore;
use app_core::ViewportMode;
use app_render::{Renderer, RendererConfig, ScreenDescriptor, logical_rect_to_physical};
use app_ui::{
    FontSource, ShellChrome, WindowChromeRequest, draw_shell, install_fonts,
    suppress_alt_text_events,
};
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
use crate::input::{
    PointerSample, ViewportDragGate, point_in_rect, reset_alt_held_on_focus,
    viewport_navigation_allowed,
};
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

    let mut chrome = ShellChrome::foundation_default();
    chrome.app_name = config.title.clone();
    for kind in app.document_kinds() {
        chrome.register_kind(kind);
    }

    let event_loop = EventLoop::new().map_err(|err| ShellError::EventLoop(err.to_string()))?;
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);

    let egui_ctx = egui::Context::default();
    let font_report = install_fonts(&egui_ctx);
    match &font_report.source {
        FontSource::Os { path, face_index } => {
            info!(
                path = %path.display(),
                face_index,
                "installed OS Korean font with bundled Pretendard fallback"
            );
        }
        FontSource::BundledPretendard => {
            info!("installed bundled Pretendard Korean font");
        }
    }

    let mut runner = Runner {
        config,
        app,
        core,
        chrome,
        window: None,
        renderer: None,
        egui_ctx,
        egui_state: None,
        error: None,
        last_viewport_rect: None,
        last_logical_viewport: None,
        drag_gate: ViewportDragGate::new(),
        chrome_owns_pointer: false,
        pointer: PointerSample { x: 0.0, y: 0.0 },
        alt_held: false,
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
    last_viewport_rect: Option<[u32; 4]>,
    last_logical_viewport: Option<egui::Rect>,
    drag_gate: ViewportDragGate,
    chrome_owns_pointer: bool,
    pointer: PointerSample,
    alt_held: bool,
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

        let mut raw_input = egui_state.take_egui_input(&window);
        if raw_input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::WindowFocused(false)))
        {
            reset_alt_held_on_focus(false, &mut self.alt_held);
        }
        // egui 0.38 `RawInput` has no top-level modifiers field; Alt state is
        // tracked incrementally from this frame's events.
        suppress_alt_text_events(&mut raw_input.events, &mut self.alt_held);
        let mut host_actions = Vec::new();
        let mut shell_output = app_ui::ShellFrameOutput::default();
        let nav_allowed = match self.last_viewport_rect {
            Some(rect) => viewport_navigation_allowed(
                rect,
                self.pointer,
                self.drag_gate.drag_started_in_viewport(),
                self.chrome_owns_pointer,
                self.drag_gate.is_dragging(),
            ),
            None => false,
        };
        let last_logical = self.last_logical_viewport;
        let output = self.egui_ctx.run_ui(raw_input, |ui| {
            shell_output = draw_shell(ui, &mut self.chrome, |ui| {
                let mut frame = HostFrame::with_viewport(
                    &mut self.core,
                    &mut host_actions,
                    last_logical,
                    nav_allowed,
                );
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

        for request in &shell_output.window_requests {
            match request {
                WindowChromeRequest::Drag => {
                    let _ = window.drag_window();
                }
                WindowChromeRequest::Minimize => window.set_minimized(true),
                WindowChromeRequest::Maximize => {
                    window.set_maximized(!window.is_maximized());
                }
                WindowChromeRequest::Close => {
                    event_loop.exit();
                    discard_textures(textures_delta);
                    return;
                }
            }
        }

        self.chrome_owns_pointer = shell_output.chrome_owns_pointer;
        self.last_logical_viewport = shell_output.viewport_rect;
        let physical_rect = shell_output.viewport_rect.map(|rect| {
            logical_rect_to_physical(
                rect.min.x,
                rect.min.y,
                rect.width(),
                rect.height(),
                pixels_per_point,
                size.width.max(1),
                size.height.max(1),
            )
        });
        self.last_viewport_rect = physical_rect;
        let viewport = if self.chrome.tabs.viewport_mode() == ViewportMode::Custom3D {
            self.app.viewport_pass()
        } else {
            None
        };
        if let Err(err) = renderer.render(
            &paint_jobs,
            &screen,
            &textures_delta,
            viewport,
            physical_rect,
        ) {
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

        // Provisional §10: keep OS decorations so Linux/macOS/Windows launch
        // reliably. The in-app titlebar is drawn inside the client area.
        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_decorations(self.config.decorations)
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

        if let WindowEvent::Focused(focused) = event {
            reset_alt_held_on_focus(focused, &mut self.alt_held);
            if !focused {
                self.drag_gate.on_release();
            }
        }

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
                        | WindowEvent::Focused(_)
                )
            {
                return;
            }
        }

        match &event {
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = PointerSample {
                    x: position.x as f32,
                    y: position.y as f32,
                };
            }
            WindowEvent::MouseInput { state, .. } => {
                let in_viewport = self
                    .last_viewport_rect
                    .is_some_and(|rect| point_in_rect(self.pointer, rect));
                match state {
                    winit::event::ElementState::Pressed => {
                        self.drag_gate
                            .on_press(in_viewport, self.chrome_owns_pointer);
                    }
                    winit::event::ElementState::Released => self.drag_gate.on_release(),
                }
            }
            _ => {}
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
