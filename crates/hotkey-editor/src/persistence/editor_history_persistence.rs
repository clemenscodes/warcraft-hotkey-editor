use crate::persistence::browser_entry::BrowserEntry;
use crate::persistence::browser_entry::EntryNotation;

const UNDO_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.undo-history",
    EntryNotation::Compressed,
);

/// The undo history, stored compressed under its own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct EditorHistoryPersistence;

impl EditorHistoryPersistence {
    pub(crate) fn load() -> Option<String> {
        UNDO_STORAGE.load()
    }

    pub(crate) fn save(text: &str) {
        UNDO_STORAGE.save(text);
    }

    pub(crate) fn remove() {
        UNDO_STORAGE.remove();
    }
}
