//! UI-free application core for RUST-METAL hosts.
//!
//! This crate owns document-agnostic state, named command dispatch, undo/redo
//! history, and the [`AppModule`] extension boundary. It has no windowing, GPU,
//! or egui dependencies so downstream crates such as `IDEA` can reuse it from
//! headless tests and non-UI services.

#![deny(missing_docs)]

pub mod action;
mod command;
mod document;
mod error;
mod history;
mod module;
mod state;
mod tab;

pub use action::{Action, ActionId, ActionValue};
pub use command::{CommandDispatcher, CommandHandler, CommandOutcome};
pub use document::{
    AccentColor, DocumentCapabilities, DocumentKindDescriptor, DocumentKindId,
    DocumentKindRegistry, ViewportMode,
};
pub use error::CoreError;
pub use history::{History, HistoryEntry, UndoStack};
pub use module::{AppModule, ModuleId, ModuleOutcome, ModuleRegistry};
pub use state::{AppCore, AppState};
pub use tab::{DocumentId, TabId, TabKind, TabSession, TabWorkspace};

/// Crate version string, matching the workspace package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
