use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::Query;
use warcraft_keybinds::CollisionSummary;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::GridLayout;

pub struct CollisionSummaryQuery {
    layout: GridLayout,
}

impl From<GridLayout> for CollisionSummaryQuery {
    fn from(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl CollisionSummaryQuery {
    pub fn answer(&self, custom_keys: Option<&CustomKeys>) -> CollisionSummary {
        match custom_keys {
            Some(keys) => CollisionSummary::compute(keys, self.layout),
            None => CollisionSummary::default(),
        }
    }
}

impl Layer for CollisionSummaryQuery {
    type Layer = ApplicationLayer;
}

impl Query for CollisionSummaryQuery {
    type Output = CollisionSummary;
}

#[cfg(test)]
mod tests {
    use super::CollisionSummaryQuery;
    use warcraft_keybinds::GridLayout;

    #[test]
    fn an_empty_document_summarises_to_no_collisions() {
        let layout = GridLayout::default();
        let query = CollisionSummaryQuery::from(layout);
        let summary = query.answer(None);
        assert_eq!(summary, warcraft_keybinds::CollisionSummary::default());
    }
}
