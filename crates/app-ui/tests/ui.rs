//! Headless egui tests for chrome models and drawing.

use app_core::Action;
use app_ui::{
    PanelLayout, ShellChrome, Shortcut, ShortcutRegistry, ThemeKind, ThemeRegistry,
    run_headless_frame,
};
use egui::Key;

#[test]
fn shortcut_registry_lookup_and_replace() {
    let mut registry = ShortcutRegistry::new();
    registry.bind(Shortcut::ctrl("z"), "edit.undo");
    registry.bind(Shortcut::ctrl("z"), "edit.undo.alt");
    assert_eq!(registry.len(), 1);
    assert_eq!(
        registry.lookup(Key::Z, true, false, false),
        Some("edit.undo.alt")
    );
    assert_eq!(registry.lookup(Key::Z, true, true, false), None);
}

#[test]
fn theme_toggle_flips_kind() {
    assert_eq!(ThemeKind::Dark.toggled(), ThemeKind::Light);
    assert_eq!(ThemeKind::Light.toggled(), ThemeKind::Dark);
    let ctx = egui::Context::default();
    ThemeRegistry::apply(&ctx, ThemeKind::Light);
}

#[test]
fn chrome_actions_toggle_panels_and_theme() {
    let mut chrome = ShellChrome::foundation_default();
    assert!(chrome.panels.left.visible);
    assert!(chrome.apply_chrome_action(&Action::new(app_core::action::ids::VIEW_TOGGLE_PROJECT)));
    assert!(!chrome.panels.left.visible);
    assert!(chrome.apply_chrome_action(&Action::new(app_core::action::ids::VIEW_TOGGLE_THEME)));
    assert_eq!(chrome.theme, ThemeKind::Light);
    assert!(!chrome.apply_chrome_action(&Action::new("demo.increment")));
}

#[test]
fn default_panel_layout_hides_bottom_slot() {
    let layout = PanelLayout::foundation_default();
    assert!(layout.left.visible);
    assert!(layout.right.visible);
    assert!(!layout.bottom.visible);
}

#[test]
fn headless_shell_frame_draws_without_window() {
    let ctx = egui::Context::default();
    let mut chrome = ShellChrome::foundation_default();
    run_headless_frame(&ctx, &mut chrome);
    run_headless_frame(&ctx, &mut chrome);
    assert!(chrome.take_actions().is_empty());
}
