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

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn a_swap_exchanges_the_keys_of_two_sections() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::from((&catalog, "[Ctr1]\nHotkey=9\n[Ctr2]\nHotkey=49"));
        let [source, target] = ["Ctr1", "Ctr2"].map(ObjectIdentity::new);

        let change = BindingSwap::from((source, target)).change_aggregate(custom_keys);

        let text = "[Ctr1]\nHotkey=49\nCtrlGroupCommand=1\n\n[Ctr2]\nHotkey=9\nCtrlGroupCommand=1\n\n";
        assert_eq!(change.aggregate().to_string(), text);
    }
}
