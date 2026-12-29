use crate::game::UnitProfile;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitProfileQuery {
    pub unit_identity: ObjectIdentity,
}

impl Layer for UnitProfileQuery {
    type Layer = ApplicationLayer;
}

impl Query for UnitProfileQuery {
    type Output = Option<UnitProfile>;
}
