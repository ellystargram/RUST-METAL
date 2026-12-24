//! Status bar model and drawing.

use egui::Ui;

/// Status bar text shown along the bottom of the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusBarModel {
    /// Primary status message.
    pub message: String,
    /// Optional trailing detail (backend name, zoom, …).
    pub detail: Option<String>,
}

impl StatusBarModel {
    /// Create a status bar with a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            detail: None,
        }
    }

    /// Replace the primary message.
    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    /// Draw the status bar.
    pub fn ui(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(&self.message);
            if let Some(detail) = &self.detail {
                ui.separator();
                ui.label(detail);
            }
        });
    }
}
