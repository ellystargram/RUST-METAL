//! Error types for the application core.

use thiserror::Error;

/// Failures raised by dispatch, history, and module registration.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// No handler is registered for the requested action.
    #[error("unknown action `{0}`")]
    UnknownAction(String),
    /// A command handler rejected the action.
    #[error("command `{action}` failed: {reason}")]
    CommandFailed {
        /// Action that failed.
        action: String,
        /// Human-readable failure reason.
        reason: String,
    },
    /// Undo was requested with an empty undo stack.
    #[error("nothing to undo")]
    NothingToUndo,
    /// Redo was requested with an empty redo stack.
    #[error("nothing to redo")]
    NothingToRedo,
    /// A module with the same id is already registered.
    #[error("module `{0}` is already registered")]
    DuplicateModule(String),
    /// The requested module is not registered.
    #[error("module `{0}` is not registered")]
    UnknownModule(String),
    /// A module hook returned an error.
    #[error("module `{module}` failed: {reason}")]
    ModuleFailed {
        /// Module that failed.
        module: String,
        /// Human-readable failure reason.
        reason: String,
    },
    /// The requested document kind is not registered.
    #[error("document kind `{0}` is not registered")]
    UnknownDocumentKind(String),
    /// The requested tab id is not open.
    #[error("tab `{0}` is not open")]
    UnknownTab(String),
    /// A 1-based tab index is outside the open tab strip.
    #[error("tab index `{0}` is out of range")]
    TabIndexOutOfRange(usize),
}
