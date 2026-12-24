//! Host viewport hook for 3D or custom GPU work.

use wgpu::{CommandEncoder, Device, Queue, RenderPass, TextureFormat, TextureView};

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
    /// Physical-pixel viewport `[x, y, width, height]`, clamped to the surface.
    pub viewport_rect: [u32; 4],
}

impl ViewportFrame<'_> {
    /// Apply [`Self::viewport_rect`] as the GPU viewport and scissor.
    ///
    /// Returns `false` when the rectangle is empty or otherwise unusable so the
    /// caller can skip drawing. Zero width/height never reaches wgpu.
    pub fn apply_viewport(&self, pass: &mut RenderPass<'_>) -> bool {
        let Some((x, y, width, height)) =
            usable_viewport_rect(self.viewport_rect, self.width, self.height)
        else {
            return false;
        };
        pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
        pass.set_scissor_rect(x, y, width, height);
        true
    }
}

/// Convert a logical egui rectangle into a clamped physical `[x, y, width, height]`.
///
/// `pixels_per_point` is applied first, then values are rounded and clamped into
/// `[0, surface_width] × [0, surface_height]`. Empty or inverted inputs yield a
/// zero-sized rectangle.
pub fn logical_rect_to_physical(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    pixels_per_point: f32,
    surface_width: u32,
    surface_height: u32,
) -> [u32; 4] {
    if !pixels_per_point.is_finite()
        || pixels_per_point <= 0.0
        || !x.is_finite()
        || !y.is_finite()
        || !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || surface_width == 0
        || surface_height == 0
    {
        return [0, 0, 0, 0];
    }

    let left = (x * pixels_per_point).round();
    let top = (y * pixels_per_point).round();
    let right = ((x + width) * pixels_per_point).round();
    let bottom = ((y + height) * pixels_per_point).round();

    let max_x = surface_width as f32;
    let max_y = surface_height as f32;
    let clamped_left = left.clamp(0.0, max_x);
    let clamped_top = top.clamp(0.0, max_y);
    let clamped_right = right.clamp(0.0, max_x);
    let clamped_bottom = bottom.clamp(0.0, max_y);

    let phys_w = (clamped_right - clamped_left).max(0.0).round() as u32;
    let phys_h = (clamped_bottom - clamped_top).max(0.0).round() as u32;
    if phys_w == 0 || phys_h == 0 {
        return [clamped_left as u32, clamped_top as u32, 0, 0];
    }
    [clamped_left as u32, clamped_top as u32, phys_w, phys_h]
}

/// Clamp a physical viewport rectangle to the surface. Empty results use zero width/height.
pub fn clamp_viewport_rect(rect: [u32; 4], surface_width: u32, surface_height: u32) -> [u32; 4] {
    match usable_viewport_rect(rect, surface_width, surface_height) {
        Some((x, y, width, height)) => [x, y, width, height],
        None => {
            let x = rect[0].min(surface_width);
            let y = rect[1].min(surface_height);
            [x, y, 0, 0]
        }
    }
}

/// Full-surface viewport rectangle.
pub fn full_surface_rect(surface_width: u32, surface_height: u32) -> [u32; 4] {
    [0, 0, surface_width, surface_height]
}

fn usable_viewport_rect(
    rect: [u32; 4],
    surface_width: u32,
    surface_height: u32,
) -> Option<(u32, u32, u32, u32)> {
    if surface_width == 0 || surface_height == 0 {
        return None;
    }
    let x = rect[0].min(surface_width);
    let y = rect[1].min(surface_height);
    let max_w = surface_width.saturating_sub(x);
    let max_h = surface_height.saturating_sub(y);
    let width = rect[2].min(max_w);
    let height = rect[3].min(max_h);
    if width == 0 || height == 0 {
        None
    } else {
        Some((x, y, width, height))
    }
}

/// Host hook invoked after the clear pass and before the egui overlay.
///
/// Downstream apps implement this to draw 3D content without taking ownership
/// of windowing or egui presentation. Implementations should call
/// [`ViewportFrame::apply_viewport`] on their render pass and skip drawing when
/// it returns `false`.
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
    fn paint(&mut self, _encoder: &mut CommandEncoder, frame: &ViewportFrame<'_>) {
        // Hosts call `frame.apply_viewport` on their own render pass. This
        // placeholder only skips empty rectangles; the clear pass already
        // filled the swapchain.
        if frame.viewport_rect[2] == 0 || frame.viewport_rect[3] == 0 {}
    }
}
