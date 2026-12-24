//! Reusable cross-platform desktop shell for RUST-METAL hosts.
//!
//! Downstream apps depend on this crate as a library and call [`run_app`] with
//! a [`HostApp`] implementation. The optional `rust-metal` binary opens a demo
//! window titled `RUST-METAL` for smoke testing.
//!
//! [`run_app`] installs Korean-capable egui fonts once on the shell context
//! before the first frame.

#![deny(missing_docs)]

mod config;
mod demo;
mod error;
mod host;
mod input;
mod logging;
mod runner;

pub use config::ShellConfig;
pub use demo::{DemoApp, route_actions};
pub use error::ShellError;
pub use host::{HostApp, HostFrame, dispatch_to_core};
pub use input::{
    PointerSample, ViewportDragGate, point_in_rect, reset_alt_held_on_focus,
    suppress_global_shortcuts, viewport_navigation_allowed,
};
pub use logging::init_logging;
pub use runner::run_app;

/// Foundation crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
