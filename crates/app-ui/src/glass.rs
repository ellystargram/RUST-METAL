//! Prototype frosted-glass frames (translucent fill + 1px border + shadow).
//!
//! Real backdrop blur is deferred; these helpers only paint the prototype look.

use egui::{Color32, CornerRadius, Frame, Shadow, Stroke};

use crate::theme::ThemeTokens;

/// Outer floating glass island.
pub fn glass_frame(tokens: &ThemeTokens) -> Frame {
    Frame::NONE
        .fill(tokens.shell_fill)
        .stroke(Stroke::new(1.0, tokens.shell_stroke))
        .shadow(Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(40),
        })
        .corner_radius(CornerRadius::same(10))
        .inner_margin(8.0)
}

/// Nested inner glass used by an expanded ribbon group.
pub fn nested_glass_frame(tokens: &ThemeTokens) -> Frame {
    Frame::NONE
        .fill(tokens.nested_fill)
        .stroke(Stroke::new(1.0, tokens.shell_stroke))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(6.0)
}
