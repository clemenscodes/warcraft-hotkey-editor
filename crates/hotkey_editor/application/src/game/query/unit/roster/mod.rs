use crate::unit::UnitVisibility;
use crate::unit::listing::UnitEntry;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitRosterQuery {
    pub visibility: UnitVisibility,
}

impl Layer for UnitRosterQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitRosterQuery {
    type Output = Vec<UnitEntry>;
}
