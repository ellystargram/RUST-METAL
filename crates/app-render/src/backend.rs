//! Cross-platform backend selection helpers.

use wgpu::{Backends, PresentMode};

/// Native backends requested for the current OS.
///
/// - macOS: Metal
/// - Windows: DX12 and Vulkan
/// - Linux: Vulkan
pub fn native_backends() -> Backends {
    #[cfg(target_os = "macos")]
    {
        Backends::METAL
    }
    #[cfg(target_os = "windows")]
    {
        Backends::DX12 | Backends::VULKAN
    }
    #[cfg(target_os = "linux")]
    {
        Backends::VULKAN
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Backends::PRIMARY
    }
}

/// Clamp a window size so wgpu surface configuration never sees zeros.
pub fn clamp_surface_size(width: u32, height: u32) -> (u32, u32) {
    (width.max(1), height.max(1))
}

/// Prefer FIFO (vsync) when available, otherwise the first reported mode.
pub fn preferred_present_mode(modes: &[PresentMode], vsync: bool) -> PresentMode {
    if vsync && modes.contains(&PresentMode::Fifo) {
        PresentMode::Fifo
    } else if !vsync && modes.contains(&PresentMode::Immediate) {
        PresentMode::Immediate
    } else if !vsync && modes.contains(&PresentMode::Mailbox) {
        PresentMode::Mailbox
    } else {
        modes.first().copied().unwrap_or(PresentMode::Fifo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_backends_match_current_os() {
        let backends = native_backends();
        #[cfg(target_os = "linux")]
        assert_eq!(backends, Backends::VULKAN);
        #[cfg(target_os = "macos")]
        assert_eq!(backends, Backends::METAL);
        #[cfg(target_os = "windows")]
        assert!(backends.contains(Backends::DX12));
        assert!(!backends.is_empty());
    }

    #[test]
    fn clamp_surface_size_never_returns_zero() {
        assert_eq!(clamp_surface_size(0, 0), (1, 1));
        assert_eq!(clamp_surface_size(800, 600), (800, 600));
    }

    #[test]
    fn present_mode_prefers_fifo_when_vsync() {
        let modes = [PresentMode::Immediate, PresentMode::Fifo];
        assert_eq!(preferred_present_mode(&modes, true), PresentMode::Fifo);
        assert_eq!(
            preferred_present_mode(&modes, false),
            PresentMode::Immediate
        );
    }
}
