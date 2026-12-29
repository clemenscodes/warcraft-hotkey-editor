use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AffectedUnit {
    pub unit_identity: ObjectIdentity,
    pub slot_identities: Vec<SlotIdentity>,
}

impl Layer for AffectedUnit {
    type Layer = ApplicationLayer;
}

impl ReadModel for AffectedUnit {}
