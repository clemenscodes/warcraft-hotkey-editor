use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_collision::unit_report::UnitCollisionReport;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitCollisionQuery {
    grid_layout: GridLayout,
}

impl From<GridLayout> for UnitCollisionQuery {
    fn from(grid_layout: GridLayout) -> Self {
        Self { grid_layout }
    }
}

impl Layer for UnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitCollisionQuery {
    type Output = UnitCollisionReport;
}

impl UnitCollisionQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: Option<&CustomKeys>,
    ) -> UnitCollisionReport {
        let default_keys = CustomKeys::default();
        let custom_keys = custom_keys.unwrap_or(&default_keys);
        let catalog = game_reference.catalog();
        let catalog_grids = game_reference.catalog_grids();
        UnitCollisionReport::from((catalog, catalog_grids, custom_keys, &self.grid_layout))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_document_has_no_unit_collisions() {
        let game_reference = GameReference::default();
        let answer = UnitCollisionQuery::from(GridLayout::default()).answer(&game_reference, None);
        assert!(!answer.has_collision());
    }
}
