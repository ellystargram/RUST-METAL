//! Menu bar model and drawing.

use app_core::Action;
use egui::Ui;

/// One clickable menu entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// Display label.
    pub label: String,
    /// Action emitted when clicked.
    pub action: String,
    /// Optional shortcut hint shown on the right.
    pub shortcut_hint: Option<String>,
}

impl MenuItem {
    /// Create a menu item.
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            action: action.into(),
            shortcut_hint: None,
        }
    }

    /// Attach a shortcut hint.
    pub fn with_shortcut(mut self, hint: impl Into<String>) -> Self {
        self.shortcut_hint = Some(hint.into());
        self
    }
}

/// Named menu (File, Edit, View, …).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuGroup {
    /// Menu title.
    pub title: String,
    /// Items in the menu.
    pub items: Vec<MenuItem>,
}

/// Top-level menu bar model. Hosts replace or extend this at startup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuBarModel {
    /// Ordered menus.
    pub menus: Vec<MenuGroup>,
}

impl MenuBarModel {
    /// Foundation menus shared by the demo shell.
    pub fn foundation_default() -> Self {
        Self {
            menus: vec![
                MenuGroup {
                    title: "File".into(),
                    items: vec![MenuItem::new("Quit", app_core::action::ids::APP_QUIT)],
                },
                MenuGroup {
                    title: "Edit".into(),
                    items: vec![
                        MenuItem::new("Undo", app_core::action::ids::EDIT_UNDO)
                            .with_shortcut("Ctrl+Z"),
                        MenuItem::new("Redo", app_core::action::ids::EDIT_REDO)
                            .with_shortcut("Ctrl+Y"),
                    ],
                },
                MenuGroup {
                    title: "View".into(),
                    items: vec![
                        MenuItem::new("Project Panel", app_core::action::ids::VIEW_TOGGLE_PROJECT),
                        MenuItem::new(
                            "Inspector Panel",
                            app_core::action::ids::VIEW_TOGGLE_INSPECTOR,
                        ),
                        MenuItem::new("Toggle Theme", app_core::action::ids::VIEW_TOGGLE_THEME),
                    ],
                },
            ],
        }
    }

    /// Draw the menu bar and push clicked actions.
    pub fn ui(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        egui::MenuBar::new().ui(ui, |ui| {
            for menu in &self.menus {
                ui.menu_button(&menu.title, |ui| {
                    for item in &menu.items {
                        let mut label = item.label.clone();
                        if let Some(hint) = &item.shortcut_hint {
                            label = format!("{}    {hint}", item.label);
                        }
                        if ui.button(label).clicked() {
                            actions.push(Action::new(item.action.clone()));
                            ui.close();
                        }
                    }
                });
            }
        });
    }
}
