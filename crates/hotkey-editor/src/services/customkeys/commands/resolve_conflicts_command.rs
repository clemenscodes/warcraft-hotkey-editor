use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CascadePlan;
use warcraft_keybinds::CustomKeys;

pub struct ResolveConflictsCommand;

impl Layer for ResolveConflictsCommand {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for ResolveConflictsCommand {
    type Outcome = CascadePlan;

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let outcome = keys.resolve_conflicts();
        Change::from((keys, outcome))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::ResolveConflictsCommand;
    use crate::services::customkeys::commands::assert_command;

    #[test]
    fn resolve_conflicts_is_a_command() {
        assert_command::<ResolveConflictsCommand>();
    }
}
