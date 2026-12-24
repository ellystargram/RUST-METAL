//! Headless egui tests for chrome models, shortcuts, and interaction helpers.

use app_core::{
    AccentColor, Action, DocumentCapabilities, DocumentKindDescriptor, TabKind, action::ids,
};
use app_ui::{
    DrawerSide, HoverPeekDrawer, LauncherLayout, LauncherModel, PanelLayout, RecentDocument,
    RibbonCollapse, RibbonGroup, RibbonIsland, ShellChrome, Shortcut, ShortcutRegistry, ThemeKind,
    ThemeRegistry, cards_for_kind, hover_pan_delta, launcher_layout, parse_key, run_headless_frame,
    shortcut_actions_from_events, shortcut_allows_repeat, suppress_alt_text_events,
    tab_uses_accent, tokens_for, tokens_for_tab,
};
use egui::{Event, ImeEvent, Key, Modifiers};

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
fn foundation_shortcuts_rebind_primary_t_and_drop_theme() {
    let chrome = ShellChrome::foundation_default();
    assert!(!chrome.shortcuts.binds_theme_toggle());
    assert_eq!(
        chrome.shortcuts.lookup(Key::T, true, false, false),
        Some(ids::TAB_NEW_LAUNCHER)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::W, true, false, false),
        Some(ids::TAB_CLOSE_ACTIVE)
    );
    assert_eq!(
        chrome.shortcuts.lookup_control(Key::Tab, false),
        Some(ids::TAB_NEXT)
    );
    assert_eq!(
        chrome.shortcuts.lookup_control(Key::Tab, true),
        Some(ids::TAB_PREV)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::Num1, true, false, false),
        Some(ids::TAB_ACTIVATE_INDEX)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::R, false, false, true),
        Some(ids::VIEW_TOGGLE_ROLL_LOCK)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::R, false, true, true),
        Some(ids::VIEW_RESET_ROLL)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::Q, false, false, true),
        Some(ids::VIEW_ROLL_CCW)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::E, false, false, true),
        Some(ids::VIEW_ROLL_CW)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::F, false, false, true),
        Some(ids::VIEW_FIT_SELECTION)
    );
    assert_eq!(
        chrome.shortcuts.lookup(Key::ArrowUp, false, false, true),
        Some(ids::VIEW_NUDGE_LAYER_UP)
    );
    assert!(
        chrome
            .shortcuts
            .lookup(Key::Num1, false, false, false)
            .is_none()
    );
    assert!(parse_key("F2").is_some());
    assert!(parse_key("Esc").is_some());
    assert!(parse_key("Numpad1").is_none());
}

#[test]
fn parse_key_covers_editing_and_alt_layer() {
    assert_eq!(parse_key("R"), Some(Key::R));
    assert_eq!(parse_key("F"), Some(Key::F));
    assert_eq!(parse_key("E"), Some(Key::E));
    assert_eq!(parse_key("Q"), Some(Key::Q));
    assert_eq!(parse_key("Tab"), Some(Key::Tab));
    assert_eq!(parse_key("Enter"), Some(Key::Enter));
    assert_eq!(parse_key("ArrowLeft"), Some(Key::ArrowLeft));
    assert_eq!(parse_key("9"), Some(Key::Num9));
}

#[test]
fn option_text_events_are_suppressed_while_alt_is_held() {
    let mut events = vec![
        Event::Text("œ".into()),
        Event::Text("®".into()),
        Event::Copy,
    ];
    let mut alt_held = true;
    suppress_alt_text_events(&mut events, &mut alt_held);
    assert_eq!(events, vec![Event::Copy]);
    let mut kept = vec![Event::Text("a".into())];
    let mut alt_released = false;
    suppress_alt_text_events(&mut kept, &mut alt_released);
    assert_eq!(kept.len(), 1);
}

#[test]
fn same_frame_text_before_and_after_option_release() {
    let mut alt_mods = Modifiers::NONE;
    alt_mods.alt = true;
    let mut events = vec![
        Event::ModifiersChanged(alt_mods),
        Event::Text("®".into()),
        Event::Ime(ImeEvent::Commit("®".into())),
        Event::ModifiersChanged(Modifiers::NONE),
        Event::Text("a".into()),
        Event::Ime(ImeEvent::Commit("한".into())),
    ];
    let mut alt_held = false;
    suppress_alt_text_events(&mut events, &mut alt_held);
    assert!(!alt_held);
    assert_eq!(
        events,
        vec![
            Event::ModifiersChanged(alt_mods),
            Event::ModifiersChanged(Modifiers::NONE),
            Event::Text("a".into()),
            Event::Ime(ImeEvent::Commit("한".into())),
        ]
    );
}

