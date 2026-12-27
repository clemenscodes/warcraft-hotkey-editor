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
