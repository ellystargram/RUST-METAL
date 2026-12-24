//! Titlebar, tab bar, ribbon, drawers, and pills drawn by [`crate::draw_shell`].

use app_core::{Action, TabId, TabKind, action::ids};
use egui::{Align, Id, Layout, PointerButton, RichText, Sense, Ui, Vec2};

use crate::ShellChrome;
use crate::drawers::DrawerSide;
use crate::glass::{glass_frame, nested_glass_frame};
use crate::hover_pan::{hover_pan_delta, integrate_pan, pan_hints};
use crate::pills::{formula_pill_ui, status_pill_ui};
use crate::ribbon::RibbonCollapse;
use crate::theme::ThemeTokens;

/// Window-chrome request emitted by the titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowChromeRequest {
    /// Begin an OS window drag.
    Drag,
    /// Minimize the window.
    Minimize,
    /// Toggle maximized state.
    Maximize,
    /// Close the window.
    Close,
}

/// Result of one shell frame.
#[derive(Clone, Debug, Default)]
pub struct ShellFrameOutput {
    /// Logical viewport rectangle when the active tab uses a custom 3D pass.
    pub viewport_rect: Option<egui::Rect>,
    /// True when chrome, a floating island, or a popup owns the pointer.
    pub chrome_owns_pointer: bool,
    /// Window-control / drag requests for `app-shell`.
    pub window_requests: Vec<WindowChromeRequest>,
}

/// Draw the dedicated titlebar row.
pub fn titlebar_ui(ui: &mut Ui, chrome: &mut ShellChrome, output: &mut ShellFrameOutput) {
    let title = chrome.window_title();
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("×").on_hover_text("Close").clicked() {
                output.window_requests.push(WindowChromeRequest::Close);
            }
            if ui.button("□").on_hover_text("Maximize").clicked() {
                output.window_requests.push(WindowChromeRequest::Maximize);
            }
            if ui.button("—").on_hover_text("Minimize").clicked() {
                output.window_requests.push(WindowChromeRequest::Minimize);
            }
            if ui.button("☾").on_hover_text("Toggle theme").clicked() {
                chrome.emit(Action::new(ids::VIEW_TOGGLE_THEME));
            }
        });
    });
    let drag = ui.interact(ui.max_rect(), Id::unique("rm.titlebar.drag"), Sense::drag());
    if drag.dragged() {
        output.window_requests.push(WindowChromeRequest::Drag);
    }
}

/// Draw the full-width tab bar row.
pub fn tabbar_ui(
    ui: &mut Ui,
    chrome: &mut ShellChrome,
    tokens: &ThemeTokens,
    output: &mut ShellFrameOutput,
) {
    ui.horizontal(|ui| {
        ui.menu_button("☰", |ui| {
            chrome.menu.ui(ui, &mut chrome.pending_actions);
        });
        ui.separator();
        let tabs: Vec<(TabId, String, bool)> = chrome
            .tabs
            .tabs()
            .iter()
            .map(|tab| {
                (
                    tab.id(),
                    tab.display_title(),
                    tab.id() == chrome.tabs.active().id(),
                )
            })
            .collect();
        let mut activate = None;
        let mut close = None;
        let mut reorder = None;
        for (index, (id, title, active)) in tabs.iter().enumerate() {
            let mut label = RichText::new(title);
            if *active {
                if let Some(accent) = tokens.accent {
                    label = label.color(accent);
                } else {
                    label = label.strong();
                }
            }
            let response = ui.selectable_label(*active, label);
            if response.clicked() {
                activate = Some(*id);
            }
            if response.dragged()
                && let Some(pointer) = ui.ctx().pointer_interact_pos()
            {
                if pointer.x > response.rect.right() && index + 1 < tabs.len() {
                    reorder = Some((index, index + 1));
                } else if pointer.x < response.rect.left() && index > 0 {
                    reorder = Some((index, index - 1));
                }
            }
            if ui.small_button("×").clicked() {
                close = Some(*id);
            }
        }
        if ui.button("+").clicked() {
            chrome.emit(Action::new(ids::TAB_NEW_LAUNCHER));
        }
        if let Some(id) = activate {
            let _ = chrome.tabs.activate(id);
        }
        if let Some(id) = close {
            let _ = chrome.tabs.close(id);
        }
        if let Some((from, to)) = reorder {
            let _ = chrome.tabs.reorder(from, to);
        }
    });
    let drag = ui.interact(ui.max_rect(), Id::unique("rm.tabbar.drag"), Sense::drag());
    if drag.dragged() && ui.ctx().dragged_id() == Some(Id::unique("rm.tabbar.drag")) {
        output.window_requests.push(WindowChromeRequest::Drag);
    }
}

