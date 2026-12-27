use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::GridLayout;

pub struct ApplyGridLayoutCommand {
    layout: GridLayout,
}

impl ApplyGridLayoutCommand {
    pub fn new(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl Layer for ApplyGridLayoutCommand {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for ApplyGridLayoutCommand {
    type Outcome = usize;

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let outcome = keys.apply_grid_to_all_bindings(self.layout);
        Change::from((keys, outcome))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::ApplyGridLayoutCommand;
    use crate::services::customkeys::commands::assert_command;

    #[test]
    fn a_grid_layout_change_is_a_command() {
        assert_command::<ApplyGridLayoutCommand>();
    }
}
