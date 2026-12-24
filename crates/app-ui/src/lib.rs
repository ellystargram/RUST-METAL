//! egui shell chrome for RUST-METAL hosts.
//!
//! This crate draws menus, toolbars, dockable panel slots, and a status bar.
//! It depends on `app-core` action ids and on `egui`, and stays decoupled from
//! `wgpu`, `winit`, and host document internals.

#![deny(missing_docs)]

mod menu;
mod panels;
mod shortcuts;
mod status;
mod theme;
mod toolbar;

pub use menu::{MenuBarModel, MenuItem};
pub use panels::{PanelLayout, PanelSlot};
pub use shortcuts::{Shortcut, ShortcutRegistry};
pub use status::StatusBarModel;
pub use theme::{ThemeKind, ThemeRegistry};
pub use toolbar::{ToolbarItem, ToolbarModel};

use app_core::Action;
use egui::{Context, Ui};

/// Mutable chrome state owned by the shell runner or a host app.
#[derive(Clone, Debug)]
pub struct ShellChrome {
    /// Top menu model.
    pub menu: MenuBarModel,
    /// Toolbar model.
    pub toolbar: ToolbarModel,
    /// Dockable panel visibility.
    pub panels: PanelLayout,
    /// Status bar model.
    pub status: StatusBarModel,
    /// Active theme.
    pub theme: ThemeKind,
    /// Keyboard shortcuts mapped onto action ids.
    pub shortcuts: ShortcutRegistry,
    /// Actions emitted by chrome widgets during the last frame.
    pending_actions: Vec<Action>,
}

impl Default for ShellChrome {
    fn default() -> Self {
        Self::foundation_default()
    }
}

impl ShellChrome {
    /// Default chrome used by the RUST-METAL demo and as a starting point for hosts.
    pub fn foundation_default() -> Self {
        let mut shortcuts = ShortcutRegistry::new();
        shortcuts.bind(Shortcut::ctrl("z"), app_core::action::ids::EDIT_UNDO);
        shortcuts.bind(Shortcut::ctrl_shift("z"), app_core::action::ids::EDIT_REDO);
        shortcuts.bind(Shortcut::ctrl("y"), app_core::action::ids::EDIT_REDO);
        shortcuts.bind(
            Shortcut::ctrl("i"),
            app_core::action::ids::VIEW_TOGGLE_INSPECTOR,
        );
        shortcuts.bind(
            Shortcut::ctrl("b"),
            app_core::action::ids::VIEW_TOGGLE_PROJECT,
        );
        shortcuts.bind(
            Shortcut::ctrl("t"),
            app_core::action::ids::VIEW_TOGGLE_THEME,
        );

        Self {
            menu: MenuBarModel::foundation_default(),
            toolbar: ToolbarModel::foundation_default(),
            panels: PanelLayout::foundation_default(),
            status: StatusBarModel::new("Ready"),
            theme: ThemeKind::Dark,
            shortcuts,
            pending_actions: Vec::new(),
        }
    }

    /// Drain actions produced by menus, toolbar buttons, or shortcuts.
    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.pending_actions)
    }

    /// Queue an action for the host/core to dispatch after the frame.
    pub fn emit(&mut self, action: Action) {
        self.pending_actions.push(action);
    }

    /// Apply a chrome-local action (panel/theme toggles) and return whether it was consumed.
    pub fn apply_chrome_action(&mut self, action: &Action) -> bool {
        match action.id().as_str() {
            app_core::action::ids::VIEW_TOGGLE_INSPECTOR => {
                self.panels.right.visible = !self.panels.right.visible;
                true
            }
            app_core::action::ids::VIEW_TOGGLE_PROJECT => {
                self.panels.left.visible = !self.panels.left.visible;
                true
            }
            app_core::action::ids::VIEW_TOGGLE_THEME => {
                self.theme = self.theme.toggled();
                true
            }
            _ => false,
        }
    }
}

/// Draw the standard shell chrome and invoke `content` for the host viewport.
pub fn draw_shell(ui: &mut Ui, chrome: &mut ShellChrome, mut content: impl FnMut(&mut Ui)) {
    ThemeRegistry::apply(ui.ctx(), chrome.theme);
    collect_shortcuts(ui.ctx(), chrome);

    egui::Panel::top("rm.menu").show(ui, |ui| {
        chrome.menu.ui(ui, &mut chrome.pending_actions);
    });
    egui::Panel::top("rm.toolbar")
        .resizable(false)
        .show(ui, |ui| {
            chrome.toolbar.ui(ui, &mut chrome.pending_actions);
        });
    egui::Panel::bottom("rm.status")
        .resizable(false)
        .show(ui, |ui| {
            chrome.status.ui(ui);
        });
    if chrome.panels.left.visible {
        egui::Panel::left("rm.left")
            .resizable(true)
            .default_size(chrome.panels.left.size)
            .show(ui, |ui| {
                ui.heading(&chrome.panels.left.title);
                ui.separator();
                ui.label("Host panel slot");
            });
    }
    if chrome.panels.right.visible {
        egui::Panel::right("rm.right")
            .resizable(true)
            .default_size(chrome.panels.right.size)
            .show(ui, |ui| {
                ui.heading(&chrome.panels.right.title);
                ui.separator();
                ui.label("Inspector slot");
            });
    }
    if chrome.panels.bottom.visible {
        egui::Panel::bottom("rm.bottom_panel")
            .resizable(true)
            .default_size(chrome.panels.bottom.size)
            .show(ui, |ui| {
                ui.heading(&chrome.panels.bottom.title);
            });
    }
    egui::CentralPanel::default().show(ui, |ui| {
        content(ui);
    });
}

fn collect_shortcuts(ctx: &Context, chrome: &mut ShellChrome) {
    ctx.input(|input| {
        for shortcut in chrome.shortcuts.iter() {
            if input.key_pressed(shortcut.key) && modifiers_match(input.modifiers, shortcut) {
                chrome
                    .pending_actions
                    .push(Action::new(shortcut.action.clone()));
            }
        }
    });
}

fn modifiers_match(mods: egui::Modifiers, shortcut: &Shortcut) -> bool {
    mods.command == shortcut.command && mods.shift == shortcut.shift && mods.alt == shortcut.alt
}

/// Run one headless egui frame. Useful for unit tests without a window.
pub fn run_headless_frame(ctx: &Context, chrome: &mut ShellChrome) {
    let output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_shell(ui, chrome, |ui| {
            ui.label("headless");
        });
    });
    output.drop_without_applying_deltas();
}