#[test]
fn ime_passes_through_when_alt_is_not_held() {
    let mut events = vec![
        Event::Ime(ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        }),
        Event::Ime(ImeEvent::Commit("한".into())),
        Event::Text("한".into()),
    ];
    let original = events.clone();
    let mut alt_held = false;
    suppress_alt_text_events(&mut events, &mut alt_held);
    assert_eq!(events, original);
}

#[test]
fn focus_loss_clears_alt_held_so_later_text_passes() {
    let mut events = vec![Event::WindowFocused(false), Event::Text("a".into())];
    let mut alt_held = true;
    suppress_alt_text_events(&mut events, &mut alt_held);
    assert!(!alt_held);
    assert_eq!(
        events,
        vec![Event::WindowFocused(false), Event::Text("a".into())]
    );
}

#[test]
fn key_repeat_does_not_fire_toggle_or_tab_shortcuts() {
    let chrome = ShellChrome::foundation_default();
    let mut primary = Modifiers::NONE;
    primary.command = true;
    primary.ctrl = true;
    let repeat_new_tab = Event::Key {
        key: Key::T,
        physical_key: Some(Key::T),
        pressed: true,
        repeat: true,
        modifiers: primary,
    };
    let first_new_tab = Event::Key {
        key: Key::T,
        physical_key: Some(Key::T),
        pressed: true,
        repeat: false,
        modifiers: primary,
    };
    assert!(shortcut_actions_from_events(&[repeat_new_tab], &chrome.shortcuts, false).is_empty());
    let actions = shortcut_actions_from_events(&[first_new_tab], &chrome.shortcuts, false);
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].id().as_str(), ids::TAB_NEW_LAUNCHER);

    let mut alt = Modifiers::NONE;
    alt.alt = true;
    let repeat_roll = Event::Key {
        key: Key::R,
        physical_key: Some(Key::R),
        pressed: true,
        repeat: true,
        modifiers: alt,
    };
    assert!(shortcut_actions_from_events(&[repeat_roll], &chrome.shortcuts, false).is_empty());
    assert!(!shortcut_allows_repeat(ids::TAB_NEW_LAUNCHER));
    assert!(!shortcut_allows_repeat(ids::VIEW_TOGGLE_ROLL_LOCK));
    assert!(shortcut_allows_repeat(ids::EDIT_UNDO));
    assert!(shortcut_allows_repeat(ids::VIEW_NUDGE_LAYER_UP));

    let repeat_undo = Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed: true,
        repeat: true,
        modifiers: primary,
    };
    let undo = shortcut_actions_from_events(&[repeat_undo], &chrome.shortcuts, false);
    assert_eq!(undo[0].id().as_str(), ids::EDIT_UNDO);
}

#[test]
fn ctrl_tab_matches_physical_control_without_primary() {
    let shortcut = Shortcut::control("Tab");
    let mut mods = Modifiers::NONE;
    mods.ctrl = true;
    assert!(shortcut.modifiers_match(mods));
    mods.mac_cmd = true;
    mods.command = true;
    assert!(!shortcut.modifiers_match(mods));
}

#[test]
fn hover_pan_deadzone_and_edges() {
    assert_eq!(hover_pan_delta(50.0, 0.0, 100.0, 10.0), 0.0);
    assert_eq!(hover_pan_delta(20.0, 0.0, 100.0, 10.0), 0.0);
    assert!(hover_pan_delta(5.0, 0.0, 100.0, 10.0) < 0.0);
    assert!(hover_pan_delta(95.0, 0.0, 100.0, 10.0) > 0.0);
    assert!(hover_pan_delta(0.0, 0.0, 100.0, 10.0) < hover_pan_delta(10.0, 0.0, 100.0, 10.0));
}

#[test]
fn drawer_collapse_delay_pin_lock_and_drag_ignore() {
    let mut drawer = HoverPeekDrawer::new(DrawerSide::Left);
    drawer.update(true, false, false, 0.0);
    assert!(drawer.expanded);
    drawer.update(false, false, false, 0.10);
    assert!(drawer.expanded);
    drawer.update(false, false, false, 0.40);
    assert!(!drawer.expanded);

    drawer.update(true, false, true, 1.0);
    assert!(!drawer.expanded);

    drawer.update(true, false, false, 1.1);
    drawer.update(false, true, false, 2.0);
    assert!(drawer.expanded);

    drawer.toggle_pin();
    drawer.update(false, false, false, 3.0);
    assert!(drawer.expanded);
    assert!(drawer.pinned);
}

