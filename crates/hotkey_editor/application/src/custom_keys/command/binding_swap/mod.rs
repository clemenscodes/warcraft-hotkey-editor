use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::WarcraftObjectId;

pub struct BindingSwap {
    source_id: WarcraftObjectId,
    target_id: WarcraftObjectId,
}

impl From<(WarcraftObjectId, WarcraftObjectId)> for BindingSwap {
    fn from((source_id, target_id): (WarcraftObjectId, WarcraftObjectId)) -> Self {
        Self {
            source_id,
            target_id,
        }
    }
}

impl Layer for BindingSwap {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for BindingSwap {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        keys.swap_system_bindings(self.source_id, self.target_id);
        Change::from((keys, ()))
    }
}
