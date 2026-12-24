//! Named actions that flow from UI chrome into the core dispatcher.

use std::fmt;

/// Stable identifier for a command or UI action (`file.save`, `edit.undo`, …).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActionId(String);

impl ActionId {
    /// Create an action id from any string-like value.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the raw identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for ActionId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for ActionId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// Optional payload attached to an [`Action`].
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ActionValue {
    /// No payload.
    #[default]
    None,
    /// Boolean flag.
    Bool(bool),
    /// Integer payload.
    Integer(i64),
    /// Floating-point payload.
    Float(f64),
    /// UTF-8 text payload.
    Text(String),
}

/// A dispatched action: a stable id plus an optional payload.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    id: ActionId,
    value: ActionValue,
}

impl Action {
    /// Create an action with no payload.
    pub fn new(id: impl Into<ActionId>) -> Self {
        Self {
            id: id.into(),
            value: ActionValue::None,
        }
    }

    /// Create an action with a payload.
    pub fn with_value(id: impl Into<ActionId>, value: ActionValue) -> Self {
        Self {
            id: id.into(),
            value,
        }
    }

    /// Action identifier.
    pub fn id(&self) -> &ActionId {
        &self.id
    }

    /// Action payload.
    pub fn value(&self) -> &ActionValue {
        &self.value
    }
}

/// Well-known shell action ids shared by the demo host and downstream apps.
pub mod ids {
    /// Undo the last recorded command.
    pub const EDIT_UNDO: &str = "edit.undo";
    /// Redo the last undone command.
    pub const EDIT_REDO: &str = "edit.redo";
    /// Toggle the inspector panel.
    pub const VIEW_TOGGLE_INSPECTOR: &str = "view.toggle_inspector";
    /// Toggle the project panel.
    pub const VIEW_TOGGLE_PROJECT: &str = "view.toggle_project";
    /// Toggle dark/light theme.
    pub const VIEW_TOGGLE_THEME: &str = "view.toggle_theme";
    /// Increment the demo counter (undoable).
    pub const DEMO_INCREMENT: &str = "demo.increment";
    /// Request application exit.
    pub const APP_QUIT: &str = "app.quit";
}
