use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SharedSlot {
    pub slot_identity: SlotIdentity,
    pub unit_identities: Vec<ObjectIdentity>,
}

impl Layer for SharedSlot {
    type Layer = ApplicationLayer;
}

impl ReadModel for SharedSlot {}
