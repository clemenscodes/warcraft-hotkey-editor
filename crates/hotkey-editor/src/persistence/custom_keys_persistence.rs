use crate::persistence::browser_entry::BrowserEntry;
use crate::persistence::browser_entry::EntryNotation;

const CUSTOM_KEYS_STORAGE: BrowserEntry =
    BrowserEntry::new("warcraft-hotkey-editor.custom-keys", EntryNotation::Plain);

/// The CustomKeys.txt text, the single source of truth, under its own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CustomKeysPersistence;

impl CustomKeysPersistence {
    pub(crate) fn load() -> Option<String> {
        CUSTOM_KEYS_STORAGE.load()
    }

    pub(crate) fn save(text: &str) {
        CUSTOM_KEYS_STORAGE.save(text);
    }

    pub(crate) fn remove() {
        CUSTOM_KEYS_STORAGE.remove();
    }
}