#[test]
fn ribbon_expands_one_group_and_collapses() {
    let mut ribbon = RibbonIsland::new();
    ribbon.set_groups(vec![
        RibbonGroup::new("홈", vec!["붙여넣기".into()]),
        RibbonGroup::new("삽입", vec!["+층".into()]),
    ]);
    ribbon.click_group(1);
    assert_eq!(ribbon.expanded(), Some(1));
    ribbon.click_group(0);
    assert_eq!(ribbon.expanded(), Some(0));
    ribbon.click_group(0);
    assert_eq!(ribbon.expanded(), None);
    ribbon.click_group(1);
    ribbon.collapse(RibbonCollapse::Escape);
    assert!(!ribbon.is_expanded());
    ribbon.click_group(1);
    ribbon.collapse(RibbonCollapse::EmptyViewport);
    assert!(!ribbon.is_expanded());
    ribbon.click_group(1);
    ribbon.collapse(RibbonCollapse::CloseButton);
    assert!(!ribbon.is_expanded());
}

#[test]
fn launcher_branches_on_recent_and_blank_card_is_first() {
    assert_eq!(launcher_layout(true), LauncherLayout::FullWidthCreate);
    match launcher_layout(false) {
        LauncherLayout::Split { recent, create } => {
            assert!((recent - 0.55).abs() < f32::EPSILON);
            assert!((create - 0.45).abs() < f32::EPSILON);
        }
        LauncherLayout::FullWidthCreate => panic!("expected split layout"),
    }
    let mut model = LauncherModel::default();
    model.recent.push(RecentDocument {
        title: "A".into(),
        subtitle: "어제".into(),
        kind: "demo".into(),
    });
    let cards = cards_for_kind(&model, "demo");
    assert_eq!(cards[0].label, "빈 문서");
}

#[test]
fn theme_accent_is_neutral_on_launcher_and_scoped_to_document_tabs() {
    let mut chrome = ShellChrome::foundation_default();
    chrome.register_kind(
        DocumentKindDescriptor::new(
            "demo",
            "Demo",
            "icon.demo",
            "demo",
            AccentColor::new("#059669", "#34D399"),
        )
        .with_capabilities(DocumentCapabilities::custom_3d()),
    );
    let launcher_tokens = tokens_for(&chrome);
    assert!(launcher_tokens.accent.is_none());
    assert!(!tab_uses_accent(
        chrome.tabs.active().kind(),
        &launcher_tokens
    ));

    chrome
        .tabs
        .create_document(app_core::DocumentKindId::from("demo"), "Demo 1")
        .unwrap();
    let doc_tokens = tokens_for(&chrome);
    assert!(doc_tokens.accent.is_some());
    assert!(tab_uses_accent(chrome.tabs.active().kind(), &doc_tokens));
    let light = tokens_for_tab(ThemeKind::Light, chrome.tabs.active().kind(), &chrome.tabs);
    assert_eq!(light.accent, app_ui::parse_hex_color("#059669"));
}

#[test]
fn theme_toggle_flips_kind() {
    assert_eq!(ThemeKind::Dark.toggled(), ThemeKind::Light);
    assert_eq!(ThemeKind::Light.toggled(), ThemeKind::Dark);
    let ctx = egui::Context::default();
    ThemeRegistry::apply(&ctx, ThemeKind::Light);
}

#[test]
fn chrome_actions_toggle_panels_theme_and_tabs() {
    let mut chrome = ShellChrome::foundation_default();
    assert!(chrome.panels.left.visible);
    assert!(chrome.apply_chrome_action(&Action::new(ids::VIEW_TOGGLE_PROJECT)));
    assert!(!chrome.panels.left.visible);
    assert!(chrome.apply_chrome_action(&Action::new(ids::VIEW_TOGGLE_THEME)));
    assert_eq!(chrome.theme, ThemeKind::Light);
    assert!(!chrome.apply_chrome_action(&Action::new("demo.increment")));
    assert_eq!(chrome.tabs.len(), 1);
    chrome.apply_chrome_action(&Action::new(ids::TAB_NEW_LAUNCHER));
    assert_eq!(chrome.tabs.len(), 2);
    chrome.apply_chrome_action(&Action::new(ids::TAB_CLOSE_ACTIVE));
    assert_eq!(chrome.tabs.len(), 1);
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
    assert!(matches!(chrome.tabs.active().kind(), TabKind::Launcher));
}
