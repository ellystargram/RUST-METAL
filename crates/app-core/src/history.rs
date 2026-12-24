//! Undo/redo history.

use crate::error::CoreError;
use crate::state::AppState;

/// A reversible mutation recorded after a command succeeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    /// Short label shown in menus or logs.
    pub label: String,
    undo_ops: Vec<StateOp>,
    redo_ops: Vec<StateOp>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum StateOp {
    Set { key: String, value: String },
    Remove { key: String },
}

impl HistoryEntry {
    /// Build an entry that restores `before` on undo and `after` on redo for one key.
    pub fn replace_value(
        label: impl Into<String>,
        key: impl Into<String>,
        before: Option<String>,
        after: Option<String>,
    ) -> Self {
        let key = key.into();
        Self {
            label: label.into(),
            undo_ops: vec![op_for(&key, before)],
            redo_ops: vec![op_for(&key, after)],
        }
    }

    fn apply_undo(&self, state: &mut AppState) {
        apply_ops(state, &self.undo_ops);
    }

    fn apply_redo(&self, state: &mut AppState) {
        apply_ops(state, &self.redo_ops);
    }
}

fn op_for(key: &str, value: Option<String>) -> StateOp {
    match value {
        Some(value) => StateOp::Set {
            key: key.to_owned(),
            value,
        },
        None => StateOp::Remove {
            key: key.to_owned(),
        },
    }
}

fn apply_ops(state: &mut AppState, ops: &[StateOp]) {
    for op in ops {
        match op {
            StateOp::Set { key, value } => state.set(key.clone(), value.clone()),
            StateOp::Remove { key } => {
                state.remove(key);
            }
        }
    }
}

/// Undo/redo interface used by [`crate::AppCore`] and host tests.
pub trait History {
    /// Record a new entry, clearing the redo stack.
    fn push(&mut self, entry: HistoryEntry);
    /// Revert the last entry.
    fn undo(&mut self, state: &mut AppState) -> Result<HistoryEntry, CoreError>;
    /// Re-apply the last undone entry.
    fn redo(&mut self, state: &mut AppState) -> Result<HistoryEntry, CoreError>;
    /// True when undo is available.
    fn can_undo(&self) -> bool;
    /// True when redo is available.
    fn can_redo(&self) -> bool;
}

/// Bounded undo/redo stack.
#[derive(Clone, Debug)]
pub struct UndoStack {
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    capacity: usize,
}

impl UndoStack {
    /// Create a stack that retains at most `capacity` undo entries.
    pub fn new(capacity: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    /// Maximum retained undo entries.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Number of undo entries.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Number of redo entries.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new(128)
    }
}

impl History for UndoStack {
    fn push(&mut self, entry: HistoryEntry) {
        self.redo.clear();
        self.undo.push(entry);
        if self.undo.len() > self.capacity {
            let overflow = self.undo.len() - self.capacity;
            self.undo.drain(0..overflow);
        }
    }

    fn undo(&mut self, state: &mut AppState) -> Result<HistoryEntry, CoreError> {
        let entry = self.undo.pop().ok_or(CoreError::NothingToUndo)?;
        entry.apply_undo(state);
        self.redo.push(entry.clone());
        Ok(entry)
    }

    fn redo(&mut self, state: &mut AppState) -> Result<HistoryEntry, CoreError> {
        let entry = self.redo.pop().ok_or(CoreError::NothingToRedo)?;
        entry.apply_redo(state);
        self.undo.push(entry.clone());
        Ok(entry)
    }

    fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}
