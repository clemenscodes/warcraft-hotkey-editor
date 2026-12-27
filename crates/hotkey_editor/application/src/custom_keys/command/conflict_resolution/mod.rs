use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CascadePlan;
use warcraft_keybinds::CustomKeys;

pub struct ConflictResolution;

impl Layer for ConflictResolution {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for ConflictResolution {
    type Outcome = CascadePlan;

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let outcome = keys.resolve_conflicts();
        Change::from((keys, outcome))
    }
}
