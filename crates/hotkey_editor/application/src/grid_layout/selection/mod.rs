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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selection_replaces_the_present_layout() {
        let mut coordinates = GridLayout::coordinates();
        let source = coordinates.next().expect("the grid has a slot");
        let target = coordinates.next().expect("the grid has a second slot");
        let grid_layout = GridLayout::default().swap_letters(source, target);

        let selection = GridLayoutSelection::from(grid_layout);
        let change = selection.change_aggregate(GridLayout::default());

        assert_eq!(change.aggregate(), &grid_layout);
    }
}
