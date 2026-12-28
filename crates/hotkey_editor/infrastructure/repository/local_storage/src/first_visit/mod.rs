use crate::entry::BrowserEntry;
use crate::entry::EntryNotation;

const FIRST_VISIT_SEEN_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.onboarding-seen",
    EntryNotation::PlainState,
);

const FIRST_VISIT_SEEN_VALUE: &str = "true";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FirstVisitPersistence;

impl FirstVisitPersistence {
    pub fn has_completion() -> bool {
        let entry = FIRST_VISIT_SEEN_STORAGE.load();
        Self::parse_completion(entry)
    }

    pub fn mark_completion() {
        FIRST_VISIT_SEEN_STORAGE.save(FIRST_VISIT_SEEN_VALUE);
    }

    fn parse_completion(entry: Option<String>) -> bool {
        let stored_value = entry.as_deref();
        stored_value == Some(FIRST_VISIT_SEEN_VALUE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn absent_value_is_not_seen() {
        let entry = None;
        let result = FirstVisitPersistence::parse_completion(entry);
        assert!(!result);
    }

    #[wasm_bindgen_test]
    fn exact_true_value_is_seen() {
        let entry = Some(String::from("true"));
        let result = FirstVisitPersistence::parse_completion(entry);
        assert!(result);
    }

    #[wasm_bindgen_test]
    fn other_values_are_not_seen() {
        let entry = Some(String::from("false"));
        let result = FirstVisitPersistence::parse_completion(entry);
        assert!(!result);
    }

    #[wasm_bindgen_test]
    fn a_marked_completion_is_stored() {
        FIRST_VISIT_SEEN_STORAGE.remove();
        assert!(!FirstVisitPersistence::has_completion());

        FirstVisitPersistence::mark_completion();

        assert!(FirstVisitPersistence::has_completion());
    }
}
