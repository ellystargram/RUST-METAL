//! Command dispatch, undo/redo, and module-boundary tests.

use app_core::{
    Action, AppCore, AppModule, AppState, CommandDispatcher, CommandOutcome, CoreError, History,
    HistoryEntry, ModuleId, ModuleOutcome, ModuleRegistry, UndoStack,
};

struct CounterModule;

impl AppModule for CounterModule {
    fn id(&self) -> ModuleId {
        ModuleId::new("counter")
    }

    fn register(
        &mut self,
        dispatcher: &mut CommandDispatcher,
        state: &mut AppState,
    ) -> Result<(), CoreError> {
        state.set_i64("counter", 0);
        dispatcher.register("demo.increment", |_action, state| {
            let before = state.get("counter").map(str::to_owned);
            let next = state.get_i64("counter") + 1;
            state.set_i64("counter", next);
            let after = state.get("counter").map(str::to_owned);
            let mut outcome = CommandOutcome::status(format!("counter={next}"));
            outcome.history = Some(HistoryEntry::replace_value(
                "increment",
                "counter",
                before,
                after,
            ));
            Ok(outcome)
        });
        Ok(())
    }
}

struct GateModule {
    seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl AppModule for GateModule {
    fn id(&self) -> ModuleId {
        ModuleId::new("gate")
    }

    fn register(
        &mut self,
        _dispatcher: &mut CommandDispatcher,
        _state: &mut AppState,
    ) -> Result<(), CoreError> {
        Ok(())
    }

    fn on_action(
        &mut self,
        action: &Action,
        _state: &mut AppState,
    ) -> Result<ModuleOutcome, CoreError> {
        self.seen
            .lock()
            .expect("lock")
            .push(action.id().as_str().to_owned());
        if action.id().as_str() == "blocked" {
            Ok(ModuleOutcome::stop())
        } else {
            Ok(ModuleOutcome::propagate())
        }
    }
}

#[test]
fn dispatch_unknown_action_fails() {
    let mut core = AppCore::new();
    let err = core.dispatch(Action::new("missing")).unwrap_err();
    assert_eq!(err, CoreError::UnknownAction("missing".into()));
}

#[test]
fn dispatch_runs_registered_handler_and_records_history() {
    let mut core = AppCore::new();
    core.register_module(Box::new(CounterModule)).unwrap();

    let outcome = core.dispatch(Action::new("demo.increment")).unwrap();
    assert_eq!(outcome.status.as_deref(), Some("counter=1"));
    assert_eq!(core.state().get_i64("counter"), 1);
    assert!(core.history().can_undo());
}

#[test]
fn undo_and_redo_restore_counter() {
    let mut core = AppCore::new();
    core.register_module(Box::new(CounterModule)).unwrap();
    core.dispatch(Action::new("demo.increment")).unwrap();
    core.dispatch(Action::new("demo.increment")).unwrap();
    assert_eq!(core.state().get_i64("counter"), 2);

    core.undo().unwrap();
    assert_eq!(core.state().get_i64("counter"), 1);
    core.undo().unwrap();
    assert_eq!(core.state().get_i64("counter"), 0);
    assert!(matches!(core.undo(), Err(CoreError::NothingToUndo)));

    core.redo().unwrap();
    assert_eq!(core.state().get_i64("counter"), 1);
    core.redo().unwrap();
    assert_eq!(core.state().get_i64("counter"), 2);
    assert!(matches!(core.redo(), Err(CoreError::NothingToRedo)));
}

#[test]
fn new_dispatch_clears_redo_stack() {
    let mut core = AppCore::new();
    core.register_module(Box::new(CounterModule)).unwrap();
    core.dispatch(Action::new("demo.increment")).unwrap();
    core.undo().unwrap();
    assert!(core.history().can_redo());
    core.dispatch(Action::new("demo.increment")).unwrap();
    assert!(!core.history().can_redo());
}

#[test]
fn history_capacity_drops_oldest_entries() {
    let mut stack = UndoStack::new(2);
    let mut state = AppState::new();
    for i in 1..=3 {
        let before = state.get("n").map(str::to_owned);
        state.set_i64("n", i);
        let after = state.get("n").map(str::to_owned);
        stack.push(HistoryEntry::replace_value(
            format!("set-{i}"),
            "n",
            before,
            after,
        ));
    }
    assert_eq!(stack.undo_len(), 2);
    stack.undo(&mut state).unwrap();
    stack.undo(&mut state).unwrap();
    assert_eq!(state.get_i64("n"), 1);
    assert!(matches!(
        stack.undo(&mut state),
        Err(CoreError::NothingToUndo)
    ));
}

#[test]
fn duplicate_module_registration_is_rejected() {
    let mut core = AppCore::new();
    core.register_module(Box::new(CounterModule)).unwrap();
    let err = core.register_module(Box::new(CounterModule)).unwrap_err();
    assert_eq!(err, CoreError::DuplicateModule("counter".into()));
}

#[test]
fn modules_observe_actions_and_can_stop_propagation() {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut registry = ModuleRegistry::new();
    let mut dispatcher = CommandDispatcher::new();
    let mut state = AppState::new();
    registry
        .register(
            Box::new(GateModule {
                seen: std::sync::Arc::clone(&seen),
            }),
            &mut dispatcher,
            &mut state,
        )
        .unwrap();

    registry
        .notify(&Action::new("demo.increment"), &mut state)
        .unwrap();
    registry
        .notify(&Action::new("blocked"), &mut state)
        .unwrap();
    assert_eq!(
        seen.lock().unwrap().as_slice(),
        ["demo.increment", "blocked"]
    );
}

#[test]
fn command_handler_error_is_surfaceable() {
    let mut dispatcher = CommandDispatcher::new();
    dispatcher.register("fail", |_action, _state| {
        Err(CoreError::CommandFailed {
            action: "fail".into(),
            reason: "nope".into(),
        })
    });
    let mut state = AppState::new();
    let err = dispatcher
        .dispatch(&Action::new("fail"), &mut state)
        .unwrap_err();
    assert_eq!(
        err,
        CoreError::CommandFailed {
            action: "fail".into(),
            reason: "nope".into(),
        }
    );
}
