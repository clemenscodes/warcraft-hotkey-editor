use crate::persistence::browser_entry::BrowserEntry;
use crate::persistence::browser_entry::EntryNotation;

const ONBOARDING_SEEN_STORAGE: BrowserEntry = BrowserEntry::new(
    "warcraft-hotkey-editor.onboarding-seen",
    EntryNotation::Plain,
);

const ONBOARDING_SEEN_VALUE: &str = "true";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct OnboardingPersistence;

impl OnboardingPersistence {
    pub(crate) fn has_been_seen() -> bool {
        let entry = ONBOARDING_SEEN_STORAGE.load();
        Self::seen_from_stored(entry)
    }

    pub(crate) fn mark_seen() {
        ONBOARDING_SEEN_STORAGE.save(ONBOARDING_SEEN_VALUE);
    }

    fn seen_from_stored(entry: Option<String>) -> bool {
        let stored_value = entry.as_deref();
        stored_value == Some(ONBOARDING_SEEN_VALUE)
    }
}

#[cfg(test)]
mod onboarding_tests {
    use super::OnboardingPersistence;

    #[test]
    fn absent_value_is_not_seen() {
        let entry = None;
        let result = OnboardingPersistence::seen_from_stored(entry);
        assert!(!result);
    }

    #[test]
    fn exact_true_value_is_seen() {
        let entry = Some(String::from("true"));
        let result = OnboardingPersistence::seen_from_stored(entry);
        assert!(result);
    }

    #[test]
    fn other_values_are_not_seen() {
        let entry = Some(String::from("false"));
        let result = OnboardingPersistence::seen_from_stored(entry);
        assert!(!result);
    }
}
