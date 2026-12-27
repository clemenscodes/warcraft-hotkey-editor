use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::Query;
use warcraft_keybinds::CrossUnitCollisionReport;
use warcraft_keybinds::CustomKeys;

pub struct CrossUnitCollisionQuery;

impl CrossUnitCollisionQuery {
    pub fn answer(&self, custom_keys: Option<&CustomKeys>) -> CrossUnitCollisionReport {
        let default_keys = CustomKeys::default();
        let keys = custom_keys.unwrap_or(&default_keys);
        CrossUnitCollisionReport::compute(keys)
    }
}

impl Layer for CrossUnitCollisionQuery {
    type Layer = ApplicationLayer;
}

impl Query for CrossUnitCollisionQuery {
    type Output = CrossUnitCollisionReport;
}

#[cfg(test)]
mod tests {
    use super::CrossUnitCollisionQuery;

    #[test]
    fn an_empty_document_has_no_cross_unit_collisions() {
        let query = CrossUnitCollisionQuery;
        let report = query.answer(None);
        assert!(report.position_groups().is_empty());
    }
}
