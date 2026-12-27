use crate::persistence::browser_entry::BrowserEntry;
use crate::persistence::browser_entry::EntryNotation;

const UPDATE_HOTKEYS_ON_MOVE_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.update-hotkeys-on-move",
    EntryNotation::Plain,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct UpdateHotkeysOnMovePersistence;

impl UpdateHotkeysOnMovePersistence {
    pub(crate) fn load() -> bool {
        let entry = UPDATE_HOTKEYS_ON_MOVE_STORAGE.load();
        Self::from_stored(entry)
    }

    pub(crate) fn save(toggle_state: bool) {
        let value = if toggle_state { "true" } else { "false" };
        UPDATE_HOTKEYS_ON_MOVE_STORAGE.save(value);
    }

    fn from_stored(entry: Option<String>) -> bool {
        let stored_value = entry.as_deref();
        stored_value != Some("false")
    }
}

#[cfg(test)]
mod update_hotkeys_on_move_tests {
    use super::UpdateHotkeysOnMovePersistence;

    #[test]
    fn absent_value_defaults_to_enabled() {
        let entry = None;
        let result = UpdateHotkeysOnMovePersistence::from_stored(entry);
        assert!(result);
    }

    #[test]
    fn explicit_false_is_disabled() {
        let entry = Some(String::from("false"));
        let result = UpdateHotkeysOnMovePersistence::from_stored(entry);
        assert!(!result);
    }

    #[test]
    fn explicit_true_is_enabled() {
        let entry = Some(String::from("true"));
        let result = UpdateHotkeysOnMovePersistence::from_stored(entry);
        assert!(result);
    }
}
