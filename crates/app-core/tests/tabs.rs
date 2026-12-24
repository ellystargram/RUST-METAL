//! Domain-neutral tab, document-kind, and action-id tests.

use app_core::{
    AccentColor, Action, DocumentCapabilities, DocumentKindDescriptor, DocumentKindId, History,
    HistoryEntry, TabKind, TabWorkspace, ViewportMode, action::ids,
};

fn demo_kind() -> DocumentKindDescriptor {
    DocumentKindDescriptor::new(
        "demo",
        "Demo",
        "icon.demo",
        "Foundation demo document",
        AccentColor::new("#059669", "#34D399"),
    )
    .with_capabilities(DocumentCapabilities::custom_3d())
}

#[test]
fn well_known_action_ids_match_spec() {
    assert_eq!(ids::TAB_NEW_LAUNCHER, "tab.new_launcher");
    assert_eq!(ids::TAB_CLOSE_ACTIVE, "tab.close_active");
    assert_eq!(ids::TAB_NEXT, "tab.next");
    assert_eq!(ids::TAB_PREV, "tab.prev");
    assert_eq!(ids::TAB_ACTIVATE_INDEX, "tab.activate_index");
    assert_eq!(ids::DOC_CREATE, "doc.create");
    assert_eq!(ids::VIEW_TOGGLE_ROLL_LOCK, "view.toggle_roll_lock");
    assert_eq!(ids::VIEW_RESET_ROLL, "view.reset_roll");
    assert_eq!(ids::VIEW_TOGGLE_THEME, "view.toggle_theme");
}

#[test]
fn document_kind_descriptor_carries_accent_and_viewport() {
    let kind = demo_kind();
    assert_eq!(kind.id, DocumentKindId::from("demo"));
    assert_eq!(kind.accent_color.for_theme(false), "#059669");
    assert_eq!(kind.accent_color.for_theme(true), "#34D399");
    assert_eq!(kind.capabilities.viewport, ViewportMode::Custom3D);
}

#[test]
fn workspace_starts_with_one_launcher_tab() {
    let workspace = TabWorkspace::new();
    assert_eq!(workspace.len(), 1);
    assert!(matches!(workspace.active().kind(), TabKind::Launcher));
    assert_eq!(workspace.viewport_mode(), ViewportMode::None);
    assert_eq!(workspace.active().title(), "새 문서 만들기");
}

#[test]
fn first_document_replaces_initial_launcher() {
    let mut workspace = TabWorkspace::new();
    workspace.kinds_mut().register(demo_kind());
    let id = workspace
        .create_document(DocumentKindId::from("demo"), "Demo 1")
        .unwrap();
    assert_eq!(workspace.len(), 1);
    assert_eq!(workspace.active().id(), id);
    assert!(matches!(
        workspace.active().kind(),
        TabKind::Document { .. }
    ));
    assert_eq!(workspace.viewport_mode(), ViewportMode::Custom3D);
}

#[test]
fn new_launcher_and_last_tab_fallback() {
    let mut workspace = TabWorkspace::new();
    workspace.kinds_mut().register(demo_kind());
    workspace.open_launcher();
    assert_eq!(workspace.len(), 2);
    workspace.close_active().unwrap();
    assert_eq!(workspace.len(), 1);
    workspace.close_active().unwrap();
    assert_eq!(workspace.len(), 1);
    assert!(matches!(workspace.active().kind(), TabKind::Launcher));
}

#[test]
fn tab_cycle_index_and_reorder() {
    let mut workspace = TabWorkspace::new();
    workspace.open_launcher();
    workspace.open_launcher();
    assert_eq!(workspace.len(), 3);
    workspace.activate_index(1).unwrap();
    workspace.activate_next();
    assert_eq!(workspace.active_index(), 1);
    workspace.activate_prev();
    assert_eq!(workspace.active_index(), 0);
    workspace.reorder(0, 2).unwrap();
    assert_eq!(workspace.active_index(), 2);
}

#[test]
fn per_tab_history_dirty_selection_and_view_stay_isolated() {
    let mut workspace = TabWorkspace::new();
    workspace.kinds_mut().register(demo_kind());
    workspace
        .create_document(DocumentKindId::from("demo"), "A")
        .unwrap();
    {
        let tab = workspace.active_mut();
        tab.state_mut().set_i64("n", 1);
        tab.push_history(HistoryEntry::replace_value(
            "set",
            "n",
            Some("0".into()),
            Some("1".into()),
        ));
        tab.set_dirty(true);
        tab.set_selection(b"sel-a".to_vec());
        tab.set_view_state(b"cam-a".to_vec());
    }

    workspace.open_launcher();
    workspace
        .create_document(DocumentKindId::from("demo"), "B")
        .unwrap();
    {
        let tab = workspace.active_mut();
        tab.state_mut().set_i64("n", 9);
        tab.push_history(HistoryEntry::replace_value(
            "set",
            "n",
            Some("0".into()),
            Some("9".into()),
        ));
        tab.set_selection(b"sel-b".to_vec());
        tab.set_view_state(b"cam-b".to_vec());
    }

    workspace.activate_index(1).unwrap();
    let first = workspace.active();
    assert_eq!(first.state().get_i64("n"), 1);
    assert!(first.history().can_undo());
    assert!(first.is_dirty());
    assert_eq!(first.selection(), b"sel-a");
    assert_eq!(first.view_state(), b"cam-a");
    assert_eq!(first.display_title(), "A •");

    workspace.activate_index(2).unwrap();
    let second = workspace.active_mut();
    assert_eq!(second.state().get_i64("n"), 9);
    second.undo().unwrap();
    assert_eq!(second.state().get_i64("n"), 0);
    assert_eq!(second.selection(), b"sel-b");

    workspace.activate_index(1).unwrap();
    assert_eq!(workspace.active().state().get_i64("n"), 1);
    assert!(workspace.active().history().can_undo());
}

#[test]
fn unknown_document_kind_is_rejected() {
    let mut workspace = TabWorkspace::new();
    let err = workspace
        .create_document(DocumentKindId::from("missing"), "X")
        .unwrap_err();
    assert_eq!(
        err,
        app_core::CoreError::UnknownDocumentKind("missing".into())
    );
}

#[test]
fn activate_index_action_payload_is_integer() {
    let action = Action::with_value(ids::TAB_ACTIVATE_INDEX, app_core::ActionValue::Integer(2));
    assert_eq!(action.id().as_str(), ids::TAB_ACTIVATE_INDEX);
}
