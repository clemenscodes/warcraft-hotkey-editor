use crate::entry::BrowserEntry;
use crate::entry::EntryNotation;

const HOTKEY_UPDATE_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.update-hotkeys-on-move",
    EntryNotation::PlainState,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HotkeyUpdatePersistence;

impl HotkeyUpdatePersistence {
    pub fn load() -> bool {
        let entry = HOTKEY_UPDATE_STORAGE.load();
        Self::parse_stored_entry(entry)
    }

    pub fn save(toggle_state: bool) {
        let value = if toggle_state { "true" } else { "false" };
        HOTKEY_UPDATE_STORAGE.save(value);
    }

    fn parse_stored_entry(entry: Option<String>) -> bool {
        let stored_value = entry.as_deref();
        stored_value != Some("false")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn absent_value_defaults_to_enabled() {
        let entry = None;
        let result = HotkeyUpdatePersistence::parse_stored_entry(entry);
        assert!(result);
    }

    #[wasm_bindgen_test]
    fn explicit_false_is_disabled() {
        let entry = Some(String::from("false"));
        let result = HotkeyUpdatePersistence::parse_stored_entry(entry);
        assert!(!result);
    }

    #[wasm_bindgen_test]
    fn explicit_true_is_enabled() {
        let entry = Some(String::from("true"));
        let result = HotkeyUpdatePersistence::parse_stored_entry(entry);
        assert!(result);
    }

    #[wasm_bindgen_test]
    fn a_saved_preference_is_loaded() {
        for toggle_state in [false, true] {
            HotkeyUpdatePersistence::save(toggle_state);

            assert_eq!(HotkeyUpdatePersistence::load(), toggle_state);
        }
    }
}
