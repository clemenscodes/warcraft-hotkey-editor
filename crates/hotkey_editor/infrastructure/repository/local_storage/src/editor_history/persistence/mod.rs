use crate::entry::BrowserEntry;
use crate::entry::EntryNotation;

const UNDO_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.undo-history",
    EntryNotation::Compression,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct EditorHistoryPersistence;

impl EditorHistoryPersistence {
    pub fn load() -> Option<String> {
        UNDO_STORAGE.load()
    }

    pub fn save(text: &str) {
        UNDO_STORAGE.save(text);
    }

    pub fn remove() {
        UNDO_STORAGE.remove();
    }
}
