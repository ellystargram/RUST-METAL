//! Host module / extension boundary.

use tracing::debug;

use crate::action::Action;
use crate::command::CommandDispatcher;
use crate::error::CoreError;
use crate::state::AppState;

/// Stable module identifier (`shell`, `cube`, …).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModuleId(String);

impl ModuleId {
    /// Create a module id.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the raw identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for ModuleId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// Result of a module action hook.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleOutcome {
    /// When true, later modules still see the action.
    pub propagate: bool,
}

impl ModuleOutcome {
    /// Continue notifying remaining modules.
    pub fn propagate() -> Self {
        Self { propagate: true }
    }

    /// Stop notifying remaining modules.
    pub fn stop() -> Self {
        Self { propagate: false }
    }
}

/// Extension point implemented by foundation modules and downstream hosts.
pub trait AppModule: Send {
    /// Unique module id.
    fn id(&self) -> ModuleId;

    /// Called once when the module is registered. Typical implementations
    /// install command handlers on `dispatcher`.
    fn register(
        &mut self,
        dispatcher: &mut CommandDispatcher,
        state: &mut AppState,
    ) -> Result<(), CoreError>;

    /// Observe or intercept an action before command dispatch.
    fn on_action(
        &mut self,
        action: &Action,
        state: &mut AppState,
    ) -> Result<ModuleOutcome, CoreError> {
        let _ = (action, state);
        Ok(ModuleOutcome::propagate())
    }
}

/// Ordered collection of registered [`AppModule`]s.
#[derive(Default)]
pub struct ModuleRegistry {
    modules: Vec<Box<dyn AppModule>>,
}

impl ModuleRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registered module ids in insertion order.
    pub fn ids(&self) -> Vec<ModuleId> {
        self.modules.iter().map(|module| module.id()).collect()
    }

    /// True when `id` is registered.
    pub fn contains(&self, id: &str) -> bool {
        self.modules.iter().any(|module| module.id().as_str() == id)
    }

    /// Register a module, rejecting duplicate ids, then run [`AppModule::register`].
    pub fn register(
        &mut self,
        mut module: Box<dyn AppModule>,
        dispatcher: &mut CommandDispatcher,
        state: &mut AppState,
    ) -> Result<(), CoreError> {
        let id = module.id();
        if self.contains(id.as_str()) {
            return Err(CoreError::DuplicateModule(id.as_str().to_owned()));
        }
        module
            .register(dispatcher, state)
            .map_err(|err| match err {
                CoreError::ModuleFailed { .. } => err,
                other => CoreError::ModuleFailed {
                    module: id.as_str().to_owned(),
                    reason: other.to_string(),
                },
            })?;
        debug!(module = id.as_str(), "registered module");
        self.modules.push(module);
        Ok(())
    }

    /// Notify modules in registration order until one stops propagation.
    pub fn notify(&mut self, action: &Action, state: &mut AppState) -> Result<(), CoreError> {
        for module in &mut self.modules {
            let outcome = module.on_action(action, state)?;
            if !outcome.propagate {
                break;
            }
        }
        Ok(())
    }
}
