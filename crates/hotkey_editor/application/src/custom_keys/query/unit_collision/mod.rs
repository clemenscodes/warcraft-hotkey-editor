use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::Query;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::UnitCollisionReport;

pub struct UnitCollisionQuery {
    layout: GridLayout,
}

impl From<GridLayout> for UnitCollisionQuery {
    fn from(layout: GridLayout) -> Self {
        Self { layout }
    }
}

impl UnitCollisionQuery {
    pub fn answer(&self, custom_keys: Option<&CustomKeys>) -> UnitCollisionReport {
        let default_keys = CustomKeys::default();
        let keys = custom_keys.unwrap_or(&default_keys);
        UnitCollisionReport::compute(keys, self.layout)
    }
}

impl Layer for UnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitCollisionQuery {
    type Output = UnitCollisionReport;
}

#[cfg(test)]
mod tests {
    use super::UnitCollisionQuery;
    use warcraft_keybinds::GridLayout;

    #[test]
    fn an_empty_document_has_no_unit_collisions() {
        let layout = GridLayout::default();
        let query = UnitCollisionQuery::from(layout);
        let report = query.answer(None);
        assert!(report.entries().is_empty());
    }
}
