//! Headless-safe renderer helper tests (no window or GPU required).

use app_render::{
    ClearViewportPass, ViewportFrame, clamp_surface_size, clamp_viewport_rect,
    logical_rect_to_physical, native_backends, preferred_present_mode,
};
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

#[test]
fn viewport_frame_is_publicly_reexported() {
    fn assert_frame_type(_: Option<ViewportFrame<'_>>) {}
    assert_frame_type(None);
}

#[test]
fn logical_rect_converts_with_hidpi_and_rounding() {
    let rect = logical_rect_to_physical(10.0, 20.0, 100.0, 50.0, 2.0, 800, 600);
    assert_eq!(rect, [20, 40, 200, 100]);
}

#[test]
fn logical_rect_clamps_to_surface_and_rejects_empty() {
    assert_eq!(
        logical_rect_to_physical(-10.0, -4.0, 30.0, 20.0, 1.0, 16, 16),
        [0, 0, 16, 16]
    );
    assert_eq!(
        logical_rect_to_physical(0.0, 0.0, 0.0, 10.0, 1.0, 100, 100),
        [0, 0, 0, 0]
    );
    assert_eq!(
        logical_rect_to_physical(200.0, 200.0, 10.0, 10.0, 1.0, 100, 100),
        [100, 100, 0, 0]
    );
    assert_eq!(
        clamp_viewport_rect([90, 90, 40, 40], 100, 100),
        [90, 90, 10, 10]
    );
    assert_eq!(clamp_viewport_rect([0, 0, 0, 10], 100, 100), [0, 0, 0, 0]);
}
