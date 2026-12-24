//! Theme registry boundary and selection-accent tokens.

use app_core::{TabKind, TabWorkspace};
use egui::{Color32, Context, Visuals};

use crate::ShellChrome;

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

    /// True for the dark theme.
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

/// Neutral shell colors plus an optional selection accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeTokens {
    /// Neutral glass / chrome fill.
    pub shell_fill: Color32,
    /// Neutral 1px border.
    pub shell_stroke: Color32,
    /// Nested inner-glass fill.
    pub nested_fill: Color32,
    /// Primary text.
    pub text: Color32,
    /// Selection accent. `None` on launcher tabs (achromatic shell).
    pub accent: Option<Color32>,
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

/// Parse a `#RRGGBB` hex string into an egui color.
pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

/// Resolve tokens for the current chrome. Accent is injected only for document tabs.
pub fn tokens_for(chrome: &ShellChrome) -> ThemeTokens {
    tokens_for_tab(chrome.theme, chrome.tabs.active().kind(), &chrome.tabs)
}

/// Resolve tokens for an arbitrary tab kind.
pub fn tokens_for_tab(theme: ThemeKind, kind: &TabKind, tabs: &TabWorkspace) -> ThemeTokens {
    let dark = theme.is_dark();
    let (shell_fill, shell_stroke, nested_fill, text) = if dark {
        (
            Color32::from_rgba_unmultiplied(28, 28, 30, 210),
            Color32::from_rgba_unmultiplied(255, 255, 255, 36),
            Color32::from_rgba_unmultiplied(44, 44, 48, 230),
            Color32::from_rgb(230, 230, 232),
        )
    } else {
        (
            Color32::from_rgba_unmultiplied(248, 248, 250, 220),
            Color32::from_rgba_unmultiplied(0, 0, 0, 28),
            Color32::from_rgba_unmultiplied(255, 255, 255, 236),
            Color32::from_rgb(28, 28, 30),
        )
    };
    let accent = match kind {
        TabKind::Launcher => None,
        TabKind::Document { kind, .. } => tabs
            .kinds()
            .get(kind)
            .and_then(|descriptor| parse_hex_color(descriptor.accent_color.for_theme(dark))),
    };
    ThemeTokens {
        shell_fill,
        shell_stroke,
        nested_fill,
        text,
        accent,
    }
}

/// Soft accent fill used only for selected rows / nested glass tint.
pub fn accent_soft(accent: Color32, dark: bool) -> Color32 {
    let alpha = if dark { 41 } else { 31 };
    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha)
}
