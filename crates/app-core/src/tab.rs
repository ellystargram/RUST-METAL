//! Tab identity, per-tab session state, and workspace lifecycle helpers.

use crate::document::{DocumentKindId, DocumentKindRegistry, ViewportMode};
use crate::error::CoreError;
use crate::history::{History, HistoryEntry, UndoStack};
use crate::state::AppState;

/// Opaque document identifier owned by the host (`doc-1`, UUID, …).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocumentId(String);

impl DocumentId {
    /// Create a document id.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the raw identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for DocumentId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// Stable tab identifier allocated by [`TabWorkspace`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(u64);

impl TabId {
    /// Raw numeric id.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Kind of workspace tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabKind {
    /// Start / new-document launcher.
    Launcher,
    /// Open document of a registered kind.
    Document {
        /// Registered document kind.
        kind: DocumentKindId,
        /// Host document id.
        doc_id: DocumentId,
    },
}

impl TabKind {
    /// Viewport mode for this tab, using `kinds` when the tab is a document.
    pub fn viewport_mode(&self, kinds: &DocumentKindRegistry) -> ViewportMode {
        match self {
            Self::Launcher => ViewportMode::None,
            Self::Document { kind, .. } => kinds
                .get(kind)
                .map(|descriptor| descriptor.capabilities.viewport)
                .unwrap_or(ViewportMode::None),
        }
    }

    /// True when this tab is a launcher.
    pub fn is_launcher(&self) -> bool {
        matches!(self, Self::Launcher)
    }
}

/// Per-tab state isolated from every other tab.
///
/// History, dirty flag, opaque selection, and opaque camera/view bytes stay on
/// the session so switching tabs cannot leak undo stacks or view state.
#[derive(Clone, Debug)]
pub struct TabSession {
    id: TabId,
    kind: TabKind,
    title: String,
    dirty: bool,
    history: UndoStack,
    state: AppState,
    selection: Vec<u8>,
    view_state: Vec<u8>,
}

impl TabSession {
    fn launcher(id: TabId) -> Self {
        Self {
            id,
            kind: TabKind::Launcher,
            title: "새 문서 만들기".into(),
            dirty: false,
            history: UndoStack::default(),
            state: AppState::new(),
            selection: Vec::new(),
            view_state: Vec::new(),
        }
    }

    fn document(id: TabId, kind: DocumentKindId, doc_id: DocumentId, title: String) -> Self {
        Self {
            id,
            kind: TabKind::Document { kind, doc_id },
            title,
            dirty: false,
            history: UndoStack::default(),
            state: AppState::new(),
            selection: Vec::new(),
            view_state: Vec::new(),
        }
    }

    /// Tab id.
    pub fn id(&self) -> TabId {
        self.id
    }

    /// Tab kind.
    pub fn kind(&self) -> &TabKind {
        &self.kind
    }

    /// Display title without the dirty marker.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Replace the display title.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Dirty flag shown as `•` on the tab.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Set the dirty flag.
    pub fn set_dirty(&mut self, dirty: bool) {
        self.dirty = dirty;
    }

    /// Title with a trailing dirty marker when needed.
    pub fn display_title(&self) -> String {
        if self.dirty {
            format!("{} •", self.title)
        } else {
            self.title.clone()
        }
    }

    /// Per-tab undo/redo stack.
    pub fn history(&self) -> &UndoStack {
        &self.history
    }

    /// Mutable per-tab undo/redo stack.
    pub fn history_mut(&mut self) -> &mut UndoStack {
        &mut self.history
    }

    /// Per-tab key/value state bag.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Mutable per-tab key/value state bag.
    pub fn state_mut(&mut self) -> &mut AppState {
        &mut self.state
    }

    /// Opaque selection bytes owned by the host.
    pub fn selection(&self) -> &[u8] {
        &self.selection
    }

    /// Replace opaque selection bytes.
    pub fn set_selection(&mut self, selection: impl Into<Vec<u8>>) {
        self.selection = selection.into();
    }

    /// Opaque camera/view bytes owned by the host.
    pub fn view_state(&self) -> &[u8] {
        &self.view_state
    }

    /// Replace opaque camera/view bytes.
    pub fn set_view_state(&mut self, view_state: impl Into<Vec<u8>>) {
        self.view_state = view_state.into();
    }

    /// Record a history entry on this tab only.
    pub fn push_history(&mut self, entry: HistoryEntry) {
        self.history.push(entry);
    }

    /// Undo against this tab's state bag.
    pub fn undo(&mut self) -> Result<HistoryEntry, CoreError> {
        self.history.undo(&mut self.state)
    }

    /// Redo against this tab's state bag.
    pub fn redo(&mut self) -> Result<HistoryEntry, CoreError> {
        self.history.redo(&mut self.state)
    }
}

/// Ordered tab strip with isolated per-tab sessions.
#[derive(Clone, Debug)]
pub struct TabWorkspace {
    tabs: Vec<TabSession>,
    active: usize,
    next_id: u64,
    kinds: DocumentKindRegistry,
    next_doc: u64,
}

impl Default for TabWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

impl TabWorkspace {
    /// Workspace that starts with a single launcher tab.
    pub fn new() -> Self {
        let mut workspace = Self {
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            kinds: DocumentKindRegistry::new(),
            next_doc: 1,
        };
        let id = workspace.alloc_id();
        workspace.tabs.push(TabSession::launcher(id));
        workspace
    }

