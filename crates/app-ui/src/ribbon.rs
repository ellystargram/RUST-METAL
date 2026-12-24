//! Single-row nested-glass ribbon island state machine.

/// One ribbon group and its option labels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RibbonGroup {
    /// Short group label.
    pub label: String,
    /// Option labels shown when the group is expanded.
    pub options: Vec<String>,
}

impl RibbonGroup {
    /// Create a group.
    pub fn new(label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            label: label.into(),
            options,
        }
    }
}

/// Collapse reasons for the expanded group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RibbonCollapse {
    /// Clicked the expanded group again.
    Reclick,
    /// Inner-layer close control.
    CloseButton,
    /// Escape key.
    Escape,
    /// Empty viewport click.
    EmptyViewport,
}

/// Single-row ribbon: at most one group expanded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RibbonIsland {
    /// Host-supplied groups.
    pub groups: Vec<RibbonGroup>,
    expanded: Option<usize>,
}

impl RibbonIsland {
    /// Empty ribbon.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace groups and collapse any expansion.
    pub fn set_groups(&mut self, groups: Vec<RibbonGroup>) {
        self.groups = groups;
        self.expanded = None;
    }

    /// Currently expanded group index.
    pub fn expanded(&self) -> Option<usize> {
        self.expanded
    }

    /// True when a group is expanded.
    pub fn is_expanded(&self) -> bool {
        self.expanded.is_some()
    }

    /// Click a group: expand it, or collapse if it was already expanded.
    pub fn click_group(&mut self, index: usize) {
        if index >= self.groups.len() {
            return;
        }
        if self.expanded == Some(index) {
            self.expanded = None;
        } else {
            self.expanded = Some(index);
        }
    }

    /// Collapse the expanded group.
    pub fn collapse(&mut self, _reason: RibbonCollapse) {
        self.expanded = None;
    }
}
