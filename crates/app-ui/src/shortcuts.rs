//! Keyboard shortcut registry boundary.

use egui::{Event, Key, Modifiers};

/// A keyboard chord mapped onto an action id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// Primary key.
    pub key: Key,
    /// `Primary` modifier (`Cmd` on macOS, `Ctrl` on Windows/Linux).
    pub command: bool,
    /// Physical Control modifier. Used for `Ctrl+Tab` on every OS, including macOS.
    pub ctrl: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Alt / Option modifier.
    pub alt: bool,
    /// Action id emitted when the chord is pressed.
    pub action: String,
    /// Optional integer payload (`tab.activate_index`).
    pub payload: Option<i64>,
}

impl Shortcut {
    fn from_key(key: &str) -> Self {
        Self {
            key: parse_key(key).unwrap_or(Key::A),
            command: false,
            ctrl: false,
            shift: false,
            alt: false,
            action: String::new(),
            payload: None,
        }
    }

    /// Primary (`Cmd`/`Ctrl`) + key.
    pub fn ctrl(key: &str) -> Self {
        Self {
            command: true,
            ..Self::from_key(key)
        }
    }

    /// Primary + Shift + key.
    pub fn ctrl_shift(key: &str) -> Self {
        Self {
            command: true,
            shift: true,
            ..Self::from_key(key)
        }
    }

    /// Physical Control + key. Distinct from [`Self::ctrl`] on macOS.
    pub fn control(key: &str) -> Self {
        Self {
            ctrl: true,
            ..Self::from_key(key)
        }
    }

    /// Physical Control + Shift + key.
    pub fn control_shift(key: &str) -> Self {
        Self {
            ctrl: true,
            shift: true,
            ..Self::from_key(key)
        }
    }

    /// Alt / Option + key.
    pub fn alt(key: &str) -> Self {
        Self {
            alt: true,
            ..Self::from_key(key)
        }
    }

    /// Alt / Option + Shift + key.
    pub fn alt_shift(key: &str) -> Self {
        Self {
            alt: true,
            shift: true,
            ..Self::from_key(key)
        }
    }

    /// Attach an integer payload.
    pub fn with_payload(mut self, payload: i64) -> Self {
        self.payload = Some(payload);
        self
    }

    /// True when `modifiers` match this chord.
    pub fn modifiers_match(&self, modifiers: Modifiers) -> bool {
        if self.ctrl {
            modifiers.ctrl
                && modifiers.shift == self.shift
                && modifiers.alt == self.alt
                && !modifiers.mac_cmd
        } else {
            modifiers.command == self.command
                && modifiers.shift == self.shift
                && modifiers.alt == self.alt
        }
    }
}

/// Parse a shortcut key name. Unknown names return `None`.
pub fn parse_key(key: &str) -> Option<Key> {
    Some(match key {
        "a" | "A" => Key::A,
        "b" | "B" => Key::B,
        "c" | "C" => Key::C,
        "e" | "E" => Key::E,
        "f" | "F" => Key::F,
        "i" | "I" => Key::I,
        "n" | "N" => Key::N,
        "o" | "O" => Key::O,
        "q" | "Q" => Key::Q,
        "r" | "R" => Key::R,
        "s" | "S" => Key::S,
        "t" | "T" => Key::T,
        "v" | "V" => Key::V,
        "w" | "W" => Key::W,
        "x" | "X" => Key::X,
        "y" | "Y" => Key::Y,
        "z" | "Z" => Key::Z,
        "1" => Key::Num1,
        "2" => Key::Num2,
        "3" => Key::Num3,
        "4" => Key::Num4,
        "5" => Key::Num5,
        "6" => Key::Num6,
        "7" => Key::Num7,
        "8" => Key::Num8,
        "9" => Key::Num9,
        "F2" | "f2" => Key::F2,
        "Esc" | "Escape" | "esc" => Key::Escape,
        "Tab" | "tab" => Key::Tab,
        "Enter" | "Return" | "enter" => Key::Enter,
        "ArrowUp" | "Up" | "up" => Key::ArrowUp,
        "ArrowDown" | "Down" | "down" => Key::ArrowDown,
        "ArrowLeft" | "Left" | "left" => Key::ArrowLeft,
        "ArrowRight" | "Right" | "right" => Key::ArrowRight,
        _ => return None,
    })
}

