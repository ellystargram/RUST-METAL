//! Keyboard shortcut registry boundary.

use egui::Key;

/// A keyboard chord mapped onto an action id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// Primary key.
    pub key: Key,
    /// Command/Ctrl modifier.
    pub command: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Alt modifier.
    pub alt: bool,
    /// Action id emitted when the chord is pressed.
    pub action: String,
}

impl Shortcut {
    /// Ctrl/Cmd + key.
    pub fn ctrl(key: &str) -> Self {
        Self {
            key: parse_key(key),
            command: true,
            shift: false,
            alt: false,
            action: String::new(),
        }
    }

    /// Ctrl/Cmd + Shift + key.
    pub fn ctrl_shift(key: &str) -> Self {
        Self {
            key: parse_key(key),
            command: true,
            shift: true,
            alt: false,
            action: String::new(),
        }
    }
}

fn parse_key(key: &str) -> Key {
    match key {
        "z" | "Z" => Key::Z,
        "y" | "Y" => Key::Y,
        "i" | "I" => Key::I,
        "b" | "B" => Key::B,
        "t" | "T" => Key::T,
        "s" | "S" => Key::S,
        "q" | "Q" => Key::Q,
        _ => Key::A,
    }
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
                && item.shift == shortcut.shift
                && item.alt == shortcut.alt
        }) {
            *existing = shortcut;
        } else {
            self.shortcuts.push(shortcut);
        }
    }

    /// Look up an action id for a chord.
    pub fn lookup(&self, key: Key, command: bool, shift: bool, alt: bool) -> Option<&str> {
        self.shortcuts.iter().find_map(|item| {
            if item.key == key && item.command == command && item.shift == shift && item.alt == alt
            {
                Some(item.action.as_str())
            } else {
                None
            }
        })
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
}
