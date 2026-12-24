//! Bottom formula and status/mode pill containers.

use egui::{Align, Layout, RichText, Ui};

use crate::glass::glass_frame;
use crate::theme::{ThemeTokens, accent_soft};

/// Bottom-left formula pill model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormulaPill {
    /// Active address label (`A1·L0`, host-defined).
    pub address: String,
    /// Formula / value text.
    pub text: String,
    /// True while the pill editor is focused.
    pub focused: bool,
}

/// Bottom-right status / mode pill model.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusPill {
    /// Roll lock label state.
    pub roll_locked: bool,
    /// True when the 3D mode toggle is active.
    pub mode_3d: bool,
    /// Optional trailing detail (FPS, backend, …).
    pub detail: Option<String>,
}

impl Default for StatusPill {
    fn default() -> Self {
        Self {
            roll_locked: true,
            mode_3d: true,
            detail: None,
        }
    }
}

/// Draw the formula pill. Accent is applied only while focused.
pub fn formula_pill_ui(ui: &mut Ui, pill: &mut FormulaPill, tokens: &ThemeTokens) {
    glass_frame(tokens).show(ui, |ui| {
        ui.horizontal(|ui| {
            let address = if pill.focused {
                if let Some(accent) = tokens.accent {
                    RichText::new(&pill.address).color(accent)
                } else {
                    RichText::new(&pill.address)
                }
            } else {
                RichText::new(&pill.address)
            };
            ui.label(address);
            ui.label("fx");
            ui.text_edit_singleline(&mut pill.text);
        });
    });
}

/// Draw the status/mode pill. Accent marks the active mode toggle.
pub fn status_pill_ui(
    ui: &mut Ui,
    pill: &mut StatusPill,
    tokens: &ThemeTokens,
) -> StatusPillAction {
    let mut action = StatusPillAction::None;
    glass_frame(tokens).show(ui, |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let roll_label = if pill.roll_locked {
                "Roll:잠금"
            } else {
                "Roll:해제"
            };
            if accent_toggle(ui, roll_label, true, tokens).clicked() {
                pill.roll_locked = !pill.roll_locked;
                action = StatusPillAction::ToggleRollLock;
            }
            ui.separator();
            if accent_toggle(ui, "2D", !pill.mode_3d, tokens).clicked() {
                pill.mode_3d = false;
                action = StatusPillAction::SetMode2d;
            }
            if accent_toggle(ui, "3D", pill.mode_3d, tokens).clicked() {
                pill.mode_3d = true;
                action = StatusPillAction::SetMode3d;
            }
            if let Some(detail) = &pill.detail {
                ui.separator();
                ui.label(detail);
            }
        });
    });
    action
}

fn accent_toggle(ui: &mut Ui, label: &str, active: bool, tokens: &ThemeTokens) -> egui::Response {
    let mut text = RichText::new(label);
    if active && let Some(accent) = tokens.accent {
        text = text.color(accent);
    }
    let response = ui.selectable_label(active, text);
    if active && let Some(accent) = tokens.accent {
        ui.painter().rect_filled(
            response.rect,
            4.0,
            accent_soft(accent, ui.visuals().dark_mode),
        );
    }
    response
}

/// Actions emitted by the status pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusPillAction {
    /// No change.
    None,
    /// Roll lock toggled.
    ToggleRollLock,
    /// Switched to 2D.
    SetMode2d,
    /// Switched to 3D.
    SetMode3d,
}
