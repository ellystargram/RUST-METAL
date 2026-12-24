//! Standalone demo host used by the `rust-metal` binary.

use app_core::{
    AccentColor, Action, AppCore, AppModule, AppState, CommandDispatcher, CommandOutcome,
    CoreError, DocumentKindDescriptor, HistoryEntry, ModuleId, action::ids,
};
use app_ui::ShellChrome;
use egui::Ui;

use crate::error::ShellError;
use crate::host::{HostApp, HostFrame};

/// Foundation demo: undoable counter plus the standard shell chrome.
#[derive(Default)]
pub struct DemoApp;

struct DemoModule;

impl AppModule for DemoModule {
    fn id(&self) -> ModuleId {
        ModuleId::new("demo")
    }

    fn register(
        &mut self,
        dispatcher: &mut CommandDispatcher,
        state: &mut AppState,
    ) -> Result<(), CoreError> {
        state.set_i64("counter", 0);
        dispatcher.register(ids::DEMO_INCREMENT, |_action, state| {
            let before = state.get("counter").map(str::to_owned);
            let next = state.get_i64("counter") + 1;
            state.set_i64("counter", next);
            let after = state.get("counter").map(str::to_owned);
            let mut outcome = CommandOutcome::status(format!("Counter {next}"));
            outcome.history = Some(HistoryEntry::replace_value(
                "increment",
                "counter",
                before,
                after,
            ));
            Ok(outcome)
        });
        dispatcher.register(ids::APP_QUIT, |_action, _state| {
            let mut outcome = CommandOutcome::ok();
            outcome.quit = true;
            Ok(outcome)
        });
        Ok(())
    }
}

impl HostApp for DemoApp {
    fn on_start(&mut self, core: &mut AppCore) -> Result<(), ShellError> {
        core.register_module(Box::new(DemoModule))
            .map_err(|err| ShellError::Host(err.to_string()))
    }

    fn document_kinds(&self) -> Vec<DocumentKindDescriptor> {
        vec![DocumentKindDescriptor::new(
            "demo",
            "Demo",
            "icon.demo",
            "Foundation counter document",
            AccentColor::new("#4B5563", "#D1D5DB"),
        )]
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut HostFrame<'_>) {
        ui.heading("RUST-METAL");
        ui.label("Reusable wgpu + winit + egui foundation for IDEA.");
        ui.separator();
        ui.label(format!(
            "Counter: {}",
            frame.core.state().get_i64("counter")
        ));
        ui.label("Use the toolbar, Edit menu, or Ctrl+Z / Ctrl+Y.");
        if ui.button("Increment").clicked() {
            frame.emit(Action::new(ids::DEMO_INCREMENT));
        }
    }

    fn on_action(&mut self, action: &Action, core: &mut AppCore) -> Result<(), ShellError> {
        match action.id().as_str() {
            ids::EDIT_UNDO => {
                let _ = core.undo();
                Ok(())
            }
            ids::EDIT_REDO => {
                let _ = core.redo();
                Ok(())
            }
            _ => crate::host::dispatch_to_core(action, core),
        }
    }
}

/// Apply chrome-local actions and return remaining host actions plus a quit flag.
pub fn route_actions(
    chrome: &mut ShellChrome,
    core: &mut AppCore,
    host: &mut dyn HostApp,
    actions: Vec<Action>,
) -> Result<bool, ShellError> {
    let mut quit = false;
    for action in actions {
        if chrome.apply_chrome_action(&action) {
            continue;
        }
        if action.id().as_str() == ids::APP_QUIT {
            quit = true;
            continue;
        }
        host.on_action(&action, core)?;
        if action.id().as_str() == ids::EDIT_UNDO || action.id().as_str() == ids::EDIT_REDO {
            chrome
                .status
                .set_message(format!("Counter {}", core.state().get_i64("counter")));
        } else if let Some(value) = core.state().get("counter") {
            chrome.status.set_message(format!("Counter {value}"));
        }
    }
    Ok(quit)
}
