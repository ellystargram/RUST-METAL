//! Domain-neutral document-kind descriptors registered by host apps.

use std::fmt;

/// Stable document-kind identifier (`demo`, host-defined kinds, …).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocumentKindId(String);

impl DocumentKindId {
    /// Create a document-kind id from any string-like value.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the raw identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DocumentKindId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for DocumentKindId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for DocumentKindId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// Light/dark accent colors injected by a document kind.
///
/// Values are `#RRGGBB` hex strings so `app-core` stays UI-free. Hosts such as
/// `IDEA` fill this slot when they register a kind; the shell stays neutral
/// until a document tab of that kind is active.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccentColor {
    /// Accent used with the light theme (`#RRGGBB`).
    pub light: String,
    /// Accent used with the dark theme (`#RRGGBB`).
    pub dark: String,
}

impl AccentColor {
    /// Build an accent token from light and dark hex strings.
    pub fn new(light: impl Into<String>, dark: impl Into<String>) -> Self {
        Self {
            light: light.into(),
            dark: dark.into(),
        }
    }

    /// Hex string for the requested dark-mode flag.
    pub fn for_theme(&self, dark: bool) -> &str {
        if dark { &self.dark } else { &self.light }
    }
}

/// Viewport presentation requested by the active tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportMode {
    /// No host GPU viewport (launcher and 2D document kinds).
    #[default]
    None,
    /// Host-owned 3D or custom GPU viewport.
    Custom3D,
}

/// Capability flags advertised by a [`DocumentKindDescriptor`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentCapabilities {
    /// Viewport mode used when a document of this kind is the active tab.
    pub viewport: ViewportMode,
}

impl Default for DocumentCapabilities {
    fn default() -> Self {
        Self {
            viewport: ViewportMode::None,
        }
    }
}

impl DocumentCapabilities {
    /// Capabilities for a kind that owns a custom 3D viewport.
    pub fn custom_3d() -> Self {
        Self {
            viewport: ViewportMode::Custom3D,
        }
    }
}

/// Host-registered document kind shown on the launcher and tab strip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentKindDescriptor {
    /// Stable kind id.
    pub id: DocumentKindId,
    /// Human-readable label (`Demo`, host labels, …).
    pub label: String,
    /// Icon lookup key interpreted by the host/UI layer.
    pub icon_key: String,
    /// Short description shown on launcher rows.
    pub description: String,
    /// Kind capabilities, including viewport mode.
    pub capabilities: DocumentCapabilities,
    /// Selection accent for light and dark themes.
    pub accent_color: AccentColor,
}

impl DocumentKindDescriptor {
    /// Create a descriptor with default (no-viewport) capabilities.
    pub fn new(
        id: impl Into<DocumentKindId>,
        label: impl Into<String>,
        icon_key: impl Into<String>,
        description: impl Into<String>,
        accent_color: AccentColor,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon_key: icon_key.into(),
            description: description.into(),
            capabilities: DocumentCapabilities::default(),
            accent_color,
        }
    }

    /// Replace capability flags.
    pub fn with_capabilities(mut self, capabilities: DocumentCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

/// Ordered registry of document kinds contributed by the host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DocumentKindRegistry {
    kinds: Vec<DocumentKindDescriptor>,
}

impl DocumentKindRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register or replace a kind, preserving insertion order for new ids.
    pub fn register(&mut self, descriptor: DocumentKindDescriptor) {
        if let Some(existing) = self.kinds.iter_mut().find(|kind| kind.id == descriptor.id) {
            *existing = descriptor;
        } else {
            self.kinds.push(descriptor);
        }
    }

    /// Look up a kind by id.
    pub fn get(&self, id: &DocumentKindId) -> Option<&DocumentKindDescriptor> {
        self.kinds.iter().find(|kind| &kind.id == id)
    }

    /// Registered kinds in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = &DocumentKindDescriptor> {
        self.kinds.iter()
    }

    /// Number of registered kinds.
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// True when no kinds are registered.
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }
}
