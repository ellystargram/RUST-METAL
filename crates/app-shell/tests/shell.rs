//! Headless-safe shell configuration and demo routing tests.

use app_core::{Action, AppCore, action::ids};
use app_shell::{DemoApp, ShellConfig, route_actions};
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