/// Draw floating viewport chrome: ribbon, drawers, pills.
pub fn viewport_overlays(
    ui: &mut Ui,
    chrome: &mut ShellChrome,
    tokens: &ThemeTokens,
    viewport: egui::Rect,
    output: &mut ShellFrameOutput,
) {
    let pointer = ui.ctx().pointer_hover_pos();
    let now = ui.input(|input| input.time);
    let viewport_drag = ui.input(|input| {
        input.pointer.button_down(PointerButton::Middle)
            || (input.pointer.button_down(PointerButton::Primary) && input.modifiers.alt)
    });

    if chrome.tabs.active().kind().is_launcher() {
        return;
    }

    // Ribbon island
    let ribbon_rect = egui::Rect::from_center_size(
        egui::pos2(viewport.center().x, viewport.top() + 28.0),
        Vec2::new((viewport.width() - 48.0).max(240.0), 36.0),
    );
    egui::Area::new(Id::unique("rm.ribbon"))
        .fixed_pos(ribbon_rect.min)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.set_max_width(ribbon_rect.width());
            ui.set_max_height(36.0);
            glass_frame(tokens).show(ui, |ui| {
                ui.set_height(20.0);
                ribbon_row(ui, chrome, tokens);
            });
        });

    // Drawers
    for side in [DrawerSide::Left, DrawerSide::Right] {
        let hovering = pointer.is_some_and(|pos| drawer_hit_rect(viewport, side).contains(pos));
        let locked = ui.ctx().egui_wants_keyboard_input() || ui.ctx().any_popup_open();
        let drawer = match side {
            DrawerSide::Left => &mut chrome.drawers.left,
            DrawerSide::Right => &mut chrome.drawers.right,
        };
        drawer.update(hovering, locked, viewport_drag, now);
        let expanded = drawer.expanded;
        let pinned = drawer.pinned;
        egui::Area::new(Id::unique(("rm.drawer", side as u8)))
            .fixed_pos(drawer_anchor(viewport, side, expanded))
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                glass_frame(tokens).show(ui, |ui| {
                    if expanded {
                        ui.set_min_width(180.0);
                        ui.horizontal(|ui| {
                            ui.label(match side {
                                DrawerSide::Left => "층",
                                DrawerSide::Right => "속성",
                            });
                            let pin_label = if pinned { "📌" } else { "핀" };
                            if ui.small_button(pin_label).clicked() {
                                match side {
                                    DrawerSide::Left => chrome.drawers.left.toggle_pin(),
                                    DrawerSide::Right => chrome.drawers.right.toggle_pin(),
                                }
                            }
                        });
                        ui.separator();
                        ui.label("Host drawer slot");
                    } else {
                        ui.label(match side {
                            DrawerSide::Left => "층",
                            DrawerSide::Right => "속",
                        });
                    }
                });
            });
    }

    // Pills
    egui::Area::new(Id::unique("rm.formula.pill"))
        .fixed_pos(egui::pos2(viewport.left() + 16.0, viewport.bottom() - 48.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            formula_pill_ui(ui, &mut chrome.formula, tokens);
        });
    egui::Area::new(Id::unique("rm.status.pill"))
        .fixed_pos(egui::pos2(
            viewport.right() - 280.0,
            viewport.bottom() - 48.0,
        ))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            let action = status_pill_ui(ui, &mut chrome.status_pill, tokens);
            match action {
                crate::pills::StatusPillAction::ToggleRollLock => {
                    chrome.emit(Action::new(ids::VIEW_TOGGLE_ROLL_LOCK));
                }
                crate::pills::StatusPillAction::None
                | crate::pills::StatusPillAction::SetMode2d
                | crate::pills::StatusPillAction::SetMode3d => {}
            }
        });

    if let Some(pos) = pointer {
        let over_ribbon = ribbon_rect.contains(pos);
        let over_left = drawer_hit_rect(viewport, DrawerSide::Left).contains(pos)
            || chrome.drawers.left.expanded;
        let over_right = drawer_hit_rect(viewport, DrawerSide::Right).contains(pos)
            || chrome.drawers.right.expanded;
        if over_ribbon || over_left || over_right {
            output.chrome_owns_pointer = true;
        }
    }

    if ui.input(|input| input.key_pressed(egui::Key::Escape))
        && !ui.ctx().egui_wants_keyboard_input()
    {
        chrome.ribbon.collapse(RibbonCollapse::Escape);
    }
    if ui.input(|input| input.pointer.primary_clicked())
        && let Some(pos) = ui.ctx().pointer_interact_pos()
        && viewport.contains(pos)
        && !output.chrome_owns_pointer
    {
        chrome.ribbon.collapse(RibbonCollapse::EmptyViewport);
    }
}

