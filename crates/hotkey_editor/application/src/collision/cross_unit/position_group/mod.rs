use crate::collision::cross_unit::AffectedUnit;
use crate::collision::cross_unit::SharedSlot;
use crate::command_card::GridRole;
use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PositionGroup {
    pub coordinate: Coordinate,
    pub grid_role: GridRole,
    pub shared_slots: Vec<SharedSlot>,
    pub affected_units: Vec<AffectedUnit>,
}

impl Layer for PositionGroup {
    type Layer = ApplicationLayer;
}

impl ReadModel for PositionGroup {}
