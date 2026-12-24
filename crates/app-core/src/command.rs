//! Named command dispatch.

use std::collections::HashMap;

use crate::action::{Action, ActionId};
use crate::error::CoreError;
use crate::history::HistoryEntry;
use crate::state::AppState;

/// Result of a successful command invocation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandOutcome {
    /// Optional status text for the shell status bar.
    pub status: Option<String>,
    /// When set, the shell should request application exit.
    pub quit: bool,
    /// Optional undo record produced by the command.
    pub history: Option<HistoryEntry>,
}

impl CommandOutcome {
    /// Empty successful outcome.
    pub fn ok() -> Self {
        Self::default()
    }

    /// Outcome with a status-bar message.
    pub fn status(message: impl Into<String>) -> Self {
        Self {
            status: Some(message.into()),
            ..Self::default()
        }
    }
}

/// Handler invoked for a registered action id.
pub type CommandHandler =
    Box<dyn FnMut(&Action, &mut AppState) -> Result<CommandOutcome, CoreError> + Send>;

/// Maps [`ActionId`] values onto command handlers.
#[derive(Default)]
pub struct CommandDispatcher {
    handlers: HashMap<String, CommandHandler>,
}

impl CommandDispatcher {
    /// Empty dispatcher.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register or replace a handler for `id`.
    pub fn register(
        &mut self,
        id: impl Into<ActionId>,
        handler: impl FnMut(&Action, &mut AppState) -> Result<CommandOutcome, CoreError>
        + Send
        + 'static,
    ) {
        self.handlers
            .insert(id.into().as_str().to_owned(), Box::new(handler));
    }

    /// Returns true when a handler exists for `id`.
    pub fn contains(&self, id: &str) -> bool {
        self.handlers.contains_key(id)
    }

    /// Number of registered handlers.
    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    /// True when no handlers are registered.
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    /// Invoke the handler for `action`.
    pub fn dispatch(
        &mut self,
        action: &Action,
        state: &mut AppState,
    ) -> Result<CommandOutcome, CoreError> {
        let id = action.id().as_str();
        let handler = self
            .handlers
            .get_mut(id)
            .ok_or_else(|| CoreError::UnknownAction(id.to_owned()))?;
        handler(action, state)
    }
}
