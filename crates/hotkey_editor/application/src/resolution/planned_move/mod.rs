use crate::coordinate::Coordinate;
use crate::identity::ObjectIdentity;
use crate::resolution::MoveReason;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlannedMove {
    pub slot_identity: SlotIdentity,
    pub source: Coordinate,
    pub target: Coordinate,
    pub carriers: Vec<ObjectIdentity>,
    pub reason: MoveReason,
}

impl Layer for PlannedMove {
    type Layer = ApplicationLayer;
}

impl ReadModel for PlannedMove {}
