//! egui shell chrome for RUST-METAL hosts.
//!
//! This crate draws the split titlebar and tab bar, launcher, floating glass
//! islands, and theme/shortcut registries. It depends on `app-core` action ids
//! and on `egui`, and stays decoupled from `wgpu`, `winit`, and host internals.
//! Korean UI text uses an OS font when one is readable, otherwise the bundled
//! Pretendard Regular fallback. Hosts should call [`install_fonts`] once on the
//! egui context at startup.

#![deny(missing_docs)]

mod chrome;
mod drawers;
mod fonts;
mod glass;
mod hover_pan;
mod launcher;
mod menu;
mod panels;
mod pills;
mod ribbon;
mod shortcuts;
mod status;
mod theme;
mod toolbar;

pub use chrome::{ShellFrameOutput, WindowChromeRequest, tab_uses_accent};
pub use drawers::{COLLAPSE_DELAY_SECS, DrawerLayout, DrawerSide, HoverPeekDrawer};
pub use fonts::{
    BUNDLED_KOREAN_FONT_NAME, FontInstallReport, FontSource, OS_KOREAN_FONT_NAME,
    build_font_definitions, build_font_definitions_with_report, install_fonts,
    system_korean_font_candidates,
};
pub use hover_pan::{DEADZONE_FRACTION, EDGE_FRACTION, hover_pan_delta, pan_hints};
pub use launcher::{
    LauncherLayout, LauncherModel, RecentDocument, RecentViewMode, TemplateCard, cards_for_kind,
    launcher_layout,
};
pub use menu::{MenuBarModel, MenuItem};
pub use panels::{PanelLayout, PanelSlot};
pub use pills::{FormulaPill, StatusPill, StatusPillAction};
pub use ribbon::{RibbonCollapse, RibbonGroup, RibbonIsland};
pub use shortcuts::{
    Shortcut, ShortcutRegistry, alt_held_in_events, bind_foundation_shortcuts, parse_key,
    shortcut_actions_from_events, shortcut_allows_repeat, suppress_alt_text_events,
};
pub use status::StatusBarModel;
pub use theme::{
    ThemeKind, ThemeRegistry, ThemeTokens, parse_hex_color, tokens_for, tokens_for_tab,
};
pub use toolbar::{ToolbarItem, ToolbarModel};

use app_core::{Action, ActionValue, DocumentKindDescriptor, TabWorkspace, ViewportMode};
use egui::{Context, Ui};

use chrome::{tabbar_ui, titlebar_ui, viewport_overlays};
use launcher::launcher_ui;
use shortcuts::bind_foundation_shortcuts as bind_shortcuts;

/// Mutable chrome state owned by the shell runner or a host app.
#[derive(Clone, Debug)]
pub struct ShellChrome {
    /// App menu model shown from the `[☰]` button.
    pub menu: MenuBarModel,
    /// Legacy toolbar model kept for hosts that still populate it.
    pub toolbar: ToolbarModel,
    /// Dockable panel visibility (legacy slots; drawers replace the visual).
    pub panels: PanelLayout,
    /// Status bar model (legacy; status pill is preferred on 3D tabs).
    pub status: StatusBarModel,
    /// Active theme.
    pub theme: ThemeKind,
    /// Keyboard shortcuts mapped onto action ids.
    pub shortcuts: ShortcutRegistry,
    /// Tab workspace. Starts with a single launcher tab.
    pub tabs: TabWorkspace,
    /// Launcher recent documents and templates.
    pub launcher: LauncherModel,
    /// Single-row ribbon island.
    pub ribbon: RibbonIsland,
    /// Hover-panning offset for the expanded ribbon group.
    pub ribbon_offset: f32,
    /// Left/right hover-peek drawers.
    pub drawers: DrawerLayout,
    /// Bottom formula pill.
    pub formula: FormulaPill,
    /// Bottom status/mode pill.
    pub status_pill: StatusPill,
    /// Application name used in the titlebar.
    pub app_name: String,
    /// Actions emitted by chrome widgets during the last frame.
    pub(crate) pending_actions: Vec<Action>,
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
        bind_shortcuts(&mut shortcuts);

