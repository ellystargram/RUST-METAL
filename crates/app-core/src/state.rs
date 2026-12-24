//! Application state bag and the [`AppCore`] facade.

use std::collections::BTreeMap;

use tracing::{debug, instrument};

use crate::action::Action;
use crate::command::{CommandDispatcher, CommandOutcome};
use crate::error::CoreError;
use crate::history::{History, HistoryEntry, UndoStack};
use crate::module::{AppModule, ModuleRegistry};

/// Domain-agnostic key/value state shared by modules and commands.
///
/// Host apps such as `IDEA` keep their document model beside this bag; the
/// foundation uses it for shell-visible values (counters, flags, labels).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppState {
    values: BTreeMap<String, String>,
    revision: u64,
}

impl AppState {
    /// Empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Current mutation revision. Incremented on every successful write.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Read a string value.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Insert or replace a string value and bump the revision.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
        self.revision = self.revision.saturating_add(1);
    }

    /// Remove a key if present and bump the revision.
    pub fn remove(&mut self, key: &str) -> Option<String> {
        let removed = self.values.remove(key);
        if removed.is_some() {
            self.revision = self.revision.saturating_add(1);
        }
        removed
    }

    /// Parse an `i64` stored as text, defaulting to `0` when missing or invalid.
    pub fn get_i64(&self, key: &str) -> i64 {
        self.get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    /// Store an integer as text.
    pub fn set_i64(&mut self, key: impl Into<String>, value: i64) {
        self.set(key, value.to_string());
    }
}

/// Facade that owns state, dispatch, history, and registered modules.
pub struct AppCore {
    state: AppState,
    dispatcher: CommandDispatcher,
    history: UndoStack,
    modules: ModuleRegistry,
}

impl Default for AppCore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppCore {
    /// Create an empty core with a default history capacity.
    pub fn new() -> Self {
        Self {
            state: AppState::new(),
            dispatcher: CommandDispatcher::new(),
            history: UndoStack::new(128),
            modules: ModuleRegistry::new(),
        }
    }

    /// Shared application state.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Mutable application state.
    pub fn state_mut(&mut self) -> &mut AppState {
        &mut self.state
    }

    /// Command dispatcher.
    pub fn dispatcher(&self) -> &CommandDispatcher {
        &self.dispatcher
    }

    /// Mutable command dispatcher.
    pub fn dispatcher_mut(&mut self) -> &mut CommandDispatcher {
        &mut self.dispatcher
    }

    /// Undo/redo history.
    pub fn history(&self) -> &UndoStack {
        &self.history
    }

    /// Mutable undo/redo history.
    pub fn history_mut(&mut self) -> &mut UndoStack {
        &mut self.history
    }

    /// Registered modules.
    pub fn modules(&self) -> &ModuleRegistry {
        &self.modules
    }

    /// Register a host or foundation module and run its setup hook.
    pub fn register_module(&mut self, module: Box<dyn AppModule>) -> Result<(), CoreError> {
        self.modules
            .register(module, &mut self.dispatcher, &mut self.state)
    }

    /// Dispatch an action through modules, then the command table, recording history.
    #[instrument(skip(self), fields(action = %action.id()))]
    pub fn dispatch(&mut self, action: Action) -> Result<CommandOutcome, CoreError> {
        debug!("dispatching action");
        self.modules.notify(&action, &mut self.state)?;

        let outcome = self.dispatcher.dispatch(&action, &mut self.state)?;
        if let Some(entry) = outcome.history.clone() {
            self.history.push(entry);
        }
        Ok(outcome)
    }

    /// Undo the last recorded command.
    pub fn undo(&mut self) -> Result<HistoryEntry, CoreError> {
        self.history.undo(&mut self.state)
    }

    /// Redo the last undone command.
    pub fn redo(&mut self) -> Result<HistoryEntry, CoreError> {
        self.history.redo(&mut self.state)
    }
}
