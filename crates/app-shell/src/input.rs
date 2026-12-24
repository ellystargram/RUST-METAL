//! Focus and pointer gating helpers for host viewport navigation.

/// True when global non-editing shortcuts and 3D navigation keys must be ignored.
pub fn suppress_global_shortcuts(egui_wants_keyboard_input: bool) -> bool {
    egui_wants_keyboard_input
}

/// Clear sticky Alt/Option state when the window loses focus.
///
/// `Alt+Tab` can drop the window before a `ModifiersChanged` release arrives.
/// Leaving `alt_held` true would swallow ordinary typing after focus returns.
pub fn reset_alt_held_on_focus(focused: bool, alt_held: &mut bool) {
    if !focused {
        *alt_held = false;
    }
}

/// Pointer sample used to decide whether a drag may drive the host viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerSample {
    /// Pointer x in physical pixels.
    pub x: f32,
    /// Pointer y in physical pixels.
    pub y: f32,
}

/// True when `point` lies inside a physical `[x, y, width, height]` rectangle.
pub fn point_in_rect(point: PointerSample, rect: [u32; 4]) -> bool {
    if rect[2] == 0 || rect[3] == 0 {
        return false;
    }
    let x = point.x;
    let y = point.y;
    x >= rect[0] as f32
        && y >= rect[1] as f32
        && x < (rect[0] + rect[2]) as f32
        && y < (rect[1] + rect[3]) as f32
}

/// Gate wheel/pinch/orbit so they reach the host viewport only when allowed.
///
/// A drag must have started inside `viewport_rect`, the current pointer must
/// still be eligible, and floating chrome/popups must not own the pointer.
pub fn viewport_navigation_allowed(
    viewport_rect: [u32; 4],
    pointer: PointerSample,
    drag_started_in_viewport: bool,
    chrome_owns_pointer: bool,
    is_drag: bool,
) -> bool {
    if chrome_owns_pointer {
        return false;
    }
    if !point_in_rect(pointer, viewport_rect) {
        return false;
    }
    if is_drag && !drag_started_in_viewport {
        return false;
    }
    true
}

/// Tracks whether the current pointer drag began inside the viewport.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewportDragGate {
    drag_started_in_viewport: bool,
    dragging: bool,
}

impl ViewportDragGate {
    /// Empty gate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a press. `in_viewport` is true when the press landed in the host rect
    /// and chrome did not own the pointer.
    pub fn on_press(&mut self, in_viewport: bool, chrome_owns_pointer: bool) {
        self.dragging = true;
        self.drag_started_in_viewport = in_viewport && !chrome_owns_pointer;
    }

    /// Clear the drag on release.
    pub fn on_release(&mut self) {
        self.dragging = false;
        self.drag_started_in_viewport = false;
    }

    /// True while a viewport-originated drag is active.
    pub fn drag_started_in_viewport(&self) -> bool {
        self.dragging && self.drag_started_in_viewport
    }

    /// True while any pointer drag is active.
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }
}
