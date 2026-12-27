use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::GridLayout;

pub struct GridLayoutSelection {
    layout: GridLayout,
}

impl From<GridLayout> for GridLayoutSelection {
    fn from(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl Layer for GridLayoutSelection {
    type Layer = ApplicationLayer;
}

impl Command<GridLayout> for GridLayoutSelection {
    type Outcome = ();

    fn change_aggregate(self, _current: GridLayout) -> Change<GridLayout, Self::Outcome> {
        Change::from((self.layout, ()))
    }
}
