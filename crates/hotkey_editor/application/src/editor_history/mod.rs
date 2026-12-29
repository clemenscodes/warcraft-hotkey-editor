mod repository;
pub mod service;
mod snapshot;

pub use repository::HistoryRepository;
pub use service::HistoryService;
pub use snapshot::EditorSnapshot;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hotkey_editor_core_editor_history as core_history;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct EditorHistory {
    content: core_history::EditorHistory,
}

impl Layer for EditorHistory {
    type Layer = ApplicationLayer;
}

impl EditorHistory {
    pub fn has_undo_snapshot(&self) -> bool {
        self.content.maybe_undo_snapshot().is_some()
    }

    pub fn has_redo_snapshot(&self) -> bool {
        self.content.maybe_redo_snapshot().is_some()
    }

    pub fn present_snapshot(&self) -> EditorSnapshot {
        EditorSnapshot::from(self.content.present_snapshot())
    }

    pub fn replace_present_snapshot(self, editor_snapshot: EditorSnapshot) -> Self {
        let content = self
            .content
            .replace_present_snapshot(editor_snapshot.into());
        Self { content }
    }

    pub(crate) fn record_snapshot(self, editor_snapshot: EditorSnapshot) -> Self {
        let content = self.content.record_snapshot(editor_snapshot.into());
        Self { content }
    }

    pub(crate) fn resolve_undo(self) -> Self {
        let content = self.content.undo_change();
        Self { content }
    }

    pub(crate) fn resolve_redo(self) -> Self {
        let content = self.content.redo_change();
        Self { content }
    }
}

impl From<&str> for EditorHistory {
    fn from(text: &str) -> Self {
        let content = core_history::EditorHistory::from(text);
        Self { content }
    }
}

impl fmt::Display for EditorHistory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}
