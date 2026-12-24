//! Shell configuration boundary.

use crate::error::ShellError;

/// Window and logging options for [`crate::run_app`].
#[derive(Clone, Debug)]
pub struct ShellConfig {
    /// Window title.
    pub title: String,
    /// Initial inner width in logical pixels.
    pub width: u32,
    /// Initial inner height in logical pixels.
    pub height: u32,
    /// Prefer vsync when presenting.
    pub vsync: bool,
    /// Tracing filter directive (`info`, `debug`, …). Overridden by `RUST_LOG`.
    pub log_filter: String,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            title: "RUST-METAL".into(),
            width: 1280,
            height: 800,
            vsync: true,
            log_filter: "info".into(),
        }
    }
}

impl ShellConfig {
    /// Config with a custom window title.
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// Validate sizes and title.
    pub fn validate(&self) -> Result<(), ShellError> {
        if self.title.trim().is_empty() {
            return Err(ShellError::Config("title must not be empty".into()));
        }
        if self.width == 0 || self.height == 0 {
            return Err(ShellError::Config(
                "width and height must be greater than zero".into(),
            ));
        }
        Ok(())
    }
}
