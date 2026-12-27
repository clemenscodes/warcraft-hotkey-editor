use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::Query;
use warcraft_api::CatalogVisibility;
use warcraft_api::UnitRoster;
use warcraft_api::UnitRosterRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitRosterQuery {
    visibility: CatalogVisibility,
}

impl From<CatalogVisibility> for UnitRosterQuery {
    fn from(visibility: CatalogVisibility) -> Self {
        Self { visibility }
    }
}

impl UnitRosterQuery {
    pub fn answer(&self) -> UnitRoster {
        let request = UnitRosterRequest::from(self);
        UnitRoster::from(&request)
    }

    pub fn visibility(&self) -> CatalogVisibility {
        self.visibility
    }
}

impl From<&UnitRosterQuery> for UnitRosterRequest {
    fn from(query: &UnitRosterQuery) -> Self {
        Self::new(query.visibility)
    }
}

impl Layer for UnitRosterQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitRosterQuery {
    type Output = UnitRoster;
}

#[cfg(test)]
mod tests {
    use super::UnitRosterQuery;
    use warcraft_api::CatalogVisibility;

    #[test]
    fn the_roster_lists_every_unit() {
        let visibility = CatalogVisibility::default();
        let query = UnitRosterQuery::from(visibility);
        let roster = query.answer();
        assert!(
            !roster.entries().is_empty(),
            "the roster walks every unit of every race, so it is never empty"
        );
    }
}
