//! Cursor-position hover panning for overflowing single-row strips.

/// Center deadzone occupies this fraction of the strip width.
pub const DEADZONE_FRACTION: f32 = 0.60;
/// Each edge pan band occupies this fraction of the strip width.
pub const EDGE_FRACTION: f32 = 0.20;

/// Signed pan speed in points per second. Negative pans toward the start.
///
/// The middle ~60% is a deadzone. The outer ~20% on each side pans, faster as
/// the pointer approaches the edge.
pub fn hover_pan_delta(pointer_x: f32, left: f32, width: f32, max_speed: f32) -> f32 {
    if width <= 0.0 || !pointer_x.is_finite() || !left.is_finite() {
        return 0.0;
    }
    let t = ((pointer_x - left) / width).clamp(0.0, 1.0);
    let dead_start = EDGE_FRACTION;
    let dead_end = 1.0 - EDGE_FRACTION;
    if t >= dead_start && t <= dead_end {
        0.0
    } else if t < dead_start {
        let intensity = ((dead_start - t) / EDGE_FRACTION).clamp(0.0, 1.0);
        -max_speed * intensity
    } else {
        let intensity = ((t - dead_end) / EDGE_FRACTION).clamp(0.0, 1.0);
        max_speed * intensity
    }
}

/// Which overflow hints to show for a scrolled strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanHints {
    /// Content is clipped on the left.
    pub left: bool,
    /// Content is clipped on the right.
    pub right: bool,
}

/// Compute edge hints from the current offset and content/view widths.
pub fn pan_hints(offset: f32, content_width: f32, view_width: f32) -> PanHints {
    let max_offset = (content_width - view_width).max(0.0);
    PanHints {
        left: offset > 0.5,
        right: offset < max_offset - 0.5,
    }
}

/// Clamp a scroll offset into the valid range.
pub fn clamp_offset(offset: f32, content_width: f32, view_width: f32) -> f32 {
    let max_offset = (content_width - view_width).max(0.0);
    offset.clamp(0.0, max_offset)
}

/// Integrate hover panning and wheel/trackpad deltas into a new offset.
pub fn integrate_pan(
    offset: f32,
    hover_speed: f32,
    wheel_delta: f32,
    dt: f32,
    content_width: f32,
    view_width: f32,
) -> f32 {
    clamp_offset(
        offset + hover_speed * dt.max(0.0) + wheel_delta,
        content_width,
        view_width,
    )
}
