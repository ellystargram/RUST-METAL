//! Headless-safe renderer helper tests (no window or GPU required).

use app_render::{ClearViewportPass, clamp_surface_size, native_backends, preferred_present_mode};
use wgpu::PresentMode;

#[test]
fn native_backend_matches_current_os() {
    let backends = native_backends();
    #[cfg(target_os = "linux")]
    assert_eq!(backends, wgpu::Backends::VULKAN);
    #[cfg(target_os = "macos")]
    assert_eq!(backends, wgpu::Backends::METAL);
    #[cfg(target_os = "windows")]
    assert!(backends.contains(wgpu::Backends::DX12));
    assert!(!backends.is_empty());
}

#[test]
fn clamp_and_present_helpers() {
    assert_eq!(clamp_surface_size(0, 12), (1, 12));
    let mode = preferred_present_mode(&[PresentMode::Mailbox, PresentMode::Fifo], true);
    assert_eq!(mode, PresentMode::Fifo);
}

#[test]
fn clear_viewport_pass_is_constructible() {
    let _pass = ClearViewportPass;
}
