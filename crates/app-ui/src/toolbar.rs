//! Toolbar model and drawing.

use app_core::Action;
use egui::Ui;

/// One toolbar button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolbarItem {
    /// Display label.
    pub label: String,
    /// Action emitted when clicked.
    pub action: String,
}

impl ToolbarItem {
    /// Create a toolbar item.
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            action: action.into(),
        }
    }
}

/// Horizontal toolbar model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolbarModel {
    /// Ordered buttons.
    pub items: Vec<ToolbarItem>,
}

impl ToolbarModel {
    /// Foundation toolbar used by the demo shell.
    pub fn foundation_default() -> Self {
        Self {
            items: vec![
                ToolbarItem::new("Undo", app_core::action::ids::EDIT_UNDO),
                ToolbarItem::new("Redo", app_core::action::ids::EDIT_REDO),
                ToolbarItem::new("Increment", app_core::action::ids::DEMO_INCREMENT),
                ToolbarItem::new("Theme", app_core::action::ids::VIEW_TOGGLE_THEME),
            ],
        }
    }

    /// Draw toolbar buttons and push clicked actions.
    pub fn ui(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            for item in &self.items {
                if ui.button(&item.label).clicked() {
                    actions.push(Action::new(item.action.clone()));
                }
            }
        });
    }
}