    fn alloc_id(&mut self) -> TabId {
        let id = TabId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    /// Document-kind registry.
    pub fn kinds(&self) -> &DocumentKindRegistry {
        &self.kinds
    }

    /// Mutable document-kind registry.
    pub fn kinds_mut(&mut self) -> &mut DocumentKindRegistry {
        &mut self.kinds
    }

    /// Tabs in visual order.
    pub fn tabs(&self) -> &[TabSession] {
        &self.tabs
    }

    /// Number of open tabs.
    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// True when no tabs are open. Lifecycle helpers keep at least one tab.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Active tab index.
    pub fn active_index(&self) -> usize {
        self.active
    }

    /// Active tab session.
    pub fn active(&self) -> &TabSession {
        &self.tabs[self.active]
    }

    /// Mutable active tab session.
    pub fn active_mut(&mut self) -> &mut TabSession {
        &mut self.tabs[self.active]
    }

    /// Find a tab by id.
    pub fn get(&self, id: TabId) -> Option<&TabSession> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    /// Mutable tab lookup by id.
    pub fn get_mut(&mut self, id: TabId) -> Option<&mut TabSession> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Viewport mode of the active tab.
    pub fn viewport_mode(&self) -> ViewportMode {
        self.active().kind.viewport_mode(&self.kinds)
    }

    /// Open a new launcher tab and activate it.
    pub fn open_launcher(&mut self) -> TabId {
        let id = self.alloc_id();
        self.tabs.push(TabSession::launcher(id));
        self.active = self.tabs.len() - 1;
        id
    }

    /// Create a document tab.
    ///
    /// When the active tab is the initial launcher, that launcher is replaced
    /// (provisional §10 / `0003` recommendation). Creating from any other
    /// launcher also replaces that launcher so the start surface does not linger.
    pub fn create_document(
        &mut self,
        kind: DocumentKindId,
        title: impl Into<String>,
    ) -> Result<TabId, CoreError> {
        if self.kinds.get(&kind).is_none() {
            return Err(CoreError::UnknownDocumentKind(kind.as_str().to_owned()));
        }
        let doc_id = DocumentId::new(format!("doc-{}", self.next_doc));
        self.next_doc = self.next_doc.saturating_add(1);
        let title = title.into();
        let replace_launcher = self.active().kind.is_launcher();
        if replace_launcher {
            let id = self.tabs[self.active].id;
            self.tabs[self.active] = TabSession::document(id, kind, doc_id, title);
            Ok(id)
        } else {
            let id = self.alloc_id();
            self.tabs
                .push(TabSession::document(id, kind, doc_id, title));
            self.active = self.tabs.len() - 1;
            Ok(id)
        }
    }

    /// Close a tab by id. Closing the last tab replaces it with a launcher.
    pub fn close(&mut self, id: TabId) -> Result<(), CoreError> {
        let index = self
            .tabs
            .iter()
            .position(|tab| tab.id == id)
            .ok_or_else(|| CoreError::UnknownTab(id.get().to_string()))?;
        if self.tabs.len() == 1 {
            let launcher_id = self.alloc_id();
            self.tabs[0] = TabSession::launcher(launcher_id);
            self.active = 0;
            return Ok(());
        }
        self.tabs.remove(index);
        if self.active > index {
            self.active -= 1;
        } else if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        Ok(())
    }

    /// Close the active tab.
    pub fn close_active(&mut self) -> Result<(), CoreError> {
        let id = self.active().id;
        self.close(id)
    }

    /// Activate a tab by id.
    pub fn activate(&mut self, id: TabId) -> Result<(), CoreError> {
        let index = self
            .tabs
            .iter()
            .position(|tab| tab.id == id)
            .ok_or_else(|| CoreError::UnknownTab(id.get().to_string()))?;
        self.active = index;
        Ok(())
    }

    /// Activate a 1-based tab index (`Primary+1` … `Primary+9`).
    pub fn activate_index(&mut self, one_based: usize) -> Result<(), CoreError> {
        if one_based == 0 || one_based > self.tabs.len() {
            return Err(CoreError::TabIndexOutOfRange(one_based));
        }
        self.active = one_based - 1;
        Ok(())
    }

    /// Activate the next tab, wrapping around.
    pub fn activate_next(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        self.active = (self.active + 1) % self.tabs.len();
    }

    /// Activate the previous tab, wrapping around.
    pub fn activate_prev(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        self.active = if self.active == 0 {
            self.tabs.len() - 1
        } else {
            self.active - 1
        };
    }

    /// Move the tab at `from` to `to`, keeping the same session active.
    pub fn reorder(&mut self, from: usize, to: usize) -> Result<(), CoreError> {
        if from >= self.tabs.len() || to >= self.tabs.len() {
            return Err(CoreError::TabIndexOutOfRange(from.max(to)));
        }
        if from == to {
            return Ok(());
        }
        let active_id = self.active().id;
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = self
            .tabs
            .iter()
            .position(|tab| tab.id == active_id)
            .unwrap_or(0);
        Ok(())
    }
}
