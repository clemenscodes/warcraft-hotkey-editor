use crate::game_reference::GameReference;
use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_conflict::plan::CascadePlan;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_modification::resolution;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConflictResolution {
    game_reference: GameReference,
}

impl From<GameReference> for ConflictResolution {
    fn from(game_reference: GameReference) -> Self {
        Self { game_reference }
    }
}

impl Layer for ConflictResolution {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for ConflictResolution {
    type Outcome = CascadePlan;

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let catalog = self.game_reference.catalog();
        let catalog_grids = self.game_reference.catalog_grids();
        let resolution =
            resolution::ConflictResolution::from((catalog, catalog_grids, custom_keys));
        let custom_keys = resolution.custom_keys().clone();
        let plan = resolution.plan().clone();
        Change::from((custom_keys, plan))
    }
}
