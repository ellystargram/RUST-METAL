//! Renderer errors.

use thiserror::Error;

/// Failures while creating or presenting a GPU frame.
#[derive(Debug, Error)]
pub enum RenderError {
    /// No suitable GPU adapter was found.
    #[error("no compatible GPU adapter: {0}")]
    Adapter(String),
    /// Device request failed.
    #[error("failed to create GPU device: {0}")]
    Device(String),
    /// Surface creation or configuration failed.
    #[error("surface error: {0}")]
    Surface(String),
    /// The window has a zero-sized client area; skip the frame.
    #[error("surface size is zero")]
    ZeroSizedSurface,
}
