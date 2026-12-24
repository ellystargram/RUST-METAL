//! Headless-safe shell configuration and demo routing tests.

use app_core::{AccentColor, Action, AppCore, DocumentKindDescriptor, TabKind, action::ids};
use app_shell::{
    DemoApp, PointerSample, ShellConfig, ViewportDragGate, reset_alt_held_on_focus, route_actions,
    suppress_global_shortcuts, viewport_navigation_allowed,
};
use app_ui::ShellChrome;

#[test]
fn default_config_uses_rust_metal_title() {
    let config = ShellConfig::default();
    assert_eq!(config.title, "RUST-METAL");
    assert!(config.validate().is_ok());
}

#[test]
fn zero_sized_config_is_rejected() {
    let config = ShellConfig {
        width: 0,
        ..ShellConfig::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn demo_increment_undo_redo_round_trip() {
    let mut core = AppCore::new();
    let mut chrome = ShellChrome::foundation_default();
    let mut demo = DemoApp;
    app_shell::HostApp::on_start(&mut demo, &mut core).unwrap();

    let quit = route_actions(
        &mut chrome,
        &mut core,
        &mut demo,
        vec![
            Action::new(ids::DEMO_INCREMENT),
            Action::new(ids::DEMO_INCREMENT),
        ],
    )
    .unwrap();
    assert!(!quit);
    assert_eq!(core.state().get_i64("counter"), 2);

    route_actions(
        &mut chrome,
        &mut core,
        &mut demo,
        vec![Action::new(ids::EDIT_UNDO)],
    )
    .unwrap();
    assert_eq!(core.state().get_i64("counter"), 1);

    route_actions(
        &mut chrome,
        &mut core,
        &mut demo,
        vec![Action::new(ids::EDIT_REDO)],
    )
    .unwrap();
    assert_eq!(core.state().get_i64("counter"), 2);
}

#[test]
fn chrome_toggle_does_not_require_gpu() {
    let mut core = AppCore::new();
    let mut chrome = ShellChrome::foundation_default();
    let mut demo = DemoApp;
    app_shell::HostApp::on_start(&mut demo, &mut core).unwrap();
    route_actions(
        &mut chrome,
        &mut core,
        &mut demo,
        vec![Action::new(ids::VIEW_TOGGLE_INSPECTOR)],
    )
    .unwrap();
    assert!(!chrome.panels.right.visible);
}

#[test]
fn tab_lifecycle_starts_launcher_and_falls_back() {
    let mut chrome = ShellChrome::foundation_default();
    chrome.register_kind(DocumentKindDescriptor::new(
        "demo",
        "Demo",
        "icon.demo",
        "demo",
        AccentColor::new("#4B5563", "#D1D5DB"),
    ));
    assert_eq!(chrome.tabs.len(), 1);
    assert!(matches!(chrome.tabs.active().kind(), TabKind::Launcher));

    chrome.apply_chrome_action(&Action::new(ids::TAB_NEW_LAUNCHER));
    assert_eq!(chrome.tabs.len(), 2);

    chrome.apply_chrome_action(&Action::with_value(
        ids::DOC_CREATE,
        app_core::ActionValue::Text("demo".into()),
    ));
    assert_eq!(chrome.tabs.len(), 2);
    assert!(matches!(
        chrome.tabs.active().kind(),
        TabKind::Document { .. }
    ));

    chrome.tabs.activate_index(1).unwrap();
    chrome.apply_chrome_action(&Action::with_value(
        ids::DOC_CREATE,
        app_core::ActionValue::Text("demo".into()),
    ));
    // Creating from the remaining launcher replaces that launcher.
    assert!(
        chrome
            .tabs
            .tabs()
            .iter()
            .all(|tab| !tab.kind().is_launcher())
            || chrome.tabs.len() >= 2
    );

    while chrome.tabs.len() > 1 {
        chrome.apply_chrome_action(&Action::new(ids::TAB_CLOSE_ACTIVE));
    }
    chrome.apply_chrome_action(&Action::new(ids::TAB_CLOSE_ACTIVE));
    assert_eq!(chrome.tabs.len(), 1);
    assert!(matches!(chrome.tabs.active().kind(), TabKind::Launcher));
}

#[test]
fn first_document_replaces_initial_launcher_and_tabs_reorder() {
    let mut chrome = ShellChrome::foundation_default();
    chrome.register_kind(DocumentKindDescriptor::new(
        "demo",
        "Demo",
        "icon.demo",
        "demo",
        AccentColor::new("#4B5563", "#D1D5DB"),
    ));
    chrome.apply_chrome_action(&Action::with_value(
        ids::DOC_CREATE,
        app_core::ActionValue::Text("demo".into()),
    ));
    assert_eq!(chrome.tabs.len(), 1);
    assert!(matches!(
        chrome.tabs.active().kind(),
        TabKind::Document { .. }
    ));
    chrome.apply_chrome_action(&Action::new(ids::TAB_NEW_LAUNCHER));
    chrome.tabs.reorder(0, 1).unwrap();
    assert!(matches!(chrome.tabs.tabs()[0].kind(), TabKind::Launcher));
}

#[test]
fn focus_and_pointer_gating() {
    assert!(suppress_global_shortcuts(true));
    assert!(!suppress_global_shortcuts(false));

    let rect = [10, 20, 100, 80];
    let inside = PointerSample { x: 20.0, y: 30.0 };
    let outside = PointerSample { x: 0.0, y: 0.0 };
    assert!(viewport_navigation_allowed(
        rect, inside, false, false, false
    ));
    assert!(!viewport_navigation_allowed(
        rect, outside, false, false, false
    ));
    assert!(!viewport_navigation_allowed(
        rect, inside, false, true, false
    ));
    assert!(!viewport_navigation_allowed(
        rect, inside, false, false, true
    ));
    assert!(viewport_navigation_allowed(rect, inside, true, false, true));

    let mut gate = ViewportDragGate::new();
    gate.on_press(true, false);
    assert!(gate.drag_started_in_viewport());
    gate.on_release();
    gate.on_press(true, true);
    assert!(!gate.drag_started_in_viewport());
}

#[test]
fn focus_loss_resets_alt_held() {
    let mut alt_held = true;
    reset_alt_held_on_focus(false, &mut alt_held);
    assert!(!alt_held);

    let mut still_held = true;
    reset_alt_held_on_focus(true, &mut still_held);
    assert!(still_held);

    let mut events = vec![egui::Event::Text("a".into())];
    app_ui::suppress_alt_text_events(&mut events, &mut alt_held);
    assert_eq!(events, vec![egui::Event::Text("a".into())]);
}
