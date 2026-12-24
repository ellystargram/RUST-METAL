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
    /// Toggle dark/light theme. Invoked only by the titlebar `[☾]` button.
    pub const VIEW_TOGGLE_THEME: &str = "view.toggle_theme";
    /// Increment the demo counter (undoable).
    pub const DEMO_INCREMENT: &str = "demo.increment";
    /// Request application exit.
    pub const APP_QUIT: &str = "app.quit";

    /// Open a new launcher tab.
    pub const TAB_NEW_LAUNCHER: &str = "tab.new_launcher";
    /// Close the active tab, falling back to a launcher when none remain.
    pub const TAB_CLOSE_ACTIVE: &str = "tab.close_active";
    /// Activate the next tab, wrapping at the end.
    pub const TAB_NEXT: &str = "tab.next";
    /// Activate the previous tab, wrapping at the start.
    pub const TAB_PREV: &str = "tab.prev";
    /// Activate a tab by 1-based index (`ActionValue::Integer`).
    pub const TAB_ACTIVATE_INDEX: &str = "tab.activate_index";
    /// Create a document from the launcher (`ActionValue::Text` kind id).
    pub const DOC_CREATE: &str = "doc.create";
    /// Toggle viewport roll lock.
    pub const VIEW_TOGGLE_ROLL_LOCK: &str = "view.toggle_roll_lock";
    /// Reset viewport roll to the horizon without changing lock state.
    pub const VIEW_RESET_ROLL: &str = "view.reset_roll";
    /// Nudge the stacked layer/index upward (`Alt+Up`).
    pub const VIEW_NUDGE_LAYER_UP: &str = "view.nudge_layer_up";
    /// Nudge the stacked layer/index downward (`Alt+Down`).
    pub const VIEW_NUDGE_LAYER_DOWN: &str = "view.nudge_layer_down";
    /// Step roll counter-clockwise (`Alt+Q`) when roll is unlocked.
    pub const VIEW_ROLL_CCW: &str = "view.roll_ccw";
    /// Step roll clockwise (`Alt+E`) when roll is unlocked.
    pub const VIEW_ROLL_CW: &str = "view.roll_cw";
    /// Frame the current selection in the viewport (`Alt+F`).
    pub const VIEW_FIT_SELECTION: &str = "view.fit_selection";
    /// Pin or unpin the left hover-peek drawer.
    pub const VIEW_PIN_LEFT_DRAWER: &str = "view.pin_left_drawer";
    /// Pin or unpin the right hover-peek drawer.
    pub const VIEW_PIN_RIGHT_DRAWER: &str = "view.pin_right_drawer";
}
