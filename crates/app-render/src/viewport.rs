//! Host viewport hook for 3D or custom GPU work.

use wgpu::{CommandEncoder, Device, Queue, TextureFormat, TextureView};

/// Per-frame GPU handles passed to a [`ViewportPass`].
pub struct ViewportFrame<'a> {
    /// Logical device.
    pub device: &'a Device,
    /// Submission queue.
    pub queue: &'a Queue,
    /// Swapchain view for this frame.
    pub view: &'a TextureView,
    /// Swapchain format.
    pub format: TextureFormat,
    /// Surface width in pixels.
    pub width: u32,
    /// Surface height in pixels.
    pub height: u32,
}

/// Host hook invoked after the clear pass and before the egui overlay.
///
/// Downstream apps such as `IDEA`/`CUBE` implement this to draw 3D content
/// without taking ownership of windowing or egui presentation.
pub trait ViewportPass {
    /// Optional prepare step before encoding (uploads, camera updates).
    fn prepare(&mut self, _device: &Device, _queue: &Queue) {}

    /// Record GPU commands for the host viewport.
    fn paint(&mut self, encoder: &mut CommandEncoder, frame: &ViewportFrame<'_>);
}

/// Default pass that leaves the cleared color untouched.
#[derive(Debug, Default)]
pub struct ClearViewportPass;

impl ViewportPass for ClearViewportPass {
    fn paint(&mut self, _encoder: &mut CommandEncoder, _frame: &ViewportFrame<'_>) {}
}
