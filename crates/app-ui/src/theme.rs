//! Theme registry boundary.

use egui::{Context, Visuals};

/// Built-in theme selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeKind {
    /// Light visuals.
    Light,
    /// Dark visuals.
    #[default]
    Dark,
}

impl ThemeKind {
    /// Opposite theme.
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Applies a [`ThemeKind`] onto an egui context.
pub struct ThemeRegistry;

impl ThemeRegistry {
    /// Install visuals for `kind`.
    pub fn apply(ctx: &Context, kind: ThemeKind) {
        match kind {
            ThemeKind::Light => ctx.set_visuals(Visuals::light()),
            ThemeKind::Dark => ctx.set_visuals(Visuals::dark()),
        }
    }
}