/// Maps chords onto action ids. Hosts extend this registry at startup.
#[derive(Clone, Debug, Default)]
pub struct ShortcutRegistry {
    shortcuts: Vec<Shortcut>,
}

impl ShortcutRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind `shortcut` to `action`, replacing any existing chord with the same modifiers/key.
    pub fn bind(&mut self, mut shortcut: Shortcut, action: impl Into<String>) {
        shortcut.action = action.into();
        if let Some(existing) = self.shortcuts.iter_mut().find(|item| {
            item.key == shortcut.key
                && item.command == shortcut.command
                && item.ctrl == shortcut.ctrl
                && item.shift == shortcut.shift
                && item.alt == shortcut.alt
        }) {
            *existing = shortcut;
        } else {
            self.shortcuts.push(shortcut);
        }
    }

    /// Look up an action id for a Primary/Shift/Alt chord.
    pub fn lookup(&self, key: Key, command: bool, shift: bool, alt: bool) -> Option<&str> {
        self.shortcuts.iter().find_map(|item| {
            if item.key == key
                && item.command == command
                && !item.ctrl
                && item.shift == shift
                && item.alt == alt
            {
                Some(item.action.as_str())
            } else {
                None
            }
        })
    }

    /// Look up a physical-Control chord (`Ctrl+Tab` on every OS).
    pub fn lookup_control(&self, key: Key, shift: bool) -> Option<&str> {
        self.shortcuts.iter().find_map(|item| {
            if item.key == key && item.ctrl && item.shift == shift && !item.alt {
                Some(item.action.as_str())
            } else {
                None
            }
        })
    }

    /// Find the shortcut matching a key press.
    pub fn match_press(&self, key: Key, modifiers: Modifiers) -> Option<&Shortcut> {
        self.shortcuts
            .iter()
            .find(|item| item.key == key && item.modifiers_match(modifiers))
    }

    /// Iterate registered shortcuts.
    pub fn iter(&self) -> impl Iterator<Item = &Shortcut> {
        self.shortcuts.iter()
    }

    /// Number of registered shortcuts.
    pub fn len(&self) -> usize {
        self.shortcuts.len()
    }

    /// True when no shortcuts are registered.
    pub fn is_empty(&self) -> bool {
        self.shortcuts.is_empty()
    }

    /// True when any binding toggles the theme. Spec requires this to stay false.
    pub fn binds_theme_toggle(&self) -> bool {
        self.shortcuts
            .iter()
            .any(|item| item.action == app_core::action::ids::VIEW_TOGGLE_THEME)
    }
}

/// Drop `Text` / `Ime` events produced while Alt/Option is held, tracking the
/// modifier in event order so a same-frame release does not leak earlier
/// dead-key characters (`œ`/`®`/`ƒ`) and does not swallow text typed after
/// Option is released.
///
/// Korean/CJK IME events pass through unchanged whenever Alt is not held.
/// Suppression is independent of egui keyboard focus: Option dead-keys must
/// not enter cells or formula editors. Global shortcuts are still gated by
/// [`egui::Context::egui_wants_keyboard_input`] in the shell chrome.
pub fn suppress_alt_text_events(events: &mut Vec<Event>, alt_held: &mut bool) {
    events.retain(|event| match event {
        Event::WindowFocused(false) => {
            *alt_held = false;
            true
        }
        Event::ModifiersChanged(modifiers) => {
            *alt_held = modifiers.alt;
            true
        }
        Event::Key { modifiers, .. } => {
            *alt_held = modifiers.alt;
            true
        }
        Event::Text(_) | Event::Ime(_) => !*alt_held,
        _ => true,
    });
}

/// Final Alt/Option state after walking `events` in order from `previously_held`.
pub fn alt_held_in_events(events: &[Event], previously_held: bool) -> bool {
    let mut held = previously_held;
    for event in events {
        match event {
            Event::WindowFocused(false) => held = false,
            Event::ModifiersChanged(modifiers) => held = modifiers.alt,
            Event::Key { modifiers, .. } => held = modifiers.alt,
            _ => {}
        }
    }
    held
}

