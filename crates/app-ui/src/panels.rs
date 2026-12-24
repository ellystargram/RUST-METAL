//! Dockable panel slot layout.

/// One dockable panel slot.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelSlot {
    /// Title shown in the panel header.
    pub title: String,
    /// Whether the slot is currently visible.
    pub visible: bool,
    /// Preferred size in points.
    pub size: f32,
}

impl PanelSlot {
    /// Create a visible slot.
    pub fn new(title: impl Into<String>, size: f32) -> Self {
        Self {
            title: title.into(),
            visible: true,
            size,
        }
    }
}

/// Left / right / bottom dock slots around the host central viewport.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelLayout {
    /// Left project-style slot.
    pub left: PanelSlot,
    /// Right inspector-style slot.
    pub right: PanelSlot,
    /// Bottom slot (hidden by default).
    pub bottom: PanelSlot,
}

impl PanelLayout {
    /// Default office-shell layout.
    pub fn foundation_default() -> Self {
        Self {
            left: PanelSlot::new("Project", 220.0),
            right: PanelSlot::new("Inspector", 240.0),
            bottom: PanelSlot {
                title: "Output".into(),
                visible: false,
                size: 140.0,
            },
        }
    }
}

impl Default for PanelLayout {
    fn default() -> Self {
        Self::foundation_default()
    }
}
