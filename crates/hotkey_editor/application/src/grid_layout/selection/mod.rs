use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_layout::GridLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridLayoutSelection {
    grid_layout: GridLayout,
}

impl From<GridLayout> for GridLayoutSelection {
    fn from(grid_layout: GridLayout) -> Self {
        Self { grid_layout }
    }
}

impl Layer for GridLayoutSelection {
    type Layer = ApplicationLayer;
}

impl Command<GridLayout> for GridLayoutSelection {
    type Outcome = ();

    fn change_aggregate(self, _present_layout: GridLayout) -> Change<GridLayout, Self::Outcome> {
        Change::from((self.grid_layout, ()))
    }
}
