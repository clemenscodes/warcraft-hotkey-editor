use crate::game_reference::GameReference;
use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_modification::layout::LayoutAssignment;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutAdoption {
    game_reference: GameReference,
    grid_layout: GridLayout,
}

impl From<(GameReference, GridLayout)> for LayoutAdoption {
    fn from((game_reference, grid_layout): (GameReference, GridLayout)) -> Self {
        Self {
            game_reference,
            grid_layout,
        }
    }
}

impl Layer for LayoutAdoption {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for LayoutAdoption {
    type Outcome = usize;

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let assignment = LayoutAssignment::from(self.grid_layout);
        let catalog = self.game_reference.catalog();
        let layout_change = assignment.change_keys(catalog, custom_keys);
        let change_count = layout_change.change_count();
        let custom_keys = layout_change.custom_keys().clone();
        Change::from((custom_keys, change_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    #[test]
    fn an_adoption_counts_the_hotkeys_it_changes() {
        let game_reference = GameReference::from((catalog_factory(), ""));
        let custom_keys = game_reference.parse_keys("");
        let grid_layout = GridLayout::default();
        let assignment = LayoutAssignment::from(grid_layout);
        let layout_change = assignment.change_keys(game_reference.catalog(), custom_keys.clone());

        let adoption = LayoutAdoption::from((game_reference, grid_layout));
        let change = adoption.change_aggregate(custom_keys);

        assert_eq!(change.aggregate(), layout_change.custom_keys());
        assert_eq!(change.outcome(), layout_change.change_count());
    }
}
