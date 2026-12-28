use crate::custom_keys::query::cross_unit_collision::CrossUnitCollisionQuery;
use crate::custom_keys::query::unit_collision::UnitCollisionQuery;
use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_collision::CollisionSummary;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollisionSummaryQuery {
    grid_layout: GridLayout,
}

impl From<GridLayout> for CollisionSummaryQuery {
    fn from(grid_layout: GridLayout) -> Self {
        Self { grid_layout }
    }
}

impl Layer for CollisionSummaryQuery {
    type Layer = ApplicationLayer;
}

impl Query for CollisionSummaryQuery {
    type Output = CollisionSummary;
}

impl CollisionSummaryQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: &CustomKeys,
    ) -> CollisionSummary {
        let cross_unit_report = CrossUnitCollisionQuery.answer(game_reference, custom_keys);
        let unit_query = UnitCollisionQuery::from(self.grid_layout);
        let unit_report = unit_query.answer(game_reference, custom_keys);
        CollisionSummary::from((&cross_unit_report, &unit_report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_document_has_an_empty_summary() {
        let game_reference = GameReference::default();
        let answer = CollisionSummaryQuery::from(GridLayout::default())
            .answer(&game_reference, &CustomKeys::default());
        assert!(!answer.has_collision());
    }
}
