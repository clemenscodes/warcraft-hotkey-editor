use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotNameQuery {
    pub slot_identity: SlotIdentity,
}

impl Layer for SlotNameQuery {
    type Layer = ApplicationLayer;
}

impl Query for SlotNameQuery {
    type Output = String;
}
