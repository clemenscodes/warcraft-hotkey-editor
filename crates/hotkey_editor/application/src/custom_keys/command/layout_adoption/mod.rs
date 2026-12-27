use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::GridLayout;

pub struct LayoutAdoption {
    layout: GridLayout,
}

impl From<GridLayout> for LayoutAdoption {
    fn from(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl Layer for LayoutAdoption {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for LayoutAdoption {
    type Outcome = usize;

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let outcome = keys.apply_grid_to_all_bindings(self.layout);
        Change::from((keys, outcome))
    }
}
