//! Host application trait implemented by the demo and by downstream apps.

use app_core::{Action, AppCore, DocumentKindDescriptor};
use app_render::ViewportPass;
use egui::Ui;

use crate::error::ShellError;

/// Per-frame handles given to [`HostApp::ui`].
pub struct HostFrame<'a> {
    /// Shared application core.
    pub core: &'a mut AppCore,
    actions: &'a mut Vec<Action>,
    /// Logical viewport rectangle when the active tab uses a custom 3D pass.
    pub viewport_rect: Option<egui::Rect>,
    /// True when pointer/wheel/pinch may drive host 3D navigation this frame.
    pub viewport_navigation_allowed: bool,
}

impl<'a> HostFrame<'a> {
    /// Create a frame context for [`HostApp::ui`].
    pub fn new(core: &'a mut AppCore, actions: &'a mut Vec<Action>) -> Self {
        Self {
            core,
            actions,
            viewport_rect: None,
            viewport_navigation_allowed: false,
        }
    }

    /// Create a frame with viewport gating information.
    pub fn with_viewport(
        core: &'a mut AppCore,
        actions: &'a mut Vec<Action>,
        viewport_rect: Option<egui::Rect>,
        viewport_navigation_allowed: bool,
    ) -> Self {
        Self {
            core,
            actions,
            viewport_rect,
            viewport_navigation_allowed,
        }
    }

    /// Queue an action to be routed after the current UI frame.
    pub fn emit(&mut self, action: Action) {
        self.actions.push(action);
    }
}

/// Downstream desktop application launched by [`crate::run_app`].
pub trait HostApp {
    /// Called once after the core is created and before the window opens.
    fn on_start(&mut self, core: &mut AppCore) -> Result<(), ShellError> {
        let _ = core;
        Ok(())
    }

    /// Draw host content into the central viewport.
    fn ui(&mut self, ui: &mut Ui, frame: &mut HostFrame<'_>);

    /// Document kinds registered on the launcher. Default is none.
    fn document_kinds(&self) -> Vec<DocumentKindDescriptor> {
        Vec::new()
    }

    /// Optional 3D/custom GPU pass. Default is no extra viewport work.
    fn viewport_pass(&mut self) -> Option<&mut dyn ViewportPass> {
        None
    }

    /// Handle an action that chrome did not consume locally.
    fn on_action(&mut self, action: &Action, core: &mut AppCore) -> Result<(), ShellError> {
        dispatch_to_core(action, core)
    }
}

/// Default action path: dispatch through [`AppCore`] and surface command errors.
pub fn dispatch_to_core(action: &Action, core: &mut AppCore) -> Result<(), ShellError> {
    match core.dispatch(action.clone()) {
        Ok(outcome) => {
            if let Some(status) = outcome.status {
                tracing::debug!(%status, "command status");
            }
            Ok(())
        }
        Err(err) => Err(ShellError::Host(err.to_string())),
    }
}
