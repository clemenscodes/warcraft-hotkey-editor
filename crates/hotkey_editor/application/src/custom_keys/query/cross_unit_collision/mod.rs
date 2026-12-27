use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_collision::cross_unit_report::CrossUnitCollisionReport;
use keybind_core_custom_keys::CustomKeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CrossUnitCollisionQuery;

impl Layer for CrossUnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for CrossUnitCollisionQuery {
    type Output = CrossUnitCollisionReport;
}

impl CrossUnitCollisionQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: Option<&CustomKeys>,
    ) -> CrossUnitCollisionReport {
        let default_keys = CustomKeys::default();
        let custom_keys = custom_keys.unwrap_or(&default_keys);
        let catalog = game_reference.catalog();
        let catalog_grids = game_reference.catalog_grids();
        CrossUnitCollisionReport::from((catalog, catalog_grids, custom_keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_document_has_no_cross_unit_collisions() {
        let game_reference = GameReference::default();
        let answer = CrossUnitCollisionQuery.answer(&game_reference, None);
        assert!(!answer.has_collision());
    }
}
