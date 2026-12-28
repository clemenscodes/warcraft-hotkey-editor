use crate::entry::BrowserEntry;
use crate::entry::EntryNotation;

const CUSTOM_KEYS_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.custom-keys",
    EntryNotation::PlainState,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CustomKeysPersistence;

impl CustomKeysPersistence {
    pub fn load() -> Option<String> {
        CUSTOM_KEYS_STORAGE.load()
    }

    pub fn save(text: &str) {
        CUSTOM_KEYS_STORAGE.save(text);
    }

    pub fn remove() {
        CUSTOM_KEYS_STORAGE.remove();
    }
}