        Self {
            menu: MenuBarModel::foundation_default(),
            toolbar: ToolbarModel::foundation_default(),
            panels: PanelLayout::foundation_default(),
            status: StatusBarModel::new("Ready"),
            theme: ThemeKind::Dark,
            shortcuts,
            tabs: TabWorkspace::new(),
            launcher: LauncherModel::default(),
            ribbon: RibbonIsland::new(),
            ribbon_offset: 0.0,
            drawers: DrawerLayout::default(),
            formula: FormulaPill::default(),
            status_pill: StatusPill::default(),
            app_name: "RUST-METAL".into(),
            pending_actions: Vec::new(),
        }
    }

    /// Register a host document kind on the workspace.
    pub fn register_kind(&mut self, descriptor: DocumentKindDescriptor) {
        self.tabs.kinds_mut().register(descriptor);
    }

    /// Titlebar caption: app name plus the active tab title.
    pub fn window_title(&self) -> String {
        let tab = self.tabs.active();
        if tab.kind().is_launcher() {
            self.app_name.clone()
        } else {
            format!("{} - {}", self.app_name, tab.display_title())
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

    /// Apply a chrome-local action (theme, drawer pins, tab lifecycle) and
    /// return whether it was consumed.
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
            app_core::action::ids::VIEW_PIN_LEFT_DRAWER => {
                self.drawers.left.toggle_pin();
                true
            }
            app_core::action::ids::VIEW_PIN_RIGHT_DRAWER => {
                self.drawers.right.toggle_pin();
                true
            }
            app_core::action::ids::TAB_NEW_LAUNCHER => {
                self.tabs.open_launcher();
                true
            }
            app_core::action::ids::TAB_CLOSE_ACTIVE => {
                let _ = self.tabs.close_active();
                true
            }
            app_core::action::ids::TAB_NEXT => {
                self.tabs.activate_next();
                true
            }
            app_core::action::ids::TAB_PREV => {
                self.tabs.activate_prev();
                true
            }
            app_core::action::ids::TAB_ACTIVATE_INDEX => {
                if let ActionValue::Integer(index) = action.value() {
                    let _ = self.tabs.activate_index(*index as usize);
                }
                true
            }
            app_core::action::ids::DOC_CREATE => {
                if let ActionValue::Text(kind) = action.value() {
                    let label = self
                        .tabs
                        .kinds()
                        .get(&app_core::DocumentKindId::from(kind.as_str()))
                        .map(|descriptor| descriptor.label.clone())
                        .unwrap_or_else(|| kind.clone());
                    let count = self
                        .tabs
                        .tabs()
                        .iter()
                        .filter(|tab| matches!(tab.kind(), app_core::TabKind::Document { .. }))
                        .count()
                        + 1;
                    let _ = self.tabs.create_document(
                        app_core::DocumentKindId::from(kind.as_str()),
                        format!("{label} {count}"),
                    );
                }
                true
            }
            _ => false,
        }
    }
}

/// Draw the standard shell chrome and invoke `content` for the host viewport.
pub fn draw_shell(
    ui: &mut Ui,
    chrome: &mut ShellChrome,
    mut content: impl FnMut(&mut Ui),
) -> ShellFrameOutput {
    ThemeRegistry::apply(ui.ctx(), chrome.theme);
    collect_shortcuts(ui.ctx(), chrome);

    let mut output = ShellFrameOutput::default();
    let tokens = tokens_for(chrome);

    egui::Panel::top("rm.titlebar")
        .resizable(false)
        .show(ui, |ui| {
            titlebar_ui(ui, chrome, &mut output);
        });
    egui::Panel::top("rm.tabbar")
        .resizable(false)
        .show(ui, |ui| {
            tabbar_ui(ui, chrome, &tokens, &mut output);
        });

    let viewport_mode = chrome.tabs.viewport_mode();
    let launcher = chrome.tabs.active().kind().is_launcher();

    if launcher || viewport_mode == ViewportMode::None {
        egui::CentralPanel::default().show(ui, |ui| {
            if launcher {
                launcher_ui(
                    ui,
                    &mut chrome.launcher,
                    chrome.tabs.kinds(),
                    &tokens,
                    &mut chrome.pending_actions,
                );
            } else {
                content(ui);
            }
        });
    } else {
        let panel = egui::CentralPanel::default().frame(egui::Frame::NONE);
        let response = panel.show(ui, |ui| {
            content(ui);
        });
        let rect = response.response.rect;
        output.viewport_rect = Some(rect);
        viewport_overlays(ui, chrome, &tokens, rect, &mut output);
    }

    if ui.ctx().is_pointer_over_egui() && output.viewport_rect.is_none() {
        output.chrome_owns_pointer = true;
    }
    output
}

fn collect_shortcuts(ctx: &Context, chrome: &mut ShellChrome) {
    let wants_keyboard_input = ctx.egui_wants_keyboard_input();
    ctx.input(|input| {
        chrome.pending_actions.extend(shortcut_actions_from_events(
            &input.events,
            &chrome.shortcuts,
            wants_keyboard_input,
        ));
    });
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