/// Discrete toggle/tab shortcuts ignore OS key-repeat. Undo/redo and continuous
/// Alt-layer navigation (`↑`/`↓`, `Q`/`E`) stay repeatable.
pub fn shortcut_allows_repeat(action: &str) -> bool {
    matches!(
        action,
        app_core::action::ids::EDIT_UNDO
            | app_core::action::ids::EDIT_REDO
            | app_core::action::ids::VIEW_NUDGE_LAYER_UP
            | app_core::action::ids::VIEW_NUDGE_LAYER_DOWN
            | app_core::action::ids::VIEW_ROLL_CCW
            | app_core::action::ids::VIEW_ROLL_CW
    )
}

/// Collect shortcut actions from a frame's key events.
///
/// When `wants_keyboard_input` is true, no global shortcuts fire. Repeat
/// presses are ignored unless [`shortcut_allows_repeat`] is true for the action.
pub fn shortcut_actions_from_events(
    events: &[Event],
    registry: &ShortcutRegistry,
    wants_keyboard_input: bool,
) -> Vec<app_core::Action> {
    if wants_keyboard_input {
        return Vec::new();
    }
    let mut actions = Vec::new();
    for event in events {
        if let Event::Key {
            key,
            pressed: true,
            repeat,
            modifiers,
            ..
        } = event
            && let Some(shortcut) = registry.match_press(*key, *modifiers)
        {
            if *repeat && !shortcut_allows_repeat(&shortcut.action) {
                continue;
            }
            let action = if let Some(payload) = shortcut.payload {
                app_core::Action::with_value(
                    shortcut.action.clone(),
                    app_core::ActionValue::Integer(payload),
                )
            } else {
                app_core::Action::new(shortcut.action.clone())
            };
            actions.push(action);
        }
    }
    actions
}

/// Foundation shortcut table used by [`crate::ShellChrome::foundation_default`].
pub fn bind_foundation_shortcuts(registry: &mut ShortcutRegistry) {
    registry.bind(Shortcut::ctrl("z"), app_core::action::ids::EDIT_UNDO);
    registry.bind(Shortcut::ctrl_shift("z"), app_core::action::ids::EDIT_REDO);
    registry.bind(Shortcut::ctrl("y"), app_core::action::ids::EDIT_REDO);
    registry.bind(Shortcut::ctrl("t"), app_core::action::ids::TAB_NEW_LAUNCHER);
    registry.bind(Shortcut::ctrl("w"), app_core::action::ids::TAB_CLOSE_ACTIVE);
    registry.bind(Shortcut::control("Tab"), app_core::action::ids::TAB_NEXT);
    registry.bind(
        Shortcut::control_shift("Tab"),
        app_core::action::ids::TAB_PREV,
    );
    for index in 1..=9 {
        registry.bind(
            Shortcut::ctrl(&index.to_string()).with_payload(index),
            app_core::action::ids::TAB_ACTIVATE_INDEX,
        );
    }
    registry.bind(
        Shortcut::ctrl("b"),
        app_core::action::ids::VIEW_PIN_LEFT_DRAWER,
    );
    registry.bind(
        Shortcut::ctrl("i"),
        app_core::action::ids::VIEW_PIN_RIGHT_DRAWER,
    );
    registry.bind(
        Shortcut::alt("ArrowUp"),
        app_core::action::ids::VIEW_NUDGE_LAYER_UP,
    );
    registry.bind(
        Shortcut::alt("ArrowDown"),
        app_core::action::ids::VIEW_NUDGE_LAYER_DOWN,
    );
    registry.bind(
        Shortcut::alt("r"),
        app_core::action::ids::VIEW_TOGGLE_ROLL_LOCK,
    );
    registry.bind(
        Shortcut::alt_shift("r"),
        app_core::action::ids::VIEW_RESET_ROLL,
    );
    registry.bind(Shortcut::alt("q"), app_core::action::ids::VIEW_ROLL_CCW);
    registry.bind(Shortcut::alt("e"), app_core::action::ids::VIEW_ROLL_CW);
    registry.bind(
        Shortcut::alt("f"),
        app_core::action::ids::VIEW_FIT_SELECTION,
    );
}
