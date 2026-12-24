//! Hover-peek edge drawer state machine.

/// Collapse delay after the pointer leaves, in seconds (~200–300ms).
pub const COLLAPSE_DELAY_SECS: f64 = 0.25;

/// Which edge a drawer occupies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DrawerSide {
    /// Left layer/structure drawer.
    Left,
    /// Right inspector drawer.
    Right,
}

/// Hover-peek drawer with pin, focus lock, and 3D-drag suppression.
#[derive(Clone, Debug, PartialEq)]
pub struct HoverPeekDrawer {
    /// Edge this drawer belongs to.
    pub side: DrawerSide,
    /// Pinned open.
    pub pinned: bool,
    /// Currently expanded.
    pub expanded: bool,
    /// Time at which a pending collapse should fire.
    collapse_at: Option<f64>,
}

impl HoverPeekDrawer {
    /// Collapsed drawer on `side`.
    pub fn new(side: DrawerSide) -> Self {
        Self {
            side,
            pinned: false,
            expanded: false,
            collapse_at: None,
        }
    }

    /// Toggle the pin. Pinning expands the drawer.
    pub fn toggle_pin(&mut self) {
        self.pinned = !self.pinned;
        if self.pinned {
            self.expanded = true;
            self.collapse_at = None;
        }
    }

    /// Advance the state machine.
    ///
    /// `hovering` is true when the pointer is over the edge tab or the open panel.
    /// `locked` is true while a field is focused or a dropdown is open.
    /// `viewport_drag` ignores hover so 3D drags do not pop the drawer out.
    pub fn update(&mut self, hovering: bool, locked: bool, viewport_drag: bool, now: f64) {
        if self.pinned || locked {
            self.expanded = true;
            self.collapse_at = None;
            return;
        }
        if viewport_drag {
            return;
        }
        if hovering {
            self.expanded = true;
            self.collapse_at = None;
            return;
        }
        if self.expanded {
            match self.collapse_at {
                None => self.collapse_at = Some(now + COLLAPSE_DELAY_SECS),
                Some(deadline) if now >= deadline => {
                    self.expanded = false;
                    self.collapse_at = None;
                }
                Some(_) => {}
            }
        }
    }
}

/// Left and right hover-peek drawers.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawerLayout {
    /// Left drawer.
    pub left: HoverPeekDrawer,
    /// Right drawer.
    pub right: HoverPeekDrawer,
}

impl Default for DrawerLayout {
    fn default() -> Self {
        Self {
            left: HoverPeekDrawer::new(DrawerSide::Left),
            right: HoverPeekDrawer::new(DrawerSide::Right),
        }
    }
}
