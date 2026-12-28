use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_application::system_hotkey::{KeyConflicts, SystemHotkeyOverview, SystemHotkeyQuery};
use keybind_core_custom_keys::CustomKeys;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_key::KeyCode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotBindingView {
    effective_label: String,
    key_code: KeyCode,
    colliding_names: Vec<String>,
    key_conflicts: KeyConflicts,
}

impl Layer for SlotBindingView {
    type Layer = ApplicationLayer;
}

impl Default for SlotBindingView {
    fn default() -> Self {
        Self {
            effective_label: String::new(),
            key_code: KeyCode::EscapeKey,
            colliding_names: Vec::new(),
            key_conflicts: KeyConflicts::default(),
        }
    }
}

impl SlotBindingView {
    pub fn effective_label(&self) -> &str {
        &self.effective_label
    }

    pub fn key_code(&self) -> KeyCode {
        self.key_code
    }

    pub fn has_conflict(&self) -> bool {
        !self.colliding_names.is_empty()
    }

    pub fn colliding_names(&self) -> &[String] {
        &self.colliding_names
    }

    pub fn key_conflicts(&self) -> &KeyConflicts {
        &self.key_conflicts
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotBindingQuery {
    section: ObjectIdentity,
}

impl From<ObjectIdentity> for SlotBindingQuery {
    fn from(section: ObjectIdentity) -> Self {
        Self { section }
    }
}

impl SlotBindingQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: &CustomKeys,
    ) -> SlotBindingView {
        let hotkey_query = SystemHotkeyQuery::from(custom_keys);
        let overview = SystemHotkeyOverview::from((game_reference.catalog(), hotkey_query));
        let Some(view) = overview.maybe_view(self.section) else {
            return SlotBindingView::default();
        };
        let effective_hotkey = view.effective_hotkey();
        let collisions = overview.list_collisions(self.section, effective_hotkey);
        let colliding_names = collisions.map(|collision| String::from(collision.comment()));
        SlotBindingView {
            effective_label: effective_hotkey.to_string(),
            key_code: effective_hotkey.key_code(),
            colliding_names: colliding_names.collect(),
            key_conflicts: overview.resolve_conflicts(self.section, effective_hotkey.modifier()),
        }
    }
}

impl Layer for SlotBindingQuery {
    type Layer = ApplicationLayer;
}

impl Query for SlotBindingQuery {
    type Output = SlotBindingView;
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_known_section_answers_its_default_hotkey() {
        let game_reference = GameReference::from((catalog_factory(), ""));
        let system_hotkeys = game_reference.catalog().system_hotkeys();
        let sections = system_hotkeys.iter().map(|hotkey| hotkey.section());

        for section in sections {
            let view = SlotBindingQuery::from(section)
                .answer(&game_reference, &CustomKeys::default());

            assert!(!view.effective_label().is_empty());
        }
    }

    #[test]
    fn an_unknown_section_answers_an_empty_view() {
        let game_reference = GameReference::default();
        let section = ObjectIdentity::new("itm3");

        let view = SlotBindingQuery::from(section).answer(&game_reference, &CustomKeys::default());

        assert_eq!(view, SlotBindingView::default());
        assert!(!view.has_conflict());
    }

    #[test]
    fn two_sections_of_one_key_collide() {
        let game_reference = GameReference::from((catalog_factory(), ""));
        let custom_keys = game_reference.parse_keys("[Ctr1]\nHotkey=9\n[Ctr2]\nHotkey=9");
        let section = ObjectIdentity::new("Ctr1");

        let view = SlotBindingQuery::from(section).answer(&game_reference, &custom_keys);

        let conflict_names = view.key_conflicts().comments(view.key_code());
        assert!(view.has_conflict());
        assert_eq!(view.key_code(), KeyCode::TabKey);
        assert_eq!(view.colliding_names(), ["Ctrl group 2"]);
        assert_eq!(conflict_names, ["Ctrl group 2"]);
    }
}
