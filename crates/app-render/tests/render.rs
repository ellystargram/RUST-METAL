//! Headless-safe renderer helper tests (no window or GPU required).

use app_render::{ClearViewportPass, clamp_surface_size, native_backends, preferred_present_mode};
use wgpu::{Backends, PresentMode};

#[test]
fn linux_backend_is_vulkan() {
    let backends = native_backends();
    #[cfg(target_os = "linux")]
    assert_eq!(backends, Backends::VULKAN);
    #[cfg(not(target_os = "linux"))]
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
