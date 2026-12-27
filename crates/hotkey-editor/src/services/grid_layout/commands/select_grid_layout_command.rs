use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::GridLayout;

pub struct SelectGridLayoutCommand {
    layout: GridLayout,
}

impl SelectGridLayoutCommand {
    pub fn new(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl Layer for SelectGridLayoutCommand {
    type Layer = ApplicationLayer;
}

impl Command<GridLayout> for SelectGridLayoutCommand {
    type Outcome = ();

    fn change_aggregate(self, _current: GridLayout) -> Change<GridLayout, Self::Outcome> {
        Change::from((self.layout, ()))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::SelectGridLayoutCommand;
    use crate::services::grid_layout::commands::assert_command;

    #[test]
    fn select_grid_layout_is_a_command() {
        assert_command::<SelectGridLayoutCommand>();
    }
}
