use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionCollision {
    pub grid_role: GridRole,
    pub coordinate: Coordinate,
    pub slot_identities: Vec<SlotIdentity>,
}

impl Layer for PositionCollision {
    type Layer = ApplicationLayer;
}

impl ReadModel for PositionCollision {}
