use crate::coordinate::Coordinate;
use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnresolvedSlot {
    pub slot_identity: SlotIdentity,
    pub coordinate: Coordinate,
    pub carriers: Vec<ObjectIdentity>,
}

impl Layer for UnresolvedSlot {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnresolvedSlot {}
