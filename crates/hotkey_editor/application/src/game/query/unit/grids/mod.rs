use crate::command_card::UnitGrids;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitGridsQuery {
    pub unit_identity: ObjectIdentity,
}

impl Layer for UnitGridsQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitGridsQuery {
    type Output = UnitGrids;
}
