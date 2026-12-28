use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_custom_keys::CustomKeys;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_key::KeyCode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeyAssignment {
    section: ObjectIdentity,
    key_code: KeyCode,
}

impl From<(ObjectIdentity, KeyCode)> for SystemHotkeyAssignment {
    fn from((section, key_code): (ObjectIdentity, KeyCode)) -> Self {
        Self { section, key_code }
    }
}

impl Layer for SystemHotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for SystemHotkeyAssignment {
    type Outcome = ();

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let custom_keys = custom_keys.set_system_hotkey(self.section, self.key_code);
        Change::from((custom_keys, ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn an_assignment_changes_the_key_of_its_section() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::from((&catalog, "[Ctr1]\nHotkey=9"));
        let section = ObjectIdentity::new("Ctr1");
        let assignment = SystemHotkeyAssignment::from((section, KeyCode::SpaceKey));

        let change = assignment.change_aggregate(custom_keys);

        let text = "[Ctr1]\nHotkey=32\nCtrlGroupCommand=1\n\n";
        assert_eq!(change.aggregate().to_string(), text);
    }
}
