use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_custom_keys::CustomKeys;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BindingSwap {
    source: ObjectIdentity,
    target: ObjectIdentity,
}

impl From<(ObjectIdentity, ObjectIdentity)> for BindingSwap {
    fn from((source, target): (ObjectIdentity, ObjectIdentity)) -> Self {
        Self { source, target }
    }
}

impl Layer for BindingSwap {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for BindingSwap {
    type Outcome = ();

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let custom_keys = custom_keys.swap_system_hotkeys(self.source, self.target);
        Change::from((custom_keys, ()))
    }
}
