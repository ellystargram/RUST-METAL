//! wgpu renderer for RUST-METAL shells.
//!
//! Owns the surface, swapchain reconfigure path, clear pass, and egui overlay
//! pass. Host apps plug 3D work in through [`ViewportPass`]. Native backends:
//! Metal on macOS, DX12 or Vulkan on Windows, Vulkan on Linux.

#![deny(missing_docs)]

mod backend;
mod error;
mod renderer;
mod viewport;

pub use backend::{clamp_surface_size, native_backends, preferred_present_mode};
pub use error::RenderError;
pub use renderer::{RenderContext, Renderer, RendererConfig};
pub use viewport::{
    ClearViewportPass, ViewportFrame, ViewportPass, clamp_viewport_rect, full_surface_rect,
    logical_rect_to_physical,
};

/// Re-export of the wgpu crate used by this renderer so hosts can match versions.
pub use wgpu;

/// Screen descriptor used when painting the egui overlay.
pub use egui_wgpu::ScreenDescriptor;