fn ribbon_row(ui: &mut Ui, chrome: &mut ShellChrome, tokens: &ThemeTokens) {
    ui.horizontal(|ui| {
        let expanded = chrome.ribbon.expanded();
        let group_count = chrome.ribbon.groups.len();
        for index in 0..group_count {
            let label = chrome.ribbon.groups[index].label.clone();
            if expanded == Some(index) {
                nested_glass_frame(tokens).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut text = RichText::new(&label);
                        if let Some(accent) = tokens.accent {
                            text = text.color(accent);
                        }
                        if ui.selectable_label(true, text).clicked() {
                            chrome.ribbon.click_group(index);
                        }
                        ui.separator();
                        let options = chrome.ribbon.groups[index].options.clone();
                        hover_pan_options(ui, chrome, &options);
                        if ui.small_button("×").clicked() {
                            chrome.ribbon.collapse(RibbonCollapse::CloseButton);
                        }
                    });
                });
            } else {
                let chip = if expanded.is_some() {
                    label.chars().next().unwrap_or('·').to_string()
                } else {
                    label
                };
                if ui.button(chip).clicked() {
                    chrome.ribbon.click_group(index);
                }
            }
        }
    });
}

fn hover_pan_options(ui: &mut Ui, chrome: &mut ShellChrome, options: &[String]) {
    let view_width = ui.available_width().clamp(80.0, 360.0);
    let content_width = options.len() as f32 * 72.0;
    let dt = ui.input(|input| input.stable_dt);
    let wheel = ui.input(|input| input.smooth_scroll_delta.x);
    let pointer_x = ui.ctx().pointer_hover_pos().map(|pos| pos.x);
    let left = ui.cursor().min.x;
    let speed = pointer_x
        .map(|x| hover_pan_delta(x, left, view_width, 240.0))
        .unwrap_or(0.0);
    chrome.ribbon_offset = integrate_pan(
        chrome.ribbon_offset,
        speed,
        -wheel,
        dt,
        content_width,
        view_width,
    );
    let hints = pan_hints(chrome.ribbon_offset, content_width, view_width);
    ui.allocate_ui(Vec2::new(view_width, 20.0), |ui| {
        ui.horizontal(|ui| {
            if hints.left {
                ui.label("‹");
            }
            ui.add_space(-chrome.ribbon_offset);
            for option in options {
                let _ = ui.button(option);
            }
            if hints.right {
                ui.label("›");
            }
        });
    });
}

fn drawer_hit_rect(viewport: egui::Rect, side: DrawerSide) -> egui::Rect {
    match side {
        DrawerSide::Left => egui::Rect::from_min_max(
            viewport.left_top(),
            egui::pos2(viewport.left() + 28.0, viewport.bottom()),
        ),
        DrawerSide::Right => egui::Rect::from_min_max(
            egui::pos2(viewport.right() - 28.0, viewport.top()),
            viewport.right_bottom(),
        ),
    }
}

fn drawer_anchor(viewport: egui::Rect, side: DrawerSide, expanded: bool) -> egui::Pos2 {
    let y = viewport.center().y - 40.0;
    match (side, expanded) {
        (DrawerSide::Left, _) => egui::pos2(viewport.left() + 8.0, y),
        (DrawerSide::Right, true) => egui::pos2(viewport.right() - 200.0, y),
        (DrawerSide::Right, false) => egui::pos2(viewport.right() - 40.0, y),
    }
}

/// Accent underline helper used by tests and the tab bar.
pub fn tab_uses_accent(kind: &TabKind, tokens: &ThemeTokens) -> bool {
    matches!(kind, TabKind::Document { .. }) && tokens.accent.is_some()
}
