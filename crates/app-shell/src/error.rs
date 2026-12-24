//! Shell errors.

use app_render::RenderError;
use thiserror::Error;

/// Failures while starting or running the desktop shell.
#[derive(Debug, Error)]
pub enum ShellError {
    /// Event loop creation or execution failed.
    #[error("event loop error: {0}")]
    EventLoop(String),
    /// Window creation failed.
    #[error("failed to create window: {0}")]
    Window(String),
    /// Renderer initialization or frame presentation failed.
    #[error(transparent)]
    Render(#[from] RenderError),
    /// Host application returned an error.
    #[error("host application error: {0}")]
    Host(String),
    /// Invalid shell configuration.
    #[error("invalid shell config: {0}")]
    Config(String),
}
